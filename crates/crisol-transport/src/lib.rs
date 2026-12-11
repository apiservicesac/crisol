//! Talking to the outside (HTTP, SMTP) and handling files.

mod delivery_failure;
mod files;
mod http;
mod smtp;
mod transport_error;

pub use delivery_failure::DeliveryFailure;
pub use files::{ImageProcessor, MimeSniffer, PdfMerger};
pub use http::{EgressPolicy, HttpClient, HttpRequest, HttpResponse};
pub use smtp::{OutgoingAttachment, OutgoingEmail, SmtpDelivery, SmtpSettings};
pub use transport_error::TransportError;
