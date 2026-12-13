use std::collections::HashMap;
use std::sync::Arc;

use super::ModuleRoute;

pub struct RouteMatch {
    pub route: Arc<dyn ModuleRoute>,
    pub path_parameters: HashMap<String, String>,
}
