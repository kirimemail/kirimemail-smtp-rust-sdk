//! Suppression endpoints.

use serde::Serialize;
use serde_json::Value;

use crate::client::{Client, Query};
use crate::error::{Error, Result};
use crate::models::{ApiResponse, SuppressionCreated, SuppressionsList};

/// Which recipients a suppression entry targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SuppressionRecipientType {
    /// A single email address.
    Email,
    /// A whole domain.
    Domain,
}

impl SuppressionRecipientType {
    /// The wire value the API expects.
    pub fn as_str(&self) -> &'static str {
        match self {
            SuppressionRecipientType::Email => "email",
            SuppressionRecipientType::Domain => "domain",
        }
    }
}

/// The suppression list to read, when one list is addressed directly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuppressionList {
    /// Addresses that unsubscribed.
    Unsubscribes,
    /// Addresses that bounced.
    Bounces,
    /// Addresses that were explicitly allowed.
    Whitelist,
}

impl SuppressionList {
    fn segment(self) -> &'static str {
        match self {
            SuppressionList::Unsubscribes => "unsubscribes",
            SuppressionList::Bounces => "bounces",
            SuppressionList::Whitelist => "whitelist",
        }
    }
}

/// An entry to add to the whitelist.
#[derive(Debug, Clone, Serialize)]
pub struct WhitelistEntry {
    /// The email address or domain to allow.
    pub recipient: String,
    /// Whether `recipient` is an email address or a domain.
    pub recipient_type: SuppressionRecipientType,
    /// An optional note explaining why the entry exists.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl WhitelistEntry {
    /// Allow one email address.
    #[must_use]
    pub fn email(recipient: impl Into<String>) -> Self {
        Self {
            recipient: recipient.into(),
            recipient_type: SuppressionRecipientType::Email,
            description: None,
        }
    }

    /// Allow every address on a domain.
    #[must_use]
    pub fn domain(recipient: impl Into<String>) -> Self {
        Self {
            recipient: recipient.into(),
            recipient_type: SuppressionRecipientType::Domain,
            description: None,
        }
    }

    /// Add a note.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// Suppression endpoints: unsubscribes, bounces, and the whitelist.
///
/// Deleting a list removes every entry in it, so prefer the API's filter options
/// when only one recipient should be removed.
#[derive(Debug, Clone, Copy)]
pub struct SuppressionsApi<'a> {
    client: &'a Client,
}

impl<'a> SuppressionsApi<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// List every suppression of a domain.
    ///
    /// `suppression_type` filters by `unsubscribe`, `bounce`, or `whitelist`.
    pub async fn list(
        &self,
        domain: &str,
        suppression_type: Option<&str>,
        search: Option<&str>,
        page: Option<u32>,
        per_page: Option<u32>,
    ) -> Result<SuppressionsList> {
        let query = Query::new()
            .push_opt("type", suppression_type)
            .push_opt("search", search)
            .push_opt("page", page)
            .push_opt("per_page", per_page);

        self.client
            .get_with(&["api", "domains", domain, "suppressions"], query.pairs())
            .await
    }

    /// List the entries of one suppression list.
    pub async fn list_segment(
        &self,
        domain: &str,
        list: SuppressionList,
        search: Option<&str>,
        page: Option<u32>,
        per_page: Option<u32>,
    ) -> Result<SuppressionsList> {
        let query = Query::new()
            .push_opt("search", search)
            .push_opt("page", page)
            .push_opt("per_page", per_page);

        self.client
            .get_with(
                &["api", "domains", domain, "suppressions", list.segment()],
                query.pairs(),
            )
            .await
    }

    /// List unsubscribed recipients.
    pub async fn list_unsubscribes(&self, domain: &str) -> Result<SuppressionsList> {
        self.list_segment(domain, SuppressionList::Unsubscribes, None, None, None)
            .await
    }

    /// List bounced recipients.
    pub async fn list_bounces(&self, domain: &str) -> Result<SuppressionsList> {
        self.list_segment(domain, SuppressionList::Bounces, None, None, None)
            .await
    }

    /// List whitelisted recipients.
    pub async fn list_whitelist(&self, domain: &str) -> Result<SuppressionsList> {
        self.list_segment(domain, SuppressionList::Whitelist, None, None, None)
            .await
    }

    /// Remove every unsubscribe entry of a domain.
    pub async fn delete_unsubscribes(&self, domain: &str) -> Result<ApiResponse<Value>> {
        self.client
            .delete(&["api", "domains", domain, "suppressions", "unsubscribes"])
            .await
    }

    /// Remove every bounce entry of a domain.
    pub async fn delete_bounces(&self, domain: &str) -> Result<ApiResponse<Value>> {
        self.client
            .delete(&["api", "domains", domain, "suppressions", "bounces"])
            .await
    }

    /// Remove every whitelist entry of a domain.
    pub async fn delete_whitelist(&self, domain: &str) -> Result<ApiResponse<Value>> {
        self.client
            .delete(&["api", "domains", domain, "suppressions", "whitelist"])
            .await
    }

    /// Allow a recipient even when it appears on another suppression list.
    pub async fn create_whitelist(
        &self,
        domain: &str,
        entry: WhitelistEntry,
    ) -> Result<SuppressionCreated> {
        if entry.recipient.trim().is_empty() {
            return Err(Error::Config(
                "a whitelist entry needs a recipient".to_owned(),
            ));
        }

        let body = serde_json::to_value(&entry)?;
        self.client
            .post(
                &["api", "domains", domain, "suppressions", "whitelist"],
                body,
            )
            .await
    }
}
