use crisol_core::{FieldDefinition, ModelDefinition, ModuleManifest};
use crisol_orm::{Module, RegistryBuilder};

struct SettingsModule {
    group_field: FieldDefinition,
}

impl Module for SettingsModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("settings", "1.0.0", "Settings")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("res.config.settings", "Config Settings")
                .transient()
                .field(FieldDefinition::char("name").config_parameter("web.base.url"))
                .field(self.group_field.clone()),
        );
    }
}

#[test]
fn groups_are_only_implied_by_boolean_and_selection_fields() {
    let build = |group_field: FieldDefinition| {
        let module = SettingsModule { group_field };
        RegistryBuilder::build(&[&module], &["settings".to_owned()]).map(|_| ())
    };
    assert!(
        build(FieldDefinition::boolean("group_discount").implied_group("sale.group_discount"))
            .is_ok()
    );
    assert!(
        build(
            FieldDefinition::selection("group_discount", &[("0", "No"), ("1", "Yes")])
                .implied_group("sale.group_discount")
        )
        .is_ok()
    );
    let error = build(FieldDefinition::char("group_discount").implied_group("sale.group_discount"))
        .unwrap_err();
    assert!(
        error.to_string().contains("boolean or selection"),
        "{error}"
    );
    assert!(build(FieldDefinition::integer("group_level").group("base.group_user")).is_err());
}
