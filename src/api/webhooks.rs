//! Webhook endpoints.

use serde::Serialize;
use serde_json::Value;

use crate::client::{Client, Query};
use crate::error::{Error, Result};
use crate::models::{ApiResponse, Webhook, WebhookCreated, WebhookTest, WebhooksList};

/// The events a webhook can subscribe to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WebhookEvent {
    /// The message was queued for delivery.
    Queued,
    /// The message was handed to the remote server.
    Send,
    /// The remote server accepted the message.
    Delivered,
    /// The remote server rejected the message permanently.
    Bounced,
    /// Delivery failed.
    Failed,
    /// The message was rejected and will not be retried.
    PermanentFail,
    /// The recipient opened the message.
    Opened,
    /// The recipient clicked a tracked link.
    Clicked,
    /// The recipient unsubscribed.
    Unsubscribed,
    /// Delivery failed temporarily.
    TemporaryFail,
    /// Delivery was deferred by the remote server.
    Deferred,
}

impl WebhookEvent {
    /// The wire value the API expects.
    pub fn as_str(&self) -> &'static str {
        match self {
            WebhookEvent::Queued => "queued",
            WebhookEvent::Send => "send",
            WebhookEvent::Delivered => "delivered",
            WebhookEvent::Bounced => "bounced",
            WebhookEvent::Failed => "failed",
            WebhookEvent::PermanentFail => "permanent_fail",
            WebhookEvent::Opened => "opened",
            WebhookEvent::Clicked => "clicked",
            WebhookEvent::Unsubscribed => "unsubscribed",
            WebhookEvent::TemporaryFail => "temporary_fail",
            WebhookEvent::Deferred => "deferred",
        }
    }

    /// Parse a wire value, rejecting anything the API does not define.
    pub fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "queued" => WebhookEvent::Queued,
            "send" => WebhookEvent::Send,
            "delivered" => WebhookEvent::Delivered,
            "bounced" => WebhookEvent::Bounced,
            "failed" => WebhookEvent::Failed,
            "permanent_fail" => WebhookEvent::PermanentFail,
            "opened" => WebhookEvent::Opened,
            "clicked" => WebhookEvent::Clicked,
            "unsubscribed" => WebhookEvent::Unsubscribed,
            "temporary_fail" => WebhookEvent::TemporaryFail,
            "deferred" => WebhookEvent::Deferred,
            _ => return None,
        })
    }
}

/// Webhook endpoints.
#[derive(Debug, Clone, Copy)]
pub struct WebhooksApi<'a> {
    client: &'a Client,
}

impl<'a> WebhooksApi<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// List the webhooks of a domain.
    ///
    /// `webhook_type` narrows the list to one event type.
    pub async fn list(
        &self,
        domain: &str,
        webhook_type: Option<WebhookEvent>,
    ) -> Result<WebhooksList> {
        let query = Query::new().push_opt("type", webhook_type.map(|event| event.as_str()));

        self.client
            .get_with(&["api", "domains", domain, "webhooks"], query.pairs())
            .await
    }

    /// Register a webhook.
    pub async fn create(
        &self,
        domain: &str,
        event: WebhookEvent,
        url: &str,
    ) -> Result<WebhookCreated> {
        Self::require_url(url)?;

        self.client
            .post(
                &["api", "domains", domain, "webhooks"],
                serde_json::json!({ "type": event.as_str(), "url": url }),
            )
            .await
    }

    /// Read one webhook.
    pub async fn get(&self, domain: &str, webhook_guid: &str) -> Result<ApiResponse<Webhook>> {
        self.client
            .get(&["api", "domains", domain, "webhooks", webhook_guid])
            .await
    }

    /// Change the event type, the URL, or both.
    pub async fn update(
        &self,
        domain: &str,
        webhook_guid: &str,
        event: Option<WebhookEvent>,
        url: Option<&str>,
    ) -> Result<ApiResponse<Webhook>> {
        if event.is_none() && url.is_none() {
            return Err(Error::Config(
                "a webhook update must change the event type, the URL, or both".to_owned(),
            ));
        }
        if let Some(url) = url {
            Self::require_url(url)?;
        }

        let mut body = serde_json::Map::new();
        if let Some(event) = event {
            body.insert("type".to_owned(), Value::from(event.as_str()));
        }
        if let Some(url) = url {
            body.insert("url".to_owned(), Value::from(url));
        }

        self.client
            .put(
                &["api", "domains", domain, "webhooks", webhook_guid],
                Value::Object(body),
            )
            .await
    }

    /// Delete a webhook.
    pub async fn delete(&self, domain: &str, webhook_guid: &str) -> Result<ApiResponse<Value>> {
        self.client
            .delete(&["api", "domains", domain, "webhooks", webhook_guid])
            .await
    }

    /// Send a test event to a URL, without registering a webhook.
    pub async fn test(&self, domain: &str, url: &str, event: WebhookEvent) -> Result<WebhookTest> {
        Self::require_url(url)?;

        self.client
            .post(
                &["api", "domains", domain, "webhooks", "test"],
                serde_json::json!({ "url": url, "event_type": event.as_str() }),
            )
            .await
    }

    /// Reject URLs the API would reject, with a clearer message.
    fn require_url(url: &str) -> Result<()> {
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return Err(Error::Config(
                "a webhook URL must start with http:// or https://".to_owned(),
            ));
        }

        Ok(())
    }
}
