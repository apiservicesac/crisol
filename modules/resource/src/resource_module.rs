use std::sync::Arc;

use crisol_macros::module;
use crisol_orm::{Module, RegistryBuilder};

use crate::models::{Calendar, CalendarAttendance, CalendarLeave, CompanyResource, Resource};
use crate::services::ResourceDefaults;

pub struct ResourceModule;

#[module(manifest = "manifest.toml")]
impl Module for ResourceModule {
    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(Calendar::definition());
        registry.model(CalendarAttendance::definition());
        registry.model(Resource::definition());
        registry.model(CalendarLeave::definition());
        registry.extend(CompanyResource::extension());
        Calendar::register_methods(registry);
        registry.defaults_provider(Arc::new(ResourceDefaults));
    }
}
