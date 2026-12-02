//! The HTTP client and its builder.

use std::time::Duration;

use reqwest::Url;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::api::{
    ApiKeysApi, CredentialsApi, DomainsApi, EmailValidationApi, LogsApi, MessagesApi,
    SuppressionsApi, UserApi, WebhooksApi,
};
use crate::error::{Error, Result};

/// The host the SDK talks to unless a different one is configured.
pub const DEFAULT_BASE_URL: &str = "https://smtp-app.kirim.email";

/// The default per-request timeout.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(60);

/// The `User-Agent` the SDK reports, so usage is visible server-side.
pub const DEFAULT_USER_AGENT: &str =
    concat!("kirimemail-smtp-rust-sdk/", env!("CARGO_PKG_VERSION"));

/// How the client authenticates.
///
/// Both variants use HTTP Basic auth: user credentials send the account email
/// as the username, while a domain API key sends the key identifier. The secret
/// is never rendered by `Debug`.
#[derive(Clone)]
enum Auth {
    Basic { username: String, token: String },
    ApiKey { key: String, secret: String },
}

impl std::fmt::Debug for Auth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Auth::Basic { username, .. } => f
                .debug_struct("Basic")
                .field("username", username)
                .finish_non_exhaustive(),
            Auth::ApiKey { .. } => f.debug_struct("ApiKey").finish_non_exhaustive(),
        }
    }
}

/// An async client for the Kirim.Email SMTP API.
///
/// A `Client` owns a connection pool and is cheap to clone; build one per
/// process and share it.
///
/// ```no_run
/// # async fn run() -> kirimemail_smtp_sdk::Result<()> {
/// use kirimemail_smtp_sdk::Client;
///
/// let client = Client::new("you@example.com", "your-api-token");
/// let quota = client.user().get_quota().await?;
/// println!("{quota:?}");
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct Client {
    http: reqwest::Client,
    base_url: String,
    auth: Auth,
}

impl Client {
    /// Build a client that authenticates as a user.
    ///
    /// # Panics
    ///
    /// Panics when `username` or `token` is empty, because an unauthenticated
    /// client cannot do anything useful. Use [`Client::try_new`] to handle that
    /// case as an error instead.
    #[must_use]
    pub fn new(username: impl Into<String>, token: impl Into<String>) -> Self {
        Self::try_new(username, token).expect("username and token must not be empty")
    }

    /// Build a client that authenticates as a user, rejecting empty values.
    pub fn try_new(username: impl Into<String>, token: impl Into<String>) -> Result<Self> {
        ClientBuilder::default().credentials(username, token)
    }

    /// Build a client that authenticates with a domain API key.
    ///
    /// # Panics
    ///
    /// Panics when `key` or `secret` is empty. Use [`Client::try_with_api_key`]
    /// to handle that case as an error instead.
    #[must_use]
    pub fn with_api_key(key: impl Into<String>, secret: impl Into<String>) -> Self {
        Self::try_with_api_key(key, secret).expect("API key and secret must not be empty")
    }

    /// Build a client that authenticates with a domain API key, rejecting empty values.
    pub fn try_with_api_key(key: impl Into<String>, secret: impl Into<String>) -> Result<Self> {
        ClientBuilder::default().api_key(key, secret)
    }

    /// Start a client with a custom base URL, timeout, or user agent.
    pub fn builder() -> ClientBuilder {
        ClientBuilder::default()
    }

    /// The base URL in use, without a trailing slash.
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// The domain endpoints.
    pub fn domains(&self) -> DomainsApi<'_> {
        DomainsApi::new(self)
    }

    /// The SMTP credential endpoints.
    pub fn credentials(&self) -> CredentialsApi<'_> {
        CredentialsApi::new(self)
    }

    /// The transactional email endpoints.
    pub fn messages(&self) -> MessagesApi<'_> {
        MessagesApi::new(self)
    }

    /// The log endpoints, including the real-time stream.
    pub fn logs(&self) -> LogsApi<'_> {
        LogsApi::new(self)
    }

    /// The suppression endpoints.
    pub fn suppressions(&self) -> SuppressionsApi<'_> {
        SuppressionsApi::new(self)
    }

    /// The email validation endpoints.
    pub fn email_validation(&self) -> EmailValidationApi<'_> {
        EmailValidationApi::new(self)
    }

    /// The webhook endpoints.
    pub fn webhooks(&self) -> WebhooksApi<'_> {
        WebhooksApi::new(self)
    }

    /// The account endpoints: quota and user API tokens.
    pub fn user(&self) -> UserApi<'_> {
        UserApi::new(self)
    }

    /// The domain API key endpoints.
    pub fn api_keys(&self) -> ApiKeysApi<'_> {
        ApiKeysApi::new(self)
    }

    /// Send a `GET` request and decode the envelope.
    pub async fn get<T: DeserializeOwned>(&self, path_segments: &[&str]) -> Result<T> {
        self.get_with(path_segments, &[]).await
    }

    /// Send a `GET` request with query parameters and decode the envelope.
    pub async fn get_with<T: DeserializeOwned>(
        &self,
        path_segments: &[&str],
        query: &[(&str, String)],
    ) -> Result<T> {
        let mut url = self.url(path_segments)?;
        if !query.is_empty() {
            let mut pairs = url.query_pairs_mut();
            for (key, value) in query {
                pairs.append_pair(key, value);
            }
        }

        let body = self.execute(self.http.get(url)).await?;
        decode(body)
    }

    /// Send a `POST` request with a JSON body and decode the envelope.
    pub async fn post<T: DeserializeOwned>(
        &self,
        path_segments: &[&str],
        body: Value,
    ) -> Result<T> {
        let url = self.url(path_segments)?;
        let response = self.execute(self.http.post(url).json(&body)).await?;
        decode(response)
    }

    /// Send a `PUT` request with a JSON body and decode the envelope.
    pub async fn put<T: DeserializeOwned>(&self, path_segments: &[&str], body: Value) -> Result<T> {
        let url = self.url(path_segments)?;
        let response = self.execute(self.http.put(url).json(&body)).await?;
        decode(response)
    }

    /// Send a `DELETE` request and decode the envelope.
    pub async fn delete<T: DeserializeOwned>(&self, path_segments: &[&str]) -> Result<T> {
        let url = self.url(path_segments)?;
        let response = self.execute(self.http.delete(url)).await?;
        decode(response)
    }

    /// Build an absolute URL, percent-encoding each segment.
    pub(crate) fn url(&self, path_segments: &[&str]) -> Result<Url> {
        let mut url = Url::parse(&self.base_url)
            .map_err(|error| Error::Config(format!("invalid base URL: {error}")))?;
        {
            let mut segments = url
                .path_segments_mut()
                .map_err(|()| Error::Config("the base URL cannot be used as a base".to_owned()))?;
            segments.clear();
            for segment in path_segments {
                segments.push(segment);
            }
        }

        Ok(url)
    }

    /// The underlying HTTP client, for requests the SDK builds itself.
    pub(crate) fn http(&self) -> &reqwest::Client {
        &self.http
    }

    /// Attach credentials, send the request, and return the decoded body.
    ///
    /// Bodies are decoded leniently: an empty body becomes `{}` so every
    /// all-optional response model still deserializes, and a non-JSON body is
    /// kept as a string instead of failing to decode.
    pub(crate) async fn execute(&self, request: reqwest::RequestBuilder) -> Result<Value> {
        let request = match &self.auth {
            Auth::Basic { username, token } => request.basic_auth(username, Some(token)),
            Auth::ApiKey { key, secret } => request.basic_auth(key, Some(secret)),
        };

        let response = request.send().await?;
        let status = response.status();
        let bytes = response.bytes().await?;

        let body = if bytes.is_empty() {
            Value::Object(Map::new())
        } else {
            serde_json::from_slice(&bytes)
                .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()))
        };

        if status.is_success() {
            Ok(body)
        } else {
            Err(Error::from_api(status.as_u16(), body))
        }
    }

    /// Send a request and hand back the streaming response body.
    ///
    /// Used by the log stream, which cannot be buffered.
    pub(crate) async fn execute_raw(
        &self,
        request: reqwest::RequestBuilder,
    ) -> Result<reqwest::Response> {
        let request = match &self.auth {
            Auth::Basic { username, token } => request.basic_auth(username, Some(token)),
            Auth::ApiKey { key, secret } => request.basic_auth(key, Some(secret)),
        };

        let response = request.send().await?;
        let status = response.status();

        if status.is_success() {
            Ok(response)
        } else {
            let body = response.text().await.map_or(Value::Null, |text| {
                serde_json::from_str(&text).unwrap_or(Value::String(text))
            });
            Err(Error::from_api(status.as_u16(), body))
        }
    }
}

/// Decode a JSON body into a response model.
pub(crate) fn decode<T: DeserializeOwned>(body: Value) -> Result<T> {
    Ok(serde_json::from_value(body)?)
}

/// Builds query parameters, skipping values that were not set.
///
/// The API treats a missing filter and an empty filter differently, so unset
/// values must never be serialized as empty strings.
#[derive(Debug, Default, Clone)]
pub struct Query {
    pairs: Vec<(&'static str, String)>,
}

impl Query {
    /// An empty query.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a parameter.
    #[must_use]
    #[allow(clippy::needless_pass_by_value)] // accepts both `String` and `&str` without an allocation
    pub fn push(mut self, key: &'static str, value: impl ToString) -> Self {
        self.pairs.push((key, value.to_string()));
        self
    }

    /// Add a parameter only when it has a value.
    #[must_use]
    pub fn push_opt<T: ToString>(self, key: &'static str, value: Option<T>) -> Self {
        match value {
            Some(value) => self.push(key, value),
            None => self,
        }
    }

    /// True when no parameter was added.
    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }

    /// The parameters, ready for [`Client::get_with`].
    pub fn pairs(&self) -> &[(&'static str, String)] {
        &self.pairs
    }
}

/// Configures a [`Client`] before it is built.
#[derive(Debug, Clone)]
pub struct ClientBuilder {
    base_url: String,
    timeout: Duration,
    user_agent: String,
}

impl Default for ClientBuilder {
    fn default() -> Self {
        Self {
            base_url: DEFAULT_BASE_URL.to_owned(),
            timeout: DEFAULT_TIMEOUT,
            user_agent: DEFAULT_USER_AGENT.to_owned(),
        }
    }
}

impl ClientBuilder {
    /// Point the client at a different host, such as a local mock server.
    #[must_use]
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    /// Change the per-request timeout.
    #[must_use]
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Change the reported `User-Agent`.
    #[must_use]
    pub fn user_agent(mut self, user_agent: impl Into<String>) -> Self {
        self.user_agent = user_agent.into();
        self
    }

    /// Authenticate as a user, with the account email and an API token.
    pub fn credentials(
        self,
        username: impl Into<String>,
        token: impl Into<String>,
    ) -> Result<Client> {
        let username = username.into();
        let token = token.into();
        if username.trim().is_empty() {
            return Err(Error::Config("username must not be empty".to_owned()));
        }
        if token.trim().is_empty() {
            return Err(Error::Config("token must not be empty".to_owned()));
        }

        self.build(Auth::Basic { username, token })
    }

    /// Authenticate with a domain API key.
    pub fn api_key(self, key: impl Into<String>, secret: impl Into<String>) -> Result<Client> {
        let key = key.into();
        let secret = secret.into();
        if key.trim().is_empty() {
            return Err(Error::Config("API key must not be empty".to_owned()));
        }
        if secret.trim().is_empty() {
            return Err(Error::Config("API secret must not be empty".to_owned()));
        }

        self.build(Auth::ApiKey { key, secret })
    }

    fn build(self, auth: Auth) -> Result<Client> {
        let http = reqwest::Client::builder()
            .timeout(self.timeout)
            .user_agent(self.user_agent)
            .build()?;

        Ok(Client {
            http,
            base_url: self.base_url.trim_end_matches('/').to_owned(),
            auth,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_credentials_are_rejected() {
        let error = Client::try_new("", "token").expect_err("empty username must fail");
        assert!(matches!(error, Error::Config(_)));

        let error = Client::try_new("me@example.com", " ").expect_err("blank token must fail");
        assert!(matches!(error, Error::Config(_)));
    }

    #[test]
    fn empty_api_key_is_rejected() {
        let error = ClientBuilder::default()
            .api_key("", "secret")
            .expect_err("empty key must fail");
        assert!(matches!(error, Error::Config(_)));
    }

    #[test]
    fn secrets_never_appear_in_debug_output() {
        let client = Client::with_api_key("key_a1b2", "super-secret-value");
        let rendered = format!("{client:?}");

        assert!(!rendered.contains("super-secret-value"), "{rendered}");
        assert!(rendered.contains("ApiKey"), "{rendered}");

        let client = Client::new("me@example.com", "another-secret");
        let rendered = format!("{client:?}");

        assert!(!rendered.contains("another-secret"), "{rendered}");
        assert!(rendered.contains("me@example.com"), "{rendered}");
    }

    #[test]
    fn base_url_trailing_slash_is_removed() {
        let client = ClientBuilder::default()
            .base_url("http://localhost:8080/")
            .credentials("me@example.com", "token")
            .expect("valid client");

        assert_eq!(client.base_url(), "http://localhost:8080");
    }

    #[test]
    fn url_encodes_path_segments() {
        let client = Client::new("me@example.com", "token");
        let url = client
            .url(&["api", "domains", "exa mple.com"])
            .expect("valid url");

        assert_eq!(
            url.as_str(),
            "https://smtp-app.kirim.email/api/domains/exa%20mple.com"
        );
    }
}
