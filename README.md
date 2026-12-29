# Kirim.Email SMTP SDK for Rust

[![Crates.io](https://img.shields.io/crates/v/kirimemail-smtp-sdk.svg)](https://crates.io/crates/kirimemail-smtp-sdk)
[![docs.rs](https://img.shields.io/docsrs/kirimemail-smtp-sdk)](https://docs.rs/kirimemail-smtp-sdk)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

An async Rust client for the [Kirim.Email](https://kirim.email) SMTP API. It
covers all 50 documented endpoints: transactional email, domains, credentials,
logs (including the real-time stream), suppressions, email validation, webhooks,
quota, domain API keys, and user API tokens.

Built on [`reqwest`](https://crates.io/crates/reqwest) with `rustls`, so no
system TLS libraries are needed, and it works with any async runtime.

## Installation

```toml
[dependencies]
kirimemail-smtp-sdk = "0.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

## Quick start

```rust,no_run
use kirimemail_smtp_sdk::{Client, Email};

#[tokio::main]
async fn main() -> kirimemail_smtp_sdk::Result<()> {
    let client = Client::new("you@example.com", "your-api-token");

    let email = Email::new(
        "noreply@example.com",
        vec!["customer@example.org".to_owned()],
        "Your order",
        "Thanks for your order.",
    )
    .html("<p>Thanks for your order.</p>");

    let receipt = client.messages().send("example.com", &email).await?;
    println!("queued: {:?}", receipt.data.and_then(|data| data.message_id));

    Ok(())
}
```

## Authentication

Both credential kinds use HTTP Basic auth:

```rust,no_run
# use kirimemail_smtp_sdk::Client;
// The account, with an email address and an API token.
let client = Client::new("you@example.com", "your-api-token");

// A domain, with a domain API key and its secret.
let client = Client::with_api_key("key_a1b2", "your-api-secret");
```

Secrets are never rendered by `Debug`, so logging a client is safe:

```rust,no_run
# use kirimemail_smtp_sdk::Client;
let client = Client::with_api_key("key_a1b2", "super-secret");
println!("{client:?}"); // ApiKey { .. }
```

### Custom base URL and timeouts

```rust,no_run
# use std::time::Duration;
# use kirimemail_smtp_sdk::Client;
# fn main() -> kirimemail_smtp_sdk::Result<()> {
let client = Client::builder()
    .base_url("https://smtp-app.kirim.email")
    .timeout(Duration::from_secs(30))
    .credentials("you@example.com", "your-api-token")?;
# Ok(())
# }
```

## Endpoint coverage

Every module hangs off the client, so the API surface stays discoverable:

| Call | Endpoints |
| --- | --- |
| `client.messages()` | `POST /api/domains/{domain}/message`, `.../message/template` |
| `client.domains()` | list, create, get, update, delete, `setup-auth-domain`, `verify-auth-domain`, `verify-mandatory`, `setup-tracklink`, `verify-tracklink`, `ed25519`, `rsa/generate`, `verification-code/generate`, `auth-domain`, `tracklink` |
| `client.credentials()` | list, create, get, delete, `reset-password` |
| `client.logs()` | `log`, `log/{message_guid}`, `log/stream` |
| `client.suppressions()` | `suppressions`, `unsubscribes`, `bounces`, `whitelist` |
| `client.email_validation()` | `validate`, `validate/strict`, `validate/bulk`, `validate/bulk/strict` |
| `client.webhooks()` | list, create, get, update, delete, `test` |
| `client.user()` | `quota`, `api-tokens`, `api-tokens/{id}/scopes`, `api-tokens/{id}/regenerate`, `api-tokens/{id}` |
| `client.api_keys()` | `api-key`, `api-key/scopes` |

## Domains and DNS verification

```rust,no_run
# use kirimemail_smtp_sdk::{Client, CreateDomain};
# async fn run() -> kirimemail_smtp_sdk::Result<()> {
# let client = Client::new("you@example.com", "your-api-token");
client.domains().create(CreateDomain::new("example.com", 2048)).await?;

// Verification needs ownership, DKIM and SPF. MX is optional and does not fail the check.
let verification = client.domains().verify_mandatory("example.com").await?;
println!("verified: {}", verification.is_verified());

// A DNS lookup that fails temporarily answers 503, so retry with backoff.
# Ok(())
# }
```

### ed25519 DKIM

The ed25519 keypair is smaller than RSA and returns the TXT record to publish
instead of deriving it.

```rust,no_run
# use kirimemail_smtp_sdk::api::RsaKeyGenerateRequest;
# use kirimemail_smtp_sdk::Client;
# async fn run() -> kirimemail_smtp_sdk::Result<()> {
# let client = Client::new("you@example.com", "your-api-token");
let status = client.domains().ed25519_status("example.com").await?;

if !status.data.as_ref().and_then(|d| d.configured).unwrap_or(false) {
    let keys = client.domains().generate_ed25519("example.com").await?;
    if let Some(keys) = keys.data {
        // Publish `keys.record` as a TXT record at
        // `<selector>._domainkey.example.com`, then verify.
        println!("selector: {:?}", keys.selector);
    }
}

// Rotate the primary RSA DKIM key (optional key length).
let rotated = client
    .domains()
    .regenerate_dkim_key("example.com", RsaKeyGenerateRequest::new().dkim_key_length(2048))
    .await?;

// Rotate the ownership verification code.
let code = client
    .domains()
    .regenerate_verification_code("example.com")
    .await?;
# Ok(())
# }
```

## Attachments

```rust,no_run
# use kirimemail_smtp_sdk::{Attachment, Email};
# fn build() -> kirimemail_smtp_sdk::Result<Email> {
let invoice = Attachment::from_path("invoice.pdf")?;
// or: Attachment::new("invoice.pdf", bytes).with_content_type("application/pdf")

let email = Email::new(
    "billing@example.com",
    vec!["customer@example.org".to_owned()],
    "Your invoice",
    "The invoice is attached.",
)
.attach(invoice);
# Ok(email)
# }
```

The SDK rejects more than 10 attachments or 25 MB of attachment data before the
request is made, because the API rejects them too.

## Templates

```rust,no_run
# use kirimemail_smtp_sdk::{Client, TemplateEmail};
# async fn run() -> kirimemail_smtp_sdk::Result<()> {
# let client = Client::new("you@example.com", "your-api-token");
let email = TemplateEmail::new("550e8400-e29b-41d4-a716-446655440000", vec!["customer@example.org".to_owned()])
    .variables(serde_json::json!({"name": "Ada", "product": "Widget"}));

client.messages().send_template("example.com", &email).await?;
# Ok(())
# }
```

## Logs and real-time streaming

```rust,no_run
# use kirimemail_smtp_sdk::{Client, LogFilter};
# async fn run() -> kirimemail_smtp_sdk::Result<()> {
# let client = Client::new("you@example.com", "your-api-token");
// Filtered history
let logs = client
    .logs()
    .list("example.com", &LogFilter::new().event_type("delivered").limit(50))
    .await?;
println!("{} entries", logs.data.len());

// Follow the stream; dropping it closes the connection.
use futures_util::StreamExt;
let mut stream = client.logs().stream("example.com", &LogFilter::new()).await?;
while let Some(entry) = stream.next().await {
    let entry = entry?;
    println!("{:?} {:?}", entry.event_type, entry.recipient);
}
# Ok(())
# }
```

## Domain API keys

A domain key authenticates as one domain. Its secret is returned **once**, when
the key is generated.

```rust,no_run
# use kirimemail_smtp_sdk::{Client, ScopeUpdate};
# async fn run() -> kirimemail_smtp_sdk::Result<()> {
# let client = Client::new("you@example.com", "your-api-token");
let created = client
    .api_keys()
    .create("example.com", ScopeUpdate::Only(vec!["messages:write".to_owned(), "logs:read".to_owned()]))
    .await?;
println!("store this now: {:?}", created.api_secret);

// Read back the status; the secret is never included.
let status = client.api_keys().get("example.com").await?;
if let Some(key) = status.data {
    println!("prefix {:?}, can read logs: {}", key.api_key_prefix, key.has_scope("logs:read"));
}

// Replace the scopes, then revoke the key.
client.api_keys().update_scopes("example.com", ScopeUpdate::Only(vec!["logs:read".to_owned()])).await?;
client.api_keys().revoke("example.com").await?;
# Ok(())
# }
```

## User API tokens

Additional credentials for the account, with their own scopes, an optional domain
allowlist, and an optional expiry.

```rust,no_run
# use kirimemail_smtp_sdk::{Client, CreateUserApiToken, ScopeUpdate};
# async fn run() -> kirimemail_smtp_sdk::Result<()> {
# let client = Client::new("you@example.com", "your-api-token");
let created = client
    .user()
    .create_api_token(
        CreateUserApiToken::new("CI deploy key")
            .scopes(ScopeUpdate::Only(vec!["logs:read".to_owned()]))
            .domains(ScopeUpdate::Only(vec!["example.com".to_owned()]))
            .expires_at("2027-01-01T00:00:00Z"),
    )
    .await?;
println!("store this now: {:?}", created.token);

let id = created.data.map(|token| token.id).unwrap_or_default();

// Change scopes only: `domains` is left alone.
client
    .user()
    .update_api_token_scopes(id, ScopeUpdate::Only(vec!["messages:write".to_owned()]), ScopeUpdate::Absent)
    .await?;

// Rotate the secret, keeping the name, scopes, domains, and expiry.
client.user().regenerate_api_token(id).await?;

// Revoke it. The record stays for auditing.
client.user().revoke_api_token(id).await?;
# Ok(())
# }
```

### Scope semantics

Scopes are a tri-state, and the type system enforces it:

| `ScopeUpdate` | Sent | Meaning |
| --- | --- | --- |
| `Absent` | field omitted | leave the current value unchanged |
| `Unrestricted` | `null` | grant every scope (the legacy default) |
| `Only(vec![])` | `[]` | authenticate, but deny every scoped endpoint |
| `Only(vec!["logs:read"])` | `["logs:read"]` | allow exactly these |

`update_api_token_scopes` returns `Error::Config` when both fields are `Absent`,
so an accidental no-op cannot happen.

## Error handling

```rust,no_run
# use kirimemail_smtp_sdk::{Client, Error};
# async fn run() -> kirimemail_smtp_sdk::Result<()> {
# let client = Client::new("you@example.com", "your-api-token");
match client.domains().get("example.com").await {
    Ok(response) => println!("{:?}", response.data.map(|domain| domain.domain)),
    Err(error) if error.is_not_found() => println!("no such domain"),
    Err(error) if error.is_rate_limited() => println!("slow down"),
    Err(error) if error.is_temporary_dns_failure() => println!("DNS lookup failed, retry later"),
    Err(error) if error.is_retryable() => println!("retry: {error}"),
    Err(error) => return Err(error),
}
# Ok(())
# }
```

`Error` distinguishes transport failures, decode failures, configuration
mistakes, and API rejections. For the last one, `status()`, `api_message()`,
`details()`, and `body()` expose the response, and the helpers `is_unauthorized`,
`is_forbidden`, `is_not_found`, `is_conflict`, `is_validation_error`,
`is_rate_limited`, `is_server_error`, `is_temporary_dns_failure`, and
`is_retryable` cover the cases that need different handling.

## Models

Every response model tolerates missing fields, so an API addition never breaks a
working call. `ApiResponse<T>` keeps unmodelled fields in `extra`, which makes
new response fields readable before the SDK models them:

```rust,no_run
# use kirimemail_smtp_sdk::{ApiResponse, Client};
# async fn run() -> kirimemail_smtp_sdk::Result<()> {
# let client = Client::new("you@example.com", "your-api-token");
let response: ApiResponse<serde_json::Value> = client.get(&["api", "quota"]).await?;
println!("{:?}", response.extra("unknown_field"));
# Ok(())
# }
```

## Examples

```bash
cargo run --example basic      # send an email
cargo run --example api_keys   # manage domain keys and user tokens
```

Both read `KIRIM_EMAIL`, `KIRIM_TOKEN`, and optionally `KIRIM_DOMAIN` from the
environment, and exit without sending anything when they are unset.

## Development

```bash
cargo test                          # unit, integration, and doctests
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

The integration tests run against a local mock server, so they need no
credentials and no network access.

## Requirements

- Rust 1.75 or newer
- Any Tokio-compatible async runtime for the caller's own executor

## License

MIT. See [LICENSE](LICENSE).
