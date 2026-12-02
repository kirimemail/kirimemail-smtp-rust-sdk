//! Send a transactional email.
//!
//! ```bash
//! KIRIM_EMAIL=you@example.com KIRIM_TOKEN=your-api-token KIRIM_DOMAIN=example.com \
//!   cargo run --example basic
//! ```

use std::env;

use kirimemail_smtp_sdk::{Client, Email};

#[tokio::main]
async fn main() -> kirimemail_smtp_sdk::Result<()> {
    let Ok(email_address) = env::var("KIRIM_EMAIL") else {
        eprintln!("set KIRIM_EMAIL, KIRIM_TOKEN, and KIRIM_DOMAIN to send a message");
        return Ok(());
    };
    let token = env::var("KIRIM_TOKEN").unwrap_or_default();
    let domain = env::var("KIRIM_DOMAIN").unwrap_or_else(|_| "example.com".to_owned());

    let client = Client::new(email_address, token);

    let quota = client.user().get_quota().await?;
    if let Some(quota) = quota.data {
        println!(
            "quota: {} of {} used ({:.1}%)",
            quota.current_quota, quota.max_quota, quota.usage_percentage
        );
    }

    let message = Email::new(
        format!("noreply@{domain}"),
        vec!["customer@example.org".to_owned()],
        "Your order is on its way",
        "Thanks for your order. It ships today.",
    )
    .html("<h1>Thanks for your order</h1><p>It ships today.</p>")
    .from_name("Example Shop");

    let receipt = client.messages().send(&domain, &message).await?;

    println!(
        "queued message: {}",
        receipt
            .data
            .and_then(|data| data.message_id)
            .unwrap_or_else(|| "(no id returned)".to_owned())
    );

    Ok(())
}
