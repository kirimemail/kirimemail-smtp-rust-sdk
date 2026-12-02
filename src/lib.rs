//! An async Rust client for the Kirim.Email SMTP API.
//!
//! The crate wraps the REST API in typed calls over [`reqwest`], so every
//! endpoint returns a model instead of raw JSON.
//!
//! # Quick start
//!
//! ```no_run
//! use kirimemail_smtp_sdk::{Client, Email};
//!
//! # async fn run() -> kirimemail_smtp_sdk::Result<()> {
//! let client = Client::new("you@example.com", "your-api-token");
//!
//! let email = Email::new(
//!     "noreply@example.com",
//!     vec!["customer@example.org".to_owned()],
//!     "Your order",
//!     "Thanks for your order.",
//! )
//! .html("<p>Thanks for your order.</p>");
//!
//! client.messages().send("example.com", &email).await?;
//! # Ok(())
//! # }
//! ```
//!
//! # Credentials
//!
//! Two kinds of credentials work, and both use HTTP Basic auth:
//!
//! - [`Client::new`] authenticates as the account, with the account email and an
//!   API token.
//! - [`Client::with_api_key`] authenticates as a domain, with a domain API key
//!   and its secret.
//!
//! Secrets are never rendered by `Debug`, so logging a client is safe.
//!
//! # Scopes
//!
//! API keys and user tokens carry permission scopes. The three cases are
//! distinct and [`ScopeUpdate`] models them explicitly:
//!
//! | Update | Meaning |
//! | --- | --- |
//! | [`ScopeUpdate::Absent`] | leave the current value alone |
//! | [`ScopeUpdate::Unrestricted`] | send `null`, granting everything |
//! | [`ScopeUpdate::Only`] | replace the value with this list |
//!
//! An empty list is meaningful: the credential authenticates, but every
//! scope-guarded endpoint answers `403`.
//!
//! # Errors
//!
//! Every call returns [`Result<T>`], and [`Error`] separates transport failures
//! from API rejections. [`Error::status`] exposes the HTTP status, and helpers
//! such as [`Error::is_temporary_dns_failure`] and [`Error::is_retryable`] make
//! retry decisions readable.
//!
//! # Real-time logs
//!
//! [`LogsApi::stream`](api::LogsApi::stream) returns a [`futures_util::Stream`]
//! of [`LogEntry`] values, so log following needs no polling:
//!
//! ```no_run
//! # async fn run() -> kirimemail_smtp_sdk::Result<()> {
//! use futures_util::StreamExt;
//! use kirimemail_smtp_sdk::{Client, LogFilter};
//!
//! let client = Client::new("you@example.com", "your-api-token");
//! let mut stream = client.logs().stream("example.com", &LogFilter::new()).await?;
//!
//! while let Some(entry) = stream.next().await {
//!     let entry = entry?;
//!     println!("{:?}", entry.event_type);
//! }
//! # Ok(())
//! # }
//! ```

#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![warn(clippy::pedantic)]
#![allow(
    clippy::missing_errors_doc,
    clippy::must_use_candidate,
    clippy::module_name_repetitions,
    clippy::doc_markdown
)]

pub mod api;
pub mod client;
pub mod error;
pub mod models;

pub use client::{Client, ClientBuilder, Query, DEFAULT_BASE_URL, DEFAULT_TIMEOUT};
pub use error::{Error, Result};
pub use models::{
    ApiResponse, Attachment, Domain, DomainApiKey, EmailValidationBatchResult,
    EmailValidationResult, LogEntry, Pagination, Quota, ScopeUpdate, Suppression, UserApiToken,
    Webhook,
};

pub use api::{
    ApiKeysApi, AuthDomainSetupRequest, CreateDomain, CreateUserApiToken, CredentialsApi,
    DomainsApi, Email, EmailValidationApi, LogFilter, LogsApi, MessagesApi, SuppressionList,
    SuppressionRecipientType, SuppressionsApi, TemplateEmail, TrackingUpdate,
    TracklinkSetupRequest, UserApi, WebhookEvent, WebhooksApi, WhitelistEntry,
};
