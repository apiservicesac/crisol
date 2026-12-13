use crisol_module_base::BaseModule;
use crisol_module_base::models::BaseGroups;
use crisol_orm::RegistryBuilder;
use crisol_security::{Capabilities, Capability};

#[test]
fn base_names_the_group_of_each_capability() {
    let registry = RegistryBuilder::build(&[&BaseModule], &[BaseModule::NAME.to_owned()]).unwrap();
    assert_eq!(
        Capabilities::group(&registry, Capability::SettingsAdmin),
        Some(&BaseGroups::SYSTEM)
    );
    assert_eq!(
        Capabilities::group(&registry, Capability::DeveloperMode),
        Some(&BaseGroups::TECHNICAL_FEATURES)
    );
}
