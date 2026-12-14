//! What modules plug into the server and the workers: HTTP routes, background jobs, the PDF engine and the bus.

mod bus;
mod job;
mod pdf;
mod route;

pub use bus::{BusBackend, BusBackends, BusChannel, BusProtocol, BusRecord};
pub use job::{JobHandler, JobHandlers, JobRun};
pub use pdf::{PdfDocument, PdfEngine, PdfEngines, PdfPaper};

pub use route::{
    ModuleRoute, RouteAccess, RouteAnswer, RouteAttemptKey, RouteAttemptLimit, RouteContract,
    RouteCookie, RouteFile, RouteMatch, RouteMethod, RoutePath, RouteRequest, RouteResponse,
    Routes,
};
