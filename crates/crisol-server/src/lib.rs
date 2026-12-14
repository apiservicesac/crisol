//! HTTP server: the JSON API, file contents and the web client.

mod api_error;
mod api_result;
mod bus;
mod content;
mod crisol_server;
mod endpoints;
mod http;
mod interface_groups;
mod module_operations;
mod openapi;
mod request_scope;
mod requests;
mod responses;
mod second_factor;
mod server_messages;
mod server_state;
mod views;
mod web_delivery;

pub use api_error::ApiError;
use api_result::ApiResult;
pub use crisol_server::CrisolServer;
pub(crate) use http::CrossSiteGuard;
pub(crate) use http::ForwardedHeaders;
pub(crate) use http::RequestHeaders;
pub use http::RequestStatistics;
pub(crate) use http::SecurityHeaders;
pub(crate) use module_operations::ModuleOperations;
pub use openapi::OpenApiDocument;
pub use responses::FieldLabelCache;
pub use server_messages::ServerMessages;
pub use server_state::ServerState;
pub use web_delivery::WebClient;
