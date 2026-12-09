mod common;

use std::collections::HashMap;
use std::time::Duration;

use pizzora_api::dto::{
    CartItemInputDto, CheckoutRequest, CheckoutResponse, EventsReplayResponse,
    KdsTicketActionResponse, RealtimeEventDto, WsEventsFrame,
};
use pizzora_auth::WsTicketResponse;
use pizzora_core::{FulfillmentType, PaymentMethod, ScheduleType};
use pizzora_db::{new_uuid_v4, AddressDto, UpsertAddressRequest};
use reqwest::StatusCode;
use serde_json::json;
use sqlx::{PgPool, Row as _};
use uuid::Uuid;

use common::{seed_full_storefront_via_owner_api, setup_pool, TestServer, TestWsClient, WsFrame};

fn unique_pincode(seed: &Uuid) -> String {
    let bytes = seed.as_bytes();
    let tail = 10_000 + ((u32::from(bytes[0]) << 8 | u32::from(bytes[1])) % 89_000);
    format!("5{tail:05}")
}

async fn sequence_unsequenced_outbox(pool: &PgPool) -> i64 {
    let mut tx = pool.begin().await.expect("begin sequence tx");
    let cursor_last: i64 =
        sqlx::query_scalar("SELECT last_seq FROM event_stream_cursor WHERE id = 1 FOR UPDATE")
            .fetch_one(&mut *tx)
            .await
            .expect("lock event_stream_cursor");
    let max_existing: i64 =
        sqlx::query_scalar("SELECT COALESCE(MAX(stream_seq), 0) FROM outbox_events")
            .fetch_one(&mut *tx)
            .await
            .expect("max stream_seq");
    let mut next_seq = cursor_last.max(max_existing);

    let rows = sqlx::query(
        r#"
        SELECT id
        FROM outbox_events
        WHERE stream_seq IS NULL
        ORDER BY created_at ASC, id ASC
        FOR UPDATE
        "#,
    )
    .fetch_all(&mut *tx)
    .await
    .expect("select unsequenced outbox");

    for row in rows {
        next_seq += 1;
        let id: Uuid = row.try_get("id").unwrap();
        sqlx::query("UPDATE outbox_events SET stream_seq = $1, sequenced_at = NOW() WHERE id = $2")
            .bind(next_seq)
            .bind(id)
            .execute(&mut *tx)
            .await
            .expect("assign stream_seq");
    }

    sqlx::query("UPDATE event_stream_cursor SET last_seq = $1 WHERE id = 1")
        .bind(next_seq)
        .execute(&mut *tx)
        .await
        .expect("update event_stream_cursor");

    tx.commit().await.expect("commit sequence tx");
    next_seq
}

async fn next_ws_events_frame(ws: &mut TestWsClient) -> WsEventsFrame {
    tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            let text = ws.next_text_frame().await.expect("ws text frame");
            let frame: WsEventsFrame = serde_json::from_str(&text).expect("parse WsEventsFrame");
            if frame.frame_type == "EVENTS" {
                return frame;
            }
        }
    })
    .await
    .expect("timed out waiting for EVENTS ws frame")
}

async fn assert_only_heartbeats(ws: &mut TestWsClient, window: Duration) {
    let mut hb_count = 0usize;
    let res = tokio::time::timeout(window, async {
        loop {
            let text = ws.next_text_frame().await.expect("ws text frame");
            let frame: WsEventsFrame = serde_json::from_str(&text).expect("parse WsEventsFrame");
            assert_eq!(
                frame.frame_type, "HEARTBEAT",
                "unexpected leaked event frame: {frame:?}"
            );
            hb_count += 1;
        }
    })
    .await;
    assert!(res.is_err(), "heartbeat assertion loop exited unexpectedly");
    assert!(
        hb_count >= 1,
        "expected at least 1 periodic heartbeat frame"
    );
}

async fn wait_for_session_count(srv: &TestServer, expected: usize) {
    tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            if srv.state.realtime_hub.connected_session_count() == expected {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap_or_else(|_| {
        panic!(
            "timed out waiting for connected_session_count == {expected} (actual {})",
            srv.state.realtime_hub.connected_session_count()
        )
    });
}

#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_ws_ticket_bearer_auth_single_use_and_revocation() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];

    let (_, _, cust_tokens) = srv.register_and_verify_customer(tag).await;

    // 1. Missing auth or bogus ticket rejected with 401
    let no_auth = TestWsClient::connect(srv.addr, "/ws/v1/events", None)
        .await
        .expect_err("unauthenticated ws connect must fail");
    assert!(no_auth.starts_with("HTTP/1.1 401 "), "got: {no_auth}");

    let bad_ticket = TestWsClient::connect(srv.addr, "/ws/v1/events?ticket=bogus-ticket", None)
        .await
        .expect_err("bogus ticket must fail");
    assert!(bad_ticket.starts_with("HTTP/1.1 401 "), "got: {bad_ticket}");

    // 2. Single-use ws-ticket connect succeeds, second use rejected with 401
    let ticket_resp: WsTicketResponse = srv
        .client
        .post(srv.url("/api/v1/auth/ws-ticket"))
        .bearer_auth(&cust_tokens.access_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();

    let ws_path = format!("/ws/v1/events?ticket={}", ticket_resp.ticket);
    let mut ws1 = TestWsClient::connect(srv.addr, &ws_path, None)
        .await
        .expect("single-use ticket ws connect");
    let init1_raw = ws1.next_text_frame().await.unwrap();
    let init1: WsEventsFrame = serde_json::from_str(&init1_raw).unwrap();
    assert_eq!(init1.frame_type, "HEARTBEAT");
    assert_eq!(init1.resumed_from_seq, None);
    let _ = ws1.send_close().await;

    let replay_ticket = TestWsClient::connect(srv.addr, &ws_path, None)
        .await
        .expect_err("replayed single-use ticket must be rejected");
    assert!(
        replay_ticket.starts_with("HTTP/1.1 401 "),
        "got: {replay_ticket}"
    );

    // 3. Bearer JWT auth works while session is active
    let mut ws_bearer =
        TestWsClient::connect(srv.addr, "/ws/v1/events", Some(&cust_tokens.access_token))
            .await
            .expect("bearer ws connect");
    let init2_raw = ws_bearer.next_text_frame().await.unwrap();
    let init2: WsEventsFrame = serde_json::from_str(&init2_raw).unwrap();
    assert_eq!(init2.frame_type, "HEARTBEAT");
    let _ = ws_bearer.send_close().await;

    // 4. Ticket minted before logout + Bearer token are both rejected after logout
    let pre_logout_ticket: WsTicketResponse = srv
        .client
        .post(srv.url("/api/v1/auth/ws-ticket"))
        .bearer_auth(&cust_tokens.access_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();

    let logout_resp = srv
        .client
        .post(srv.url("/api/v1/auth/logout"))
        .bearer_auth(&cust_tokens.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(logout_resp.status(), StatusCode::OK);

    let revoked_bearer =
        TestWsClient::connect(srv.addr, "/ws/v1/events", Some(&cust_tokens.access_token))
            .await
            .expect_err("revoked bearer ws connect must fail");
    assert!(
        revoked_bearer.starts_with("HTTP/1.1 401 "),
        "got: {revoked_bearer}"
    );

    let revoked_ticket = TestWsClient::connect(
        srv.addr,
        &format!("/ws/v1/events?ticket={}", pre_logout_ticket.ticket),
        None,
    )
    .await
    .expect_err("pre-logout ticket must fail after session revocation");
    assert!(
        revoked_ticket.starts_with("HTTP/1.1 401 "),
        "got: {revoked_ticket}"
    );
}

#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_events_replay_and_ws_resume_with_room_isolation() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let uid = new_uuid_v4();
    let tag = &uid.simple().to_string()[..8];
    let pincode = unique_pincode(&uid);

    let (_, owner_tokens) = srv.bootstrap_and_login_owner(tag).await;
    let (_, kds_tokens) = srv
        .create_and_login_kitchen_staff(&owner_tokens.access_token, tag)
        .await;
    let (cust_a_id, _, cust_a_tokens) =
        srv.register_and_verify_customer(&format!("ca-{tag}")).await;
    let (_, _, cust_b_tokens) = srv.register_and_verify_customer(&format!("cb-{tag}")).await;
    let seeded =
        seed_full_storefront_via_owner_api(&srv, &owner_tokens.access_token, tag, &pincode).await;

    let addr_a: AddressDto = srv
        .client
        .post(srv.url("/api/v1/me/addresses"))
        .bearer_auth(&cust_a_tokens.access_token)
        .json(&UpsertAddressRequest {
            label: "Home".to_owned(),
            line1: "Indiranagar 12th Main".to_owned(),
            line2: None,
            landmark: None,
            pincode: pincode.clone(),
            city: "Bengaluru".to_owned(),
            is_default: true,
        })
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();

    // Flush any prior unsequenced rows so our baseline marks the exact start of Customer A's flow
    let baseline_seq = sequence_unsequenced_outbox(&srv.pool).await;

    let item = CartItemInputDto {
        id: None,
        product_id: seeded.product.id.clone(),
        variant_id: seeded.variant_id.clone(),
        crust_id: seeded.crust.id.clone(),
        topping_ids: vec![seeded.topping.id.clone()],
        quantity: 1,
        client_unit_price_paise: None,
        cheese_id: None,
        sauce_id: None,
        standard_topping_ids: Vec::new(),
        half_and_half_config_id: None,
        half_and_half_left_topping_ids: Vec::new(),
        half_and_half_right_topping_ids: Vec::new(),
    };

    // COD checkout -> ORDER_PLACED outbox event
    let cod_resp: CheckoutResponse = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&cust_a_tokens.access_token)
        .header("Idempotency-Key", format!("ws-cod-{tag}"))
        .json(&CheckoutRequest {
            items: vec![item.clone()],
            fulfillment_type: FulfillmentType::Delivery,
            schedule_type: ScheduleType::Asap,
            scheduled_slot_id: None,
            address_id: Some(addr_a.id.clone()),
            payment_method: PaymentMethod::Cod,
            coupon_code: None,
            clear_cart: false,
        })
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let cod_order_id = cod_resp.order.id.clone();

    // KDS ack -> KITCHEN_ACKNOWLEDGED outbox event (maps to wire `kitchen.acknowledged`,
    // matching the Kotlin KitchenRoutes ack contract)
    let ack_resp: KdsTicketActionResponse = srv
        .client
        .post(srv.url(&format!("/api/v1/kds/orders/{cod_order_id}/ack")))
        .bearer_auth(&kds_tokens.access_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(ack_resp.ticket.id, cod_order_id);

    // KDS start-prep -> ORDER_STATUS_CHANGED outbox event (maps to wire `order.status_changed`)
    let prep_resp: KdsTicketActionResponse = srv
        .client
        .post(srv.url(&format!("/api/v1/kds/orders/{cod_order_id}/start-prep")))
        .bearer_auth(&kds_tokens.access_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(prep_resp.ticket.id, cod_order_id);

    // Razorpay checkout -> inserts internal PAYMENT_GATEWAY_ORDER_REQUESTED (must NEVER replay)
    let rzp_resp = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&cust_a_tokens.access_token)
        .header("Idempotency-Key", format!("ws-rzp-{tag}"))
        .json(&CheckoutRequest {
            items: vec![item],
            fulfillment_type: FulfillmentType::Delivery,
            schedule_type: ScheduleType::Asap,
            scheduled_slot_id: None,
            address_id: Some(addr_a.id),
            payment_method: PaymentMethod::Razorpay,
            coupon_code: None,
            clear_cart: false,
        })
        .send()
        .await
        .unwrap();
    assert_eq!(rzp_resp.status(), StatusCode::CREATED);

    // Insert a private NOTIFICATION_CREATED outbox event targeted exclusively at Customer A
    let notif_event_id = new_uuid_v4();
    sqlx::query(
        r#"
        INSERT INTO outbox_events (
            id, aggregate_type, aggregate_id, aggregate_version, event_type,
            payload_json, stream_seq, sequenced_at, dispatch_status, published_at
        ) VALUES ($1, 'NOTIFICATION', $2, 1, 'NOTIFICATION_CREATED', $3, NULL, NULL, 'PENDING', NULL)
        "#,
    )
    .bind(notif_event_id)
    .bind(notif_event_id)
    .bind(json!({
        "user_id": cust_a_id.to_string(),
        "title": "Order Acknowledged",
        "order_id": cod_order_id,
    }))
    .execute(&srv.pool)
    .await
    .unwrap();

    let high_water_after = sequence_unsequenced_outbox(&srv.pool).await;
    assert!(high_water_after > baseline_seq);

    // 1. HTTP replay checks across Customer A, Customer B, KDS, and Owner
    let replay_a: EventsReplayResponse = srv
        .client
        .get(srv.url(&format!(
            "/api/v1/events/replay?since_seq={baseline_seq}&limit=100"
        )))
        .bearer_auth(&cust_a_tokens.access_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(replay_a.server_high_water_seq, high_water_after);
    assert!(replay_a
        .events
        .iter()
        .any(|e| e.aggregate_id == cod_order_id && e.event_type == "order.created"));
    assert!(replay_a
        .events
        .iter()
        .any(|e| e.aggregate_id == cod_order_id && e.event_type == "kitchen.acknowledged"));
    assert!(replay_a.events.iter().any(
        |e| e.event_id == notif_event_id.to_string() && e.event_type == "notification.created"
    ));
    assert!(!replay_a.events.iter().any(|e| {
        e.event_type.contains("payment_gateway_order_requested")
            || e.event_type.contains("email_delivery_requested")
    }));

    let replay_b: EventsReplayResponse = srv
        .client
        .get(srv.url(&format!(
            "/api/v1/events/replay?since_seq={baseline_seq}&limit=100"
        )))
        .bearer_auth(&cust_b_tokens.access_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(
        replay_b.events.is_empty(),
        "Customer B must not see Customer A events: {:?}",
        replay_b.events
    );

    let replay_kds: EventsReplayResponse = srv
        .client
        .get(srv.url(&format!(
            "/api/v1/events/replay?since_seq={baseline_seq}&limit=100"
        )))
        .bearer_auth(&kds_tokens.access_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(replay_kds
        .events
        .iter()
        .any(|e| e.aggregate_id == cod_order_id && e.event_type == "order.created"));
    assert!(!replay_kds
        .events
        .iter()
        .any(|e| e.event_id == notif_event_id.to_string()));

    let replay_owner: EventsReplayResponse = srv
        .client
        .get(srv.url(&format!(
            "/api/v1/events/replay?since_seq={baseline_seq}&limit=100"
        )))
        .bearer_auth(&owner_tokens.access_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(replay_owner
        .events
        .iter()
        .any(|e| e.aggregate_id == cod_order_id && e.event_type == "order.status_changed"));
    assert!(!replay_owner
        .events
        .iter()
        .any(|e| e.event_id == notif_event_id.to_string()));

    // 2. WebSocket resume (?since_seq=baseline_seq) pushes EVENTS for Customer A and empty HEARTBEAT for Customer B
    let mut ws_a = TestWsClient::connect(
        srv.addr,
        &format!("/ws/v1/events?since_seq={baseline_seq}"),
        Some(&cust_a_tokens.access_token),
    )
    .await
    .unwrap();
    let frame_a: WsEventsFrame =
        serde_json::from_str(&ws_a.next_text_frame().await.unwrap()).unwrap();
    assert_eq!(frame_a.frame_type, "EVENTS");
    assert_eq!(frame_a.resumed_from_seq, Some(baseline_seq));
    assert!(frame_a
        .events
        .iter()
        .any(|e| e.aggregate_id == cod_order_id && e.event_type == "order.created"));
    let _ = ws_a.send_close().await;

    let mut ws_b = TestWsClient::connect(
        srv.addr,
        &format!("/ws/v1/events?since_seq={baseline_seq}"),
        Some(&cust_b_tokens.access_token),
    )
    .await
    .unwrap();
    let frame_b: WsEventsFrame =
        serde_json::from_str(&ws_b.next_text_frame().await.unwrap()).unwrap();
    assert_eq!(frame_b.frame_type, "HEARTBEAT");
    assert!(frame_b.events.is_empty());
    assert_eq!(frame_b.resumed_from_seq, Some(baseline_seq));
    let _ = ws_b.send_close().await;
}

#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_ws_live_hub_fanout_heartbeat_ping_pong_and_oversized_frame() {
    let pool = setup_pool().await;
    let env_overrides = HashMap::from([("MAX_WS_FRAME_BYTES".to_owned(), "128".to_owned())]);
    let srv =
        TestServer::spawn_with_options(pool, env_overrides, false, Some(Duration::from_millis(50)))
            .await;
    let tag = &new_uuid_v4().simple().to_string()[..8];

    let (_, owner_tokens) = srv.bootstrap_and_login_owner(tag).await;
    let (_, kds_tokens) = srv
        .create_and_login_kitchen_staff(&owner_tokens.access_token, tag)
        .await;
    let (cust_a_id, _, cust_a_tokens) =
        srv.register_and_verify_customer(&format!("la-{tag}")).await;
    let (_, _, cust_b_tokens) = srv.register_and_verify_customer(&format!("lb-{tag}")).await;

    let baseline_sessions = srv.state.realtime_hub.connected_session_count();

    let mut ws_a =
        TestWsClient::connect(srv.addr, "/ws/v1/events", Some(&cust_a_tokens.access_token))
            .await
            .unwrap();
    let mut ws_b =
        TestWsClient::connect(srv.addr, "/ws/v1/events", Some(&cust_b_tokens.access_token))
            .await
            .unwrap();
    let mut ws_kds =
        TestWsClient::connect(srv.addr, "/ws/v1/events", Some(&kds_tokens.access_token))
            .await
            .unwrap();
    let mut ws_owner =
        TestWsClient::connect(srv.addr, "/ws/v1/events", Some(&owner_tokens.access_token))
            .await
            .unwrap();

    // Consume initial HEARTBEAT frames and wait for server registration
    for ws in [&mut ws_a, &mut ws_b, &mut ws_kds, &mut ws_owner] {
        let init: WsEventsFrame =
            serde_json::from_str(&ws.next_text_frame().await.unwrap()).unwrap();
        assert_eq!(init.frame_type, "HEARTBEAT");
    }
    wait_for_session_count(&srv, baseline_sessions + 4).await;

    let hw = srv
        .state
        .realtime_event_service
        .current_high_water_seq()
        .await
        .unwrap();
    let live_seq = hw + 100;
    let order_id = new_uuid_v4();

    let mut payload = serde_json::Map::new();
    payload.insert(
        "customer_id".to_owned(),
        serde_json::Value::String(cust_a_id.to_string()),
    );
    payload.insert(
        "order_number".to_owned(),
        serde_json::Value::String(format!("PIZ-WS-{tag}")),
    );
    let live_dto = RealtimeEventDto {
        event_id: new_uuid_v4().to_string(),
        stream_seq: live_seq,
        event_type: "ORDER_PLACED".to_owned(),
        aggregate_type: "ORDER".to_owned(),
        aggregate_id: order_id.to_string(),
        aggregate_version: 1,
        payload,
        sequenced_at: Some(chrono::Utc::now().to_rfc3339()),
        created_at: chrono::Utc::now().to_rfc3339(),
    };

    assert!(srv
        .state
        .realtime_hub
        .dispatch_serialized(&serde_json::to_string(&live_dto).unwrap()));

    let fa = next_ws_events_frame(&mut ws_a).await;
    assert_eq!(fa.events[0].event_type, "order.created");
    assert_eq!(fa.events[0].stream_seq, live_seq);

    let fk = next_ws_events_frame(&mut ws_kds).await;
    assert_eq!(fk.events[0].aggregate_id, order_id.to_string());

    let fo = next_ws_events_frame(&mut ws_owner).await;
    assert_eq!(fo.events[0].aggregate_id, order_id.to_string());

    // Customer B receives heartbeats (proving 50ms heartbeat loop works) and zero leaked events
    assert_only_heartbeats(&mut ws_b, Duration::from_millis(220)).await;

    // Duplicate/stale stream_seq and internal worker command are dropped
    assert!(!srv
        .state
        .realtime_hub
        .dispatch_serialized(&serde_json::to_string(&live_dto).unwrap()));

    let internal_dto = RealtimeEventDto {
        event_id: new_uuid_v4().to_string(),
        stream_seq: live_seq + 1,
        event_type: "PAYMENT_GATEWAY_ORDER_REQUESTED".to_owned(),
        aggregate_type: "ORDER".to_owned(),
        aggregate_id: order_id.to_string(),
        aggregate_version: 2,
        payload: serde_json::Map::new(),
        sequenced_at: None,
        created_at: chrono::Utc::now().to_rfc3339(),
    };
    assert!(!srv
        .state
        .realtime_hub
        .dispatch_serialized(&serde_json::to_string(&internal_dto).unwrap()));

    // Ping/Pong verification on Customer A socket
    ws_a.send_ping(b"pizzora-ping").await.unwrap();
    let got_pong = tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            match ws_a.read_frame().await.expect("ws_a read frame") {
                WsFrame::Pong(data) => return data,
                WsFrame::Ping(p) => {
                    let _ = p;
                }
                WsFrame::Text(_) | WsFrame::Binary(_) => {}
                WsFrame::Close(c) => panic!("unexpected close before pong: {c:?}"),
            }
        }
    })
    .await
    .expect("timed out waiting for pong");
    assert_eq!(got_pong, b"pizzora-ping");

    // Oversized frame (> 128 bytes) triggers clean server-side close and unregisters session
    ws_a.send_text(&"A".repeat(256)).await.unwrap();
    let closed_cleanly = tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            match ws_a.read_frame().await {
                Ok(WsFrame::Close(_)) => return true,
                Ok(_) => {}
                Err(_) => return true,
            }
        }
    })
    .await
    .expect("timed out waiting for server close on oversized frame");
    assert!(closed_cleanly);

    wait_for_session_count(&srv, baseline_sessions + 3).await;

    let _ = ws_b.send_close().await;
    let _ = ws_kds.send_close().await;
    let _ = ws_owner.send_close().await;
}

// ---------------------------------------------------------------------------
// M4.7 — WebSocket ticket security, lifecycle, revocation, RBAC, multi-instance
// ---------------------------------------------------------------------------

fn ws_sha256_hex(input: &str) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(Sha256::digest(input.as_bytes()))
}

async fn mint_ticket_via_api(srv: &TestServer, bearer: &str) -> WsTicketResponse {
    let resp = srv
        .client
        .post(srv.url("/api/v1/auth/ws-ticket"))
        .bearer_auth(bearer)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK, "ticket mint must succeed");
    resp.json().await.unwrap()
}

async fn ws_tickets_row_state(pool: &PgPool, raw_ticket: &str) -> Option<(Option<String>,)> {
    let row = sqlx::query("SELECT consumed_at::text FROM ws_tickets WHERE ticket_hash = $1")
        .bind(ws_sha256_hex(raw_ticket))
        .fetch_optional(pool)
        .await
        .unwrap();
    row.map(|r| (r.try_get::<Option<String>, _>("consumed_at").unwrap(),))
}

async fn latest_session_id(pool: &PgPool, user_id: Uuid) -> Uuid {
    sqlx::query_scalar(
        "SELECT id FROM user_sessions WHERE user_id = $1 ORDER BY created_at DESC LIMIT 1",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_ws_m47_expiration_boundary_malformed_and_forge_paths() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];

    let (cust_a_id, _, cust_a) = srv.register_and_verify_customer(tag).await;
    let (cust_b_id, _, _cust_b_tokens) = srv
        .register_and_verify_customer(&format!("forge-{tag}"))
        .await;

    // 1. Malformed/empty/whitespace tickets are rejected before any DB hit.
    for bad in ["", "%20", "not-a-ticket", "a".repeat(500).as_str()] {
        let err = TestWsClient::connect(srv.addr, &format!("/ws/v1/events?ticket={bad}"), None)
            .await
            .expect_err("malformed ticket must be rejected");
        assert!(err.starts_with("HTTP/1.1 401 "), "got: {err}");
    }

    // 2. Expired ticket is rejected by the backend (strict expires_at > NOW()).
    let expired = mint_ticket_via_api(&srv, &cust_a.access_token).await;
    sqlx::query(
        "UPDATE ws_tickets SET expires_at = NOW() - INTERVAL '1 second' WHERE ticket_hash = $1",
    )
    .bind(ws_sha256_hex(&expired.ticket))
    .execute(&pool)
    .await
    .unwrap();
    let err = TestWsClient::connect(
        srv.addr,
        &format!("/ws/v1/events?ticket={}", expired.ticket),
        None,
    )
    .await
    .expect_err("expired ticket must be rejected");
    assert!(err.starts_with("HTTP/1.1 401 "), "got: {err}");

    // 3. Boundary: expires_at exactly NOW() is already expired (strict >).
    let boundary = mint_ticket_via_api(&srv, &cust_a.access_token).await;
    sqlx::query("UPDATE ws_tickets SET expires_at = NOW() WHERE ticket_hash = $1")
        .bind(ws_sha256_hex(&boundary.ticket))
        .execute(&pool)
        .await
        .unwrap();
    let err = TestWsClient::connect(
        srv.addr,
        &format!("/ws/v1/events?ticket={}", boundary.ticket),
        None,
    )
    .await
    .expect_err("boundary-expired ticket must be rejected");
    assert!(err.starts_with("HTTP/1.1 401 "), "got: {err}");
    // The boundary attempt must NOT consume the row (fail closed, no write).
    let state = ws_tickets_row_state(&pool, &boundary.ticket).await.unwrap();
    assert!(
        state.0.is_none(),
        "rejected consumption must not mutate the row"
    );

    // 4. Forged row binding user A's id to user B's session must fail the
    //    ownership join (s.user_id = t.user_id). A row referencing a
    //    nonexistent session cannot even be inserted (FK constraint).
    let session_b = latest_session_id(&pool, cust_b_id).await;
    sqlx::query(
        r#"
        INSERT INTO ws_tickets (ticket_hash, user_id, role_code, session_id, expires_at)
        VALUES ($1, $2, 'CUSTOMER', $3, NOW() + INTERVAL '60 seconds')
        "#,
    )
    .bind(ws_sha256_hex("forged-cross-user-ticket"))
    .bind(cust_a_id)
    .bind(session_b)
    .execute(&pool)
    .await
    .unwrap();
    let err = TestWsClient::connect(
        srv.addr,
        "/ws/v1/events?ticket=forged-cross-user-ticket",
        None,
    )
    .await
    .expect_err("cross-user forged ticket must be rejected");
    assert!(err.starts_with("HTTP/1.1 401 "), "got: {err}");

    // 5. Forged row over a revoked session is rejected.
    let forged_revoked = "forged-revoked-session-ticket";
    let session_a = latest_session_id(&pool, cust_a_id).await;
    sqlx::query(
        r#"
        INSERT INTO ws_tickets (ticket_hash, user_id, role_code, session_id, expires_at)
        VALUES ($1, $2, 'CUSTOMER', $3, NOW() + INTERVAL '60 seconds')
        "#,
    )
    .bind(ws_sha256_hex(forged_revoked))
    .bind(cust_a_id)
    .bind(session_a)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("UPDATE user_sessions SET revoked_at = NOW() WHERE id = $1")
        .bind(session_a)
        .execute(&pool)
        .await
        .unwrap();
    let err = TestWsClient::connect(
        srv.addr,
        &format!("/ws/v1/events?ticket={forged_revoked}"),
        None,
    )
    .await
    .expect_err("revoked-session ticket must be rejected");
    assert!(err.starts_with("HTTP/1.1 401 "), "got: {err}");

    // 6. Unknown role codes cannot exist at all (DB CHECK constraint).
    let insert_err = sqlx::query(
        r#"
        INSERT INTO ws_tickets (ticket_hash, user_id, role_code, session_id, expires_at)
        VALUES ($1, $2, 'SUPERADMIN', $3, NOW() + INTERVAL '60 seconds')
        "#,
    )
    .bind(ws_sha256_hex("forged-role-ticket"))
    .bind(cust_a_id)
    .bind(session_b)
    .execute(&pool)
    .await;
    assert!(
        insert_err.is_err(),
        "role_code CHECK must reject unknown roles"
    );
}

#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_ws_m47_concurrent_consumption_exactly_one_winner() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];

    let (_, _, cust) = srv.register_and_verify_customer(tag).await;
    let ticket = mint_ticket_via_api(&srv, &cust.access_token).await;
    let path = format!("/ws/v1/events?ticket={}", ticket.ticket);

    // Eight simultaneous handshakes race for one ticket.
    let mut tasks = Vec::new();
    for _ in 0..8 {
        let addr = srv.addr;
        let path = path.clone();
        tasks.push(tokio::spawn(async move {
            TestWsClient::connect(addr, &path, None).await
        }));
    }
    let mut winners = 0usize;
    let mut rejected = 0usize;
    for task in tasks {
        match task.await.unwrap() {
            Ok(mut ws) => {
                winners += 1;
                let init: WsEventsFrame =
                    serde_json::from_str(&ws.next_text_frame().await.unwrap()).unwrap();
                assert_eq!(init.frame_type, "HEARTBEAT");
                let _ = ws.send_close().await;
            }
            Err(err) => {
                assert!(err.starts_with("HTTP/1.1 401 "), "got: {err}");
                rejected += 1;
            }
        }
    }
    assert_eq!(winners, 1, "exactly one concurrent consumer may win");
    assert_eq!(rejected, 7);

    // The winning row is committed as consumed; further uses fail everywhere.
    let state = ws_tickets_row_state(&pool, &ticket.ticket).await.unwrap();
    assert!(state.0.is_some(), "winning consumption must be persisted");
    let replay = TestWsClient::connect(srv.addr, &path, None)
        .await
        .expect_err("replay after concurrent consumption must fail");
    assert!(replay.starts_with("HTTP/1.1 401 "), "got: {replay}");
}

#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_ws_m47_multi_instance_shared_db_lifecycle() {
    let pool = setup_pool().await;
    let srv_a = TestServer::spawn_default(pool.clone()).await;
    let srv_b = TestServer::spawn_default(pool.clone()).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];

    let (_, _, cust) = srv_a.register_and_verify_customer(tag).await;

    // 1. Mint on instance A, consume on instance B (shared PostgreSQL state).
    let ticket = mint_ticket_via_api(&srv_a, &cust.access_token).await;
    let mut ws_b = TestWsClient::connect(
        srv_b.addr,
        &format!("/ws/v1/events?ticket={}", ticket.ticket),
        None,
    )
    .await
    .expect("cross-instance ticket consumption must succeed");
    let init: WsEventsFrame = serde_json::from_str(&ws_b.next_text_frame().await.unwrap()).unwrap();
    assert_eq!(init.frame_type, "HEARTBEAT");
    let _ = ws_b.send_close().await;

    // 2. Replay of the same ticket on instance A must fail (consumed_at is
    //    authoritative in PostgreSQL, not in any instance's memory).
    let replay = TestWsClient::connect(
        srv_a.addr,
        &format!("/ws/v1/events?ticket={}", ticket.ticket),
        None,
    )
    .await
    .expect_err("cross-instance replay must fail");
    assert!(replay.starts_with("HTTP/1.1 401 "), "got: {replay}");

    // 3. Mint on B, consume on A (bidirectional).
    let ticket2 = mint_ticket_via_api(&srv_b, &cust.access_token).await;
    let mut ws_a = TestWsClient::connect(
        srv_a.addr,
        &format!("/ws/v1/events?ticket={}", ticket2.ticket),
        None,
    )
    .await
    .expect("reverse cross-instance consumption must succeed");
    let _ = ws_a.next_text_frame().await.unwrap();
    let _ = ws_a.send_close().await;

    // 4. Concurrent consumption raced across BOTH instances: one winner total.
    let ticket3 = mint_ticket_via_api(&srv_a, &cust.access_token).await;
    let path = format!("/ws/v1/events?ticket={}", ticket3.ticket);
    let mut tasks = Vec::new();
    for (addr, path) in [(srv_a.addr, path.clone()), (srv_b.addr, path.clone())] {
        for _ in 0..2 {
            let path = path.clone();
            tasks.push(tokio::spawn(async move {
                TestWsClient::connect(addr, &path, None).await
            }));
        }
    }
    let mut winners = 0usize;
    for task in tasks {
        match task.await.unwrap() {
            Ok(mut ws) => {
                winners += 1;
                let _ = ws.next_text_frame().await.unwrap();
                let _ = ws.send_close().await;
            }
            Err(err) => assert!(err.starts_with("HTTP/1.1 401 "), "got: {err}"),
        }
    }
    assert_eq!(winners, 1, "exactly one cross-instance consumer may win");
    let state = ws_tickets_row_state(&pool, &ticket3.ticket).await.unwrap();
    assert!(state.0.is_some());
}

#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_ws_m47_active_connection_revocation_deactivation_and_fail_closed() {
    let pool = setup_pool().await;
    let env_overrides = HashMap::new();
    let srv = TestServer::spawn_with_options(
        pool.clone(),
        env_overrides,
        false,
        Some(Duration::from_millis(50)),
    )
    .await;
    let tag = &new_uuid_v4().simple().to_string()[..8];

    // --- 1. Logout closes the live connection within a bounded window. ---
    let baseline = srv.state.realtime_hub.connected_session_count();
    let (_, _, cust1) = srv
        .register_and_verify_customer(&format!("rv1-{tag}"))
        .await;
    let ticket1 = mint_ticket_via_api(&srv, &cust1.access_token).await;
    let mut ws1 = TestWsClient::connect(
        srv.addr,
        &format!("/ws/v1/events?ticket={}", ticket1.ticket),
        None,
    )
    .await
    .expect("connect before logout");
    let init: WsEventsFrame = serde_json::from_str(&ws1.next_text_frame().await.unwrap()).unwrap();
    assert_eq!(init.frame_type, "HEARTBEAT");

    let logout = srv
        .client
        .post(srv.url("/api/v1/auth/logout"))
        .bearer_auth(&cust1.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(logout.status(), StatusCode::OK);

    let closed = tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            match ws1.read_frame().await {
                Ok(WsFrame::Close(_)) => return true,
                Ok(_) => {}
                Err(_) => return true,
            }
        }
    })
    .await
    .expect("timed out waiting for server close after logout");
    assert!(closed, "server must close the revoked connection");
    tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            if srv.state.realtime_hub.connected_session_count() == baseline {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("hub must unregister the closed session (no leaked state)");

    // --- 2. Deactivated user: live connection closed, new logins rejected. ---
    let (cust2_id, cust2_email, cust2) = srv
        .register_and_verify_customer(&format!("rv2-{tag}"))
        .await;
    let ticket2 = mint_ticket_via_api(&srv, &cust2.access_token).await;
    let mut ws2 = TestWsClient::connect(
        srv.addr,
        &format!("/ws/v1/events?ticket={}", ticket2.ticket),
        None,
    )
    .await
    .expect("connect before deactivation");
    let _ = ws2.next_text_frame().await.unwrap();

    sqlx::query("UPDATE users SET is_active = FALSE WHERE id = $1")
        .bind(cust2_id)
        .execute(&pool)
        .await
        .unwrap();

    let closed = tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            match ws2.read_frame().await {
                Ok(WsFrame::Close(_)) => return true,
                Ok(_) => {}
                Err(_) => return true,
            }
        }
    })
    .await
    .expect("timed out waiting for server close after deactivation");
    assert!(closed, "deactivated user connection must be closed");

    let login_after = srv
        .client
        .post(srv.url("/api/v1/auth/login"))
        .json(&pizzora_auth::LoginRequest {
            email: cust2_email.clone(),
            password: "CustomerPass!2026".to_owned(),
            device_name: "TestPhone".to_owned(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(
        login_after.status(),
        StatusCode::FORBIDDEN,
        "deactivated user cannot obtain new credentials (established 403 ACCOUNT_DISABLED contract)"
    );
    let body: serde_json::Value = login_after.json().await.unwrap();
    assert_eq!(body["error"]["code"], "ACCOUNT_DISABLED");
    let mint_after = srv
        .client
        .post(srv.url("/api/v1/auth/ws-ticket"))
        .bearer_auth(&cust2.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(
        mint_after.status(),
        StatusCode::UNAUTHORIZED,
        "deactivated user cannot mint tickets (session check fails closed)"
    );

    // --- 3. Database failure during revalidation fails closed (connection is
    //        closed, never silently continued). ---
    let (_, _, cust3) = srv
        .register_and_verify_customer(&format!("rv3-{tag}"))
        .await;
    let ticket3 = mint_ticket_via_api(&srv, &cust3.access_token).await;
    let mut ws3 = TestWsClient::connect(
        srv.addr,
        &format!("/ws/v1/events?ticket={}", ticket3.ticket),
        None,
    )
    .await
    .expect("connect before pool close");
    let _ = ws3.next_text_frame().await.unwrap();

    pool.close().await;
    let closed = tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            match ws3.read_frame().await {
                Ok(WsFrame::Close(_)) => return true,
                Ok(_) => {}
                Err(_) => return true,
            }
        }
    })
    .await
    .expect("timed out waiting for fail-closed close after DB loss");
    assert!(closed, "DB revalidation failure must close the connection");
}

#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_ws_m47_rbac_room_isolation_role_heal_and_reconnection() {
    let pool = setup_pool().await;
    let env_overrides = HashMap::new();
    let srv = TestServer::spawn_with_options(
        pool.clone(),
        env_overrides,
        false,
        Some(Duration::from_millis(50)),
    )
    .await;
    let tag = &new_uuid_v4().simple().to_string()[..8];

    let (_, owner_tokens) = srv.bootstrap_and_login_owner(tag).await;
    let (kds_id, kds_tokens) = srv
        .create_and_login_kitchen_staff(&owner_tokens.access_token, tag)
        .await;
    let (cust_a_id, _, cust_a_tokens) =
        srv.register_and_verify_customer(&format!("ra-{tag}")).await;
    let (_, _, cust_b_tokens) = srv.register_and_verify_customer(&format!("rb-{tag}")).await;

    // Customer A connects via one-time ticket (RBAC isolation path).
    let ticket_a = mint_ticket_via_api(&srv, &cust_a_tokens.access_token).await;
    let mut ws_a = TestWsClient::connect(
        srv.addr,
        &format!("/ws/v1/events?ticket={}", ticket_a.ticket),
        None,
    )
    .await
    .expect("customer ticket connect");
    let init: WsEventsFrame = serde_json::from_str(&ws_a.next_text_frame().await.unwrap()).unwrap();
    assert_eq!(init.frame_type, "HEARTBEAT");

    // KDS connects via bearer for the delivery comparison.
    let mut ws_kds =
        TestWsClient::connect(srv.addr, "/ws/v1/events", Some(&kds_tokens.access_token))
            .await
            .unwrap();
    let _ = ws_kds.next_text_frame().await.unwrap();

    let hw = srv
        .state
        .realtime_event_service
        .current_high_water_seq()
        .await
        .unwrap();
    let order_id = new_uuid_v4();
    let kds_event = RealtimeEventDto {
        event_id: new_uuid_v4().to_string(),
        stream_seq: hw + 1,
        event_type: "ORDER_PLACED".to_owned(),
        aggregate_type: "ORDER".to_owned(),
        aggregate_id: order_id.to_string(),
        aggregate_version: 1,
        payload: serde_json::Map::new(), // no customer_id -> KDS + owner rooms only
        sequenced_at: None,
        created_at: chrono::Utc::now().to_rfc3339(),
    };
    assert!(srv
        .state
        .realtime_hub
        .dispatch_serialized(&serde_json::to_string(&kds_event).unwrap()));

    let fk = next_ws_events_frame(&mut ws_kds).await;
    assert_eq!(fk.events[0].aggregate_id, order_id.to_string());
    // Customer A must NOT receive the KDS/owner-room event.
    assert_only_heartbeats(&mut ws_a, Duration::from_millis(220)).await;

    // Cross-user: a private notification for customer A never reaches the
    // customer B socket, and vice versa via the HTTP replay of B.
    let notif = RealtimeEventDto {
        event_id: new_uuid_v4().to_string(),
        stream_seq: hw + 2,
        event_type: "NOTIFICATION_CREATED".to_owned(),
        aggregate_type: "NOTIFICATION".to_owned(),
        aggregate_id: new_uuid_v4().to_string(),
        aggregate_version: 1,
        payload: {
            let mut m = serde_json::Map::new();
            m.insert(
                "user_id".to_owned(),
                serde_json::Value::String(cust_a_id.to_string()),
            );
            m
        },
        sequenced_at: None,
        created_at: chrono::Utc::now().to_rfc3339(),
    };
    assert!(srv
        .state
        .realtime_hub
        .dispatch_serialized(&serde_json::to_string(&notif).unwrap()));
    let fa = next_ws_events_frame(&mut ws_a).await;
    assert_eq!(fa.events[0].event_type, "notification.created");

    let ticket_b = mint_ticket_via_api(&srv, &cust_b_tokens.access_token).await;
    let mut ws_b = TestWsClient::connect(
        srv.addr,
        &format!("/ws/v1/events?ticket={}", ticket_b.ticket),
        None,
    )
    .await
    .unwrap();
    let _ = ws_b.next_text_frame().await.unwrap();
    assert_only_heartbeats(&mut ws_b, Duration::from_millis(220)).await;

    // Role change healing (accepted M4.5 policy, WS side): demote the KDS
    // account in the DB, refresh (re-reads the DB role), reconnect with a new
    // ticket -> the KDS room is gone from the authorized rooms.
    sqlx::query(
        "UPDATE staff SET role_id = (SELECT id FROM roles WHERE code = 'CUSTOMER') WHERE user_id = $1",
    )
    .bind(kds_id)
    .execute(&pool)
    .await
    .unwrap();
    let refresh_resp = srv
        .client
        .post(srv.url("/api/v1/auth/refresh"))
        .json(&pizzora_auth::RefreshTokenRequest {
            refresh_token: kds_tokens.refresh_token.clone(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(refresh_resp.status(), StatusCode::OK);
    let healed: pizzora_auth::AuthTokensResponse = refresh_resp.json().await.unwrap();
    assert_eq!(healed.user.role, pizzora_core::UserRole::Customer);

    let healed_ticket = mint_ticket_via_api(&srv, &healed.access_token).await;
    let mut ws_healed = TestWsClient::connect(
        srv.addr,
        &format!("/ws/v1/events?ticket={}", healed_ticket.ticket),
        None,
    )
    .await
    .unwrap();
    let _ = ws_healed.next_text_frame().await.unwrap();

    let kds_event2 = RealtimeEventDto {
        event_id: new_uuid_v4().to_string(),
        stream_seq: hw + 3,
        event_type: "ORDER_PLACED".to_owned(),
        aggregate_type: "ORDER".to_owned(),
        aggregate_id: new_uuid_v4().to_string(),
        aggregate_version: 1,
        payload: serde_json::Map::new(),
        sequenced_at: None,
        created_at: chrono::Utc::now().to_rfc3339(),
    };
    assert!(srv
        .state
        .realtime_hub
        .dispatch_serialized(&serde_json::to_string(&kds_event2).unwrap()));
    assert_only_heartbeats(&mut ws_healed, Duration::from_millis(220)).await;

    // Reconnection with a fresh ticket works; the old consumed ticket fails.
    let reconnect_ticket = mint_ticket_via_api(&srv, &cust_a_tokens.access_token).await;
    let mut ws_reconnect = TestWsClient::connect(
        srv.addr,
        &format!("/ws/v1/events?ticket={}", reconnect_ticket.ticket),
        None,
    )
    .await
    .expect("reconnection with a fresh ticket must succeed");
    let _ = ws_reconnect.next_text_frame().await.unwrap();
    let _ = ws_reconnect.send_close().await;
    let replay = TestWsClient::connect(
        srv.addr,
        &format!("/ws/v1/events?ticket={}", reconnect_ticket.ticket),
        None,
    )
    .await
    .expect_err("consumed reconnect ticket must never be reused");
    assert!(replay.starts_with("HTTP/1.1 401 "), "got: {replay}");

    let _ = ws_a.send_close().await;
    let _ = ws_b.send_close().await;
    let _ = ws_kds.send_close().await;
    let _ = ws_healed.send_close().await;
}

/// Seed a synthetic notification backlog through the test-only SQL path.
/// `a_predicate` is a test-authored SQL boolean expression over the series
/// column `i`; matching rows address `user_a`'s room, all others `user_b`.
/// `created_at` strictly increases with `i`, so `sequence_unsequenced_outbox`
/// assigns `stream_seq = baseline + i` deterministically.
async fn seed_notification_backlog(
    pool: &PgPool,
    total: i32,
    a_predicate: &str,
    user_a: Uuid,
    user_b: Uuid,
) {
    let sql = format!(
        r#"
        INSERT INTO outbox_events (
            id, aggregate_type, aggregate_id, aggregate_version, event_type,
            payload_json, stream_seq, sequenced_at, dispatch_status, published_at, created_at
        )
        SELECT
            gen_random_uuid(), 'NOTIFICATION', gen_random_uuid(), 1, 'NOTIFICATION_CREATED',
            jsonb_build_object('user_id', CASE WHEN {a_predicate} THEN $1 ELSE $2 END),
            NULL, NULL, 'PENDING', NULL,
            NOW() + i * INTERVAL '1 microsecond'
        FROM generate_series(1, $3) AS i
        "#
    );
    sqlx::query(&sql)
        .bind(user_a.to_string())
        .bind(user_b.to_string())
        .bind(total)
        .execute(pool)
        .await
        .expect("seed notification backlog");
}

/// Collect replayed `stream_seq`s until the backlog through `target_seq` has
/// been sent. Fails fast on the RT-01 silent-truncation signature (session
/// registered as live while backlog remains) and on the socket closing before
/// the replay completes.
async fn collect_replay_seqs_until(
    srv: &TestServer,
    ws: &mut TestWsClient,
    target_seq: i64,
) -> Vec<i64> {
    let mut seqs = Vec::new();
    let mut last_high_water = -1i64;
    tokio::time::timeout(Duration::from_secs(90), async {
        while last_high_water < target_seq {
            assert_eq!(
                srv.state.realtime_hub.connected_session_count(),
                0,
                "RT-01: session registered as live at high-water {last_high_water} \
                 with backlog through {target_seq} still unreplayed"
            );
            let text = ws
                .next_text_frame()
                .await
                .expect("socket closed before the backlog replay completed");
            let frame: WsEventsFrame = serde_json::from_str(&text).expect("parse WsEventsFrame");
            match frame.frame_type.as_str() {
                "EVENTS" => {
                    assert!(
                        frame.server_high_water_seq > last_high_water,
                        "replay made no cursor progress: {frame:?}"
                    );
                    last_high_water = frame.server_high_water_seq;
                    seqs.extend(frame.events.iter().map(|e| e.stream_seq));
                }
                "HEARTBEAT" => {}
                other => panic!("unexpected frame type {other} during replay"),
            }
        }
    })
    .await
    .expect("timed out waiting for the complete backlog replay");
    seqs
}

#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_ws_replay_beyond_legacy_ten_page_limit_delivers_entire_backlog() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let uid = new_uuid_v4();
    let tag = &uid.simple().to_string()[..8];
    let (cust_a_id, _, cust_a_tokens) =
        srv.register_and_verify_customer(&format!("ra-{tag}")).await;
    let baseline = sequence_unsequenced_outbox(&srv.pool).await;

    // 1,150 authorized events need twelve 100-event pages. The legacy handler
    // stopped after ten pages (1,000 events) and went live, silently dropping
    // the remaining 150 (RT-01).
    const TOTAL: i32 = 1_150;
    seed_notification_backlog(&srv.pool, TOTAL, "TRUE", cust_a_id, cust_a_id).await;
    let final_seq = sequence_unsequenced_outbox(&srv.pool).await;
    assert_eq!(final_seq, baseline + i64::from(TOTAL));

    let mut ws_a = TestWsClient::connect(
        srv.addr,
        &format!("/ws/v1/events?since_seq={baseline}"),
        Some(&cust_a_tokens.access_token),
    )
    .await
    .unwrap();

    let seqs = collect_replay_seqs_until(&srv, &mut ws_a, final_seq).await;
    let expected: Vec<i64> = (baseline + 1..=final_seq).collect();
    assert_eq!(seqs, expected, "every backlog event exactly once, in order");
    // Fully caught up, the session must register as live rather than close.
    wait_for_session_count(&srv, 1).await;
    let _ = ws_a.send_close().await;
}

#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_ws_replay_sparse_authorized_backlog_scans_beyond_ten_thousand_rows() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let uid = new_uuid_v4();
    let tag = &uid.simple().to_string()[..8];
    let (cust_a_id, _, cust_a_tokens) =
        srv.register_and_verify_customer(&format!("sa-{tag}")).await;
    let (cust_b_id, _, _) = srv.register_and_verify_customer(&format!("sb-{tag}")).await;
    let baseline = sequence_unsequenced_outbox(&srv.pool).await;

    // 10,050 rows of which only twelve are authorized for Customer A: one per
    // 900 rows plus the final row. Each replay page scans at most 1,000 rows,
    // so the legacy ten-page handshake stopped at row 10,000 and went live,
    // permanently skipping the authorized event in the last 50 rows (RT-01).
    const TOTAL: i32 = 10_050;
    seed_notification_backlog(
        &srv.pool,
        TOTAL,
        "i % 900 = 0 OR i = 10050",
        cust_a_id,
        cust_b_id,
    )
    .await;
    let final_seq = sequence_unsequenced_outbox(&srv.pool).await;
    assert_eq!(final_seq, baseline + i64::from(TOTAL));

    let mut ws_a = TestWsClient::connect(
        srv.addr,
        &format!("/ws/v1/events?since_seq={baseline}"),
        Some(&cust_a_tokens.access_token),
    )
    .await
    .unwrap();

    let seqs = collect_replay_seqs_until(&srv, &mut ws_a, final_seq).await;
    let mut expected: Vec<i64> = (1..=11i64).map(|k| baseline + k * 900).collect();
    expected.push(final_seq);
    assert_eq!(
        seqs, expected,
        "exactly the twelve authorized events, including the one past row 10,000"
    );
    wait_for_session_count(&srv, 1).await;
    let _ = ws_a.send_close().await;
}
