//! Shared types for [paperboy](https://github.com/bytebury/paperboy), a
//! microservice that sends emails on your behalf over SMTP.
//!
//! Paperboy ships (eventually) as two things, mirroring geodude:
//!
//! - an **HTTP microservice** that owns the SMTP credentials and sends mail, and
//! - a **Rust client crate** that other services use to ask it to send mail.
//!
//! For now only the server exists. This module holds the request/response
//! shapes that both halves speak, so the client SDK can reuse them when it
//! lands behind the `client` feature (see geodude's `client.rs` for the
//! pattern it will follow).

use serde::{Deserialize, Serialize};

/// A request to send an email. This is the JSON body of `POST /send`.
///
/// `to` is required and may contain many recipients; `cc` and `attachments`
/// default to empty when omitted. Each address accepts either a bare email
/// (`alice@example.com`) or a named mailbox (`Alice <alice@example.com>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendEmailRequest {
    /// The email subject line.
    pub subject: String,
    /// The email body. Plain text by default; set `html` to `true` to send it
    /// as an HTML body instead.
    pub body: String,
    /// Recipients. At least one is required.
    pub to: Vec<String>,
    /// Carbon-copy recipients.
    #[serde(default)]
    pub cc: Vec<String>,
    /// File attachments.
    #[serde(default)]
    pub attachments: Vec<Attachment>,
    /// Optional override for the From address. Falls back to the server's
    /// `SMTP_FROM` when omitted.
    #[serde(default)]
    pub from: Option<String>,
    /// Treat `body` as HTML (`text/html`) instead of plain text.
    #[serde(default)]
    pub html: bool,
}

/// A single file attachment. `content` is the file's bytes encoded as standard
/// (RFC 4648) base64.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attachment {
    /// The filename shown to the recipient, e.g. `invoice.pdf`.
    pub filename: String,
    /// The MIME type of the attachment, e.g. `application/pdf`.
    pub content_type: String,
    /// The attachment's bytes, base64-encoded.
    pub content: String,
}

/// The JSON returned by `POST /send` on success.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendEmailResponse {
    pub status: String,
    pub message: String,
}

/// The JSON returned by paperboy on error: `{"error": "..."}`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub error: String,
}
