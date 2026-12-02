//! Transactional email endpoints.

use reqwest::multipart::{Form, Part};

use crate::client::Client;
use crate::error::{Error, Result};
use crate::models::{Attachment, MessageSent};

/// The API accepts at most this many attachments per email.
pub const MAX_ATTACHMENTS: usize = 10;

/// The API accepts at most this much attachment data per email, in bytes.
pub const MAX_ATTACHMENT_BYTES: usize = 25 * 1024 * 1024;

/// A transactional email with inline content.
///
/// ```no_run
/// # async fn run() -> kirimemail_smtp_sdk::Result<()> {
/// use kirimemail_smtp_sdk::{Client, Email};
///
/// let client = Client::new("you@example.com", "your-api-token");
/// let email = Email::new(
///     "noreply@example.com",
///     vec!["customer@example.org".to_owned()],
///     "Your order",
///     "Thanks for your order.",
/// )
/// .html("<p>Thanks for your order.</p>");
///
/// let receipt = client.messages().send("example.com", &email).await?;
/// println!("{:?}", receipt.data.and_then(|data| data.message_id));
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct Email {
    /// The sender address; must belong to the authenticated domain.
    pub from: String,
    /// An optional sender display name.
    pub from_name: Option<String>,
    /// One to a thousand recipients.
    pub to: Vec<String>,
    /// The subject line.
    pub subject: String,
    /// The plain-text body. Required by the API as a fallback.
    pub text: String,
    /// The HTML body.
    pub html: Option<String>,
    /// The `Reply-To` address.
    pub reply_to: Option<String>,
    /// Extra MIME headers.
    pub headers: Option<serde_json::Value>,
    /// Files to attach.
    pub attachments: Vec<Attachment>,
    /// Attachment processing options, sent as JSON.
    pub attachment_options: Option<serde_json::Value>,
}

impl Email {
    /// Build an email from the values the API requires.
    #[must_use]
    pub fn new(
        from: impl Into<String>,
        to: Vec<String>,
        subject: impl Into<String>,
        text: impl Into<String>,
    ) -> Self {
        Self {
            from: from.into(),
            from_name: None,
            to,
            subject: subject.into(),
            text: text.into(),
            html: None,
            reply_to: None,
            headers: None,
            attachments: Vec::new(),
            attachment_options: None,
        }
    }

    /// Set the HTML body.
    #[must_use]
    pub fn html(mut self, html: impl Into<String>) -> Self {
        self.html = Some(html.into());
        self
    }

    /// Set the sender display name.
    #[must_use]
    pub fn from_name(mut self, from_name: impl Into<String>) -> Self {
        self.from_name = Some(from_name.into());
        self
    }

    /// Set the `Reply-To` address.
    #[must_use]
    pub fn reply_to(mut self, reply_to: impl Into<String>) -> Self {
        self.reply_to = Some(reply_to.into());
        self
    }

    /// Add extra MIME headers.
    #[must_use]
    pub fn headers(mut self, headers: serde_json::Value) -> Self {
        self.headers = Some(headers);
        self
    }

    /// Attach a file.
    #[must_use]
    pub fn attach(mut self, attachment: Attachment) -> Self {
        self.attachments.push(attachment);
        self
    }

    /// Set attachment processing options.
    #[must_use]
    pub fn attachment_options(mut self, options: serde_json::Value) -> Self {
        self.attachment_options = Some(options);
        self
    }

    /// Check the locally enforceble limits before a request is made.
    fn validate(&self) -> Result<()> {
        if self.from.trim().is_empty() {
            return Err(Error::Config("from must not be empty".to_owned()));
        }
        if self.to.is_empty() {
            return Err(Error::Config(
                "at least one recipient is required".to_owned(),
            ));
        }
        if self.to.len() > 1000 {
            return Err(Error::Config(
                "the API accepts at most 1000 recipients per email".to_owned(),
            ));
        }
        if self.subject.trim().is_empty() {
            return Err(Error::Config("subject must not be empty".to_owned()));
        }
        if self.text.trim().is_empty() {
            return Err(Error::Config(
                "text is required as a fallback for clients that cannot render HTML".to_owned(),
            ));
        }
        validate_attachments(&self.attachments)
    }
}

/// A transactional email built from a saved template.
#[derive(Debug, Clone)]
pub struct TemplateEmail {
    /// The template GUID.
    pub template_guid: String,
    /// One to a thousand recipients.
    pub to: Vec<String>,
    /// The sender address; defaults to `noreply@{domain}` when omitted.
    pub from: Option<String>,
    /// An optional sender display name.
    pub from_name: Option<String>,
    /// Values for the `{{variable}}` placeholders in the template.
    pub variables: Option<serde_json::Value>,
    /// The `Reply-To` address.
    pub reply_to: Option<String>,
    /// Extra MIME headers.
    pub headers: Option<serde_json::Value>,
    /// Files to attach.
    pub attachments: Vec<Attachment>,
    /// Attachment processing options, sent as JSON.
    pub attachment_options: Option<serde_json::Value>,
}

impl TemplateEmail {
    /// Build an email from the values the API requires.
    #[must_use]
    pub fn new(template_guid: impl Into<String>, to: Vec<String>) -> Self {
        Self {
            template_guid: template_guid.into(),
            to,
            from: None,
            from_name: None,
            variables: None,
            reply_to: None,
            headers: None,
            attachments: Vec::new(),
            attachment_options: None,
        }
    }

    /// Set the sender address.
    #[must_use]
    pub fn from(mut self, from: impl Into<String>) -> Self {
        self.from = Some(from.into());
        self
    }

    /// Set the sender display name.
    #[must_use]
    pub fn from_name(mut self, from_name: impl Into<String>) -> Self {
        self.from_name = Some(from_name.into());
        self
    }

    /// Set the template variables.
    #[must_use]
    pub fn variables(mut self, variables: serde_json::Value) -> Self {
        self.variables = Some(variables);
        self
    }

    /// Set the `Reply-To` address.
    #[must_use]
    pub fn reply_to(mut self, reply_to: impl Into<String>) -> Self {
        self.reply_to = Some(reply_to.into());
        self
    }

    /// Add extra MIME headers.
    #[must_use]
    pub fn headers(mut self, headers: serde_json::Value) -> Self {
        self.headers = Some(headers);
        self
    }

    /// Attach a file.
    #[must_use]
    pub fn attach(mut self, attachment: Attachment) -> Self {
        self.attachments.push(attachment);
        self
    }

    /// Set attachment processing options.
    #[must_use]
    pub fn attachment_options(mut self, options: serde_json::Value) -> Self {
        self.attachment_options = Some(options);
        self
    }

    fn validate(&self) -> Result<()> {
        if self.template_guid.trim().is_empty() {
            return Err(Error::Config("template_guid must not be empty".to_owned()));
        }
        if self.to.is_empty() {
            return Err(Error::Config(
                "at least one recipient is required".to_owned(),
            ));
        }
        if self.to.len() > 1000 {
            return Err(Error::Config(
                "the API accepts at most 1000 recipients per email".to_owned(),
            ));
        }
        validate_attachments(&self.attachments)
    }
}

/// Reject attachments the API would reject anyway, with a clearer message.
fn validate_attachments(attachments: &[Attachment]) -> Result<()> {
    if attachments.len() > MAX_ATTACHMENTS {
        return Err(Error::Config(format!(
            "the API accepts at most {MAX_ATTACHMENTS} attachments per email"
        )));
    }

    let total: usize = attachments.iter().map(|a| a.content.len()).sum();
    if total > MAX_ATTACHMENT_BYTES {
        return Err(Error::Config(format!(
            "attachments total {total} bytes, above the {MAX_ATTACHMENT_BYTES} byte limit"
        )));
    }

    Ok(())
}

/// Append recipients as `to[0]`, `to[1]`, ... which is how the API reads arrays.
fn push_recipients(form: Form, field: &str, recipients: &[String]) -> Form {
    let mut form = form;
    for (index, recipient) in recipients.iter().enumerate() {
        form = form.text(format!("{field}[{index}]"), recipient.clone());
    }
    form
}

/// Append attachments as repeated `attachments` parts.
fn push_attachments(form: Form, attachments: &[Attachment]) -> Result<Form> {
    let mut form = form;
    for attachment in attachments {
        let mut part =
            Part::bytes(attachment.content.clone()).file_name(attachment.filename.clone());
        if let Some(content_type) = &attachment.content_type {
            part = part.mime_str(content_type)?;
        }
        form = form.part("attachments", part);
    }

    Ok(form)
}

/// Transactional email endpoints.
#[derive(Debug, Clone, Copy)]
pub struct MessagesApi<'a> {
    client: &'a Client,
}

impl<'a> MessagesApi<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Send an email with inline content.
    pub async fn send(&self, domain: &str, email: &Email) -> Result<MessageSent> {
        email.validate()?;

        let mut form = Form::new()
            .text("from", email.from.clone())
            .text("subject", email.subject.clone())
            .text("text", email.text.clone());
        form = push_recipients(form, "to", &email.to);

        if let Some(from_name) = &email.from_name {
            form = form.text("from_name", from_name.clone());
        }
        if let Some(html) = &email.html {
            form = form.text("html", html.clone());
        }
        if let Some(reply_to) = &email.reply_to {
            form = form.text("reply_to", reply_to.clone());
        }
        if let Some(headers) = &email.headers {
            form = form.text("headers", serde_json::to_string(headers)?);
        }
        if let Some(options) = &email.attachment_options {
            form = form.text("attachment_options", serde_json::to_string(options)?);
        }
        form = push_attachments(form, &email.attachments)?;

        let url = self.client.url(&["api", "domains", domain, "message"])?;
        let body = self
            .client
            .execute(self.client.http().post(url).multipart(form))
            .await?;

        Ok(serde_json::from_value(body)?)
    }

    /// Send an email built from a saved template.
    pub async fn send_template(&self, domain: &str, email: &TemplateEmail) -> Result<MessageSent> {
        email.validate()?;

        let mut form = Form::new().text("template_guid", email.template_guid.clone());
        form = push_recipients(form, "to", &email.to);

        if let Some(from) = &email.from {
            form = form.text("from", from.clone());
        }
        if let Some(from_name) = &email.from_name {
            form = form.text("from_name", from_name.clone());
        }
        if let Some(variables) = &email.variables {
            form = form.text("variables", serde_json::to_string(variables)?);
        }
        if let Some(reply_to) = &email.reply_to {
            form = form.text("reply_to", reply_to.clone());
        }
        if let Some(headers) = &email.headers {
            form = form.text("headers", serde_json::to_string(headers)?);
        }
        if let Some(options) = &email.attachment_options {
            form = form.text("attachment_options", serde_json::to_string(options)?);
        }
        form = push_attachments(form, &email.attachments)?;

        let url = self
            .client
            .url(&["api", "domains", domain, "message", "template"])?;
        let body = self
            .client
            .execute(self.client.http().post(url).multipart(form))
            .await?;

        Ok(serde_json::from_value(body)?)
    }
}
