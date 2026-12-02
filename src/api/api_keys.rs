//! Domain API key endpoints.

use serde_json::{Map, Value};

use crate::client::Client;
use crate::error::Result;
use crate::models::{
    ApiResponse, DomainApiKeyCreated, DomainApiKeyScopes, DomainApiKeyStatus, ScopeUpdate,
};

/// Domain API key endpoints.
///
/// A domain API key authenticates as the domain instead of the account. The
/// secret is returned only when the key is generated, so store it immediately.
#[derive(Debug, Clone, Copy)]
pub struct ApiKeysApi<'a> {
    client: &'a Client,
}

impl<'a> ApiKeysApi<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Read the key status of a domain. The secret is never included.
    pub async fn get(&self, domain: &str) -> Result<DomainApiKeyStatus> {
        self.client
            .get(&["api", "domains", domain, "api-key"])
            .await
    }

    /// Generate a key for a domain.
    ///
    /// The response carries `api_key` and `api_secret`; the secret cannot be
    /// read again afterwards.
    ///
    /// Pass [`ScopeUpdate::Absent`] to create a key with unrestricted access,
    /// which is the legacy behaviour, [`ScopeUpdate::Only`] to limit it, or
    /// [`ScopeUpdate::Unrestricted`] to send an explicit `null`.
    pub async fn create(&self, domain: &str, scopes: ScopeUpdate) -> Result<DomainApiKeyCreated> {
        let mut body = Map::new();
        scopes.apply(&mut body, "scopes");

        self.client
            .post(&["api", "domains", domain, "api-key"], Value::Object(body))
            .await
    }

    /// Replace the scopes of the key.
    ///
    /// An empty list keeps the key valid for authentication but denies every
    /// scope-guarded endpoint; [`ScopeUpdate::Unrestricted`] restores full access.
    pub async fn update_scopes(
        &self,
        domain: &str,
        scopes: ScopeUpdate,
    ) -> Result<DomainApiKeyScopes> {
        let mut body = Map::new();
        scopes.apply(&mut body, "scopes");

        self.client
            .put(
                &["api", "domains", domain, "api-key", "scopes"],
                Value::Object(body),
            )
            .await
    }

    /// Revoke the key of a domain.
    pub async fn revoke(&self, domain: &str) -> Result<ApiResponse<Value>> {
        self.client
            .delete(&["api", "domains", domain, "api-key"])
            .await
    }
}
