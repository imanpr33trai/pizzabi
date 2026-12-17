use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

const ROUTER_SOURCE: &str = include_str!("../src/router.rs");
const WEBSOCKET_CONTRACT: &str = include_str!("../../../../docs/M6_OPS_T01_WEBSOCKET_CONTRACT.md");

#[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord)]
enum HttpMethod {
    Delete,
    Get,
    Patch,
    Post,
    Put,
}

impl HttpMethod {
    fn as_str(self) -> &'static str {
        match self {
            Self::Delete => "DELETE",
            Self::Get => "GET",
            Self::Patch => "PATCH",
            Self::Post => "POST",
            Self::Put => "PUT",
        }
    }

    fn parse(raw: &str) -> Option<Self> {
        match raw.to_ascii_uppercase().as_str() {
            "GET" => Some(Self::Get),
            "POST" => Some(Self::Post),
            "PUT" => Some(Self::Put),
            "PATCH" => Some(Self::Patch),
            "DELETE" => Some(Self::Delete),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
struct RouteKey {
    path: String,
    method: HttpMethod,
}

impl RouteKey {
    fn new(path: &str, method: &str) -> Self {
        Self {
            path: path.to_owned(),
            method: HttpMethod::parse(method)
                .unwrap_or_else(|| panic!("unsupported router method {method}")),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct RouteRegistration {
    key: RouteKey,
    handlers: Vec<String>,
}

fn balanced_call(source: &str, start: usize) -> (String, usize) {
    let open = source[start..]
        .find('(')
        .map(|offset| start + offset)
        .unwrap_or_else(|| panic!("route call at byte {start} has no open parenthesis"));
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    let mut index = open;
    while index < source.len() {
        let byte = source.as_bytes()[index];
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
        } else if byte == b'"' {
            in_string = true;
        } else if byte == b'(' {
            depth += 1;
        } else if byte == b')' {
            depth = depth
                .checked_sub(1)
                .unwrap_or_else(|| panic!("unbalanced route call at byte {start}"));
            if depth == 0 {
                return (source[open + 1..index].to_owned(), index + 1);
            }
        }
        index += 1;
    }
    panic!("unterminated route call at byte {start}");
}

fn router_registrations(source: &str) -> Vec<RouteRegistration> {
    let mut registrations = Vec::new();
    let mut cursor = 0usize;
    while let Some(relative) = source[cursor..].find(".route(") {
        let start = cursor + relative;
        let (call, end) = balanced_call(source, start);
        let path_match = call.trim_start().strip_prefix('"').and_then(|rest| {
            rest.split('"')
                .next()
                .map(|path| (path, rest.split('"').count()))
        });
        let (path, _) = path_match
            .unwrap_or_else(|| panic!("route call {call:?} does not start with a path string"));
        let path = path.to_owned();
        let expression = &call[call.find(&path).expect("parsed path is present") + path.len()..];
        let mut methods = Vec::new();
        for (helper, method) in [
            ("get", HttpMethod::Get),
            ("post", HttpMethod::Post),
            ("put", HttpMethod::Put),
            ("patch", HttpMethod::Patch),
            ("delete", HttpMethod::Delete),
        ] {
            if contains_method_call(expression, helper) {
                methods.push(method);
            }
        }
        if methods.is_empty() {
            panic!("route {path} has no explicit Axum method helper");
        }
        let handlers = methods
            .iter()
            .filter_map(|method| handler_for_method(expression, *method))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        registrations.push(RouteRegistration {
            key: RouteKey::new(&path, methods[0].as_str()),
            handlers,
        });
        registrations.extend(methods[1..].iter().map(|method| RouteRegistration {
            key: RouteKey::new(&path, method.as_str()),
            handlers: Vec::new(),
        }));
        cursor = end;
    }
    registrations
}

fn contains_method_call(source: &str, method: &str) -> bool {
    let needle = format!("{method}(");
    let bytes = source.as_bytes();
    (0..source.len().saturating_sub(needle.len() - 1)).any(|offset| {
        source[offset..].starts_with(&needle)
            && (offset == 0
                || !bytes[offset - 1].is_ascii_alphanumeric()
                || bytes[offset - 1] == b'.')
    })
}

fn handler_for_method(expression: &str, method: HttpMethod) -> Option<String> {
    let helper = method.as_str().to_ascii_lowercase();
    let needle = format!("{helper}(");
    let bytes = expression.as_bytes();
    let mut cursor = 0usize;
    while let Some(relative) = expression[cursor..].find(&needle) {
        let start = cursor + relative;
        let open = start + needle.len() - 1;
        let prefix_ok =
            start == 0 || !bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'.';
        if prefix_ok {
            let mut depth = 0usize;
            let mut in_string = false;
            let mut escaped = false;
            let mut index = open;
            while index < expression.len() {
                let byte = expression.as_bytes()[index];
                if in_string {
                    if escaped {
                        escaped = false;
                    } else if byte == b'\\' {
                        escaped = true;
                    } else if byte == b'"' {
                        in_string = false;
                    }
                } else if byte == b'"' {
                    in_string = true;
                } else if byte == b'(' {
                    depth += 1;
                } else if byte == b')' {
                    depth = depth
                        .checked_sub(1)
                        .unwrap_or_else(|| panic!("unbalanced handler call at byte {start}"));
                    if depth == 0 {
                        let handler = expression[open + 1..index].trim();
                        if handler.contains("::") {
                            return Some(
                                handler
                                    .rsplit("::")
                                    .next()
                                    .expect("qualified handler has final segment")
                                    .to_owned(),
                            );
                        }
                        break;
                    }
                }
                index += 1;
            }
        }
        cursor = start + 1;
    }
    None
}

#[test]
fn m6ops_t01_p01_router_inventory_and_openapi_path_method_parity() {
    let registrations = router_registrations(ROUTER_SOURCE);
    let registered: BTreeSet<RouteKey> = registrations
        .iter()
        .map(|route| route.key.clone())
        .collect();
    let document = pizzora_api::openapi::build_openapi_document("/");
    let paths = document["paths"]
        .as_object()
        .expect("OpenAPI paths must be an object");
    let documented: BTreeSet<RouteKey> = paths
        .iter()
        .flat_map(|(path, operations)| {
            operations
                .as_object()
                .expect("path operations object")
                .keys()
                .filter_map(move |method| {
                    HttpMethod::parse(&method.to_ascii_uppercase()).map(|method| RouteKey {
                        path: path.clone(),
                        method,
                    })
                })
        })
        .collect();

    let missing: Vec<_> = registered.difference(&documented).collect();
    let contract_only: Vec<_> = documented.difference(&registered).collect();
    assert!(missing.is_empty(), "undocumented operations: {missing:?}");
    assert!(
        contract_only.is_empty(),
        "contract-only operations: {contract_only:?}"
    );
    assert_eq!(registered.len(), 103);
    assert_eq!(documented.len(), 103);
    assert_eq!(registrations.len(), 103);
}

#[test]
fn m6ops_t01_p02_route_parser_canaries_and_handler_mapping() {
    let registrations = router_registrations(ROUTER_SOURCE);
    let by_key: BTreeMap<_, _> = registrations
        .iter()
        .map(|route| (route.key.clone(), route))
        .collect();

    for (path, expected) in [
        ("/api/v1/me", &["get", "patch"][..]),
        ("/api/v1/me/addresses", &["get", "post"][..]),
        ("/api/v1/me/addresses/{id}", &["patch", "delete"][..]),
        ("/api/v1/owner/categories", &["get", "post"][..]),
        ("/api/v1/owner/categories/{id}", &["patch", "delete"][..]),
        ("/api/v1/owner/products/{id}/variants", &["post"][..]),
    ] {
        for method in expected {
            assert!(
                by_key.contains_key(&RouteKey::new(path, method)),
                "multiline/chained canary missing: {method:?} {path}"
            );
        }
    }
    assert!(by_key.contains_key(&RouteKey::new("/ws/v1/events", "GET")));
    for path in [
        "/api/v1/me/addresses/{id}",
        "/api/v1/orders/{id}/reorder",
        "/api/v1/owner/staff/{userId}",
    ] {
        assert!(
            by_key.keys().any(|key| key.path == path),
            "baseline missing-path canary absent from router: {path}"
        );
    }

    let handled_paths: BTreeSet<_> = registrations
        .iter()
        .filter(|route| !route.handlers.is_empty())
        .map(|route| route.key.path.clone())
        .collect();
    assert_eq!(
        handled_paths.len(),
        82,
        "one handler reference must exist per route call"
    );
}

#[test]
fn m6ops_t01_p03_auth_and_permission_marking_matches_source_facts() {
    let document = pizzora_api::openapi::build_openapi_document("/");
    let paths = document["paths"].as_object().expect("OpenAPI paths");
    for (path, operations) in paths {
        for (method, operation) in operations.as_object().expect("path operations object") {
            let auth = operation["x-pizzora-auth"]
                .as_str()
                .unwrap_or_else(|| panic!("missing auth marking for {method} {path}"));
            let security = operation["security"].as_array().expect("security array");
            let permission = operation["x-pizzora-permission"].as_str();

            match auth {
                "PUBLIC" => assert!(security.is_empty(), "public operation has security: {path}"),
                "BEARER" => assert_eq!(security, &[serde_json::json!({ "BearerAuth": [] })]),
                "WEBHOOK_SIGNATURE" => assert!(security.is_empty()),
                "WS_TICKET_OR_BEARER" => {
                    assert_eq!(security, &[serde_json::json!({ "BearerAuth": [] })])
                }
                other => panic!("unknown auth mode {other} for {method} {path}"),
            }

            let public_or_signed = matches!(auth, "PUBLIC" | "WEBHOOK_SIGNATURE");
            if public_or_signed {
                assert!(
                    permission.is_none(),
                    "unexpected RBAC permission on {method} {path}"
                );
            } else if path.starts_with("/api/v1/owner/") {
                assert!(permission.is_some_and(|value| value.starts_with("owner:")));
            } else if path.starts_with("/api/v1/kds/") {
                assert!(permission.is_some_and(|value| value.starts_with("kds:")));
            } else if auth == "BEARER" && path.starts_with("/api/v1/cart")
                || path.starts_with("/api/v1/pricing/quote")
            {
                assert_eq!(
                    permission,
                    Some("cart:manage"),
                    "cart permission mismatch on {path}"
                );
            } else if path == "/api/v1/checkout" {
                assert_eq!(permission, Some("checkout:create"));
            } else if path == "/api/v1/orders"
                || path == "/api/v1/orders/{id}"
                || path == "/api/v1/orders/{id}/cancel"
                || path == "/api/v1/orders/{id}/payment"
                || path == "/api/v1/orders/{id}/reorder"
            {
                assert!(permission.is_some_and(|value| value.starts_with("orders:")));
            } else if path.starts_with("/api/v1/orders/{id}/payments/")
                || path == "/api/v1/payments/razorpay/verify"
            {
                assert_eq!(permission, Some("payments:retry_own"));
            }
        }
    }
}

fn allows_optional_request(path: &str, method: &str) -> bool {
    matches!(
        (method, path),
        ("POST", "/api/v1/orders/{id}/cancel")
            | ("POST", "/api/v1/orders/{id}/payments/retry")
            | ("POST", "/api/v1/orders/{id}/payments/fail")
            | ("POST", "/api/v1/kds/orders/{id}/ack")
            | ("POST", "/api/v1/kds/orders/{id}/start-prep")
            | ("POST", "/api/v1/kds/orders/{id}/ready")
            | ("POST", "/api/v1/kds/orders/{id}/dispatch")
            | ("POST", "/api/v1/kds/orders/{id}/complete")
    )
}

fn requires_request(path: &str, method: &str) -> bool {
    let request_routes = [
        ("POST", "/api/v1/auth/register"),
        ("POST", "/api/v1/auth/verify-email"),
        ("POST", "/api/v1/auth/resend-verification"),
        ("POST", "/api/v1/auth/login"),
        ("POST", "/api/v1/auth/refresh"),
        ("POST", "/api/v1/auth/forgot-password"),
        ("POST", "/api/v1/auth/reset-password"),
        ("PATCH", "/api/v1/me"),
        ("POST", "/api/v1/me/addresses"),
        ("PATCH", "/api/v1/me/addresses/{id}"),
        ("POST", "/api/v1/owner/staff"),
        ("PATCH", "/api/v1/owner/staff/{userId}"),
        ("PUT", "/api/v1/cart"),
        ("POST", "/api/v1/cart/validate"),
        ("POST", "/api/v1/pricing/quote"),
        ("POST", "/api/v1/checkout"),
        ("POST", "/api/v1/orders/{id}/cancel"),
        ("POST", "/api/v1/orders/{id}/payments/retry"),
        ("POST", "/api/v1/orders/{id}/payments/fail"),
        ("POST", "/api/v1/payments/razorpay/verify"),
        ("POST", "/api/v1/webhooks/razorpay"),
        ("PUT", "/api/v1/notifications/preferences"),
        ("POST", "/api/v1/kds/orders/{id}/ack"),
        ("POST", "/api/v1/kds/orders/{id}/start-prep"),
        ("POST", "/api/v1/kds/orders/{id}/ready"),
        ("POST", "/api/v1/kds/orders/{id}/dispatch"),
        ("POST", "/api/v1/kds/orders/{id}/complete"),
        ("PATCH", "/api/v1/kds/orders/{id}/priority"),
        ("PUT", "/api/v1/owner/settings"),
        ("PATCH", "/api/v1/owner/orders/{id}/status"),
        ("POST", "/api/v1/owner/orders/{id}/refund"),
        ("POST", "/api/v1/owner/categories"),
        ("PATCH", "/api/v1/owner/categories/{id}"),
        ("POST", "/api/v1/owner/products"),
        ("PATCH", "/api/v1/owner/products/{id}"),
        ("POST", "/api/v1/owner/products/{id}/variants"),
        ("POST", "/api/v1/owner/products/{id}/images/presign"),
        ("POST", "/api/v1/owner/products/{id}/images/confirm"),
        ("PATCH", "/api/v1/owner/variants/{id}"),
        ("POST", "/api/v1/owner/crusts"),
        ("PATCH", "/api/v1/owner/crusts/{id}"),
        ("POST", "/api/v1/owner/toppings"),
        ("PATCH", "/api/v1/owner/toppings/{id}"),
        ("POST", "/api/v1/owner/coupons"),
        ("PATCH", "/api/v1/owner/coupons/{id}"),
        ("POST", "/api/v1/owner/delivery-zones"),
        ("PATCH", "/api/v1/owner/delivery-zones/{id}"),
        ("POST", "/api/v1/owner/slots"),
        ("PATCH", "/api/v1/owner/slots/{id}"),
        ("POST", "/api/v1/owner/inventory"),
        ("PATCH", "/api/v1/owner/inventory/{id}"),
        ("POST", "/api/v1/owner/inventory/adjust"),
        ("PUT", "/api/v1/owner/recipes"),
    ];
    request_routes.contains(&(method, path))
}

#[test]
fn m6ops_t01_p04_request_response_and_parameter_completeness() {
    let document = pizzora_api::openapi::build_openapi_document("/");
    let paths = document["paths"].as_object().expect("OpenAPI paths");
    let mut operation_count = 0usize;
    for (path, operations) in paths {
        let expected_parameters = extract_path_names(path);
        for (method, operation) in operations.as_object().expect("path operations object") {
            operation_count += 1;
            let summary = operation["summary"].as_str().expect("operation summary");
            assert!(!summary.trim().is_empty(), "empty summary: {method} {path}");
            let responses = operation["responses"]
                .as_object()
                .unwrap_or_else(|| panic!("missing responses: {method} {path}"));
            assert!(!responses.is_empty(), "no responses: {method} {path}");
            let success_count = responses
                .iter()
                .filter(|(status, _)| {
                    status.as_str() != "default"
                        && status
                            .as_str()
                            .chars()
                            .next()
                            .is_some_and(|c| c != '4' && c != '5')
                })
                .count();
            assert!(success_count > 0, "no success response: {method} {path}");

            for (status, response) in responses {
                let content = response["content"].as_object();
                if status.as_str() == "204" || status.as_str() == "101" {
                    assert!(
                        content.is_none(),
                        "unexpected body for {status} {method} {path}"
                    );
                } else {
                    assert!(
                        content.is_some_and(|content| !content.is_empty()),
                        "missing content: {status} {method} {path}"
                    );
                }
            }

            let has_request = operation.get("requestBody").is_some();
            let upper_method = method.to_ascii_uppercase();
            assert_eq!(
                has_request,
                requires_request(path, &upper_method),
                "request-body presence mismatch: {method} {path}"
            );
            if let Some(body) = operation.get("requestBody") {
                let upper_method = method.to_ascii_uppercase();
                assert_eq!(
                    body["required"],
                    serde_json::Value::Bool(!allows_optional_request(path, &upper_method)),
                    "request-body requiredness mismatch: {method} {path}"
                );
            }

            let parameters = operation["parameters"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            for name in &expected_parameters {
                assert!(
                    parameters.iter().any(|parameter| {
                        parameter["in"] == "path"
                            && parameter["name"] == serde_json::Value::String(name.clone())
                            && parameter["required"] == serde_json::Value::Bool(true)
                    }),
                    "missing path parameter {name}: {method} {path}"
                );
            }
        }
    }
    assert_eq!(operation_count, 103);
}

fn extract_path_names(path: &str) -> Vec<String> {
    path.split('/')
        .filter_map(|segment| {
            segment
                .strip_prefix('{')
                .and_then(|rest| rest.strip_suffix('}'))
        })
        .map(str::to_owned)
        .collect()
}

#[test]
fn m6ops_t01_p05_error_envelope_status_and_code_completeness() {
    let document = pizzora_api::openapi::build_openapi_document("/");
    let components = &document["components"]["schemas"];
    let envelope = &components["ApiErrorEnvelope"];
    assert_eq!(envelope["type"], "object");
    assert_eq!(
        envelope["properties"]["error"]["$ref"],
        "#/components/schemas/ApiErrorDetail"
    );
    assert_eq!(
        envelope["required"],
        serde_json::json!(["error", "correlation_id", "timestamp"])
    );
    let detail = &components["ApiErrorDetail"];
    assert_eq!(detail["properties"]["code"]["type"], "string");
    assert_eq!(detail["properties"]["message"]["type"], "string");

    let paths = document["paths"].as_object().expect("OpenAPI paths");
    for (path, operations) in paths {
        for (method, operation) in operations.as_object().expect("path operations object") {
            if path == "/api/v1/health/live"
                || path == "/api/v1/health/ready"
                || path == "/api/v1/openapi.json"
                || path == "/metrics"
            {
                continue;
            }
            let error_responses = operation["responses"]
                .as_object()
                .expect("responses object")
                .iter()
                .filter(|(status, _)| {
                    status.as_str().starts_with('4')
                        || (status.as_str().starts_with('5')
                            && !(status.as_str() == "503" && path == "/api/v1/health/ready"))
                })
                .count();
            assert!(error_responses > 0, "no documented errors: {method} {path}");
            for (status, response) in operation["responses"].as_object().expect("responses") {
                if !(status.as_str().starts_with('4')
                    || (status.as_str().starts_with('5')
                        && !(status.as_str() == "503" && path == "/api/v1/health/ready")))
                {
                    continue;
                }
                let codes = response["x-pizzora-error-codes"]
                    .as_array()
                    .unwrap_or_else(|| panic!("missing error codes: {status} {method} {path}"));
                assert!(
                    !codes.is_empty(),
                    "empty error codes: {status} {method} {path}"
                );
                let schema = &response["content"]["application/json"]["schema"];
                let referenced = schema["$ref"].as_str().expect("error response schema");
                assert!(referenced.starts_with("#/components/schemas/"));
                assert!(components
                    .get(referenced.rsplit('/').next().expect("schema name"))
                    .is_some());
            }
        }
    }
}

#[test]
fn m6ops_t01_p06_openapi_refs_and_3_1_document_shape() {
    let document = pizzora_api::openapi::build_openapi_document("/");
    assert_eq!(document["openapi"], "3.1.0");
    assert!(document["paths"].as_object().is_some());
    assert!(document["components"]["securitySchemes"]["BearerAuth"].is_object());
    assert!(document["x-pizzora-artifacts"].is_object());

    fn resolve(value: &Value, document: &Value) -> Result<(), String> {
        match value {
            Value::Object(map) => {
                if let Some(reference) = map.get("$ref").and_then(Value::as_str) {
                    let target = reference
                        .strip_prefix("#/")
                        .ok_or_else(|| format!("non-document reference {reference}"))?;
                    let mut current = document;
                    for part in target.split('/') {
                        current = current
                            .get(part)
                            .ok_or_else(|| format!("unresolved {reference}"))?;
                    }
                }
                for child in map.values() {
                    resolve(child, document)?;
                }
                Ok(())
            }
            Value::Array(values) => values.iter().try_for_each(|child| resolve(child, document)),
            _ => Ok(()),
        }
    }
    resolve(&document, &document).expect("all local references resolve");
}

#[test]
fn m6ops_t01_p07_websocket_lifecycle_contract() {
    let document = pizzora_api::openapi::build_openapi_document("/");
    let operation = &document["paths"]["/ws/v1/events"]["get"];
    let extension = &operation["x-pizzora-websocket"];
    assert_eq!(
        extension["contract"],
        "docs/M6_OPS_T01_WEBSOCKET_CONTRACT.md"
    );
    assert_eq!(extension["protocol"], "websocket");
    assert_eq!(extension["replay_page_limit"], 100);
    assert_eq!(extension["close_codes"]["POLICY"], 1008);
    assert_eq!(
        extension["server_to_client_frames"]["$ref"],
        "#/components/schemas/WsEventsFrame"
    );
    assert!(operation["responses"]["101"].is_object());
    assert!(operation["responses"]["401"].is_object());
    assert!(operation["responses"]["426"].is_object());

    for marker in [
        "GET /ws/v1/events",
        "x-pizzora-websocket",
        "WsEventsFrame",
        "ticket",
        "since_seq",
        "1008 POLICY",
        "fail-closed revalidation",
        "docs/M6_OPS_T01_WEBSOCKET_CONTRACT.md",
    ] {
        assert!(
            WEBSOCKET_CONTRACT.contains(marker),
            "WebSocket contract missing marker: {marker}"
        );
    }
    assert!(!WEBSOCKET_CONTRACT.contains("postgres://"));
    assert!(!WEBSOCKET_CONTRACT.contains("postgresql://"));
}

#[test]
fn m6ops_t01_p08_no_runtime_route_or_handler_drift() {
    let registrations = router_registrations(ROUTER_SOURCE);
    let methods = registrations.len();
    let paths: BTreeSet<_> = registrations
        .iter()
        .map(|route| route.key.path.clone())
        .collect();
    let route_calls = ROUTER_SOURCE.matches(".route(").count();
    assert_eq!(route_calls, 82);
    assert_eq!(paths.len(), 82);
    assert_eq!(methods, 103);
    let handled_paths: BTreeSet<_> = registrations
        .iter()
        .filter(|route| !route.handlers.is_empty())
        .map(|route| route.key.path.clone())
        .collect();
    assert_eq!(handled_paths.len(), 82);

    let document = pizzora_api::openapi::build_openapi_document("/");
    let operations = document["paths"]
        .as_object()
        .expect("OpenAPI paths")
        .values()
        .filter_map(Value::as_object)
        .map(serde_json::Map::len)
        .sum::<usize>();
    assert_eq!(operations, 103);
}
