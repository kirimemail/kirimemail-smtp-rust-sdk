//! Log and log-stream endpoints.

use std::pin::Pin;

use futures_util::{Stream, StreamExt};
use reqwest::header::ACCEPT;

use crate::client::{Client, Query};
use crate::error::{Error, Result};
use crate::models::{LogEntry, LogsList};

/// Filters for a log query.
///
/// Every field is optional; unset fields are omitted from the request so the
/// API applies its own defaults.
#[derive(Debug, Clone, Default)]
pub struct LogFilter {
    /// Only events at or after this timestamp.
    pub start: Option<String>,
    /// Only events at or before this timestamp.
    pub end: Option<String>,
    /// Only events from this sender.
    pub sender: Option<String>,
    /// Only events for this recipient.
    pub recipient: Option<String>,
    /// Only events whose subject contains this text.
    pub subject: Option<String>,
    /// Only events of this type, such as `delivered`.
    pub event_type: Option<String>,
    /// Only events carrying these tags.
    pub tags: Option<String>,
    /// The maximum number of entries to return.
    pub limit: Option<u32>,
    /// The number of entries to skip.
    pub offset: Option<u32>,
}

impl LogFilter {
    /// A filter that matches everything the account can see.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Restrict to events at or after `start`.
    #[must_use]
    pub fn start(mut self, start: impl Into<String>) -> Self {
        self.start = Some(start.into());
        self
    }

    /// Restrict to events at or before `end`.
    #[must_use]
    pub fn end(mut self, end: impl Into<String>) -> Self {
        self.end = Some(end.into());
        self
    }

    /// Restrict to one sender.
    #[must_use]
    pub fn sender(mut self, sender: impl Into<String>) -> Self {
        self.sender = Some(sender.into());
        self
    }

    /// Restrict to one recipient.
    #[must_use]
    pub fn recipient(mut self, recipient: impl Into<String>) -> Self {
        self.recipient = Some(recipient.into());
        self
    }

    /// Restrict by subject text.
    #[must_use]
    pub fn subject(mut self, subject: impl Into<String>) -> Self {
        self.subject = Some(subject.into());
        self
    }

    /// Restrict to one event type.
    #[must_use]
    pub fn event_type(mut self, event_type: impl Into<String>) -> Self {
        self.event_type = Some(event_type.into());
        self
    }

    /// Restrict to events carrying any of these tags.
    #[must_use]
    pub fn tags(mut self, tags: impl Into<String>) -> Self {
        self.tags = Some(tags.into());
        self
    }

    /// Limit how many entries come back.
    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Skip entries, for paging.
    #[must_use]
    pub fn offset(mut self, offset: u32) -> Self {
        self.offset = Some(offset);
        self
    }

    fn to_query(&self) -> Query {
        Query::new()
            .push_opt("start", self.start.clone())
            .push_opt("end", self.end.clone())
            .push_opt("sender", self.sender.clone())
            .push_opt("recipient", self.recipient.clone())
            .push_opt("subject", self.subject.clone())
            .push_opt("event_type", self.event_type.clone())
            .push_opt("tags", self.tags.clone())
            .push_opt("limit", self.limit)
            .push_opt("offset", self.offset)
    }
}

/// Log endpoints, including the real-time stream.
#[derive(Debug, Clone, Copy)]
pub struct LogsApi<'a> {
    client: &'a Client,
}

impl<'a> LogsApi<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Read the log of a domain.
    pub async fn list(&self, domain: &str, filter: &LogFilter) -> Result<LogsList> {
        let query = filter.to_query();
        self.client
            .get_with(&["api", "domains", domain, "log"], query.pairs())
            .await
    }

    /// Read the log of a single message.
    pub async fn get_message(&self, domain: &str, message_guid: &str) -> Result<Vec<LogEntry>> {
        let response: LogsList = self
            .client
            .get(&["api", "domains", domain, "log", message_guid])
            .await?;

        Ok(response.data)
    }

    /// Read the log of a domain, filtered to one event type.
    pub async fn by_event_type(&self, domain: &str, event_type: &str) -> Result<LogsList> {
        self.list(domain, &LogFilter::new().event_type(event_type))
            .await
    }

    /// Read the log of a domain, filtered by tags.
    pub async fn by_tags(&self, domain: &str, tags: &str) -> Result<LogsList> {
        self.list(domain, &LogFilter::new().tags(tags)).await
    }

    /// Follow the log in real time.
    ///
    /// Returns a stream of Server-Sent Events. Dropping the stream closes the
    /// connection. The stream ends when the API closes it or sends `[DONE]`.
    ///
    /// ```no_run
    /// # async fn run() -> kirimemail_smtp_sdk::Result<()> {
    /// use futures_util::StreamExt;
    /// use kirimemail_smtp_sdk::{Client, LogFilter};
    ///
    /// let client = Client::new("you@example.com", "your-api-token");
    /// let mut stream = client.logs().stream("example.com", &LogFilter::new()).await?;
    ///
    /// while let Some(entry) = stream.next().await {
    ///     let entry = entry?;
    ///     println!("{:?} {:?}", entry.event_type, entry.recipient);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn stream(
        &self,
        domain: &str,
        filter: &LogFilter,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<LogEntry>> + Send>>> {
        let mut url = self
            .client
            .url(&["api", "domains", domain, "log", "stream"])?;
        {
            let mut pairs = url.query_pairs_mut();
            for (key, value) in filter.to_query().pairs() {
                pairs.append_pair(key, value);
            }
        }

        let request = self
            .client
            .http()
            .get(url)
            .header(ACCEPT, "text/event-stream");
        let response = self.client.execute_raw(request).await?;

        Ok(Box::pin(futures_util::stream::unfold(
            (response.bytes_stream(), String::new()),
            |(mut stream, mut buffer)| async move {
                loop {
                    if let Some(index) = buffer.find('\n') {
                        let line: String = buffer.drain(..=index).collect();
                        let line = line.trim_end_matches(['\r', '\n']);

                        if let Some(data) = line.strip_prefix("data:") {
                            let data = data.trim();
                            if data.is_empty() {
                                continue;
                            }
                            if data == "[DONE]" {
                                return None;
                            }

                            let entry = serde_json::from_str::<LogEntry>(data).map_err(Error::from);
                            return Some((entry, (stream, buffer)));
                        }

                        continue;
                    }

                    match stream.next().await {
                        Some(Ok(chunk)) => {
                            buffer.push_str(&String::from_utf8_lossy(&chunk));
                        }
                        Some(Err(error)) => {
                            return Some((Err(Error::Transport(error)), (stream, buffer)));
                        }
                        None => return None,
                    }
                }
            },
        )))
    }
}
