//! Manage a domain API key and a user API token.
//!
//! ```bash
//! KIRIM_EMAIL=you@example.com KIRIM_TOKEN=your-api-token KIRIM_DOMAIN=example.com \
//!   cargo run --example api_keys
//! ```

use std::env;

use kirimemail_smtp_sdk::{Client, CreateUserApiToken, ScopeUpdate};

#[tokio::main]
async fn main() -> kirimemail_smtp_sdk::Result<()> {
    let Ok(email_address) = env::var("KIRIM_EMAIL") else {
        eprintln!("set KIRIM_EMAIL, KIRIM_TOKEN, and KIRIM_DOMAIN to run this example");
        return Ok(());
    };
    let token = env::var("KIRIM_TOKEN").unwrap_or_default();
    let domain = env::var("KIRIM_DOMAIN").unwrap_or_else(|_| "example.com".to_owned());

    let client = Client::new(email_address, token);

    // --- domain API key -----------------------------------------------------
    let status = client.api_keys().get(&domain).await?;
    match status.data {
        Some(key) if key.has_key => {
            println!(
                "existing key {:?}, full access: {}",
                key.api_key_prefix,
                key.full_access()
            );
        }
        _ => println!("no key configured for {domain}"),
    }

    let created = client
        .api_keys()
        .create(
            &domain,
            ScopeUpdate::Only(vec!["messages:write".to_owned(), "logs:read".to_owned()]),
        )
        .await?;
    println!(
        "store this now, it cannot be read again: {:?}",
        created.api_secret
    );

    client
        .api_keys()
        .update_scopes(&domain, ScopeUpdate::Only(vec!["logs:read".to_owned()]))
        .await?;
    println!("scopes narrowed to logs:read");

    // --- user API token -----------------------------------------------------
    let created = client
        .user()
        .create_api_token(
            CreateUserApiToken::new("example run")
                .scopes(ScopeUpdate::Only(vec!["logs:read".to_owned()]))
                .domains(ScopeUpdate::Only(vec![domain.clone()]))
                .expires_at("2027-01-01T00:00:00Z"),
        )
        .await?;
    println!(
        "store this now, it cannot be read again: {:?}",
        created.token
    );

    let token_id = created.data.map(|token| token.id).unwrap_or_default();

    // Leave the domain allowlist untouched while replacing the scopes.
    client
        .user()
        .update_api_token_scopes(
            token_id,
            ScopeUpdate::Only(vec!["messages:write".to_owned()]),
            ScopeUpdate::Absent,
        )
        .await?;

    // Rotate the secret and print the new one.
    let rotated = client.user().regenerate_api_token(token_id).await?;
    println!("new secret: {:?}", rotated.token);

    // Clean up so a repeated run does not accumulate credentials.
    client.user().revoke_api_token(token_id).await?;
    client.api_keys().revoke(&domain).await?;
    println!("revoked the token and the domain key");

    Ok(())
}
