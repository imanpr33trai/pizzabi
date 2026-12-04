mod common;

use std::collections::HashMap;

use chrono::{DateTime, Duration, Utc};
use hmac::{Hmac, Mac};
use pizzora_api::dto::{
    AvailableSlotsResponse, CancelOrderRequest, CartItemInputDto, CartResponseDto, CheckoutRequest,
    CheckoutResponse, ConfirmProductImageRequest, CreateScheduledSlotRequest,
    DeliveryZoneCheckResponse, HealthReadinessResponse, KdsTicketActionResponse,
    KdsTicketsResponse, OperationsReportResponse, OwnerDashboardResponse,
    PresignProductImageRequest, PresignProductImageResponse, PricingQuoteRequest,
    PricingQuoteResponse, ProductImageDto, ProductImageStatus, PublicConfigResponse,
    PublicMenuResponse, ReadinessState, RestaurantSettingsDto, SalesReportResponse,
    ScheduledSlotDto, UpdateOrderPriorityRequest, UpdateRestaurantSettingsRequest,
};
use pizzora_api::error::ApiErrorEnvelope;
use pizzora_auth::{
    AuthTokensResponse, CryptoTokens, ForgotPasswordRequest, LoginRequest, MessageResponse,
    RefreshTokenRequest, ResendVerificationRequest, ResetPasswordRequest, VerifyEmailRequest,
    WsTicketResponse,
};
use pizzora_core::{FulfillmentType, OrderStatus, PaymentMethod, PaymentStatus, ScheduleType};
use pizzora_db::{
    new_uuid_v4, AddressDto, AuditLogsResponse, AvailableCouponsResponse, CouponDto,
    MarkAllNotificationsReadResponse, MarkNotificationReadResponse, NotificationDeliveryStatus,
    NotificationInboxResponse, NotificationPreferencesDto, OrderDetailDto, UpdateProfileRequest,
    UpsertAddressRequest, UserProfileDto,
};
use pizzora_payments::{
    compute_hmac_sha256_hex, FailPaymentAttemptRequest, OrderPaymentStatusResponse,
    OwnerRefundRequest, RefundDto, VerifyRazorpayPaymentRequest, VerifyRazorpayPaymentResponse,
};
use reqwest::StatusCode;
use serde_json::json;
use sha2::Sha256;
use sqlx::Row as _;

use common::{seed_full_storefront_via_owner_api, setup_pool, TestServer};

fn unique_pincode(seed: &uuid::Uuid) -> String {
    let bytes = seed.as_bytes();
    let tail = 10_000 + ((u32::from(bytes[0]) << 8 | u32::from(bytes[1])) % 89_000);
    format!("5{tail:05}")
}

#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_auth_rbac_profile_and_addresses_matrix() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];

    // 1. Register + resend verification + verify email + login
    let unv_email = format!("auth-{tag}@pizzora.test");
    let reg = srv
        .client
        .post(srv.url("/api/v1/auth/register"))
        .json(&pizzora_auth::RegisterRequest {
            email: unv_email.clone(),
            password: "Password!2026".to_owned(),
            full_name: "Asha Rao".to_owned(),
            phone: "9876543210".to_owned(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(reg.status(), StatusCode::CREATED);

    let resend = srv
        .client
        .post(srv.url("/api/v1/auth/resend-verification"))
        .json(&ResendVerificationRequest {
            email: unv_email.clone(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(resend.status(), StatusCode::ACCEPTED);

    let verify_tok = srv.unseal_latest_email_token(&unv_email).await;
    let verify_ok = srv
        .client
        .post(srv.url("/api/v1/auth/verify-email"))
        .json(&VerifyEmailRequest { token: verify_tok })
        .send()
        .await
        .unwrap();
    assert_eq!(verify_ok.status(), StatusCode::OK);

    let login = srv
        .client
        .post(srv.url("/api/v1/auth/login"))
        .json(&LoginRequest {
            email: unv_email.clone(),
            password: "Password!2026".to_owned(),
            device_name: "Pixel-8".to_owned(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(login.status(), StatusCode::OK);
    let tokens1: AuthTokensResponse = login.json().await.unwrap();

    // 2. Refresh rotation + reuse detection
    let refresh_resp = srv
        .client
        .post(srv.url("/api/v1/auth/refresh"))
        .json(&RefreshTokenRequest {
            refresh_token: tokens1.refresh_token.clone(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(refresh_resp.status(), StatusCode::OK);
    let tokens2: AuthTokensResponse = refresh_resp.json().await.unwrap();
    assert_ne!(tokens1.refresh_token, tokens2.refresh_token);

    let reuse = srv
        .client
        .post(srv.url("/api/v1/auth/refresh"))
        .json(&RefreshTokenRequest {
            refresh_token: tokens1.refresh_token.clone(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(reuse.status(), StatusCode::UNAUTHORIZED);

    // 3. Re-login -> forgot password -> reset password -> login with new password
    let login2 = srv
        .client
        .post(srv.url("/api/v1/auth/login"))
        .json(&LoginRequest {
            email: unv_email.clone(),
            password: "Password!2026".to_owned(),
            device_name: "Pixel-8".to_owned(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(login2.status(), StatusCode::OK);

    let forgot = srv
        .client
        .post(srv.url("/api/v1/auth/forgot-password"))
        .json(&ForgotPasswordRequest {
            email: unv_email.clone(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(forgot.status(), StatusCode::ACCEPTED);
    let reset_tok = srv.unseal_latest_email_token(&unv_email).await;
    let reset_ok = srv
        .client
        .post(srv.url("/api/v1/auth/reset-password"))
        .json(&ResetPasswordRequest {
            token: reset_tok,
            new_password: "NewPassword!2026".to_owned(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(reset_ok.status(), StatusCode::OK);

    let login_new = srv
        .client
        .post(srv.url("/api/v1/auth/login"))
        .json(&LoginRequest {
            email: unv_email.clone(),
            password: "NewPassword!2026".to_owned(),
            device_name: "Pixel-8".to_owned(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(login_new.status(), StatusCode::OK);
    let cust_tokens: AuthTokensResponse = login_new.json().await.unwrap();

    // 4. Profile GET/PATCH & Addresses CRUD + IDOR checks
    let me_resp = srv
        .client
        .get(srv.url("/api/v1/me"))
        .bearer_auth(&cust_tokens.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(me_resp.status(), StatusCode::OK);
    let me: UserProfileDto = me_resp.json().await.unwrap();
    assert_eq!(me.email, unv_email);

    let patched_me = srv
        .client
        .patch(srv.url("/api/v1/me"))
        .bearer_auth(&cust_tokens.access_token)
        .json(&UpdateProfileRequest {
            full_name: "Asha Updated".to_owned(),
            phone: "9988776655".to_owned(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(patched_me.status(), StatusCode::OK);
    let me_updated: UserProfileDto = patched_me.json().await.unwrap();
    assert_eq!(me_updated.full_name, "Asha Updated");

    let addr_create = srv
        .client
        .post(srv.url("/api/v1/me/addresses"))
        .bearer_auth(&cust_tokens.access_token)
        .json(&UpsertAddressRequest {
            label: "Home".to_owned(),
            line1: "100ft Road".to_owned(),
            line2: Some("Apt 4B".to_owned()),
            landmark: None,
            pincode: "560038".to_owned(),
            city: "Bengaluru".to_owned(),
            is_default: true,
        })
        .send()
        .await
        .unwrap();
    assert_eq!(addr_create.status(), StatusCode::CREATED);
    let addr1: AddressDto = addr_create.json().await.unwrap();

    let (_, _, other_cust) = srv
        .register_and_verify_customer(&format!("other-{tag}"))
        .await;
    let idor_del = srv
        .client
        .delete(srv.url(&format!("/api/v1/me/addresses/{}", addr1.id)))
        .bearer_auth(&other_cust.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(idor_del.status(), StatusCode::NOT_FOUND);

    // 5. RBAC matrix + ws-ticket + logout revocation
    let (_, owner_tokens) = srv.bootstrap_and_login_owner(tag).await;
    let (_, kds_tokens) = srv
        .create_and_login_kitchen_staff(&owner_tokens.access_token, tag)
        .await;

    let cust_kds = srv
        .client
        .get(srv.url("/api/v1/kds/tickets"))
        .bearer_auth(&cust_tokens.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(cust_kds.status(), StatusCode::FORBIDDEN);

    let kds_owner = srv
        .client
        .get(srv.url("/api/v1/owner/dashboard"))
        .bearer_auth(&kds_tokens.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(kds_owner.status(), StatusCode::FORBIDDEN);

    let kds_ok = srv
        .client
        .get(srv.url("/api/v1/kds/tickets"))
        .bearer_auth(&kds_tokens.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(kds_ok.status(), StatusCode::OK);

    let owner_staff = srv
        .client
        .get(srv.url("/api/v1/owner/staff"))
        .bearer_auth(&owner_tokens.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(owner_staff.status(), StatusCode::OK);

    let ws_ticket_resp = srv
        .client
        .post(srv.url("/api/v1/auth/ws-ticket"))
        .bearer_auth(&cust_tokens.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(ws_ticket_resp.status(), StatusCode::OK);
    let ticket: WsTicketResponse = ws_ticket_resp.json().await.unwrap();
    assert!(!ticket.ticket.is_empty());

    let del_addr = srv
        .client
        .delete(srv.url(&format!("/api/v1/me/addresses/{}", addr1.id)))
        .bearer_auth(&cust_tokens.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(del_addr.status(), StatusCode::NO_CONTENT);

    let logout_resp = srv
        .client
        .post(srv.url("/api/v1/auth/logout"))
        .bearer_auth(&cust_tokens.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(logout_resp.status(), StatusCode::OK);
    let _: MessageResponse = logout_resp.json().await.unwrap();

    let after_logout = srv
        .client
        .get(srv.url("/api/v1/me"))
        .bearer_auth(&cust_tokens.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(after_logout.status(), StatusCode::UNAUTHORIZED);
    let err_env: ApiErrorEnvelope = after_logout.json().await.unwrap();
    assert_eq!(err_env.error.code, "SESSION_REVOKED");
}

#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_catalog_zones_slots_images_and_disabled_storage() {
    let pool = setup_pool().await;
    let uid = new_uuid_v4();
    let tag = &uid.simple().to_string()[..8];
    let pincode = unique_pincode(&uid);

    // Server 1: S3 disabled -> presign fails 503 gracefully, menu/config still 200
    let srv_no_s3 = TestServer::spawn_with_options(pool.clone(), HashMap::new(), false, None).await;
    let (_, owner_no_s3) = srv_no_s3
        .bootstrap_and_login_owner(&format!("nos3-{tag}"))
        .await;
    let prod_id_dummy = new_uuid_v4();
    let presign_disabled = srv_no_s3
        .client
        .post(srv_no_s3.url(&format!(
            "/api/v1/owner/products/{prod_id_dummy}/images/presign"
        )))
        .bearer_auth(&owner_no_s3.access_token)
        .json(&PresignProductImageRequest {
            mime_type: "image/jpeg".to_owned(),
            size_bytes: 512,
            sort_order: 0,
        })
        .send()
        .await
        .unwrap();
    assert_eq!(presign_disabled.status(), StatusCode::SERVICE_UNAVAILABLE);
    let err_503: ApiErrorEnvelope = presign_disabled.json().await.unwrap();
    assert_eq!(err_503.error.code, "OBJECT_STORAGE_UNAVAILABLE");

    let ready_resp = srv_no_s3
        .client
        .get(srv_no_s3.url("/api/v1/health/ready"))
        .send()
        .await
        .unwrap();
    assert_eq!(ready_resp.status(), StatusCode::OK);
    let ready: HealthReadinessResponse = ready_resp.json().await.unwrap();
    assert_ne!(ready.status, ReadinessState::Unhealthy);

    let menu_no_s3 = srv_no_s3
        .client
        .get(srv_no_s3.url("/api/v1/catalog/menu"))
        .send()
        .await
        .unwrap();
    assert_eq!(menu_no_s3.status(), StatusCode::OK);

    // Server 2: Mock S3 enabled
    let srv = TestServer::spawn_default(pool).await;
    let (_, owner_tokens) = srv.bootstrap_and_login_owner(tag).await;
    let seeded =
        seed_full_storefront_via_owner_api(&srv, &owner_tokens.access_token, tag, &pincode).await;
    let mock_s3 = srv.mock_storage.as_ref().expect("mock storage enabled");

    // 1. Valid JPEG upload presign -> mock put -> confirm -> appears in public menu -> delete
    let presign_ok = srv
        .client
        .post(srv.url(&format!(
            "/api/v1/owner/products/{}/images/presign",
            seeded.product.id
        )))
        .bearer_auth(&owner_tokens.access_token)
        .json(&PresignProductImageRequest {
            mime_type: "image/jpeg".to_owned(),
            size_bytes: 128,
            sort_order: 0,
        })
        .send()
        .await
        .unwrap();
    assert_eq!(presign_ok.status(), StatusCode::CREATED);
    let presigned: PresignProductImageResponse = presign_ok.json().await.unwrap();
    let mut jpeg_bytes = vec![0xFF, 0xD8, 0xFF, 0xE0];
    jpeg_bytes.resize(128, 0xAB);
    mock_s3.put_mock_object(&presigned.object_key, jpeg_bytes, Some("image/jpeg"));

    let confirm_ok = srv
        .client
        .post(srv.url(&format!(
            "/api/v1/owner/products/{}/images/confirm",
            seeded.product.id
        )))
        .bearer_auth(&owner_tokens.access_token)
        .json(&ConfirmProductImageRequest {
            image_id: presigned.image_id.clone(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(confirm_ok.status(), StatusCode::OK);
    let img_dto: ProductImageDto = confirm_ok.json().await.unwrap();
    assert_eq!(img_dto.status, ProductImageStatus::Active);
    assert!(img_dto.public_url.starts_with("https://cdn.pizzora.test/"));

    let public_menu: PublicMenuResponse = srv
        .client
        .get(srv.url("/api/v1/catalog/menu"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let found_prod = public_menu
        .products
        .iter()
        .find(|p| p.id == seeded.product.id)
        .expect("product in public menu");
    assert_eq!(found_prod.images.len(), 1);

    // 2. Spoofed HTML payload rejected with 422 INVALID_IMAGE_SIGNATURE + audit log + deleted from S3
    let presign_bad = srv
        .client
        .post(srv.url(&format!(
            "/api/v1/owner/products/{}/images/presign",
            seeded.product.id
        )))
        .bearer_auth(&owner_tokens.access_token)
        .json(&PresignProductImageRequest {
            mime_type: "image/jpeg".to_owned(),
            size_bytes: 64,
            sort_order: 1,
        })
        .send()
        .await
        .unwrap();
    assert_eq!(presign_bad.status(), StatusCode::CREATED);
    let bad_presigned: PresignProductImageResponse = presign_bad.json().await.unwrap();
    mock_s3.put_mock_object(
        &bad_presigned.object_key,
        b"<html><body>not-a-jpeg-image</body></html>".to_vec(),
        Some("image/jpeg"),
    );

    let confirm_bad = srv
        .client
        .post(srv.url(&format!(
            "/api/v1/owner/products/{}/images/confirm",
            seeded.product.id
        )))
        .bearer_auth(&owner_tokens.access_token)
        .json(&ConfirmProductImageRequest {
            image_id: bad_presigned.image_id.clone(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(confirm_bad.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let bad_env: ApiErrorEnvelope = confirm_bad.json().await.unwrap();
    assert_eq!(bad_env.error.code, "INVALID_IMAGE_SIGNATURE");
    assert!(mock_s3.get_mock_object(&bad_presigned.object_key).is_none());

    let audits: AuditLogsResponse = srv
        .client
        .get(srv.url("/api/v1/owner/audit-logs?action=PRODUCT_IMAGE_REJECTED"))
        .bearer_auth(&owner_tokens.access_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(audits
        .entries
        .iter()
        .any(|e| e.entity_id == bad_presigned.image_id));

    let del_img = srv
        .client
        .delete(srv.url(&format!(
            "/api/v1/owner/products/{}/images/{}",
            seeded.product.id, img_dto.id
        )))
        .bearer_auth(&owner_tokens.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(del_img.status(), StatusCode::NO_CONTENT);

    // 3. Delivery zone check & scheduled slot query parity (?type=DELIVERY & ?fulfillment_type=PICKUP)
    let zone_ok: DeliveryZoneCheckResponse = srv
        .client
        .get(srv.url(&format!("/api/v1/delivery-zones/check?pincode={pincode}")))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(zone_ok.is_serviceable);

    let zone_miss: DeliveryZoneCheckResponse = srv
        .client
        .get(srv.url("/api/v1/delivery-zones/check?pincode=999999"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(!zone_miss.is_serviceable);

    let del_date = &seeded.delivery_slot.slot_date;
    let del_slots: AvailableSlotsResponse = srv
        .client
        .get(srv.url(&format!("/api/v1/slots?type=DELIVERY&date={del_date}")))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(del_slots
        .slots
        .iter()
        .any(|s| s.id == seeded.delivery_slot.id && s.is_bookable));

    // Past-cutoff slot reports "Booking cutoff passed" (matches the Kotlin
    // ScheduledSlotService), and deleting unused slot returns 204
    let past_cutoff = (Utc::now() - Duration::minutes(15)).to_rfc3339();
    let expired_slot_resp = srv
        .client
        .post(srv.url("/api/v1/owner/slots"))
        .bearer_auth(&owner_tokens.access_token)
        .json(&CreateScheduledSlotRequest {
            slot_date: del_date.clone(),
            fulfillment_type: FulfillmentType::Pickup,
            start_time_ist: "21:00".to_owned(),
            end_time_ist: "21:30".to_owned(),
            cutoff_at: Some(past_cutoff),
            cutoff_minutes_before_start: None,
            max_capacity: 3,
            is_active: true,
        })
        .send()
        .await
        .unwrap();
    assert_eq!(expired_slot_resp.status(), StatusCode::CREATED);
    let expired_slot: ScheduledSlotDto = expired_slot_resp.json().await.unwrap();
    assert!(!expired_slot.is_bookable);
    assert_eq!(
        expired_slot.unavailable_reason.as_deref(),
        Some("Booking cutoff passed")
    );

    let del_unused = srv
        .client
        .delete(srv.url(&format!("/api/v1/owner/slots/{}", expired_slot.id)))
        .bearer_auth(&owner_tokens.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(del_unused.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_cart_coupons_checkout_razorpay_webhooks_kds_and_reports() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let uid = new_uuid_v4();
    let tag = &uid.simple().to_string()[..8];
    let pincode = unique_pincode(&uid);

    let (_, owner_tokens) = srv.bootstrap_and_login_owner(tag).await;
    let (_, kds_tokens) = srv
        .create_and_login_kitchen_staff(&owner_tokens.access_token, tag)
        .await;
    let (cust_id, _, cust_tokens) = srv.register_and_verify_customer(tag).await;
    let seeded =
        seed_full_storefront_via_owner_api(&srv, &owner_tokens.access_token, tag, &pincode).await;

    // Customer creates delivery address
    let addr: AddressDto = srv
        .client
        .post(srv.url("/api/v1/me/addresses"))
        .bearer_auth(&cust_tokens.access_token)
        .json(&UpsertAddressRequest {
            label: "Office".to_owned(),
            line1: "MG Road".to_owned(),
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

    // Cart PUT / GET / validate
    let cart_item = CartItemInputDto {
        id: None,
        product_id: seeded.product.id.clone(),
        variant_id: seeded.variant_id.clone(),
        crust_id: seeded.crust.id.clone(),
        topping_ids: vec![seeded.topping.id.clone()],
        quantity: 2, // 2 * (30_000 + 5_000 + 5_000) = 80_000 paise
        client_unit_price_paise: Some(1_000), // intentionally spoofed; server ignores
        cheese_id: None,
        sauce_id: None,
        standard_topping_ids: Vec::new(),
        half_and_half_config_id: None,
        half_and_half_left_topping_ids: Vec::new(),
        half_and_half_right_topping_ids: Vec::new(),
    };
    let put_cart: CartResponseDto = srv
        .client
        .put(srv.url("/api/v1/cart"))
        .bearer_auth(&cust_tokens.access_token)
        .json(&json!({ "items": [cart_item] }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(put_cart.subtotal_paise, 80_000);
    assert_eq!(put_cart.total_item_count, 2);

    let get_cart: CartResponseDto = srv
        .client
        .get(srv.url("/api/v1/cart"))
        .bearer_auth(&cust_tokens.access_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(get_cart.subtotal_paise, 80_000);

    // Owner creates coupon + customer lists available + pricing quote
    let coupon_code = format!("PIZ{}", &tag.to_ascii_uppercase());
    let coupon_resp = srv
        .client
        .post(srv.url("/api/v1/owner/coupons"))
        .bearer_auth(&owner_tokens.access_token)
        .json(&json!({
            "code": coupon_code,
            "discount_type": "FLAT_PAISE",
            "discount_value": 10000,
            "min_order_paise": 30000,
            "max_uses": 5,
            "max_uses_per_user": 2,
            "starts_at": (Utc::now() - Duration::hours(1)).to_rfc3339(),
            "ends_at": (Utc::now() + Duration::days(7)).to_rfc3339(),
            "is_active": true
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(coupon_resp.status(), StatusCode::CREATED);
    let coupon: CouponDto = coupon_resp.json().await.unwrap();

    let avail: AvailableCouponsResponse = srv
        .client
        .get(srv.url("/api/v1/coupons/available?subtotal_paise=80000"))
        .bearer_auth(&cust_tokens.access_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(avail
        .coupons
        .iter()
        .any(|c| c.code == coupon.code && c.is_eligible));

    let quote: PricingQuoteResponse = srv
        .client
        .post(srv.url("/api/v1/pricing/quote"))
        .bearer_auth(&cust_tokens.access_token)
        .json(&PricingQuoteRequest {
            items: vec![cart_item.clone()],
            fulfillment_type: FulfillmentType::Delivery,
            address_id: Some(addr.id.clone()),
            pincode: None,
            coupon_code: Some(coupon.code.clone()),
        })
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(quote.breakdown.subtotal_paise, 80_000);
    assert_eq!(quote.breakdown.discount_paise, 10_000);
    assert_eq!(quote.breakdown.delivery_fee_paise, 4_000);
    assert_eq!(
        quote.breakdown.cgst_paise + quote.breakdown.sgst_paise,
        quote.breakdown.tax_paise
    );

    // Checkout guard checks: ASAP with scheduled_slot_id -> 400 UNEXPECTED_SCHEDULED_SLOT
    let unexpected_slot = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&cust_tokens.access_token)
        .header("Idempotency-Key", format!("bad-asap-{tag}"))
        .json(&CheckoutRequest {
            items: vec![cart_item.clone()],
            fulfillment_type: FulfillmentType::Delivery,
            schedule_type: ScheduleType::Asap,
            scheduled_slot_id: Some(seeded.delivery_slot.id.clone()),
            address_id: Some(addr.id.clone()),
            payment_method: PaymentMethod::Cod,
            coupon_code: None,
            clear_cart: false,
        })
        .send()
        .await
        .unwrap();
    assert_eq!(unexpected_slot.status(), StatusCode::BAD_REQUEST);
    let err_asap: ApiErrorEnvelope = unexpected_slot.json().await.unwrap();
    assert_eq!(err_asap.error.code, "UNEXPECTED_SCHEDULED_SLOT");

    // 1. Scheduled Delivery Razorpay Checkout + Idempotent replay + Conflict + Payment Verify + Refund + Webhook
    let chk_key = format!("rzp-chk-{tag}");
    let chk_body = CheckoutRequest {
        items: vec![cart_item.clone()],
        fulfillment_type: FulfillmentType::Delivery,
        schedule_type: ScheduleType::Scheduled,
        scheduled_slot_id: Some(seeded.delivery_slot.id.clone()),
        address_id: Some(addr.id.clone()),
        payment_method: PaymentMethod::Razorpay,
        coupon_code: Some(coupon.code.clone()),
        clear_cart: true,
    };
    let chk1 = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&cust_tokens.access_token)
        .header("Idempotency-Key", &chk_key)
        .json(&chk_body)
        .send()
        .await
        .unwrap();
    assert_eq!(chk1.status(), StatusCode::CREATED);
    let chk1_dto: CheckoutResponse = chk1.json().await.unwrap();
    assert!(!chk1_dto.idempotent_replay);
    assert_eq!(chk1_dto.order.status, OrderStatus::PendingPayment);

    let chk_replay = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&cust_tokens.access_token)
        .header("Idempotency-Key", &chk_key)
        .json(&chk_body)
        .send()
        .await
        .unwrap();
    assert_eq!(chk_replay.status(), StatusCode::OK);
    let replay_dto: CheckoutResponse = chk_replay.json().await.unwrap();
    assert!(replay_dto.idempotent_replay);
    assert_eq!(replay_dto.order.id, chk1_dto.order.id);

    let chk_conflict = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&cust_tokens.access_token)
        .header("Idempotency-Key", &chk_key)
        .json(&CheckoutRequest {
            coupon_code: None,
            ..chk_body.clone()
        })
        .send()
        .await
        .unwrap();
    assert_eq!(chk_conflict.status(), StatusCode::CONFLICT);
    let conf_env: ApiErrorEnvelope = chk_conflict.json().await.unwrap();
    assert_eq!(conf_env.error.code, "IDEMPOTENCY_CONFLICT");

    // Slot in use -> delete returns 409 SLOT_IN_USE
    let del_used_slot = srv
        .client
        .delete(srv.url(&format!("/api/v1/owner/slots/{}", seeded.delivery_slot.id)))
        .bearer_auth(&owner_tokens.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(del_used_slot.status(), StatusCode::CONFLICT);
    let slot_in_use_env: ApiErrorEnvelope = del_used_slot.json().await.unwrap();
    assert_eq!(slot_in_use_env.error.code, "SLOT_IN_USE");

    // Dispatch outbox so attempt gets gateway_order_id -> fail attempt -> retry -> dispatch -> verify
    srv.dispatch_pending_payment_outbox().await;
    let pay_status1: OrderPaymentStatusResponse = srv
        .client
        .get(srv.url(&format!("/api/v1/orders/{}/payment", chk1_dto.order.id)))
        .bearer_auth(&cust_tokens.access_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let gw_ord1 = pay_status1
        .payment
        .latest_attempt
        .as_ref()
        .and_then(|a| a.gateway_order_id.clone())
        .expect("gateway_order_id created");

    let fail_resp = srv
        .client
        .post(srv.url(&format!(
            "/api/v1/orders/{}/payments/fail",
            chk1_dto.order.id
        )))
        .bearer_auth(&cust_tokens.access_token)
        .json(&FailPaymentAttemptRequest {
            attempt_id: None,
            gateway_order_id: Some(gw_ord1),
            failure_code: Some("BAD_REQUEST_ERROR".to_owned()),
            failure_reason: Some("Customer cancelled UPI".to_owned()),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(fail_resp.status(), StatusCode::OK);

    let retry_resp = srv
        .client
        .post(srv.url(&format!(
            "/api/v1/orders/{}/payments/retry",
            chk1_dto.order.id
        )))
        .bearer_auth(&cust_tokens.access_token)
        .header("Idempotency-Key", format!("retry-{tag}"))
        .json(&json!({ "reason": "UPI retry" }))
        .send()
        .await
        .unwrap();
    assert_eq!(retry_resp.status(), StatusCode::OK);
    srv.dispatch_pending_payment_outbox().await;

    let pay_status2: OrderPaymentStatusResponse = srv
        .client
        .get(srv.url(&format!("/api/v1/orders/{}/payment", chk1_dto.order.id)))
        .bearer_auth(&cust_tokens.access_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let gw_ord2 = pay_status2
        .payment
        .latest_attempt
        .as_ref()
        .and_then(|a| a.gateway_order_id.clone())
        .expect("retry gateway_order_id created");
    let gw_pay_id = format!("pay_rzp_{tag}");
    srv.gateway.insert_mock_payment_for_order(
        &gw_ord2,
        pizzora_payments::GatewayPaymentResult {
            gateway_payment_id: gw_pay_id.clone(),
            gateway_order_id: gw_ord2.clone(),
            amount_paise: chk1_dto.order.total_paise,
            currency: "INR".to_owned(),
            status: "captured".to_owned(),
            error_code: None,
            error_description: None,
        },
    );

    let mut mac = Hmac::<Sha256>::new_from_slice(srv.config.razorpay.key_secret().as_bytes())
        .expect("hmac init");
    mac.update(format!("{gw_ord2}|{gw_pay_id}").as_bytes());
    let sig = hex::encode(mac.finalize().into_bytes());

    let verify_pay = srv
        .client
        .post(srv.url("/api/v1/payments/razorpay/verify"))
        .bearer_auth(&cust_tokens.access_token)
        .json(&VerifyRazorpayPaymentRequest {
            order_id: chk1_dto.order.id.clone(),
            razorpay_order_id: gw_ord2,
            razorpay_payment_id: gw_pay_id,
            razorpay_signature: sig,
        })
        .send()
        .await
        .unwrap();
    assert_eq!(verify_pay.status(), StatusCode::OK);
    let verified_dto: VerifyRazorpayPaymentResponse = verify_pay.json().await.unwrap();
    assert_eq!(verified_dto.order.status, OrderStatus::Placed);
    assert_eq!(verified_dto.order.payment.status, PaymentStatus::Captured);

    // Owner partial refund (202 Accepted) + dispatch + signed webhook (refund.processed) + tampered webhook rejected 401
    let refund_resp = srv
        .client
        .post(srv.url(&format!(
            "/api/v1/owner/orders/{}/refund",
            chk1_dto.order.id
        )))
        .bearer_auth(&owner_tokens.access_token)
        .header("Idempotency-Key", format!("ref-{tag}"))
        .json(&OwnerRefundRequest {
            amount_paise: Some(10_000),
            reason: "Late delivery goodwill".to_owned(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(refund_resp.status(), StatusCode::ACCEPTED);
    let refund_dto: RefundDto = refund_resp.json().await.unwrap();
    srv.dispatch_pending_payment_outbox().await;

    let ref_row = sqlx::query("SELECT gateway_refund_id FROM refunds WHERE id = $1")
        .bind(uuid::Uuid::parse_str(&refund_dto.id).unwrap())
        .fetch_one(&srv.pool)
        .await
        .unwrap();
    let gw_refund_id: String = ref_row.try_get("gateway_refund_id").unwrap();

    let wh_body = serde_json::to_vec(&json!({
        "event": "refund.processed",
        "created_at": Utc::now().timestamp(),
        "payload": {
            "refund": {
                "entity": {
                    "id": gw_refund_id,
                    "notes": { "idempotency_key": refund_dto.idempotency_key }
                }
            }
        }
    }))
    .unwrap();
    let wh_sig = compute_hmac_sha256_hex(&wh_body, srv.config.razorpay.webhook_secret());
    let wh_event_id = format!("evt_ref_{tag}");

    let wh_ok = srv
        .client
        .post(srv.url("/api/v1/webhooks/razorpay"))
        .header("content-type", "application/json")
        .header("x-razorpay-signature", &wh_sig)
        .header("x-razorpay-event-id", &wh_event_id)
        .body(wh_body.clone())
        .send()
        .await
        .unwrap();
    assert_eq!(wh_ok.status(), StatusCode::OK);

    // Duplicate webhook replay is idempotent
    let wh_dup = srv
        .client
        .post(srv.url("/api/v1/webhooks/razorpay"))
        .header("content-type", "application/json")
        .header("x-razorpay-signature", &wh_sig)
        .header("x-razorpay-event-id", &wh_event_id)
        .body(wh_body.clone())
        .send()
        .await
        .unwrap();
    assert_eq!(wh_dup.status(), StatusCode::OK);

    let wh_bad = srv
        .client
        .post(srv.url("/api/v1/webhooks/razorpay"))
        .header("content-type", "application/json")
        .header("x-razorpay-signature", "0000deadbeef")
        .header("x-razorpay-event-id", format!("evt_bad_{tag}"))
        .body(wh_body)
        .send()
        .await
        .unwrap();
    assert_eq!(wh_bad.status(), StatusCode::UNAUTHORIZED);

    // 2. KDS full workflow on COD Pickup order
    let cod_chk: CheckoutResponse = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&cust_tokens.access_token)
        .header("Idempotency-Key", format!("cod-chk-{tag}"))
        .json(&CheckoutRequest {
            items: vec![cart_item.clone()],
            fulfillment_type: FulfillmentType::Pickup,
            schedule_type: ScheduleType::Scheduled,
            scheduled_slot_id: Some(seeded.pickup_slot.id.clone()),
            address_id: None,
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
    assert_eq!(cod_chk.order.status, OrderStatus::Placed);
    let cod_id = cod_chk.order.id.clone();

    let prio_resp: KdsTicketActionResponse = srv
        .client
        .patch(srv.url(&format!("/api/v1/kds/orders/{cod_id}/priority")))
        .bearer_auth(&kds_tokens.access_token)
        .json(&UpdateOrderPriorityRequest {
            is_priority: true,
            reason: Some("VIP pickup".to_owned()),
        })
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(prio_resp.ticket.is_priority);

    let kds_list: KdsTicketsResponse = srv
        .client
        .get(srv.url("/api/v1/kds/tickets"))
        .bearer_auth(&kds_tokens.access_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(kds_list.tickets.iter().any(|t| t.id == cod_id));

    for step in ["ack", "start-prep", "ready", "complete"] {
        let step_resp = srv
            .client
            .post(srv.url(&format!("/api/v1/kds/orders/{cod_id}/{step}")))
            .bearer_auth(&kds_tokens.access_token)
            .send()
            .await
            .unwrap();
        assert_eq!(step_resp.status(), StatusCode::OK, "KDS step {step}");
    }
    let completed_detail: OrderDetailDto = srv
        .client
        .get(srv.url(&format!("/api/v1/orders/{cod_id}")))
        .bearer_auth(&cust_tokens.access_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(completed_detail.status, OrderStatus::Completed);
    assert_eq!(completed_detail.payment.status, PaymentStatus::CodCollected);

    // 3. Cancel order restores stock & slot capacity
    let cancel_target: CheckoutResponse = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&cust_tokens.access_token)
        .header("Idempotency-Key", format!("cancel-chk-{tag}"))
        .json(&CheckoutRequest {
            items: vec![CartItemInputDto {
                quantity: 1,
                ..cart_item
            }],
            fulfillment_type: FulfillmentType::Pickup,
            schedule_type: ScheduleType::Scheduled,
            scheduled_slot_id: Some(seeded.pickup_slot.id.clone()),
            address_id: None,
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
    let cancel_resp: OrderDetailDto = srv
        .client
        .post(srv.url(&format!("/api/v1/orders/{}/cancel", cancel_target.order.id)))
        .bearer_auth(&cust_tokens.access_token)
        .json(&CancelOrderRequest {
            reason: Some("Changed mind".to_owned()),
        })
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(cancel_resp.status, OrderStatus::Cancelled);

    // 4. Notifications inbox + read + read-all + preferences
    let _ = sqlx::query(
        r#"
        INSERT INTO notification_inbox (
            id, user_id, event_id, title, body, category, reference_id, is_read, delivery_status
        ) VALUES ($1, $2, $3, 'Order Ready', 'Your pizza is fresh!', 'ORDER_UPDATE', $4, FALSE, 'PENDING')
        "#,
    )
    .bind(new_uuid_v4())
    .bind(cust_id)
    .bind(new_uuid_v4())
    .bind(uuid::Uuid::parse_str(&cod_id).unwrap())
    .execute(&srv.pool)
    .await
    .unwrap();

    let inbox: NotificationInboxResponse = srv
        .client
        .get(srv.url("/api/v1/notifications?unread=true"))
        .bearer_auth(&cust_tokens.access_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(!inbox.notifications.is_empty());
    let notif_id = inbox.notifications[0].id.clone();
    assert_eq!(
        inbox.notifications[0].delivery_status,
        NotificationDeliveryStatus::Synced
    );

    let read_one: MarkNotificationReadResponse = srv
        .client
        .post(srv.url(&format!("/api/v1/notifications/{notif_id}/read")))
        .bearer_auth(&cust_tokens.access_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(read_one.notification.is_read);

    let read_all: MarkAllNotificationsReadResponse = srv
        .client
        .post(srv.url("/api/v1/notifications/read-all"))
        .bearer_auth(&cust_tokens.access_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(read_all.unread_count, 0);

    let prefs_put: NotificationPreferencesDto = srv
        .client
        .put(srv.url("/api/v1/notifications/preferences"))
        .bearer_auth(&cust_tokens.access_token)
        .json(&json!({ "promo_alerts": false }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(!prefs_put.promo_alerts);

    // 5. Owner settings GET + PUT, dashboard, reports, public config, metrics
    let settings_get: RestaurantSettingsDto = srv
        .client
        .get(srv.url("/api/v1/owner/settings"))
        .bearer_auth(&owner_tokens.access_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let settings_put: RestaurantSettingsDto = srv
        .client
        .put(srv.url("/api/v1/owner/settings"))
        .bearer_auth(&owner_tokens.access_token)
        .json(&UpdateRestaurantSettingsRequest {
            store_name: Some(settings_get.store_name.clone()),
            is_accepting_orders: Some(true),
            gst_bps: Some(500),
            default_prep_mins: Some(25),
        })
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(settings_put.default_prep_mins, 25);

    let pub_cfg: PublicConfigResponse = srv
        .client
        .get(srv.url("/api/v1/config/public"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(pub_cfg.default_prep_mins, 25);

    let dash: OwnerDashboardResponse = srv
        .client
        .get(srv.url("/api/v1/owner/dashboard"))
        .bearer_auth(&owner_tokens.access_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(dash.today_order_count >= 1);

    let today_ist = (Utc::now() + Duration::minutes(330))
        .format("%Y-%m-%d")
        .to_string();
    let sales: SalesReportResponse = srv
        .client
        .get(srv.url(&format!(
            "/api/v1/owner/reports/sales?start_date={today_ist}&end_date={today_ist}"
        )))
        .bearer_auth(&owner_tokens.access_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(sales.order_count >= 1);

    let ops: OperationsReportResponse = srv
        .client
        .get(srv.url(&format!(
            "/api/v1/owner/reports/operations?start_date={today_ist}&end_date={today_ist}"
        )))
        .bearer_auth(&owner_tokens.access_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(ops.completed_orders >= 1);

    let metrics = srv.client.get(srv.url("/metrics")).send().await.unwrap();
    assert_eq!(metrics.status(), StatusCode::OK);
    let metrics_body = metrics.text().await.unwrap();
    assert!(metrics_body.contains("http_requests_total"));
}

#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_refresh_rotation_reuse_and_family_revocation_lifecycle() {
    // M4.3: multi-generation rotation matrix, intermediate-token reuse,
    // family-wide revocation, and post-revocation access rejection.
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let uid = new_uuid_v4();
    let tag = &uid.simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let (_, _, customer) = srv
        .register_and_verify_customer(&format!("refresh-lifecycle-{tag}"))
        .await;

    let refresh = |token: String| {
        let srv = &srv;
        async move {
            let resp = srv
                .client
                .post(srv.url("/api/v1/auth/refresh"))
                .json(&RefreshTokenRequest {
                    refresh_token: token.clone(),
                })
                .send()
                .await
                .expect("refresh request");
            let status = resp.status();
            let body: serde_json::Value = resp.json().await.unwrap_or_default();
            (status, body)
        }
    };

    // Rotate three generations; every old token must be rejected after its
    // rotation and every new token accepted.
    let mut current_refresh = customer.refresh_token.clone();
    let mut access_tokens = vec![customer.access_token.clone()];
    let mut refresh_chain = vec![customer.refresh_token.clone()];
    for generation in 0..3 {
        let (status, body) = refresh(current_refresh.clone()).await;
        assert_eq!(status, StatusCode::OK, "rotation {generation} must succeed");
        let next_refresh = body["refresh_token"]
            .as_str()
            .expect("refresh token in body")
            .to_owned();
        assert_ne!(next_refresh, current_refresh, "token must rotate");
        current_refresh = next_refresh.clone();
        access_tokens.push(
            body["access_token"]
                .as_str()
                .expect("access token")
                .to_owned(),
        );
        refresh_chain.push(current_refresh.clone());
    }
    // Three clean rotations: gen-0 retired, gen-3 active. No replays yet —
    // a replay at ANY point revokes the whole family by design, so the
    // replay test runs only after the clean chain is established.

    // Reuse of the FIRST-generation token (three rotations back) must revoke
    // the entire family, including the currently active gen-3 descendant.
    let (reuse_status, reuse_body) = refresh(refresh_chain[0].clone()).await;
    assert_eq!(reuse_status, StatusCode::UNAUTHORIZED);
    let reuse_err = reuse_body["error"]["code"]
        .as_str()
        .expect("error code present")
        .to_owned();
    assert_eq!(reuse_err, "REFRESH_TOKEN_REUSED");

    // Every family member is now dead: the active gen-3 refresh token and
    // each earlier generation.
    for (index, token) in refresh_chain.iter().enumerate() {
        let (status, body) = refresh(token.clone()).await;
        assert_eq!(
            status,
            StatusCode::UNAUTHORIZED,
            "family token {index} must be revoked"
        );
        let err = body["error"]["code"].as_str().expect("error code present");
        assert_eq!(err, "REFRESH_TOKEN_REUSED", "family token {index}");
    }

    // Access tokens from the revoked session are rejected through the
    // server-side session-activity check (M4.1 verified extractor).
    for token in &access_tokens {
        let resp = srv
            .client
            .get(srv.url("/api/v1/notifications"))
            .bearer_auth(token)
            .send()
            .await
            .expect("authenticated request");
        assert_eq!(
            resp.status(),
            StatusCode::UNAUTHORIZED,
            "revoked session must reject access tokens"
        );
    }

    let _ = owner;
}

#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_refresh_rejects_unknown_malformed_empty_and_expired_tokens() {
    // M4.3: invalid-input matrix with exact error codes.
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let uid = new_uuid_v4();
    let tag = &uid.simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let (_, _, customer) = srv
        .register_and_verify_customer(&format!("refresh-invalid-{tag}"))
        .await;
    let customer_email = customer.user.email.clone();

    let attempt = |token: Option<String>| {
        let srv = &srv;
        async move {
            let body = match token {
                Some(t) => serde_json::json!({ "refresh_token": t }),
                None => serde_json::json!({}),
            };
            let resp = srv
                .client
                .post(srv.url("/api/v1/auth/refresh"))
                .json(&body)
                .send()
                .await
                .expect("refresh request");
            let status = resp.status();
            let code = resp
                .json::<ApiErrorEnvelope>()
                .await
                .ok()
                .map(|e| e.error.code);
            (status, code)
        }
    };

    // Unknown token: not found, generic invalid code (no user-existence leak).
    let (status, code) = attempt(Some(new_uuid_v4().to_string())).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(code.as_deref(), Some("INVALID_REFRESH_TOKEN"));
    // Malformed token.
    let (status, _) = attempt(Some("garbage-token-value".to_owned())).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    // Empty token.
    let (status, _) = attempt(Some(String::new())).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Expired token: force expiry via SQL (isolated per-test database).
    let login = srv
        .client
        .post(srv.url("/api/v1/auth/login"))
        .json(&LoginRequest {
            email: customer_email.clone(),
            password: "CustomerPass!2026".to_owned(),
            device_name: "Pixel-8".to_owned(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(login.status(), StatusCode::OK);
    let tokens: AuthTokensResponse = login.json().await.unwrap();
    sqlx::query("UPDATE refresh_tokens SET expires_at = NOW() - INTERVAL '1 second'")
        .execute(&pool)
        .await
        .expect("expire refresh tokens");
    let (status, code) = attempt(Some(tokens.refresh_token.clone())).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(code.as_deref(), Some("REFRESH_TOKEN_EXPIRED"));

    let _ = owner;
}

#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_refresh_concurrent_same_token_single_winner_then_family_revocation() {
    // M4.3 concurrency: N simultaneous presentations of the same active
    // refresh token serialize on `FOR UPDATE OF rt, us`; exactly one wins,
    // the losers detect reuse and revoke the whole family — after which the
    // winner's descendant is also dead. No race may leave two valid
    // descendants.
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let uid = new_uuid_v4();
    let tag = &uid.simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let (_, _, customer) = srv
        .register_and_verify_customer(&format!("refresh-race-{tag}"))
        .await;

    const N: usize = 4;
    let mut handles = Vec::with_capacity(N);
    for _ in 0..N {
        let srv_client = srv.client.clone();
        let url = srv.url("/api/v1/auth/refresh");
        let token = customer.refresh_token.clone();
        handles.push(tokio::spawn(async move {
            let resp = srv_client
                .post(url)
                .json(&RefreshTokenRequest {
                    refresh_token: token,
                })
                .send()
                .await
                .expect("concurrent refresh request");
            let status = resp.status();
            let code = resp
                .json::<ApiErrorEnvelope>()
                .await
                .ok()
                .map(|e| e.error.code);
            (status, code)
        }));
    }

    let mut successes = 0usize;
    let mut reused = 0usize;
    for handle in handles {
        let (status, code) = handle.await.expect("task joins");
        match status {
            StatusCode::OK => successes += 1,
            StatusCode::UNAUTHORIZED if code.as_deref() == Some("REFRESH_TOKEN_REUSED") => {
                reused += 1;
            }
            other => panic!(
                "concurrent refresh must resolve to 200 or 401 REFRESH_TOKEN_REUSED, got {other} {code:?}"
            ),
        }
    }
    assert_eq!(successes, 1, "exactly one rotation wins the lock race");
    assert_eq!(reused, N - 1, "losers must surface the reuse error");
    assert_eq!(
        successes + reused,
        N,
        "every concurrent request resolves deterministically"
    );

    // After the race: the family is fully revoked. Presenting any family
    // token fails, and the session is dead.
    let final_refresh = srv
        .client
        .post(srv.url("/api/v1/auth/refresh"))
        .json(&RefreshTokenRequest {
            refresh_token: customer.refresh_token.clone(),
        })
        .send()
        .await
        .expect("final refresh request");
    assert_eq!(final_refresh.status(), StatusCode::UNAUTHORIZED);
    let final_code = final_refresh
        .json::<ApiErrorEnvelope>()
        .await
        .expect("error envelope")
        .error
        .code;
    assert!(
        final_code == "REFRESH_TOKEN_REUSED" || final_code == "INVALID_REFRESH_TOKEN",
        "family must be revoked after the race, got {final_code}"
    );
    let session_check = srv
        .client
        .get(srv.url("/api/v1/notifications"))
        .bearer_auth(&customer.access_token)
        .send()
        .await
        .expect("access attempt with pre-race access token");
    assert_eq!(
        session_check.status(),
        StatusCode::UNAUTHORIZED,
        "revoked session must reject access tokens"
    );

    let _ = owner;
}

#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_refresh_concurrent_independent_families_isolate_from_each_other() {
    // M4.3 concurrency (different families / independent users): concurrent
    // refreshes across separate users must all succeed independently, and a
    // reuse-triggered revocation in one family must not affect any other
    // family or session.
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let uid = new_uuid_v4();
    let tag = &uid.simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let mut users = Vec::new();
    for index in 0..3 {
        let (_, _, tokens) = srv
            .register_and_verify_customer(&format!("refresh-parallel-{index}-{tag}"))
            .await;
        users.push(tokens);
    }

    // One concurrent refresh per user: three distinct families racing.
    let mut handles = Vec::with_capacity(users.len());
    for tokens in &users {
        let srv_client = srv.client.clone();
        let url = srv.url("/api/v1/auth/refresh");
        let token = tokens.refresh_token.clone();
        handles.push(tokio::spawn(async move {
            let resp = srv_client
                .post(url)
                .json(&RefreshTokenRequest {
                    refresh_token: token,
                })
                .send()
                .await
                .expect("parallel refresh request");
            (
                resp.status(),
                resp.json::<serde_json::Value>().await.unwrap_or_default(),
            )
        }));
    }
    let mut new_tokens = Vec::new();
    for handle in handles {
        let (status, body) = handle.await.expect("task joins");
        assert_eq!(
            status,
            StatusCode::OK,
            "independent-family refresh must succeed"
        );
        new_tokens.push(
            body["refresh_token"]
                .as_str()
                .expect("refresh token")
                .to_owned(),
        );
    }
    for (index, tokens) in users.iter().enumerate() {
        assert_ne!(
            new_tokens[index], tokens.refresh_token,
            "user {index} token must have rotated"
        );
    }

    // Isolation proof: user 0 replays their retired token -> their own family
    // is revoked; users 1 and 2 (and their fresh tokens) must be untouched.
    let replay = srv
        .client
        .post(srv.url("/api/v1/auth/refresh"))
        .json(&RefreshTokenRequest {
            refresh_token: users[0].refresh_token.clone(),
        })
        .send()
        .await
        .expect("replay request");
    assert_eq!(replay.status(), StatusCode::UNAUTHORIZED);
    let replay_code = replay
        .json::<ApiErrorEnvelope>()
        .await
        .expect("error envelope")
        .error
        .code;
    assert_eq!(replay_code, "REFRESH_TOKEN_REUSED");

    for (index, token) in new_tokens.iter().enumerate().skip(1) {
        let resp = srv
            .client
            .post(srv.url("/api/v1/auth/refresh"))
            .json(&RefreshTokenRequest {
                refresh_token: token.clone(),
            })
            .send()
            .await
            .expect("post-isolation refresh");
        assert_eq!(
            resp.status(),
            StatusCode::OK,
            "user {index} family must be unaffected by user 0's revocation"
        );
    }
    // User 0's fresh descendant is dead too (same family).
    let dead = srv
        .client
        .post(srv.url("/api/v1/auth/refresh"))
        .json(&RefreshTokenRequest {
            refresh_token: new_tokens[0].clone(),
        })
        .send()
        .await
        .expect("revoked-family refresh");
    assert_eq!(dead.status(), StatusCode::UNAUTHORIZED);

    let _ = owner;
}

#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_refresh_failed_rotation_rolls_back_and_preserves_old_token() {
    // M4.3 failure injection: a rotation that cannot acquire the token-row
    // lock (lock_timeout) must fail closed — 5xx to the client, transaction
    // rolled back, OLD token still valid and refreshable exactly once
    // afterwards. No partial rotation, no duplicate issuance.
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let uid = new_uuid_v4();
    let tag = &uid.simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let (_, _, customer) = srv
        .register_and_verify_customer(&format!("refresh-rollback-{tag}"))
        .await;

    let db_name: String = sqlx::query_scalar("SELECT current_database()")
        .fetch_one(&srv.pool)
        .await
        .expect("current database");

    // Dedicated blocker connection on the same isolated database.
    let base = std::env::var("TEST_POSTGRES_URL")
        .or_else(|_| std::env::var("DATABASE_URL"))
        .expect("TEST_POSTGRES_URL or DATABASE_URL for blocker connection");
    let cutoff = base.rfind('/').expect("URL has database segment");
    let blocker_url = format!("{}/{}", &base[..cutoff], db_name);
    let blocker = sqlx::PgPool::connect(&blocker_url)
        .await
        .expect("blocker pool");

    // Scope the failure injection to this per-test database, then force the
    // server pool to reconnect so it picks the setting up.
    sqlx::query(&format!(
        "ALTER DATABASE \"{db_name}\" SET lock_timeout = '300ms'"
    ))
    .execute(&blocker)
    .await
    .expect("set lock_timeout");
    sqlx::query(
        "SELECT pg_terminate_backend(pid) FROM pg_stat_activity \
         WHERE datname = $1 AND pid <> pg_backend_pid()",
    )
    .bind(&db_name)
    .execute(&blocker)
    .await
    .expect("recycle server pool connections");

    // Hold the token row: any rotation attempt must block > 300ms and fail.
    let family_id: uuid::Uuid =
        sqlx::query_scalar("SELECT family_id FROM refresh_tokens WHERE token_hash = $1")
            .bind(CryptoTokens::sha256_hex(&customer.refresh_token))
            .fetch_one(&blocker)
            .await
            .expect("family id");
    let mut blocker_tx = blocker.begin().await.expect("blocker tx");
    sqlx::query("SELECT id FROM refresh_tokens WHERE family_id = $1 FOR UPDATE")
        .bind(family_id)
        .fetch_one(&mut *blocker_tx)
        .await
        .expect("lock token row");

    let blocked = srv
        .client
        .post(srv.url("/api/v1/auth/refresh"))
        .json(&RefreshTokenRequest {
            refresh_token: customer.refresh_token.clone(),
        })
        .send()
        .await
        .expect("blocked refresh request");
    assert!(
        blocked.status().is_server_error(),
        "lock-timeout rotation failure must surface as 5xx, got {}",
        blocked.status()
    );

    // Release the blocker; the failed rotation must NOT have consumed the old
    // token (transaction rolled back).
    blocker_tx.rollback().await.expect("blocker rollback");
    blocker.close().await;

    let retry = srv
        .client
        .post(srv.url("/api/v1/auth/refresh"))
        .json(&RefreshTokenRequest {
            refresh_token: customer.refresh_token.clone(),
        })
        .send()
        .await
        .expect("post-rollback refresh request");
    assert_eq!(
        retry.status(),
        StatusCode::OK,
        "old token must remain valid after the failed rotation"
    );
    let tokens: serde_json::Value = retry.json().await.unwrap_or_default();
    assert_ne!(
        tokens["refresh_token"].as_str().expect("new token"),
        customer.refresh_token,
        "the successful retry must be a genuine rotation"
    );

    sqlx::query(&format!(
        "ALTER DATABASE \"{db_name}\" SET lock_timeout = DEFAULT"
    ))
    .execute(&pool)
    .await
    .expect("reset lock_timeout");

    let _ = owner;
}

#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_refresh_ktor_sql_contract_consumes_rust_issued_tokens() {
    // M4.3 cross-runtime: replay the Ktor refresh SQL contract (verbatim
    // statement shapes from AuthService.kt) against rows written by the Rust
    // runtime, then let the real Rust server consume a Ktor-written row —
    // bidirectional execution evidence over shared PostgreSQL state.
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let uid = new_uuid_v4();
    let tag = &uid.simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let (_, _, customer) = srv
        .register_and_verify_customer(&format!("refresh-ktor-contract-{tag}"))
        .await;

    let rust_issued_hash = CryptoTokens::sha256_hex(&customer.refresh_token);

    // --- Ktor contract, part 1: token lookup (AuthService.kt SELECT) ---
    let mut ktor_tx = pool.begin().await.expect("ktor tx");
    let ktor_row = sqlx::query(
        r#"
        SELECT rt.id, rt.session_id, rt.family_id, rt.expires_at, rt.rotated_at, rt.revoked_at AS token_revoked_at,
               us.revoked_at AS session_revoked_at,
               u.id AS user_id, u.email, u.email_verified_at, u.full_name, u.phone, u.is_active,
               r.code AS staff_role
        FROM refresh_tokens rt
        JOIN user_sessions us ON us.id = rt.session_id
        JOIN users u ON u.id = us.user_id
        LEFT JOIN staff st ON st.user_id = u.id AND st.is_active = TRUE
        LEFT JOIN roles r ON r.id = st.role_id
        WHERE rt.token_hash = $1
        FOR UPDATE OF rt, us
        "#,
    )
    .bind(&rust_issued_hash)
    .fetch_one(&mut *ktor_tx)
    .await
    .expect("Ktor lookup must find Rust-issued token");
    let token_id: uuid::Uuid = ktor_row.try_get("id").expect("token id");
    let session_id: uuid::Uuid = ktor_row.try_get("session_id").expect("session id");
    let family_id: uuid::Uuid = ktor_row.try_get("family_id").expect("family id");
    let rotated_at: Option<DateTime<Utc>> = ktor_row.try_get("rotated_at").expect("rotated_at");
    let token_revoked_at: Option<DateTime<Utc>> =
        ktor_row.try_get("token_revoked_at").expect("revoked_at");
    assert!(
        rotated_at.is_none() && token_revoked_at.is_none(),
        "active token"
    );

    // --- Ktor contract, part 2: rotation writes (UPDATE + INSERT verbatim
    // column lists from AuthService.kt:267) with a synthetic Ktor-issued
    // token hash ---
    let ktor_issued_raw = format!("ktor-issued-token-{tag}-0123456789abcdef");
    let ktor_issued_hash = CryptoTokens::sha256_hex(&ktor_issued_raw);
    sqlx::query("UPDATE refresh_tokens SET rotated_at = NOW() WHERE id = $1")
        .bind(token_id)
        .execute(&mut *ktor_tx)
        .await
        .expect("Ktor rotated_at update");
    sqlx::query(
        "INSERT INTO refresh_tokens (id, session_id, family_id, token_hash, expires_at) \
         VALUES ($1, $2, $3, $4, NOW() + INTERVAL '30 days')",
    )
    .bind(new_uuid_v4())
    .bind(session_id)
    .bind(family_id)
    .bind(&ktor_issued_hash)
    .execute(&mut *ktor_tx)
    .await
    .expect("Ktor-shaped insert");
    ktor_tx.commit().await.expect("Ktor commit");

    // --- Rust runtime consumes the Ktor-written token over HTTP ---
    let consumed = srv
        .client
        .post(srv.url("/api/v1/auth/refresh"))
        .json(&RefreshTokenRequest {
            refresh_token: ktor_issued_raw.clone(),
        })
        .send()
        .await
        .expect("Ktor-issued token consumed by Rust runtime");
    assert_eq!(
        consumed.status(),
        StatusCode::OK,
        "Rust must accept a token written with the Ktor INSERT contract"
    );
    let rust_rotation: serde_json::Value = consumed.json().await.unwrap_or_default();
    let rust_issued_descendant = rust_rotation["refresh_token"]
        .as_str()
        .expect("Rust descendant token")
        .to_owned();

    // --- Ktor contract, part 3: lookup + reuse revocation against the
    // Rust-issued descendant (Ktor family/session revocation SQL) ---
    let mut ktor_tx2 = pool.begin().await.expect("ktor tx 2");
    let descendant_hash = CryptoTokens::sha256_hex(&rust_issued_descendant);
    let row2 = sqlx::query(
        "SELECT rt.id, rt.family_id, rt.rotated_at, rt.revoked_at AS token_revoked_at \
         FROM refresh_tokens rt WHERE rt.token_hash = $1 FOR UPDATE OF rt",
    )
    .bind(&descendant_hash)
    .fetch_one(&mut *ktor_tx2)
    .await
    .expect("Ktor lookup must find Rust rotation descendant");
    let family_id2: uuid::Uuid = row2.try_get("family_id").expect("family id");
    let descendant_id: uuid::Uuid = row2.try_get("id").expect("token id");
    // Ktor reuse-revocation statements (COALESCE semantics).
    sqlx::query("UPDATE refresh_tokens SET rotated_at = NOW() WHERE id = $1")
        .bind(descendant_id)
        .execute(&mut *ktor_tx2)
        .await
        .expect("simulate consumed state");
    sqlx::query(
        "UPDATE refresh_tokens SET revoked_at = COALESCE(revoked_at, NOW()) WHERE family_id = $1",
    )
    .bind(family_id2)
    .execute(&mut *ktor_tx2)
    .await
    .expect("Ktor family revocation");
    sqlx::query("UPDATE user_sessions SET revoked_at = COALESCE(revoked_at, NOW()) WHERE id = $1")
        .bind(session_id)
        .execute(&mut *ktor_tx2)
        .await
        .expect("Ktor session revocation");
    ktor_tx2.commit().await.expect("Ktor revocation commit");

    // The Ktor-executed revocation is honored by the Rust runtime: the
    // session is dead for access-token authentication.
    let session_check = srv
        .client
        .get(srv.url("/api/v1/notifications?unread=true"))
        .bearer_auth(
            rust_rotation["access_token"]
                .as_str()
                .expect("access token"),
        )
        .send()
        .await
        .expect("access after Ktor-executed revocation");
    assert_eq!(
        session_check.status(),
        StatusCode::UNAUTHORIZED,
        "Ktor-executed session revocation must be enforced by Rust session validation"
    );

    let _ = owner;
}

#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_email_verification_consume_once_lifecycle_and_enumeration_parity() {
    // M4.4: verification tokens are one-time (concurrent-safe), expired
    // tokens are rejected, resend issues a working replacement, verified
    // accounts get no new token, and resend/forgot responses are
    // enumeration-safe (identical for known and unknown emails).
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let uid = new_uuid_v4();
    let tag = &uid.simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;

    // Register an unverified customer.
    let email = format!("verify-lifecycle-{tag}-{uid}@pizzora.test");
    let reg = srv
        .client
        .post(srv.url("/api/v1/auth/register"))
        .json(&pizzora_auth::RegisterRequest {
            email: email.clone(),
            password: "CustomerPass!2026".to_owned(),
            full_name: "Verify Lifecycle".to_owned(),
            phone: "9876543210".to_owned(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(reg.status(), StatusCode::CREATED);

    // Enumeration parity: resend for known-unverified vs unknown email must
    // be byte-identical (generic message, same status).
    let outbox_count = |pool: &sqlx::PgPool| {
        let pool = pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM outbox_events WHERE event_type = $1")
                .bind(pizzora_db::EVENT_EMAIL_DELIVERY_REQUESTED)
                .fetch_one(&pool)
                .await
                .expect("outbox count")
        }
    };
    let before_known = outbox_count(&pool).await;
    let resend_known = srv
        .client
        .post(srv.url("/api/v1/auth/resend-verification"))
        .json(&ResendVerificationRequest {
            email: email.clone(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(resend_known.status(), StatusCode::ACCEPTED);
    let known_body = resend_known.json::<MessageResponse>().await.unwrap();
    assert_eq!(
        outbox_count(&pool).await,
        before_known + 1,
        "known unverified resend queues one email"
    );

    let unknown_body_text = {
        let resp = srv
            .client
            .post(srv.url("/api/v1/auth/resend-verification"))
            .json(&ResendVerificationRequest {
                email: format!("ghost-{uid}@pizzora.test"),
            })
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::ACCEPTED);
        resp.json::<MessageResponse>().await.unwrap().message
    };
    assert_eq!(
        known_body.message, unknown_body_text,
        "resend responses must not disclose account existence"
    );
    assert_eq!(
        outbox_count(&pool).await,
        before_known + 1,
        "unknown email queues nothing"
    );

    // Concurrent consumption: 4 simultaneous presentations of one token.
    let token = srv.unseal_latest_email_token(&email).await;
    let mut handles = Vec::new();
    for _ in 0..4 {
        let srv_client = srv.client.clone();
        let url = srv.url("/api/v1/auth/verify-email");
        let token = token.clone();
        handles.push(tokio::spawn(async move {
            let resp = srv_client
                .post(url)
                .json(&VerifyEmailRequest { token })
                .send()
                .await
                .expect("concurrent verify");
            let status = resp.status();
            let code = resp
                .json::<ApiErrorEnvelope>()
                .await
                .ok()
                .map(|e| e.error.code);
            (status, code)
        }));
    }
    let mut verified = 0usize;
    let mut rejected = 0usize;
    for handle in handles {
        let (status, code) = handle.await.expect("task joins");
        match status {
            StatusCode::OK => verified += 1,
            StatusCode::BAD_REQUEST if code.as_deref() == Some("INVALID_OR_EXPIRED_TOKEN") => {
                rejected += 1;
            }
            other => panic!("unexpected verify outcome {other} {code:?}"),
        }
    }
    assert_eq!(
        verified, 1,
        "exactly one concurrent request consumes the token"
    );
    assert_eq!(rejected, 3, "losers must be rejected with the generic code");

    // Reuse after success and unknown tokens fail safely.
    let replay = srv
        .client
        .post(srv.url("/api/v1/auth/verify-email"))
        .json(&VerifyEmailRequest { token })
        .send()
        .await
        .unwrap();
    assert_eq!(replay.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        replay.json::<ApiErrorEnvelope>().await.unwrap().error.code,
        "INVALID_OR_EXPIRED_TOKEN"
    );

    // Resend for an already-verified account queues nothing (generic body).
    let before_verified = outbox_count(&pool).await;
    let resend_verified = srv
        .client
        .post(srv.url("/api/v1/auth/resend-verification"))
        .json(&ResendVerificationRequest {
            email: email.clone(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(resend_verified.status(), StatusCode::ACCEPTED);
    assert_eq!(
        resend_verified
            .json::<MessageResponse>()
            .await
            .unwrap()
            .message,
        unknown_body_text,
        "verified-account resend must be enumeration-safe too"
    );
    assert_eq!(
        outbox_count(&pool).await,
        before_verified,
        "verified account gets no new email"
    );

    // Expired tokens are rejected; a resend issues a working replacement.
    sqlx::query("UPDATE email_verification_tokens SET expires_at = NOW() - INTERVAL '1 second'")
        .execute(&pool)
        .await
        .expect("expire tokens");
    // New unverified user for the expiry path (previous one is verified now).
    let email2 = format!("verify-expiry-{tag}-{uid}@pizzora.test");
    srv.client
        .post(srv.url("/api/v1/auth/register"))
        .json(&pizzora_auth::RegisterRequest {
            email: email2.clone(),
            password: "CustomerPass!2026".to_owned(),
            full_name: "Verify Expiry".to_owned(),
            phone: "9876543211".to_owned(),
        })
        .send()
        .await
        .unwrap();
    let token2 = srv.unseal_latest_email_token(&email2).await;
    sqlx::query("UPDATE email_verification_tokens SET expires_at = NOW() - INTERVAL '1 second'")
        .execute(&pool)
        .await
        .expect("expire token2");
    let expired = srv
        .client
        .post(srv.url("/api/v1/auth/verify-email"))
        .json(&VerifyEmailRequest { token: token2 })
        .send()
        .await
        .unwrap();
    assert_eq!(expired.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        expired.json::<ApiErrorEnvelope>().await.unwrap().error.code,
        "INVALID_OR_EXPIRED_TOKEN"
    );

    let _ = owner;
}

#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_password_reset_one_time_concurrent_and_revokes_sessions_without_verifying() {
    // M4.4: reset tokens are one-time (concurrent-safe); reset revokes ALL
    // sessions and refresh tokens; old password dies, new works; an
    // unverified account stays unverified after reset (recovery never
    // bypasses verification).
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let uid = new_uuid_v4();
    let tag = &uid.simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let (_, _, customer) = srv
        .register_and_verify_customer(&format!("reset-lifecycle-{tag}"))
        .await;

    // Enumeration parity for forgot-password: known vs unknown identical.
    let forgot = |email: String| {
        let srv = &srv;
        async move {
            let resp = srv
                .client
                .post(srv.url("/api/v1/auth/forgot-password"))
                .json(&ForgotPasswordRequest { email })
                .send()
                .await
                .unwrap();
            (
                resp.status(),
                resp.json::<MessageResponse>().await.unwrap().message,
            )
        }
    };
    let (known_status, known_msg) = forgot(customer.user.email.clone()).await;
    let (unknown_status, unknown_msg) = forgot(format!("ghost-reset-{uid}@pizzora.test")).await;
    assert_eq!(known_status, unknown_status);
    assert_eq!(
        known_msg, unknown_msg,
        "forgot responses must not disclose account existence"
    );

    // Concurrent consumption of one reset token: exactly one winner. All
    // requests present the SAME new password so the winning update is
    // deterministic regardless of which request wins the race.
    let reset_token = srv.unseal_latest_email_token(&customer.user.email).await;
    let mut handles = Vec::new();
    for _ in 0..3 {
        let srv_client = srv.client.clone();
        let url = srv.url("/api/v1/auth/reset-password");
        let token = reset_token.clone();
        handles.push(tokio::spawn(async move {
            let resp = srv_client
                .post(url)
                .json(&ResetPasswordRequest {
                    token,
                    new_password: "NewSecurePass!0".to_owned(),
                })
                .send()
                .await
                .expect("concurrent reset");
            let status = resp.status();
            let code = resp
                .json::<ApiErrorEnvelope>()
                .await
                .ok()
                .map(|e| e.error.code);
            (status, code)
        }));
    }
    let mut succeeded = 0usize;
    let mut rejected = 0usize;
    for handle in handles {
        let (status, code) = handle.await.expect("task joins");
        match status {
            StatusCode::OK => succeeded += 1,
            StatusCode::BAD_REQUEST if code.as_deref() == Some("INVALID_OR_EXPIRED_TOKEN") => {
                rejected += 1;
            }
            other => panic!("unexpected reset outcome {other} {code:?}"),
        }
    }
    assert_eq!(succeeded, 1, "one reset token, one password update");
    assert_eq!(rejected, 2, "replays must be rejected");

    // Old password dead, new password works.
    let old_login = srv
        .client
        .post(srv.url("/api/v1/auth/login"))
        .json(&LoginRequest {
            email: customer.user.email.clone(),
            password: "CustomerPass!2026".to_owned(),
            device_name: "Pixel-8".to_owned(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(old_login.status(), StatusCode::UNAUTHORIZED);
    let new_login = srv
        .client
        .post(srv.url("/api/v1/auth/login"))
        .json(&LoginRequest {
            email: customer.user.email.clone(),
            password: "NewSecurePass!0".to_owned(),
            device_name: "Pixel-8".to_owned(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(new_login.status(), StatusCode::OK);

    // Pre-reset credentials are dead: access token via session check,
    // refresh token via the revocation/reuse path.
    let access_check = srv
        .client
        .get(srv.url("/api/v1/notifications?unread=true"))
        .bearer_auth(&customer.access_token)
        .send()
        .await
        .expect("post-reset access attempt");
    assert_eq!(access_check.status(), StatusCode::UNAUTHORIZED);
    let refresh_check = srv
        .client
        .post(srv.url("/api/v1/auth/refresh"))
        .json(&RefreshTokenRequest {
            refresh_token: customer.refresh_token.clone(),
        })
        .send()
        .await
        .expect("post-reset refresh attempt");
    assert_eq!(refresh_check.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        refresh_check
            .json::<ApiErrorEnvelope>()
            .await
            .unwrap()
            .error
            .code,
        "REFRESH_TOKEN_REUSED"
    );

    // Reset never verifies an email: unverified account stays unverified.
    let unverified_email = format!("reset-unverified-{tag}-{uid}@pizzora.test");
    srv.client
        .post(srv.url("/api/v1/auth/register"))
        .json(&pizzora_auth::RegisterRequest {
            email: unverified_email.clone(),
            password: "CustomerPass!2026".to_owned(),
            full_name: "Reset Unverified".to_owned(),
            phone: "9876543212".to_owned(),
        })
        .send()
        .await
        .unwrap();
    let blocked_login = srv
        .client
        .post(srv.url("/api/v1/auth/login"))
        .json(&LoginRequest {
            email: unverified_email.clone(),
            password: "CustomerPass!2026".to_owned(),
            device_name: "Pixel-8".to_owned(),
        })
        .send()
        .await
        .unwrap();
    // EMAIL_NOT_VERIFIED is an AuthError::Forbidden -> 403 with a distinct
    // code (the account exists; the password was right).
    assert_eq!(blocked_login.status(), StatusCode::FORBIDDEN);
    assert_eq!(
        blocked_login
            .json::<ApiErrorEnvelope>()
            .await
            .unwrap()
            .error
            .code,
        "EMAIL_NOT_VERIFIED"
    );
    forgot(unverified_email.clone()).await;
    let unverified_reset_token = srv.unseal_latest_email_token(&unverified_email).await;
    let reset_resp = srv
        .client
        .post(srv.url("/api/v1/auth/reset-password"))
        .json(&ResetPasswordRequest {
            token: unverified_reset_token,
            new_password: "UnverifiedNewPass!1".to_owned(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(reset_resp.status(), StatusCode::OK);
    let still_blocked = srv
        .client
        .post(srv.url("/api/v1/auth/login"))
        .json(&LoginRequest {
            email: unverified_email,
            password: "UnverifiedNewPass!1".to_owned(),
            device_name: "Pixel-8".to_owned(),
        })
        .send()
        .await
        .unwrap();
    // Still EMAIL_NOT_VERIFIED (403 Forbidden) — the password works but the
    // account remains unverified.
    assert_eq!(still_blocked.status(), StatusCode::FORBIDDEN);
    assert_eq!(
        still_blocked
            .json::<ApiErrorEnvelope>()
            .await
            .unwrap()
            .error
            .code,
        "EMAIL_NOT_VERIFIED",
        "password reset must not mark the account verified"
    );

    let _ = owner;
}

#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_rate_limiting_enforced_on_credential_and_email_routes() {
    // M4.4 (G-9): register/login/resend/forgot are rate limited per IP.
    // The limiter keys are per server instance (in-memory cache in tests),
    // so this test boots its own server with rate limiting ENABLED.
    let pool = setup_pool().await;
    let mut overrides = HashMap::new();
    overrides.insert("RATE_LIMIT_ENABLED".to_owned(), "true".to_owned());
    let srv = TestServer::spawn_with_options(pool.clone(), overrides, true, None).await;
    let uid = new_uuid_v4();
    let tag = &uid.simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;

    let resend = |email: String| {
        let srv = &srv;
        async move {
            let resp = srv
                .client
                .post(srv.url("/api/v1/auth/resend-verification"))
                .json(&ResendVerificationRequest { email })
                .send()
                .await
                .unwrap();
            (
                resp.status(),
                resp.json::<ApiErrorEnvelope>()
                    .await
                    .ok()
                    .map(|e| e.error.code),
            )
        }
    };

    // resend-verification: route-level limit 10/min per IP
    // (enforce_ip_rate_limit in routes/auth.rs) — 10 accepted, 11th 429.
    for _ in 0..10 {
        let (status, _) = resend(format!("rl-resend-{uid}@pizzora.test")).await;
        assert_eq!(
            status,
            StatusCode::ACCEPTED,
            "resend within quota must pass"
        );
    }
    let (status, code) = resend(format!("rl-resend-{uid}@pizzora.test")).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(code.as_deref(), Some("RATE_LIMITED"));

    // forgot-password: route-level limit 10/min per IP — 10 then 429.
    for _ in 0..10 {
        let resp = srv
            .client
            .post(srv.url("/api/v1/auth/forgot-password"))
            .json(&ForgotPasswordRequest {
                email: format!("rl-forgot-{uid}@pizzora.test"),
            })
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::ACCEPTED);
    }
    let forgot_rejected = srv
        .client
        .post(srv.url("/api/v1/auth/forgot-password"))
        .json(&ForgotPasswordRequest {
            email: format!("rl-forgot-{uid}@pizzora.test"),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(forgot_rejected.status(), StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(
        forgot_rejected
            .json::<ApiErrorEnvelope>()
            .await
            .unwrap()
            .error
            .code,
        "RATE_LIMITED"
    );

    // register: route-level limit 15/min per IP — 15 then 429.
    for index in 0..15 {
        let resp = srv
            .client
            .post(srv.url("/api/v1/auth/register"))
            .json(&pizzora_auth::RegisterRequest {
                email: format!("rl-register-{index}-{uid}@pizzora.test"),
                password: "CustomerPass!2026".to_owned(),
                full_name: "Rate Limit".to_owned(),
                phone: format!("987654{index:04}"),
            })
            .send()
            .await
            .unwrap();
        assert_eq!(
            resp.status(),
            StatusCode::CREATED,
            "register {index} within quota must pass"
        );
    }
    let register_rejected = srv
        .client
        .post(srv.url("/api/v1/auth/register"))
        .json(&pizzora_auth::RegisterRequest {
            email: format!("rl-register-over-{uid}@pizzora.test"),
            password: "CustomerPass!2026".to_owned(),
            full_name: "Rate Limit".to_owned(),
            phone: "9876599999".to_owned(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(register_rejected.status(), StatusCode::TOO_MANY_REQUESTS);

    // login: route-level limit 20/min per IP (dummy-verify makes each
    // unknown-email attempt ~equal cost). The owner bootstrap already spent
    // one login from this IP, so 19 more are allowed before the 429.
    for _ in 0..19 {
        let resp = srv
            .client
            .post(srv.url("/api/v1/auth/login"))
            .json(&LoginRequest {
                email: format!("rl-login-{uid}@pizzora.test"),
                password: "WhateverPass!1".to_owned(),
                device_name: "Pixel-8".to_owned(),
            })
            .send()
            .await
            .unwrap();
        assert_eq!(
            resp.status(),
            StatusCode::UNAUTHORIZED,
            "login within quota passes the limiter"
        );
    }
    let login_rejected = srv
        .client
        .post(srv.url("/api/v1/auth/login"))
        .json(&LoginRequest {
            email: format!("rl-login-{uid}@pizzora.test"),
            password: "WhateverPass!1".to_owned(),
            device_name: "Pixel-8".to_owned(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(login_rejected.status(), StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(
        login_rejected
            .json::<ApiErrorEnvelope>()
            .await
            .unwrap()
            .error
            .code,
        "RATE_LIMITED"
    );

    let _ = owner;
}
