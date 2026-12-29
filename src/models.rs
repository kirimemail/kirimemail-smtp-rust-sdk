//! Response and request models.
//!
//! Every struct is `#[serde(default)]`-tolerant: the API omits fields freely,
//! and a missing field must never turn a successful call into a decoding error.
//! Optional fields therefore use `Option<T>` and lists use `Vec<T>`.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// A map of unknown fields, used to keep forward compatibility.
pub type Metadata = Map<String, Value>;

/// The envelope every endpoint wraps its payload in.
#[derive(Debug, Clone, Deserialize)]
pub struct ApiResponse<T> {
    /// Whether the call succeeded, when the API reports it.
    #[serde(default)]
    pub success: Option<bool>,
    /// A human readable message, when the API reports one.
    #[serde(default)]
    pub message: Option<String>,
    /// The endpoint payload.
    #[serde(default)]
    pub data: Option<T>,
    /// Fields this SDK version does not model yet.
    #[serde(flatten)]
    pub extra: Metadata,
}

impl<T> ApiResponse<T> {
    /// The payload, or `None` when the endpoint returned no data.
    pub fn data(&self) -> Option<&T> {
        self.data.as_ref()
    }

    /// Consume the envelope and return the payload.
    pub fn into_data(self) -> Option<T> {
        self.data
    }

    /// Read an unmodelled top-level field, such as `api_secret`.
    pub fn extra(&self, key: &str) -> Option<&Value> {
        self.extra.get(key)
    }
}

/// Offset/limit pagination used by list endpoints.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Pagination {
    /// Total number of records across all pages.
    pub total: i64,
    /// Current page number.
    pub page: i64,
    /// Page size.
    pub limit: i64,
    /// Record offset.
    pub offset: i64,
}

/// Page metadata used by the log endpoints.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct PageMeta {
    /// Total number of records.
    pub total: i64,
    /// Records per page.
    pub per_page: i64,
    /// Current page number.
    pub current_page: i64,
    /// Last page number.
    pub last_page: i64,
}

// ---------------------------------------------------------------------------
// Domains
// ---------------------------------------------------------------------------

/// A sending domain.
#[allow(clippy::struct_excessive_bools)] // mirrors the API payload
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Domain {
    /// Numeric identifier.
    pub id: i64,
    /// The domain name.
    pub domain: String,
    /// The tracking (click/open) domain.
    pub tracklink_domain: Option<String>,
    /// Whether the tracking domain has been verified.
    pub tracklink_domain_is_verified: bool,
    /// Whether the authentication (bounce) domain has been verified.
    pub auth_domain_is_verified: bool,
    /// DKIM selector.
    pub dns_selector: Option<String>,
    /// The domain ownership TXT token; publish it at `_kirimemail.<domain>`.
    pub verification_code: Option<String>,
    /// The DKIM DNS record value.
    pub dns_record: Option<String>,
    /// The ed25519 DKIM selector when configured.
    pub dns_selector_ed25519: Option<String>,
    /// The ed25519 DKIM TXT record when configured.
    pub dns_record_ed25519: Option<String>,
    /// The SPF DNS record value.
    pub spf_record: Option<String>,
    /// Whether click tracking is enabled.
    pub click_track: bool,
    /// Whether open tracking is enabled.
    pub open_track: bool,
    /// Whether unsubscribe tracking is enabled.
    pub unsub_track: bool,
    /// Whether the domain passed verification.
    pub is_verified: bool,
    /// Whether the domain is active.
    pub status: bool,
    /// Unix timestamp of creation.
    pub created_at: i64,
    /// Unix timestamp of the last change.
    pub modified_at: i64,
}

/// The `GET /api/domains` payload.
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
#[derive(Default)]
pub struct DomainsList {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// The domains.
    pub data: Vec<Domain>,
    /// Pagination details.
    pub pagination: Option<Pagination>,
}

/// The identifier of a domain that was just created.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct CreatedDomain {
    /// The domain name.
    pub domain: String,
    /// The domain ownership TXT token; publish it at `_kirimemail.<domain>`.
    pub verification_code: Option<String>,
}

/// The `POST /api/domains` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct DomainCreated {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// A human readable message.
    pub message: Option<String>,
    /// The created domain.
    pub data: Option<CreatedDomain>,
}

/// Tracking switches that can be toggled on a domain.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct TrackingSettings {
    /// Whether click tracking is enabled.
    pub click_track: Option<bool>,
    /// Whether open tracking is enabled.
    pub open_track: Option<bool>,
    /// Whether unsubscribe tracking is enabled.
    pub unsub_track: Option<bool>,
}

/// The `PUT /api/domains/{domain}` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct DomainTrackingUpdated {
    /// The tracking switches after the update.
    pub data: Option<TrackingSettings>,
}

/// The authentication domain that is configured for a sending domain.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct AuthDomain {
    /// The authentication domain name.
    pub auth_domain: String,
}

/// The `POST /api/domains/{domain}/setup-auth-domain` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct AuthDomainSetup {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// A human readable message.
    pub message: Option<String>,
    /// The configured authentication domain.
    pub data: Option<AuthDomain>,
}

/// The DNS records that make up mandatory domain verification.
///
/// MX validation is optional, so a missing MX record does not fail verification.
#[allow(clippy::struct_excessive_bools)] // one flag per DNS record, matching the API
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct DNSRecords {
    /// DKIM record found.
    pub dkim: bool,
    /// SPF record found.
    pub spf: bool,
    /// Ownership TXT record at `_kirimemail.<domain>` found.
    pub ownership: bool,
    /// MX record found (optional).
    pub mx: bool,
    /// A record found.
    pub a: bool,
    /// DMARC record found.
    pub dmarc: bool,
}

/// The `POST /api/domains/{domain}/verify-mandatory` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct DNSVerification {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// A human readable message.
    pub message: Option<String>,
    /// Which records were found.
    pub records: DNSRecords,
}

impl DNSVerification {
    /// True when ownership, DKIM and SPF are all in place.
    pub fn is_verified(&self) -> bool {
        self.records.ownership && self.records.dkim && self.records.spf
    }
}

/// The records verified for an authentication domain.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct AuthRecords {
    /// The DKIM record of the authentication domain was found.
    pub auth_dkim: bool,
    /// The SPF record of the authentication domain was found.
    pub auth_spf: bool,
    /// The MX record of the authentication domain was found (optional).
    pub auth_mx: bool,
}

/// The `POST /api/domains/{domain}/verify-auth-domain` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct AuthDomainVerification {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// A human readable message.
    pub message: Option<String>,
    /// Which records were found.
    pub records: AuthRecords,
}

/// The tracking domain configured for a sending domain.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct TracklinkDomain {
    /// The tracking domain name.
    pub tracking_domain: String,
}

/// The `POST /api/domains/{domain}/setup-tracklink` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct TracklinkSetup {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// A human readable message.
    pub message: Option<String>,
    /// The configured tracking domain.
    pub data: Option<TracklinkDomain>,
}

/// The records verified for a tracking domain.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct TracklinkRecords {
    /// The CNAME record was found.
    pub cname: bool,
    /// The tracking domain the records belong to.
    pub tracking_domain: String,
}

/// The `POST /api/domains/{domain}/verify-tracklink` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct TracklinkVerification {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// A human readable message.
    pub message: Option<String>,
    /// Which records were found.
    pub records: TracklinkRecords,
}

/// The ed25519 keypair published for a sending domain.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Ed25519Keys {
    /// The DNS selector the record is published under.
    pub selector: Option<String>,
    /// The full TXT record value to publish.
    pub record: Option<String>,
}

/// The ed25519 DKIM configuration of a sending domain.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Ed25519Config {
    /// Whether a keypair is configured for the domain.
    pub configured: Option<bool>,
    /// The DNS selector, absent when no keypair exists.
    pub selector: Option<String>,
    /// The TXT record to publish, absent when no keypair exists.
    pub record: Option<String>,
}

/// The `GET /api/domains/{domain}/ed25519` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Ed25519Status {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// The keypair status.
    pub data: Option<Ed25519Config>,
}

/// The `POST /api/domains/{domain}/ed25519` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Ed25519Generate {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// A human readable message.
    pub message: Option<String>,
    /// The keypair to publish.
    pub data: Option<Ed25519Keys>,
}

/// The rotated primary RSA DKIM key.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct RsaKey {
    /// The domain the key belongs to.
    pub domain: Option<String>,
    /// The selector the record is published under.
    pub selector: Option<String>,
    /// The full DNS TXT record value to publish.
    pub dns_record: Option<String>,
    /// The key size in bits.
    pub key_length: Option<u32>,
}

/// The `POST /api/domains/{domain}/rsa/generate` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct RsaKeyGenerated {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// A human readable message.
    pub message: Option<String>,
    /// The rotated key.
    pub data: Option<RsaKey>,
}

/// The rotated ownership verification code.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct VerificationCode {
    /// The domain the token belongs to.
    pub domain: Option<String>,
    /// The new ownership TXT token.
    pub verification_code: Option<String>,
}

/// The `POST /api/domains/{domain}/verification-code/generate` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct VerificationCodeGenerated {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// A human readable message.
    pub message: Option<String>,
    /// The rotated token.
    pub data: Option<VerificationCode>,
}

// ---------------------------------------------------------------------------
// Credentials
// ---------------------------------------------------------------------------

/// An SMTP credential belonging to a domain.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Credential {
    /// Numeric identifier.
    pub id: i64,
    /// The credential GUID.
    pub user_smtp_guid: String,
    /// The SMTP username.
    pub username: String,
    /// Unix timestamp of creation.
    pub created_at: i64,
    /// Unix timestamp of the last change.
    pub modified_at: i64,
}

/// A credential together with its one-time password.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct CredentialWithPassword {
    /// The credential metadata.
    pub credential: Option<Credential>,
    /// The generated password. Only returned at creation and reset time.
    pub password: Option<String>,
    /// The generated password, on a reset response.
    pub new_password: Option<String>,
    /// Whether the change was mirrored to the mail server.
    pub remote_synced: Option<bool>,
    /// Password strength details, when the API reports them.
    pub strength_info: Option<Value>,
}

/// The `GET /api/domains/{domain}/credentials` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct CredentialsList {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// The domain the credentials belong to.
    pub domain: Option<String>,
    /// The credentials.
    pub data: Vec<Credential>,
}

/// The `POST /api/domains/{domain}/credentials` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct CredentialCreated {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// A human readable message.
    pub message: Option<String>,
    /// The credential and its one-time password.
    pub data: Option<CredentialWithPassword>,
}

/// The `PUT /api/domains/{domain}/credentials/{id}/reset-password` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct CredentialPasswordReset {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// A human readable message.
    pub message: Option<String>,
    /// The credential and its new password.
    pub data: Option<CredentialWithPassword>,
}

// ---------------------------------------------------------------------------
// Messages
// ---------------------------------------------------------------------------

/// A single file attached to an outgoing email.
#[derive(Debug, Clone)]
pub struct Attachment {
    /// The filename the recipient sees.
    pub filename: String,
    /// The raw file bytes.
    pub content: Vec<u8>,
    /// The MIME type; guessed from the filename when omitted.
    pub content_type: Option<String>,
}

impl Attachment {
    /// Attach in-memory bytes.
    #[must_use]
    pub fn new(filename: impl Into<String>, content: impl Into<Vec<u8>>) -> Self {
        Self {
            filename: filename.into(),
            content: content.into(),
            content_type: None,
        }
    }

    /// Attach a file from disk.
    pub fn from_path(path: impl AsRef<std::path::Path>) -> std::io::Result<Self> {
        let path = path.as_ref();
        let filename = path
            .file_name()
            .and_then(std::ffi::OsStr::to_str)
            .unwrap_or("attachment")
            .to_owned();

        Ok(Self {
            content: std::fs::read(path)?,
            filename,
            content_type: None,
        })
    }

    /// Override the MIME type.
    #[must_use]
    pub fn with_content_type(mut self, content_type: impl Into<String>) -> Self {
        self.content_type = Some(content_type.into());
        self
    }
}

/// The `POST /api/domains/{domain}/message` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct MessageSent {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// A human readable message.
    pub message: Option<String>,
    /// Details about the queued message.
    pub data: Option<MessageData>,
}

/// Details about a queued message.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct MessageData {
    /// The message identifier, usable with the log endpoints.
    pub message_id: Option<String>,
    /// The recipients the message was queued for.
    pub recipients: Vec<String>,
    /// The domain the message was sent from.
    pub domain: Option<String>,
    /// Fields this SDK version does not model yet.
    #[serde(flatten)]
    pub extra: Metadata,
}

// ---------------------------------------------------------------------------
// Logs
// ---------------------------------------------------------------------------

/// One delivery or engagement event.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct LogEntry {
    /// The log identifier.
    pub id: Option<String>,
    /// The message identifier.
    pub message_id: Option<String>,
    /// The sending domain.
    pub domain: Option<String>,
    /// The envelope sender.
    pub sender: Option<String>,
    /// The recipient.
    pub recipient: Option<String>,
    /// The subject line.
    pub subject: Option<String>,
    /// The delivery status.
    pub status: Option<String>,
    /// The event type, such as `delivered` or `bounced`.
    pub event_type: Option<String>,
    /// The SMTP response or rejection reason.
    pub response_message: Option<String>,
    /// The client IP address.
    pub ip_address: Option<String>,
    /// The client user agent.
    pub user_agent: Option<String>,
    /// ISO-8601 creation timestamp.
    pub created_at: Option<String>,
    /// ISO-8601 timestamp of the last change.
    pub updated_at: Option<String>,
    /// Arbitrary event metadata.
    pub metadata: Option<Value>,
    /// Tags attached to the message.
    pub tags: Option<Vec<String>>,
}

/// The `GET /api/domains/{domain}/log` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct LogsList {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// The log entries.
    pub data: Vec<LogEntry>,
    /// The number of entries in this page.
    pub count: Option<i64>,
    /// The record offset.
    pub offset: Option<i64>,
    /// The requested limit.
    pub limit: Option<i64>,
    /// Page metadata.
    pub pagination: Option<PageMeta>,
}

// ---------------------------------------------------------------------------
// Suppressions
// ---------------------------------------------------------------------------

/// A suppressed recipient or domain.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Suppression {
    /// Numeric identifier.
    pub id: i64,
    /// The suppression type: `unsubscribe`, `bounce`, or `whitelist`.
    pub r#type: String,
    /// Whether the suppression targets an `email` or a `domain`.
    pub recipient_type: String,
    /// The suppressed email address or domain.
    pub recipient: String,
    /// Tags carried over from the original message.
    pub tags: Option<String>,
    /// An optional description.
    pub description: Option<String>,
    /// Where the suppression came from.
    pub source: Option<String>,
    /// Unix timestamp of creation.
    pub created_at: i64,
}

/// The `GET /api/domains/{domain}/suppressions*` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct SuppressionsList {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// The suppressions.
    pub data: Vec<Suppression>,
    /// Pagination details.
    pub pagination: Option<Pagination>,
    /// The filters that were applied.
    pub filters: Option<Value>,
}

/// The `POST /api/domains/{domain}/suppressions/whitelist` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct SuppressionCreated {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// A human readable message.
    pub message: Option<String>,
    /// The created suppression.
    pub data: Option<Suppression>,
}

// ---------------------------------------------------------------------------
// Email validation
// ---------------------------------------------------------------------------

/// The result of validating one address.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct EmailValidationResult {
    /// The address that was validated.
    pub email: String,
    /// Whether the address passed every check.
    pub is_valid: bool,
    /// The reason the address failed, when it did.
    pub error: Option<String>,
    /// Non-fatal findings.
    pub warnings: Vec<String>,
    /// Whether the answer came from cache.
    pub cached: bool,
    /// ISO-8601 timestamp of the validation.
    pub validated_at: Option<String>,
    /// Whether the address looks like a spamtrap.
    pub is_spamtrap: bool,
    /// The spamtrap probability, between 0.0 and 1.0.
    pub spamtrap_score: Option<f64>,
}

/// The result of validating a batch of addresses.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct EmailValidationBatchResult {
    /// How many addresses were submitted.
    pub total: i64,
    /// How many are valid.
    pub valid: i64,
    /// How many are invalid.
    pub invalid: i64,
    /// How many answers came from cache.
    pub cached: i64,
    /// How many addresses were validated fresh.
    pub validated: i64,
    /// The per-address results.
    pub results: Vec<EmailValidationResult>,
    /// Aggregate statistics.
    pub summary: Option<Value>,
}

/// The `POST /api/email/validate` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct EmailValidated {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// The validation result.
    pub data: Option<EmailValidationResult>,
}

/// The `POST /api/email/validate/bulk` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct EmailBatchValidated {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// The batch result.
    pub data: Option<EmailValidationBatchResult>,
}

// ---------------------------------------------------------------------------
// Webhooks
// ---------------------------------------------------------------------------

/// A webhook registration.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Webhook {
    /// The webhook GUID.
    pub webhook_guid: String,
    /// The owning user GUID.
    pub user_guid: Option<String>,
    /// The owning domain GUID.
    pub user_domain_guid: Option<String>,
    /// The owning SMTP credential GUID.
    pub user_smtp_guid: Option<String>,
    /// The event type the webhook listens for.
    pub r#type: String,
    /// The URL that receives the event.
    pub url: String,
    /// Whether the webhook was deleted.
    pub is_deleted: bool,
    /// Unix timestamp of creation.
    pub created_at: i64,
    /// Unix timestamp of the last change.
    pub modified_at: i64,
}

/// The `GET /api/domains/{domain}/webhooks` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct WebhooksList {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// The webhooks.
    pub data: Vec<Webhook>,
    /// The number of webhooks returned.
    pub count: Option<i64>,
}

/// The `POST /api/domains/{domain}/webhooks` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct WebhookCreated {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// A human readable message.
    pub message: Option<String>,
    /// The created webhook.
    pub data: Option<Webhook>,
}

/// The `POST /api/domains/{domain}/webhooks/test` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct WebhookTest {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// A human readable message.
    pub message: Option<String>,
    /// The test delivery details.
    pub data: Option<WebhookTestResult>,
}

/// What happened when the API called the webhook URL.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct WebhookTestResult {
    /// The URL that was called.
    pub url: String,
    /// The event type that was sent.
    pub event_type: Option<String>,
    /// The status code the endpoint answered with.
    pub response_status: Option<i64>,
    /// How long the call took, in milliseconds.
    pub response_time: Option<i64>,
}

// ---------------------------------------------------------------------------
// Quota
// ---------------------------------------------------------------------------

/// The `GET /api/quota` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct QuotaResponse {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// The quota details.
    pub data: Option<Quota>,
}

/// An hourly or daily allowance window.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct QuotaWindow {
    /// Maximum sends in the window.
    pub limit: i64,
    /// Sends used in the window.
    pub used: i64,
    /// Sends remaining, or `None` when unconfigured/unlimited.
    pub remaining: Option<i64>,
    /// ISO 8601 timestamp when the window resets.
    pub reset_at: String,
}

/// How much of the sending quota is used.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Quota {
    /// Messages already sent in the current period.
    pub current_quota: i64,
    /// The limit for the current period.
    pub max_quota: i64,
    /// The percentage of the limit that is used.
    pub usage_percentage: f64,
    /// `credit` or `allowance`.
    pub billing_mode: Option<String>,
    /// Allowance products only: false when no limits are configured.
    pub configured: Option<bool>,
    /// Hourly allowance window (allowance products only).
    pub hourly: Option<QuotaWindow>,
    /// Daily allowance window (allowance products only).
    pub daily: Option<QuotaWindow>,
}

// ---------------------------------------------------------------------------
// Domain API keys
// ---------------------------------------------------------------------------

/// The status of the API key configured for a domain.
///
/// The secret itself is never part of this model.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct DomainApiKey {
    /// Whether a key is configured.
    pub has_key: bool,
    /// The first characters of the key, for identification.
    pub api_key_prefix: Option<String>,
    /// The assigned scopes; `None` means unrestricted access.
    pub api_scopes: Option<Vec<String>>,
    /// Whether the key has unrestricted access, when the API reports it.
    ///
    /// Prefer [`DomainApiKey::full_access`], which derives the answer from
    /// `api_scopes` when this field is absent.
    #[serde(default)]
    pub full_access: Option<bool>,
    /// Every scope that can be assigned.
    pub available_scopes: Vec<String>,
}

impl DomainApiKey {
    /// True when the key has unrestricted access.
    ///
    /// A null scope list grants every scope, which is the legacy behaviour.
    pub fn full_access(&self) -> bool {
        self.full_access.unwrap_or(self.api_scopes.is_none())
    }

    /// True when the key may call endpoints guarded by `scope`.
    ///
    /// An unrestricted key may call everything; a key with an empty scope list
    /// may call nothing that is scope-guarded.
    pub fn has_scope(&self, scope: &str) -> bool {
        match &self.api_scopes {
            None => true,
            Some(scopes) => scopes.iter().any(|s| s == scope),
        }
    }
}

/// The `GET /api/domains/{domain}/api-key` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct DomainApiKeyStatus {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// The key status.
    pub data: Option<DomainApiKey>,
}

/// The `POST /api/domains/{domain}/api-key` payload.
///
/// `api_key` and `api_secret` are only ever returned here.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct DomainApiKeyCreated {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// A human readable message.
    pub message: Option<String>,
    /// The key identifier.
    pub api_key: Option<String>,
    /// The secret. Store it now; it cannot be read again.
    pub api_secret: Option<String>,
    /// The scopes the key was created with.
    pub api_scopes: Option<Vec<String>>,
}

/// The `PUT /api/domains/{domain}/api-key/scopes` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct DomainApiKeyScopes {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// A human readable message.
    pub message: Option<String>,
    /// The scopes after the update.
    pub api_scopes: Option<Vec<String>>,
}

// ---------------------------------------------------------------------------
// User API tokens
// ---------------------------------------------------------------------------

/// A user API token, without its secret.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct UserApiToken {
    /// Numeric identifier.
    pub id: i64,
    /// The label the user gave the token.
    pub name: String,
    /// The first characters of the token, for identification.
    pub token_prefix: Option<String>,
    /// The assigned scopes; `None` means unrestricted access.
    pub scopes: Option<Vec<String>>,
    /// The domain allowlist; `None` means every domain.
    pub domains: Option<Vec<String>>,
    /// Whether the token may act on every domain, when the API reports it.
    ///
    /// Prefer [`UserApiToken::full_domain_access`], which derives the answer from
    /// `domains` when this field is absent.
    #[serde(default)]
    pub full_domain_access: Option<bool>,
    /// Whether the token has unrestricted access.
    #[serde(default)]
    pub full_access: Option<bool>,
    /// Whether the token can still authenticate.
    pub is_active: bool,
    /// ISO-8601 expiry timestamp, when the token expires.
    pub expires_at: Option<String>,
    /// ISO-8601 timestamp of the last authenticated call.
    pub last_used_at: Option<String>,
    /// Every scope that can be assigned.
    pub available_scopes: Vec<String>,
}

impl UserApiToken {
    /// True when the token may act on every domain.
    ///
    /// A null allowlist grants access to every domain.
    pub fn full_domain_access(&self) -> bool {
        self.full_domain_access.unwrap_or(self.domains.is_none())
    }

    /// True when the token may call endpoints guarded by `scope`.
    pub fn has_scope(&self, scope: &str) -> bool {
        match &self.scopes {
            None => true,
            Some(scopes) => scopes.iter().any(|s| s == scope),
        }
    }

    /// True when the token may act on `domain`.
    pub fn allows_domain(&self, domain: &str) -> bool {
        match &self.domains {
            None => true,
            Some(domains) => domains.iter().any(|d| d == domain),
        }
    }
}

/// The `GET /api/user/api-tokens` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct UserApiTokensList {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// The tokens.
    pub data: Vec<UserApiToken>,
}

/// The `POST /api/user/api-tokens` payload.
///
/// `token` is only ever returned here and on regeneration.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct UserApiTokenCreated {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// A human readable message.
    pub message: Option<String>,
    /// The secret. Store it now; it cannot be read again.
    pub token: Option<String>,
    /// The token metadata.
    pub data: Option<UserApiToken>,
}

/// The `POST /api/user/api-tokens/{id}/regenerate` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct UserApiTokenRegenerated {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// A human readable message.
    pub message: Option<String>,
    /// The new secret. Store it now; the previous one no longer works.
    pub token: Option<String>,
    /// The token metadata.
    pub data: Option<UserApiToken>,
}

/// The `PUT /api/user/api-tokens/{id}/scopes` payload.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct UserApiTokenScopes {
    /// Whether the call succeeded.
    pub success: Option<bool>,
    /// A human readable message.
    pub message: Option<String>,
    /// The token metadata after the update.
    pub data: Option<UserApiToken>,
}

// ---------------------------------------------------------------------------
// Scope updates
// ---------------------------------------------------------------------------

/// One scope-like field in an update request.
///
/// The API distinguishes three cases, and so does this enum:
/// omitting the field leaves the current value alone, sending `null` restores
/// unrestricted access, and sending a list replaces the current value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScopeUpdate {
    /// Leave the current value unchanged by omitting the field.
    Absent,
    /// Grant unrestricted access by sending `null`.
    Unrestricted,
    /// Replace the value with this list.
    ///
    /// An empty list is meaningful: the token authenticates but every
    /// scope-guarded endpoint answers `403`.
    Only(Vec<String>),
}

impl ScopeUpdate {
    /// Insert this update into a request body under `key`, when present.
    pub fn apply(&self, body: &mut Map<String, Value>, key: &str) {
        match self {
            ScopeUpdate::Absent => {}
            ScopeUpdate::Unrestricted => {
                body.insert(key.to_owned(), Value::Null);
            }
            ScopeUpdate::Only(values) => {
                body.insert(key.to_owned(), Value::from(values.clone()));
            }
        }
    }

    /// True when the field is omitted.
    pub fn is_absent(&self) -> bool {
        matches!(self, ScopeUpdate::Absent)
    }
}

impl From<Option<Vec<String>>> for ScopeUpdate {
    fn from(value: Option<Vec<String>>) -> Self {
        match value {
            None => ScopeUpdate::Unrestricted,
            Some(values) => ScopeUpdate::Only(values),
        }
    }
}

impl From<Vec<String>> for ScopeUpdate {
    fn from(values: Vec<String>) -> Self {
        ScopeUpdate::Only(values)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn api_response_keeps_unknown_fields() {
        let raw = json!({"success": true, "data": null, "api_secret": "s3cret"});
        let parsed: ApiResponse<Value> = serde_json::from_value(raw).expect("valid envelope");

        assert_eq!(parsed.success, Some(true));
        assert_eq!(parsed.extra("api_secret"), Some(&json!("s3cret")));
    }

    #[test]
    fn domain_api_key_null_scopes_grant_everything() {
        let key: DomainApiKey =
            serde_json::from_value(json!({"has_key": true, "api_scopes": null}))
                .expect("valid key");

        assert!(key.has_scope("messages:write"));
    }

    #[test]
    fn domain_api_key_empty_scopes_deny_everything() {
        let key: DomainApiKey =
            serde_json::from_value(json!({"has_key": true, "api_scopes": []})).expect("valid key");

        assert!(!key.has_scope("messages:write"));
        assert!(!key.has_scope("logs:read"));
    }

    #[test]
    fn user_token_domain_allowlist_is_enforced() {
        let token: UserApiToken = serde_json::from_value(json!({
            "id": 3,
            "name": "CI",
            "domains": ["example.com"],
            "scopes": ["logs:read"],
        }))
        .expect("valid token");

        assert!(token.allows_domain("example.com"));
        assert!(!token.allows_domain("other.com"));
        assert!(token.has_scope("logs:read"));
        assert!(!token.has_scope("messages:write"));
    }

    #[test]
    fn user_token_without_allowlist_allows_every_domain() {
        let token: UserApiToken =
            serde_json::from_value(json!({"id": 3, "name": "CI"})).expect("valid token");

        assert!(token.allows_domain("anything.com"));
        assert!(token.has_scope("messages:write"));
    }

    #[test]
    fn scope_update_distinguishes_absent_null_and_list() {
        let mut body = Map::new();
        ScopeUpdate::Absent.apply(&mut body, "scopes");
        assert!(body.is_empty(), "absent must omit the key");

        let mut body = Map::new();
        ScopeUpdate::Unrestricted.apply(&mut body, "scopes");
        assert_eq!(body.get("scopes"), Some(&Value::Null));

        let mut body = Map::new();
        ScopeUpdate::Only(vec!["logs:read".to_owned()]).apply(&mut body, "scopes");
        assert_eq!(body.get("scopes"), Some(&json!(["logs:read"])));
    }

    #[test]
    fn dns_verification_requires_dkim_and_spf_only() {
        let verification: DNSVerification = serde_json::from_value(json!({
            "records": {"dkim": true, "spf": true, "mx": false, "a": true, "dmarc": true}
        }))
        .expect("valid response");

        assert!(verification.is_verified(), "a missing MX record is allowed");
    }
}
