//! Crisol's infrastructure for talking to the outside and handling files:
//! the HTTP client and its egress policy, SMTP delivery, PDF merging, image
//! processing and MIME sniffing. Nothing here touches the database; modules
//! read their settings and call these.

mod delivery_failure;
mod files;
mod http;
mod smtp;
mod transport_error;

pub use delivery_failure::DeliveryFailure;
pub use files::{ImageProcessor, MimeSniffer, PdfMerger};
pub use http::{EgressPolicy, EgressResolver, HttpClient, HttpRequest, HttpResponse};
pub use smtp::{OutgoingAttachment, OutgoingEmail, SmtpDelivery, SmtpSettings};
pub use transport_error::TransportError;
