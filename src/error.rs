//! Every error the SDK can return.

use serde_json::Value;

/// Convenience alias used throughout the crate.
pub type Result<T> = std::result::Result<T, Error>;

/// A failure raised while talking to the Kirim.Email API.
///
/// The variants separate problems that need different handling: transport
/// failures are usually retryable, `Api` failures carry a status code and a
/// server-supplied message, and `Config` failures are programming errors.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The request could not be sent, or the response could not be read.
    #[error("transport error: {0}")]
    Transport(#[from] reqwest::Error),

    /// A response body was not the JSON the SDK expected.
    #[error("could not decode the response body: {0}")]
    Decode(#[from] serde_json::Error),

    /// The client was built with an unusable configuration.
    #[error("invalid configuration: {0}")]
    Config(String),

    /// The API rejected the request with a non-2xx status.
    #[error("API error (HTTP {status}): {message}")]
    Api {
        /// The HTTP status code.
        status: u16,
        /// The human readable message the API supplied.
        message: String,
        /// Field-level validation details, when the API supplied them.
        details: Option<Value>,
        /// The raw response body, kept for debugging and logging.
        body: Value,
    },
}

impl Error {
    /// The HTTP status code, for the `Api` variant only.
    pub fn status(&self) -> Option<u16> {
        match self {
            Error::Api { status, .. } => Some(*status),
            _ => None,
        }
    }

    /// The server-supplied message, for the `Api` variant only.
    pub fn api_message(&self) -> Option<&str> {
        match self {
            Error::Api { message, .. } => Some(message),
            _ => None,
        }
    }

    /// Field-level validation details, when the API reported any.
    pub fn details(&self) -> Option<&Value> {
        match self {
            Error::Api { details, .. } => details.as_ref(),
            _ => None,
        }
    }

    /// The raw response body, for the `Api` variant only.
    pub fn body(&self) -> Option<&Value> {
        match self {
            Error::Api { body, .. } => Some(body),
            _ => None,
        }
    }

    /// True when the status code matches.
    pub fn is_status(&self, status: u16) -> bool {
        self.status() == Some(status)
    }

    /// The credentials were missing, wrong, or revoked.
    pub fn is_unauthorized(&self) -> bool {
        self.is_status(401)
    }

    /// The credentials are valid but lack the required scope.
    pub fn is_forbidden(&self) -> bool {
        self.is_status(403)
    }

    /// The domain or resource does not exist.
    pub fn is_not_found(&self) -> bool {
        self.is_status(404)
    }

    /// The domain already exists.
    pub fn is_conflict(&self) -> bool {
        self.is_status(409)
    }

    /// The request body failed server-side validation (422).
    pub fn is_validation_error(&self) -> bool {
        self.is_status(422)
    }

    /// A rate limit was hit, so the request should be retried later.
    pub fn is_rate_limited(&self) -> bool {
        self.is_status(429)
    }

    /// The API failed while handling the request, so a retry may succeed.
    pub fn is_server_error(&self) -> bool {
        matches!(self.status(), Some(500..=599))
    }

    /// A DNS lookup failed temporarily (503) during domain verification.
    ///
    /// These are expected right after changing DNS records; retry with backoff.
    pub fn is_temporary_dns_failure(&self) -> bool {
        self.is_status(503)
    }

    /// True when a plain retry of the same request may succeed.
    pub fn is_retryable(&self) -> bool {
        matches!(self, Error::Transport(_)) || self.is_rate_limited() || self.is_server_error()
    }

    /// Build an `Api` error from a status code and a decoded body.
    pub(crate) fn from_api(status: u16, body: Value) -> Self {
        let message = body
            .get("message")
            .and_then(Value::as_str)
            .map_or_else(|| status_message(status).to_owned(), str::to_owned);
        let details = body.get("errors").cloned().filter(|value| !value.is_null());

        Error::Api {
            status,
            message,
            details,
            body,
        }
    }
}

/// The human readable form of an empty API error, mirroring the docs.
fn status_message(status: u16) -> &'static str {
    match status {
        400 => "The request was malformed.",
        401 => "Authentication failed. Check your username, API key, or token.",
        403 => "The credentials are valid but lack the required scope.",
        404 => "The requested resource was not found.",
        409 => "The resource already exists.",
        422 => "The request failed validation.",
        429 => "Too many requests. Retry with backoff.",
        500 => "The API failed to process the request.",
        503 => "The service is temporarily unavailable. Try again shortly.",
        _ => "The request failed.",
    }
}
