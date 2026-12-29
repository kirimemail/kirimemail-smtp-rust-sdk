//! Domain endpoints.

use serde::Serialize;
use serde_json::{json, Value};

use crate::client::{Client, Query};
use crate::error::{Error, Result};
use crate::models::{
    ApiResponse, AuthDomainSetup, AuthDomainVerification, DNSVerification, DomainCreated,
    DomainTrackingUpdated, DomainsList, Ed25519Generate, Ed25519Status, RsaKeyGenerated,
    TracklinkSetup, TracklinkVerification, VerificationCodeGenerated,
};

/// The payload for `POST /api/domains`.
#[derive(Debug, Clone, Serialize)]
pub struct CreateDomain {
    /// The domain to add.
    pub domain: String,
    /// The DKIM key length: use `2048` unless the DNS provider cannot store it.
    pub dkim_key_length: u32,
}

impl CreateDomain {
    /// Add a domain with the given DKIM key length.
    #[must_use]
    pub fn new(domain: impl Into<String>, dkim_key_length: u32) -> Self {
        Self {
            domain: domain.into(),
            dkim_key_length,
        }
    }
}

/// The payload for `PUT /api/domains/{domain}`.
///
/// Only the switches that are set are sent, so unrelated settings stay as they are.
#[derive(Debug, Clone, Default, Serialize)]
pub struct TrackingUpdate {
    /// Enable or disable open tracking.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_track: Option<bool>,
    /// Enable or disable click tracking.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub click_track: Option<bool>,
    /// Enable or disable unsubscribe tracking.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unsub_track: Option<bool>,
}

impl TrackingUpdate {
    /// An update that changes nothing.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the open-tracking switch.
    #[must_use]
    pub fn open_track(mut self, enabled: bool) -> Self {
        self.open_track = Some(enabled);
        self
    }

    /// Set the click-tracking switch.
    #[must_use]
    pub fn click_track(mut self, enabled: bool) -> Self {
        self.click_track = Some(enabled);
        self
    }

    /// Set the unsubscribe-tracking switch.
    #[must_use]
    pub fn unsub_track(mut self, enabled: bool) -> Self {
        self.unsub_track = Some(enabled);
        self
    }

    /// True when no switch was set, which would make the request a no-op.
    pub fn is_empty(&self) -> bool {
        self.open_track.is_none() && self.click_track.is_none() && self.unsub_track.is_none()
    }
}

/// The payload for `POST /api/domains/{domain}/setup-auth-domain`.
#[derive(Debug, Clone, Serialize)]
pub struct AuthDomainSetupRequest {
    /// A custom authentication domain; defaults to the domain itself when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_domain: Option<String>,
    /// The DKIM key length.
    pub dkim_key_length: u32,
}

impl AuthDomainSetupRequest {
    /// Configure an authentication domain with the given DKIM key length.
    #[must_use]
    pub fn new(dkim_key_length: u32) -> Self {
        Self {
            auth_domain: None,
            dkim_key_length,
        }
    }

    /// Use a custom authentication domain instead of the sending domain.
    #[must_use]
    pub fn auth_domain(mut self, auth_domain: impl Into<String>) -> Self {
        self.auth_domain = Some(auth_domain.into());
        self
    }
}

/// The payload for `POST /api/domains/{domain}/rsa/generate`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct RsaKeyGenerateRequest {
    /// Optional key length; defaults to the current size or config default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dkim_key_length: Option<u32>,
}

impl RsaKeyGenerateRequest {
    /// Use the current key size or the config default.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Rotate to a specific key length (1024 or 2048).
    #[must_use]
    pub fn dkim_key_length(mut self, dkim_key_length: u32) -> Self {
        self.dkim_key_length = Some(dkim_key_length);
        self
    }
}

/// The payload for `POST /api/domains/{domain}/setup-tracklink`.
#[derive(Debug, Clone, Serialize)]
pub struct TracklinkSetupRequest {
    /// The tracking domain to configure.
    pub tracking_domain: String,
}

impl TracklinkSetupRequest {
    /// Configure a tracking domain.
    #[must_use]
    pub fn new(tracking_domain: impl Into<String>) -> Self {
        Self {
            tracking_domain: tracking_domain.into(),
        }
    }
}

/// Domain management endpoints.
#[derive(Debug, Clone, Copy)]
pub struct DomainsApi<'a> {
    client: &'a Client,
}

impl<'a> DomainsApi<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// List the domains on the account.
    pub async fn list(&self) -> Result<DomainsList> {
        self.list_with(&Query::new(), None).await
    }

    /// List domains with extra filters.
    ///
    /// `search` matches against the domain name; unset values are omitted.
    pub async fn list_with(&self, query: &Query, search: Option<&str>) -> Result<DomainsList> {
        let query = query.clone().push_opt("search", search);
        self.client
            .get_with(&["api", "domains"], query.pairs())
            .await
    }

    /// Add a domain.
    pub async fn create(&self, request: CreateDomain) -> Result<DomainCreated> {
        let body = serde_json::to_value(&request)?;
        self.client.post(&["api", "domains"], body).await
    }

    /// Read one domain.
    pub async fn get(&self, domain: &str) -> Result<ApiResponse<crate::models::Domain>> {
        self.client.get(&["api", "domains", domain]).await
    }

    /// Update the tracking switches of a domain.
    pub async fn update(
        &self,
        domain: &str,
        update: TrackingUpdate,
    ) -> Result<DomainTrackingUpdated> {
        if update.is_empty() {
            return Err(Error::Config(
                "a tracking update must set at least one switch".to_owned(),
            ));
        }

        let body = serde_json::to_value(&update)?;
        self.client.put(&["api", "domains", domain], body).await
    }

    /// Delete a domain and everything attached to it.
    pub async fn delete(&self, domain: &str) -> Result<ApiResponse<Value>> {
        self.client.delete(&["api", "domains", domain]).await
    }

    /// Configure an authentication (bounce) domain.
    pub async fn setup_auth_domain(
        &self,
        domain: &str,
        request: AuthDomainSetupRequest,
    ) -> Result<AuthDomainSetup> {
        let body = serde_json::to_value(&request)?;
        self.client
            .post(&["api", "domains", domain, "setup-auth-domain"], body)
            .await
    }

    /// Verify the mandatory DNS records: DKIM and SPF.
    ///
    /// MX record validation is optional and does not affect the result. When the
    /// lookup fails temporarily the API answers `503`; see
    /// [`Error::is_temporary_dns_failure`](crate::Error::is_temporary_dns_failure).
    pub async fn verify_mandatory(&self, domain: &str) -> Result<DNSVerification> {
        self.client
            .post(&["api", "domains", domain, "verify-mandatory"], json!({}))
            .await
    }

    /// Verify the DNS records of the authentication domain.
    pub async fn verify_auth_domain(&self, domain: &str) -> Result<AuthDomainVerification> {
        self.client
            .post(&["api", "domains", domain, "verify-auth-domain"], json!({}))
            .await
    }

    /// Configure a tracking domain.
    pub async fn setup_tracklink(
        &self,
        domain: &str,
        request: TracklinkSetupRequest,
    ) -> Result<TracklinkSetup> {
        let body = serde_json::to_value(&request)?;
        self.client
            .post(&["api", "domains", domain, "setup-tracklink"], body)
            .await
    }

    /// Verify the DNS records of the tracking domain.
    pub async fn verify_tracklink(&self, domain: &str) -> Result<TracklinkVerification> {
        self.client
            .post(&["api", "domains", domain, "verify-tracklink"], json!({}))
            .await
    }

    /// Read the ed25519 DKIM status of a sending domain.
    ///
    /// The secret is never returned: only whether a keypair is configured, its
    /// selector, and the TXT record to publish.
    pub async fn ed25519_status(&self, domain: &str) -> Result<Ed25519Status> {
        self.client
            .get(&["api", "domains", domain, "ed25519"])
            .await
    }

    /// Generate (or return the existing) ed25519 DKIM keypair.
    ///
    /// Publish the returned TXT record, then run verification.
    pub async fn generate_ed25519(&self, domain: &str) -> Result<Ed25519Generate> {
        self.client
            .post(&["api", "domains", domain, "ed25519"], json!({}))
            .await
    }

    /// Rotate the primary RSA DKIM keypair for a sending domain.
    ///
    /// Signing switches to the new key immediately; verify DNS again after
    /// publishing the returned TXT record.
    pub async fn regenerate_dkim_key(
        &self,
        domain: &str,
        request: RsaKeyGenerateRequest,
    ) -> Result<RsaKeyGenerated> {
        let body = serde_json::to_value(&request)?;
        self.client
            .post(&["api", "domains", domain, "rsa", "generate"], body)
            .await
    }

    /// Rotate the domain ownership verification code.
    ///
    /// Publish the new code at `_kirimemail.<domain>` and verify again.
    pub async fn regenerate_verification_code(
        &self,
        domain: &str,
    ) -> Result<VerificationCodeGenerated> {
        self.client
            .post(
                &["api", "domains", domain, "verification-code", "generate"],
                json!({}),
            )
            .await
    }

    /// Remove the authentication domain from a sending domain.
    pub async fn delete_auth_domain(&self, domain: &str) -> Result<ApiResponse<Value>> {
        self.client
            .delete(&["api", "domains", domain, "auth-domain"])
            .await
    }

    /// Remove the tracking domain from a sending domain.
    pub async fn delete_tracklink(&self, domain: &str) -> Result<ApiResponse<Value>> {
        self.client
            .delete(&["api", "domains", domain, "tracklink"])
            .await
    }
}
