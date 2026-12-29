//! Endpoint groups.
//!
//! Every group is reached through the [`Client`](crate::Client), for example
//! `client.domains()`, and borrows the client for the duration of the call.

mod api_keys;
mod credentials;
mod domains;
mod email_validation;
mod logs;
mod messages;
mod suppressions;
mod user;
mod webhooks;

pub use api_keys::ApiKeysApi;
pub use credentials::CredentialsApi;
pub use domains::{
    AuthDomainSetupRequest, CreateDomain, DomainsApi, RsaKeyGenerateRequest, TrackingUpdate,
    TracklinkSetupRequest,
};
pub use email_validation::EmailValidationApi;
pub use logs::{LogFilter, LogsApi};
pub use messages::{Email, MessagesApi, TemplateEmail};
pub use suppressions::{
    SuppressionList, SuppressionRecipientType, SuppressionsApi, WhitelistEntry,
};
pub use user::{CreateUserApiToken, UserApi};
pub use webhooks::{WebhookEvent, WebhooksApi};
