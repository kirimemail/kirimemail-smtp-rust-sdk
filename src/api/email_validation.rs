//! Email validation endpoints.

use serde_json::json;

use crate::client::Client;
use crate::error::{Error, Result};
use crate::models::{EmailBatchValidated, EmailValidated};

/// The API accepts at most this many addresses per bulk request.
pub const MAX_BULK_EMAILS: usize = 100;

/// Email validation endpoints.
#[derive(Debug, Clone, Copy)]
pub struct EmailValidationApi<'a> {
    client: &'a Client,
}

impl<'a> EmailValidationApi<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Validate one address.
    pub async fn validate(&self, email: &str) -> Result<EmailValidated> {
        Self::require_email(email)?;
        self.client
            .post(&["api", "email", "validate"], json!({ "email": email }))
            .await
    }

    /// Validate one address with strict mode, which rejects more risky addresses.
    pub async fn validate_strict(&self, email: &str) -> Result<EmailValidated> {
        Self::require_email(email)?;
        self.client
            .post(
                &["api", "email", "validate", "strict"],
                json!({ "email": email }),
            )
            .await
    }

    /// Validate several addresses.
    pub async fn validate_bulk(&self, emails: &[String]) -> Result<EmailBatchValidated> {
        Self::require_batch(emails)?;
        self.client
            .post(
                &["api", "email", "validate", "bulk"],
                json!({ "emails": emails }),
            )
            .await
    }

    /// Validate several addresses with strict mode.
    pub async fn validate_bulk_strict(&self, emails: &[String]) -> Result<EmailBatchValidated> {
        Self::require_batch(emails)?;
        self.client
            .post(
                &["api", "email", "validate", "bulk", "strict"],
                json!({ "emails": emails }),
            )
            .await
    }

    fn require_email(email: &str) -> Result<()> {
        if email.trim().is_empty() {
            return Err(Error::Config("email must not be empty".to_owned()));
        }

        Ok(())
    }

    fn require_batch(emails: &[String]) -> Result<()> {
        if emails.is_empty() {
            return Err(Error::Config(
                "at least one email address is required".to_owned(),
            ));
        }
        if emails.len() > MAX_BULK_EMAILS {
            return Err(Error::Config(format!(
                "the API accepts at most {MAX_BULK_EMAILS} addresses per bulk request"
            )));
        }

        Ok(())
    }
}
