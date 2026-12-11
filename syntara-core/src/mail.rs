use crate::config::MailConfig;
use crate::error::SyntaraError;
use lettre::message::{header::ContentType, Attachment, Mailbox, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use std::path::PathBuf;

pub struct Mailer {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    default_from: Mailbox,
}

impl Mailer {
    pub fn new(config: &MailConfig) -> Result<Self, SyntaraError> {
        let creds = Credentials::new(config.username.clone(), config.password.clone());

        let transport = match config.encryption.as_str() {
            "tls" => AsyncSmtpTransport::<Tokio1Executor>::relay(&config.host)
                .map_err(|e| SyntaraError::Config(format!("SMTP config error: {e}")))?
                .port(config.port)
                .credentials(creds)
                .build(),
            "starttls" => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&config.host)
                .map_err(|e| SyntaraError::Config(format!("SMTP config error: {e}")))?
                .port(config.port)
                .credentials(creds)
                .build(),
            _ => AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&config.host)
                .port(config.port)
                .build(),
        };

        let default_from: Mailbox = format!("{} <{}>", config.from_name, config.from_address)
            .parse()
            .map_err(|e| SyntaraError::Config(format!("Invalid from address: {e}")))?;

        Ok(Self {
            transport,
            default_from,
        })
    }

    pub fn compose(&self) -> MailBuilder {
        MailBuilder {
            from: Some(self.default_from.clone()),
            to: Vec::new(),
            cc: Vec::new(),
            bcc: Vec::new(),
            subject: String::new(),
            text_body: None,
            html_body: None,
            attachments: Vec::new(),
        }
    }

    pub async fn send(&self, mail: BuiltMail) -> Result<(), SyntaraError> {
        self.transport
            .send(mail.0)
            .await
            .map_err(|e| SyntaraError::Internal(format!("Failed to send email: {e}")))?;
        Ok(())
    }
}

pub struct MailBuilder {
    from: Option<Mailbox>,
    to: Vec<Mailbox>,
    cc: Vec<Mailbox>,
    bcc: Vec<Mailbox>,
    subject: String,
    text_body: Option<String>,
    html_body: Option<String>,
    attachments: Vec<(String, Vec<u8>, ContentType)>,
}

pub struct BuiltMail(Message);

impl MailBuilder {
    pub fn from(mut self, addr: &str) -> Result<Self, SyntaraError> {
        self.from = Some(
            addr.parse()
                .map_err(|e| SyntaraError::BadRequest(format!("Invalid from address: {e}")))?,
        );
        Ok(self)
    }

    pub fn to(mut self, addr: &str) -> Result<Self, SyntaraError> {
        self.to.push(
            addr.parse()
                .map_err(|e| SyntaraError::BadRequest(format!("Invalid to address: {e}")))?,
        );
        Ok(self)
    }

    pub fn cc(mut self, addr: &str) -> Result<Self, SyntaraError> {
        self.cc.push(
            addr.parse()
                .map_err(|e| SyntaraError::BadRequest(format!("Invalid cc address: {e}")))?,
        );
        Ok(self)
    }

    pub fn bcc(mut self, addr: &str) -> Result<Self, SyntaraError> {
        self.bcc.push(
            addr.parse()
                .map_err(|e| SyntaraError::BadRequest(format!("Invalid bcc address: {e}")))?,
        );
        Ok(self)
    }

    pub fn subject(mut self, subject: impl Into<String>) -> Self {
        self.subject = subject.into();
        self
    }

    pub fn body_text(mut self, text: impl Into<String>) -> Self {
        self.text_body = Some(text.into());
        self
    }

    pub fn body_html(mut self, html: impl Into<String>) -> Self {
        self.html_body = Some(html.into());
        self
    }

    pub fn attach_file(mut self, path: PathBuf) -> Result<Self, SyntaraError> {
        let filename = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let data = std::fs::read(&path)
            .map_err(|e| SyntaraError::Internal(format!("Failed to read attachment: {e}")))?;
        let content_type =
            ContentType::parse("application/octet-stream").unwrap();
        self.attachments.push((filename, data, content_type));
        Ok(self)
    }

    pub fn attach_bytes(
        mut self,
        filename: impl Into<String>,
        data: Vec<u8>,
        mime_type: &str,
    ) -> Self {
        let content_type = ContentType::parse(mime_type)
            .unwrap_or_else(|_| ContentType::parse("application/octet-stream").unwrap());
        self.attachments.push((filename.into(), data, content_type));
        self
    }

    pub fn build(self) -> Result<BuiltMail, SyntaraError> {
        let from = self
            .from
            .ok_or_else(|| SyntaraError::BadRequest("From address is required".into()))?;

        if self.to.is_empty() {
            return Err(SyntaraError::BadRequest(
                "At least one recipient is required".into(),
            ));
        }

        let mut builder = Message::builder()
            .from(from)
            .subject(self.subject);

        for addr in self.to {
            builder = builder.to(addr);
        }
        for addr in self.cc {
            builder = builder.cc(addr);
        }
        for addr in self.bcc {
            builder = builder.bcc(addr);
        }

        let message = if self.attachments.is_empty() {
            match (self.text_body, self.html_body) {
                (Some(text), Some(html)) => builder
                    .multipart(MultiPart::alternative_plain_html(text, html))
                    .map_err(|e| SyntaraError::Internal(format!("Failed to build email: {e}")))?,
                (Some(text), None) => builder
                    .body(text)
                    .map_err(|e| SyntaraError::Internal(format!("Failed to build email: {e}")))?,
                (None, Some(html)) => builder
                    .header(ContentType::TEXT_HTML)
                    .body(html)
                    .map_err(|e| SyntaraError::Internal(format!("Failed to build email: {e}")))?,
                (None, None) => builder
                    .body(String::new())
                    .map_err(|e| SyntaraError::Internal(format!("Failed to build email: {e}")))?,
            }
        } else {
            let mut multi = match (self.text_body, self.html_body) {
                (Some(text), Some(html)) => {
                    MultiPart::mixed().multipart(MultiPart::alternative_plain_html(text, html))
                }
                (Some(text), None) => {
                    MultiPart::mixed().singlepart(SinglePart::plain(text))
                }
                (None, Some(html)) => {
                    MultiPart::mixed().singlepart(SinglePart::html(html))
                }
                (None, None) => MultiPart::mixed().singlepart(SinglePart::plain(String::new())),
            };

            for (filename, data, content_type) in self.attachments {
                let attachment = Attachment::new(filename).body(data, content_type);
                multi = multi.singlepart(attachment);
            }

            builder
                .multipart(multi)
                .map_err(|e| SyntaraError::Internal(format!("Failed to build email: {e}")))?
        };

        Ok(BuiltMail(message))
    }
}
