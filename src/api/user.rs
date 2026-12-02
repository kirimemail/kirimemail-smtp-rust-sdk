//! Account endpoints: quota and user API tokens.

use serde_json::{Map, Value};

use crate::client::Client;
use crate::error::{Error, Result};
use crate::models::{
    ApiResponse, QuotaResponse, ScopeUpdate, UserApiTokenCreated, UserApiTokenRegenerated,
    UserApiTokenScopes, UserApiTokensList,
};

/// The longest token name the API accepts.
pub const MAX_TOKEN_NAME_LENGTH: usize = 100;

/// The payload for `POST /api/user/api-tokens`.
///
/// Scopes and domains default to [`ScopeUpdate::Absent`], which creates a token
/// with unrestricted access, matching the API default.
#[derive(Debug, Clone)]
pub struct CreateUserApiToken {
    /// A label so the token can be recognised later.
    pub name: String,
    /// The permission scopes to grant.
    pub scopes: ScopeUpdate,
    /// The domain allowlist to apply.
    pub domains: ScopeUpdate,
    /// An ISO-8601 expiry timestamp; tokens without one never expire.
    pub expires_at: Option<String>,
}

impl CreateUserApiToken {
    /// Create a token with the given label and unrestricted access.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            scopes: ScopeUpdate::Absent,
            domains: ScopeUpdate::Absent,
            expires_at: None,
        }
    }

    /// Grant only these scopes.
    #[must_use]
    pub fn scopes(mut self, scopes: impl Into<ScopeUpdate>) -> Self {
        self.scopes = scopes.into();
        self
    }

    /// Limit the token to these domains.
    #[must_use]
    pub fn domains(mut self, domains: impl Into<ScopeUpdate>) -> Self {
        self.domains = domains.into();
        self
    }

    /// Make the token expire at this ISO-8601 timestamp.
    #[must_use]
    pub fn expires_at(mut self, expires_at: impl Into<String>) -> Self {
        self.expires_at = Some(expires_at.into());
        self
    }

    /// Build the JSON body, omitting the fields that were not set.
    fn into_body(self) -> Result<Value> {
        let name = self.name.trim();
        if name.is_empty() {
            return Err(Error::Config("a token needs a name".to_owned()));
        }
        if name.chars().count() > MAX_TOKEN_NAME_LENGTH {
            return Err(Error::Config(format!(
                "a token name may be at most {MAX_TOKEN_NAME_LENGTH} characters"
            )));
        }

        let mut body = Map::new();
        body.insert("name".to_owned(), Value::from(name));
        self.scopes.apply(&mut body, "scopes");
        self.domains.apply(&mut body, "domains");
        if let Some(expires_at) = self.expires_at {
            body.insert("expires_at".to_owned(), Value::from(expires_at));
        }

        Ok(Value::Object(body))
    }
}

/// Account endpoints: the sending quota and the API tokens of the user.
#[derive(Debug, Clone, Copy)]
pub struct UserApi<'a> {
    client: &'a Client,
}

impl<'a> UserApi<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Read how much of the sending quota is used.
    pub async fn get_quota(&self) -> Result<QuotaResponse> {
        self.client.get(&["api", "quota"]).await
    }

    /// List the API tokens of the user. Secrets are never included.
    pub async fn list_api_tokens(&self) -> Result<UserApiTokensList> {
        self.client.get(&["api", "user", "api-tokens"]).await
    }

    /// Create a token.
    ///
    /// The response carries the secret in `token`; store it now, it cannot be
    /// read again.
    pub async fn create_api_token(
        &self,
        request: CreateUserApiToken,
    ) -> Result<UserApiTokenCreated> {
        let body = request.into_body()?;
        self.client.post(&["api", "user", "api-tokens"], body).await
    }

    /// Replace the scopes, the domain allowlist, or both.
    ///
    /// Pass [`ScopeUpdate::Absent`] to leave a field untouched,
    /// [`ScopeUpdate::Unrestricted`] to grant everything, or
    /// [`ScopeUpdate::Only`] to set an explicit list.
    pub async fn update_api_token_scopes(
        &self,
        token_id: i64,
        scopes: ScopeUpdate,
        domains: ScopeUpdate,
    ) -> Result<UserApiTokenScopes> {
        if scopes.is_absent() && domains.is_absent() {
            return Err(Error::Config(
                "a scope update must change the scopes, the domains, or both".to_owned(),
            ));
        }

        let mut body = Map::new();
        scopes.apply(&mut body, "scopes");
        domains.apply(&mut body, "domains");

        self.client
            .put(
                &["api", "user", "api-tokens", &token_id.to_string(), "scopes"],
                Value::Object(body),
            )
            .await
    }

    /// Rotate the secret of a token, keeping its name, scopes, and expiry.
    ///
    /// The response carries the new secret in `token`; the previous one stops
    /// working immediately.
    pub async fn regenerate_api_token(&self, token_id: i64) -> Result<UserApiTokenRegenerated> {
        self.client
            .post(
                &[
                    "api",
                    "user",
                    "api-tokens",
                    &token_id.to_string(),
                    "regenerate",
                ],
                Value::Object(Map::new()),
            )
            .await
    }

    /// Revoke a token. The record is kept for auditing.
    pub async fn revoke_api_token(&self, token_id: i64) -> Result<ApiResponse<Value>> {
        self.client
            .delete(&["api", "user", "api-tokens", &token_id.to_string()])
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_token_needs_a_name() {
        let error = CreateUserApiToken::new("  ")
            .into_body()
            .expect_err("a blank name must be rejected");

        assert!(matches!(error, Error::Config(_)));
    }

    #[test]
    fn omitted_scopes_and_domains_are_not_sent() {
        let body = CreateUserApiToken::new("CI")
            .into_body()
            .expect("valid request");
        let object = body.as_object().expect("an object body");

        assert_eq!(object.len(), 1, "{object:?}");
        assert_eq!(object.get("name"), Some(&Value::from("CI")));
    }

    #[test]
    fn explicit_scopes_and_domains_are_sent() {
        let body = CreateUserApiToken::new("CI")
            .scopes(ScopeUpdate::Only(vec!["logs:read".to_owned()]))
            .domains(ScopeUpdate::Only(vec!["example.com".to_owned()]))
            .expires_at("2027-01-01T00:00:00Z")
            .into_body()
            .expect("valid request");
        let object = body.as_object().expect("an object body");

        assert_eq!(
            object.get("scopes"),
            Some(&serde_json::json!(["logs:read"]))
        );
        assert_eq!(
            object.get("domains"),
            Some(&serde_json::json!(["example.com"]))
        );
        assert_eq!(
            object.get("expires_at"),
            Some(&Value::from("2027-01-01T00:00:00Z"))
        );
    }

    #[test]
    fn unrestricted_sends_null() {
        let body = CreateUserApiToken::new("CI")
            .scopes(ScopeUpdate::Unrestricted)
            .into_body()
            .expect("valid request");

        assert_eq!(body.get("scopes"), Some(&Value::Null));
    }

    #[test]
    fn long_names_are_rejected() {
        let name = "a".repeat(MAX_TOKEN_NAME_LENGTH + 1);
        let error = CreateUserApiToken::new(name)
            .into_body()
            .expect_err("an over-long name must be rejected");

        assert!(matches!(error, Error::Config(_)));
    }
}
