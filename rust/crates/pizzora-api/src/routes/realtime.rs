use std::sync::atomic::Ordering;

use axum::extract::ws::{close_code, CloseFrame, Message, WebSocket, WebSocketUpgrade};
use axum::extract::{FromRequestParts, Query, Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use tracing::warn;

use crate::dto::{EventsReplayResponse, WsEventsFrame};
use crate::error::{now_iso8601, ApiError};
use crate::extractors::{authenticate_ws_parts, AuthPrincipal};
use crate::state::AppState;

/// Maximum number of replay pages fetched during a single WebSocket handshake.
///
/// Each page streams at most 100 authorized events (scanning at most 1,000
/// outbox rows) directly to the socket, so memory stays bounded regardless of
/// backlog size; the bound only caps handshake duration and database work. It
/// is not a truncation license: if backlog remains after this many pages, the
/// connection is closed with a resumable cursor instead of being registered as
/// live (RT-01).
pub(crate) const MAX_WS_REPLAY_PAGES: u32 = 100;

/// What the WebSocket handshake does after a replay page (RT-01 paging policy).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WsReplayAction {
    /// Backlog remains and the page budget is not exhausted: fetch the next
    /// page from the returned cursor.
    Continue,
    /// `has_more == false`: the backlog is fully replayed, so the session may
    /// be registered as live at the final cursor.
    CaughtUp,
    /// The page budget is exhausted while backlog remains. Never register as
    /// live: close so the client reconnects with `since_seq` and resumes from
    /// the last frame it received.
    Truncated,
}

pub(crate) fn ws_replay_action(pages_fetched: u32, has_more: bool) -> WsReplayAction {
    if !has_more {
        WsReplayAction::CaughtUp
    } else if pages_fetched >= MAX_WS_REPLAY_PAGES {
        WsReplayAction::Truncated
    } else {
        WsReplayAction::Continue
    }
}

#[derive(Debug, Deserialize, Default)]
pub struct ReplayQuery {
    pub since_seq: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Deserialize, Default)]
pub struct WsEventsQuery {
    pub ticket: Option<String>,
    pub since_seq: Option<i64>,
}

pub async fn replay_events(
    State(state): State<AppState>,
    AuthPrincipal(principal): AuthPrincipal,
    Query(query): Query<ReplayQuery>,
) -> Result<Json<EventsReplayResponse>, ApiError> {
    let since_seq = query.since_seq.unwrap_or(0);
    let limit = query.limit.unwrap_or(100);
    let resp = state
        .realtime_event_service
        .replay_events(&principal, since_seq, limit)
        .await?;
    Ok(Json(resp))
}

pub async fn ws_events(
    State(state): State<AppState>,
    Query(query): Query<WsEventsQuery>,
    req: Request,
) -> Response {
    let (mut parts, _body) = req.into_parts();
    let principal = match authenticate_ws_parts(&parts, &state, query.ticket.as_deref()).await {
        Ok(p) => p,
        Err(err) => {
            if let Some(cid) = parts.extensions.get::<crate::middleware::CorrelationId>() {
                return err.into_response_with_correlation(&cid.0);
            }
            return err.into_response();
        }
    };

    let ws_upgrade = match WebSocketUpgrade::from_request_parts(&mut parts, &state).await {
        Ok(ws) => ws,
        Err(_) => {
            return (
                StatusCode::UPGRADE_REQUIRED,
                "WebSocket upgrade headers are required.",
            )
                .into_response();
        }
    };

    let max_frame_bytes =
        usize::try_from(state.config.security.max_ws_frame_bytes).unwrap_or(65_536);
    let since_seq = query.since_seq;

    ws_upgrade.on_upgrade(move |socket| {
        handle_ws_connection(socket, state, principal, since_seq, max_frame_bytes)
    })
}

async fn handle_ws_connection(
    mut socket: WebSocket,
    state: AppState,
    principal: pizzora_auth::PizzoraPrincipal,
    since_seq_param: Option<i64>,
    max_frame_bytes: usize,
) {
    let mut cursor_seq = 0i64;
    if let Some(since_seq) = since_seq_param.filter(|v| *v >= 0) {
        let mut page_since = since_seq;
        let mut sent_any_replay_frame = false;
        let mut pages_fetched = 0u32;
        // Page until the backlog is fully replayed (`has_more == false`). Every
        // page with `has_more == true` strictly advances the scan cursor, so the
        // loop terminates; the budget only bounds pathological handshakes.
        let truncated = loop {
            let Ok(replay) = state
                .realtime_event_service
                .replay_events(&principal, page_since, 100)
                .await
            else {
                let _ = socket.send(Message::Close(None)).await;
                return;
            };
            pages_fetched += 1;
            cursor_seq = cursor_seq.max(replay.server_high_water_seq);
            if !replay.events.is_empty() || !sent_any_replay_frame {
                let frame = WsEventsFrame {
                    frame_type: if replay.events.is_empty() {
                        "HEARTBEAT".to_owned()
                    } else {
                        "EVENTS".to_owned()
                    },
                    events: replay.events,
                    server_high_water_seq: replay.server_high_water_seq,
                    server_now: replay.server_now,
                    resumed_from_seq: (pages_fetched == 1).then_some(since_seq),
                };
                if let Ok(encoded) = serde_json::to_string(&frame) {
                    if socket.send(Message::Text(encoded.into())).await.is_err() {
                        return;
                    }
                    sent_any_replay_frame = true;
                }
            }
            page_since = replay.server_high_water_seq;
            match ws_replay_action(pages_fetched, replay.has_more) {
                WsReplayAction::Continue => {}
                WsReplayAction::CaughtUp => break false,
                WsReplayAction::Truncated => break true,
            }
        };
        if truncated {
            // RT-01: a truncated replay must never register as caught up. The
            // client resumes from the highest `server_high_water_seq` it
            // received through the existing `since_seq` contract; every attempt
            // advances the cursor, so reconnecting converges instead of
            // silently dropping the remaining historical events.
            warn!(
                user_id = %principal.user_id,
                since_seq,
                cursor_seq,
                pages_fetched,
                "ws replay page budget exhausted with backlog remaining; closing for resumable reconnect"
            );
            let _ = socket
                .send(Message::Close(Some(CloseFrame {
                    code: close_code::POLICY,
                    reason:
                        "replay backlog exceeds page budget; reconnect with since_seq to resume"
                            .into(),
                })))
                .await;
            return;
        }
    } else {
        cursor_seq = state
            .realtime_event_service
            .current_high_water_seq()
            .await
            .unwrap_or(0);
        let initial = WsEventsFrame {
            frame_type: "HEARTBEAT".to_owned(),
            events: Vec::new(),
            server_high_water_seq: cursor_seq,
            server_now: now_iso8601(),
            resumed_from_seq: None,
        };
        if let Ok(encoded) = serde_json::to_string(&initial) {
            if socket.send(Message::Text(encoded.into())).await.is_err() {
                return;
            }
        }
    }

    let mut handle = state.realtime_hub.register_session(&principal, cursor_seq);
    let mut heartbeat_interval = tokio::time::interval(state.ws_heartbeat_interval);
    heartbeat_interval.tick().await;

    loop {
        tokio::select! {
            maybe_frame = handle.outbound_rx.recv() => {
                match maybe_frame {
                    Some(frame) => {
                        if let Ok(encoded) = serde_json::to_string(&frame) {
                            if socket.send(Message::Text(encoded.into())).await.is_err() {
                                break;
                            }
                        }
                    }
                    None => break,
                }
            }
            _ = heartbeat_interval.tick() => {
                // M4.7 bounded revocation revalidation: every heartbeat tick
                // re-checks session revocation and user activity against
                // PostgreSQL (the authoritative source). Detection is bounded
                // by the heartbeat interval (20 s by default), not immediate;
                // database failures close the connection (fail closed) rather
                // than silently continuing an unvalidated session.
                match state
                    .authz_service
                    .is_session_active(principal.user_id, principal.session_id)
                    .await
                {
                    Ok(true) => {}
                    Ok(false) => {
                        warn!(
                            user_id = %principal.user_id,
                            session_id = %principal.session_id,
                            "websocket session revoked or user deactivated; closing connection"
                        );
                        let _ = socket.send(Message::Close(None)).await;
                        break;
                    }
                    Err(err) => {
                        warn!(
                            error = %err,
                            user_id = %principal.user_id,
                            "websocket session revalidation failed; closing connection (fail closed)"
                        );
                        let _ = socket.send(Message::Close(None)).await;
                        break;
                    }
                }

                let db_hw = state
                    .realtime_event_service
                    .current_high_water_seq()
                    .await
                    .unwrap_or(0);
                let seq = handle.last_sent_seq.load(Ordering::Acquire).max(db_hw);
                let hb = WsEventsFrame {
                    frame_type: "HEARTBEAT".to_owned(),
                    events: Vec::new(),
                    server_high_water_seq: seq,
                    server_now: now_iso8601(),
                    resumed_from_seq: None,
                };
                if let Ok(encoded) = serde_json::to_string(&hb) {
                    if socket.send(Message::Text(encoded.into())).await.is_err() {
                        break;
                    }
                }
            }
            incoming = socket.recv() => {
                match incoming {
                    Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                    Some(Ok(Message::Text(text))) => {
                        if text.len() > max_frame_bytes {
                            let _ = socket.send(Message::Close(None)).await;
                            break;
                        }
                    }
                    Some(Ok(Message::Binary(bin))) => {
                        if bin.len() > max_frame_bytes {
                            let _ = socket.send(Message::Close(None)).await;
                            break;
                        }
                    }
                    Some(Ok(Message::Ping(payload))) => {
                        if socket.send(Message::Pong(payload)).await.is_err() {
                            break;
                        }
                    }
                    Some(Ok(Message::Pong(_))) => {}
                }
            }
        }
    }

    state.realtime_hub.unregister_session(handle.session_id);
}
