//! Integration tests against a local mock server.
//!
//! These assert the wire contract: paths, methods, auth, bodies, and how
//! failures are surfaced. No network access is required.

use futures_util::StreamExt;
use kirimemail_smtp_sdk::api::{CreateDomain, CreateUserApiToken};
use kirimemail_smtp_sdk::{Client, Email, Error, LogFilter, ScopeUpdate};
use serde_json::json;
use wiremock::matchers::{
    body_json, body_string_contains, header_exists, method, path, query_param,
};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// A client pointed at the mock server, authenticating as a user.
fn client_for(server: &MockServer) -> Client {
    Client::builder()
        .base_url(server.uri())
        .credentials("me@example.com", "token-secret")
        .expect("valid credentials")
}

#[tokio::test]
async fn quota_is_requested_with_auth_and_decoded() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api/quota"))
        .and(header_exists("authorization"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "success": true,
            "data": {"current_quota": 42, "max_quota": 100, "usage_percentage": 42.0}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let quota = client_for(&server).user().get_quota().await.expect("quota");

    let data = quota.data.expect("a data payload");
    assert_eq!(data.current_quota, 42);
    assert_eq!(data.max_quota, 100);
}

#[tokio::test]
async fn creating_a_domain_sends_the_documented_body() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/api/domains"))
        .and(body_json(json!({
            "domain": "example.com",
            "dkim_key_length": 2048
        })))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "success": true,
            "message": "Domain created",
            "data": {"domain": "example.com"}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let created = client_for(&server)
        .domains()
        .create(CreateDomain::new("example.com", 2048))
        .await
        .expect("created domain");

    assert_eq!(
        created.data.map(|data| data.domain),
        Some("example.com".to_owned())
    );
}

#[tokio::test]
async fn generating_an_api_key_returns_the_secret_from_the_envelope() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/api/domains/example.com/api-key"))
        .and(body_json(json!({"scopes": ["logs:read"]})))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "success": true,
            "message": "API key generated successfully",
            "api_key": "key_a1b2",
            "api_secret": "s3cret",
            "api_scopes": ["logs:read"]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let created = client_for(&server)
        .api_keys()
        .create(
            "example.com",
            ScopeUpdate::Only(vec!["logs:read".to_owned()]),
        )
        .await
        .expect("generated key");

    assert_eq!(created.api_key.as_deref(), Some("key_a1b2"));
    assert_eq!(created.api_secret.as_deref(), Some("s3cret"));
    assert_eq!(created.api_scopes, Some(vec!["logs:read".to_owned()]));
}

#[tokio::test]
async fn creating_an_api_key_without_scopes_omits_the_field() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/api/domains/example.com/api-key"))
        .and(body_json(json!({})))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "success": true,
            "api_key": "key_a1b2",
            "api_secret": "s3cret"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let created = client_for(&server)
        .api_keys()
        .create("example.com", ScopeUpdate::Absent)
        .await
        .expect("generated key");

    assert!(created.api_scopes.is_none());
}

#[tokio::test]
async fn updating_token_scopes_can_clear_the_allowlist() {
    let server = MockServer::start().await;

    Mock::given(method("PUT"))
        .and(path("/api/user/api-tokens/7/scopes"))
        .and(body_json(json!({"scopes": ["logs:read"], "domains": null})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "success": true,
            "data": {"id": 7, "name": "CI", "scopes": ["logs:read"], "domains": null}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let updated = client_for(&server)
        .user()
        .update_api_token_scopes(
            7,
            ScopeUpdate::Only(vec!["logs:read".to_owned()]),
            ScopeUpdate::Unrestricted,
        )
        .await
        .expect("updated scopes");

    let token = updated.data.expect("token");
    assert!(token.allows_domain("anything.com"));
}

#[tokio::test]
async fn creating_a_token_sends_only_the_fields_that_were_set() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/api/user/api-tokens"))
        .and(body_json(json!({"name": "CI deploy key"})))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "success": true,
            "message": "API token created successfully",
            "token": "ut_abc123",
            "data": {"id": 7, "name": "CI deploy key"}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let created = client_for(&server)
        .user()
        .create_api_token(CreateUserApiToken::new("CI deploy key"))
        .await
        .expect("created token");

    assert_eq!(created.token.as_deref(), Some("ut_abc123"));
}

#[tokio::test]
async fn a_scope_update_without_values_is_rejected_before_the_request() {
    let server = MockServer::start().await;
    let client = client_for(&server);

    let error = client
        .user()
        .update_api_token_scopes(7, ScopeUpdate::Absent, ScopeUpdate::Absent)
        .await
        .expect_err("an empty update must fail");

    assert!(matches!(error, Error::Config(_)), "{error:?}");
}

#[tokio::test]
async fn a_missing_domain_surfaces_as_not_found() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api/domains/missing.com"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({
            "success": false,
            "message": "Domain not found"
        })))
        .mount(&server)
        .await;

    let error = client_for(&server)
        .domains()
        .get("missing.com")
        .await
        .expect_err("a 404 must fail");

    assert!(error.is_not_found(), "{error:?}");
    assert_eq!(error.status(), Some(404));
    assert_eq!(error.api_message(), Some("Domain not found"));
    assert!(!error.is_retryable(), "a 404 must not be retried");
}

#[tokio::test]
async fn a_temporary_dns_failure_is_recognisable() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/api/domains/example.com/verify-mandatory"))
        .respond_with(ResponseTemplate::new(503).set_body_json(json!({
            "success": false,
            "message": "DNS lookup temporarily failed"
        })))
        .mount(&server)
        .await;

    let error = client_for(&server)
        .domains()
        .verify_mandatory("example.com")
        .await
        .expect_err("a 503 must fail");

    assert!(error.is_temporary_dns_failure(), "{error:?}");
    assert!(error.is_retryable(), "a 503 may be retried");
}

#[tokio::test]
async fn rate_limits_are_retryable_and_validation_errors_are_not() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api/domains/limited.com"))
        .respond_with(ResponseTemplate::new(429))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api/domains/invalid.com"))
        .respond_with(ResponseTemplate::new(422).set_body_json(json!({
            "message": "The given data was invalid.",
            "errors": {"domain": ["The domain format is invalid."]}
        })))
        .mount(&server)
        .await;

    let client = client_for(&server);

    let limited = client
        .domains()
        .get("limited.com")
        .await
        .expect_err("429 must fail");
    assert!(limited.is_rate_limited());
    assert!(limited.is_retryable());

    let invalid = client
        .domains()
        .get("invalid.com")
        .await
        .expect_err("422 must fail");
    assert!(invalid.is_validation_error());
    assert!(!invalid.is_retryable());
    assert!(invalid.details().is_some(), "field errors are kept");
}

#[tokio::test]
async fn sending_an_email_uses_multipart_with_indexed_recipients() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/api/domains/example.com/message"))
        .and(body_string_contains("to[0]"))
        .and(body_string_contains("customer@example.org"))
        .and(header_exists("content-type"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "success": true,
            "message": "Message queued",
            "data": {"message_id": "msg-1"}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let email = Email::new(
        "noreply@example.com",
        vec!["customer@example.org".to_owned()],
        "Your order",
        "Thanks for your order.",
    );

    let receipt = client_for(&server)
        .messages()
        .send("example.com", &email)
        .await
        .expect("sent message");

    assert_eq!(
        receipt.data.and_then(|data| data.message_id),
        Some("msg-1".to_owned())
    );
}

#[tokio::test]
async fn an_email_without_text_is_rejected_locally() {
    let server = MockServer::start().await;

    let mut email = Email::new(
        "noreply@example.com",
        vec!["customer@example.org".to_owned()],
        "Your order",
        "Thanks",
    );
    email.text = "  ".to_owned();

    let error = client_for(&server)
        .messages()
        .send("example.com", &email)
        .await
        .expect_err("a missing text body must fail locally");

    assert!(matches!(error, Error::Config(_)), "{error:?}");
}

#[tokio::test]
async fn log_queries_send_only_the_filters_that_were_set() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api/domains/example.com/log"))
        .and(query_param("event_type", "delivered"))
        .and(query_param("limit", "10"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "success": true,
            "data": [{"id": "1", "event_type": "delivered"}],
            "count": 1,
            "pagination": {"total": 1, "per_page": 10, "current_page": 1, "last_page": 1}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let filter = LogFilter::new().event_type("delivered").limit(10);
    let logs = client_for(&server)
        .logs()
        .list("example.com", &filter)
        .await
        .expect("logs");

    assert_eq!(logs.data.len(), 1);
    assert_eq!(logs.data[0].event_type.as_deref(), Some("delivered"));
}

#[tokio::test]
async fn the_log_stream_decodes_server_sent_events() {
    let server = MockServer::start().await;

    let body = concat!(
        "event: delivered\n",
        "data: {\"id\":\"1\",\"event_type\":\"delivered\"}\n",
        "\n",
        ": keep-alive\n",
        "data: {\"id\":\"2\",\"event_type\":\"bounced\"}\n",
        "\n",
        "data: [DONE]\n",
        "\n"
    );

    Mock::given(method("GET"))
        .and(path("/api/domains/example.com/log/stream"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(body, "text/event-stream"))
        .mount(&server)
        .await;

    let stream = client_for(&server)
        .logs()
        .stream("example.com", &LogFilter::new())
        .await
        .expect("stream");

    let entries: Vec<_> = stream.map(|entry| entry.expect("entry")).collect().await;

    assert_eq!(entries.len(), 2, "the [DONE] sentinel ends the stream");
    assert_eq!(entries[0].event_type.as_deref(), Some("delivered"));
    assert_eq!(entries[1].event_type.as_deref(), Some("bounced"));
}

#[tokio::test]
async fn an_api_key_client_authenticates_as_the_domain() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api/domains"))
        .and(header_exists("authorization"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "success": true,
            "data": [{"domain": "example.com", "is_verified": true}]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .api_key("key_a1b2", "s3cret")
        .expect("valid api key");

    let domains = client.domains().list().await.expect("domains");

    assert_eq!(domains.data.len(), 1);
    assert!(domains.data[0].is_verified);
}

#[tokio::test]
async fn ed25519_status_reports_a_configured_keypair() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api/domains/example.com/ed25519"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "success": true,
            "data": {
                "configured": true,
                "selector": "trx_ke-ed25519",
                "record": "v=DKIM1; k=ed25519; p=abc"
            }
        })))
        .expect(1)
        .mount(&server)
        .await;

    let status = client_for(&server)
        .domains()
        .ed25519_status("example.com")
        .await
        .expect("ed25519 status");

    let data = status.data.expect("data");
    assert_eq!(data.configured, Some(true));
    assert_eq!(data.selector.as_deref(), Some("trx_ke-ed25519"));
    assert_eq!(data.record.as_deref(), Some("v=DKIM1; k=ed25519; p=abc"));
}

#[tokio::test]
async fn ed25519_status_leaves_an_unconfigured_domain_empty() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api/domains/example.com/ed25519"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "success": true,
            "data": {"configured": false, "selector": null, "record": null}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let status = client_for(&server)
        .domains()
        .ed25519_status("example.com")
        .await
        .expect("ed25519 status");

    let data = status.data.expect("data");
    assert_eq!(data.configured, Some(false));
    assert!(data.selector.is_none());
    assert!(data.record.is_none());
}

#[tokio::test]
async fn generating_ed25519_keys_returns_the_record_to_publish() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/api/domains/example.com/ed25519"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "success": true,
            "message": "ed25519 DKIM key ready.",
            "data": {"selector": "trx_ke-ed25519", "record": "v=DKIM1; k=ed25519; p=abc"}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let generated = client_for(&server)
        .domains()
        .generate_ed25519("example.com")
        .await
        .expect("generated keys");

    assert_eq!(
        generated.message.as_deref(),
        Some("ed25519 DKIM key ready.")
    );
    let data = generated.data.expect("data");
    assert_eq!(data.selector.as_deref(), Some("trx_ke-ed25519"));
    assert_eq!(data.record.as_deref(), Some("v=DKIM1; k=ed25519; p=abc"));
}

#[tokio::test]
async fn regenerating_the_rsa_dkim_key_posts_the_optional_length() {
    use kirimemail_smtp_sdk::api::RsaKeyGenerateRequest;

    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/api/domains/example.com/rsa/generate"))
        .and(body_json(json!({"dkim_key_length": 2048})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "success": true,
            "message": "DKIM key regenerated.",
            "data": {
                "domain": "example.com",
                "selector": "trx_ke",
                "dns_record": "v=DKIM1; k=rsa; p=abc",
                "key_length": 2048
            }
        })))
        .expect(1)
        .mount(&server)
        .await;

    let rotated = client_for(&server)
        .domains()
        .regenerate_dkim_key("example.com", RsaKeyGenerateRequest::new().dkim_key_length(2048))
        .await
        .expect("rotated key");

    let data = rotated.data.expect("data");
    assert_eq!(data.selector.as_deref(), Some("trx_ke"));
    assert_eq!(data.key_length, Some(2048));
}

#[tokio::test]
async fn regenerating_the_verification_code_posts_to_the_domain_path() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/api/domains/example.com/verification-code/generate"))
        .and(body_json(json!({})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "success": true,
            "message": "Verification code regenerated.",
            "data": {"domain": "example.com", "verification_code": "ke-new"}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let rotated = client_for(&server)
        .domains()
        .regenerate_verification_code("example.com")
        .await
        .expect("rotated code");

    let data = rotated.data.expect("data");
    assert_eq!(data.verification_code.as_deref(), Some("ke-new"));
}

#[tokio::test]
async fn quota_decodes_allowance_windows() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api/quota"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "success": true,
            "data": {
                "current_quota": 850,
                "max_quota": 1000,
                "usage_percentage": 15.0,
                "billing_mode": "allowance",
                "configured": true,
                "hourly": {"limit": 100, "used": 10, "remaining": null, "reset_at": "2026-01-01T00:00:00Z"},
                "daily": {"limit": 1000, "used": 100, "remaining": 900, "reset_at": "2026-01-02T00:00:00Z"}
            }
        })))
        .expect(1)
        .mount(&server)
        .await;

    let quota = client_for(&server).user().get_quota().await.expect("quota");
    let data = quota.data.expect("data");
    assert_eq!(data.billing_mode.as_deref(), Some("allowance"));
    assert_eq!(data.configured, Some(true));
    assert_eq!(data.hourly.and_then(|w| w.remaining), None);
    assert_eq!(data.daily.and_then(|w| w.remaining), Some(900));
}
