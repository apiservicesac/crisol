use std::sync::Arc;

use crisol_core::CrisolError;
use crisol_orm::{Registry, RegistryBuilder};

use super::{ModuleRoute, RouteMatch, RouteMethod, RoutePath};

pub struct Routes;

impl Routes {
    pub fn register(registry: &mut RegistryBuilder, route: impl ModuleRoute + 'static) {
        let taken = registry
            .contributions::<Arc<dyn ModuleRoute>>()
            .iter()
            .any(|existing| existing.method() == route.method() && existing.path() == route.path());
        if taken {
            registry.report_error(CrisolError::InvalidDefinition(format!(
                "the route {:?} {} is registered twice",
                route.method(),
                route.path()
            )));
            return;
        }
        let route: Arc<dyn ModuleRoute> = Arc::new(route);
        registry.contribute(route);
    }

    pub fn of(registry: &Registry) -> &[Arc<dyn ModuleRoute>] {
        registry.contributions::<Arc<dyn ModuleRoute>>()
    }

    pub fn find(registry: &Registry, method: RouteMethod, path: &str) -> Option<RouteMatch> {
        Self::of(registry).iter().find_map(|route| {
            if route.method() != method {
                return None;
            }
            RoutePath::matches(route.path(), path).map(|path_parameters| RouteMatch {
                route: route.clone(),
                path_parameters,
            })
        })
    }
}
