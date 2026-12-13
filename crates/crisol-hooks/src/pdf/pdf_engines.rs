use std::sync::Arc;

use crisol_orm::{Environment, EnvironmentServices};

use super::PdfEngine;

pub struct PdfEngines;

impl PdfEngines {
    pub fn install(
        services: EnvironmentServices,
        engine: Arc<dyn PdfEngine>,
    ) -> EnvironmentServices {
        services.with_service(engine)
    }

    pub fn of(environment: &Environment) -> Option<Arc<dyn PdfEngine>> {
        environment
            .services()
            .service::<Arc<dyn PdfEngine>>()
            .cloned()
    }
}
