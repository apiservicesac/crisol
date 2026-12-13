use std::collections::HashMap;

use crisol_core::ExternalIdentifier;
use crisol_orm::{Registry, RegistryBuilder};

use crate::Capability;

pub struct Capabilities {
    groups: HashMap<Capability, ExternalIdentifier>,
}

impl Capabilities {
    pub fn register(registry: &mut RegistryBuilder, groups: &[(Capability, ExternalIdentifier)]) {
        registry.provide(Self {
            groups: groups.iter().cloned().collect(),
        });
    }

    pub fn group(registry: &Registry, capability: Capability) -> Option<&ExternalIdentifier> {
        registry.service::<Self>()?.groups.get(&capability)
    }
}
