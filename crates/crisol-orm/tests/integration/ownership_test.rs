use crisol_core::{CrisolError, FieldDefinition, ModelDefinition, ModuleManifest};
use crisol_orm::{Module, RegistryBuilder};

struct OwnershipModule {
    task: fn() -> ModelDefinition,
}

impl Module for OwnershipModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("project", "1.0.0", "Project")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("project.company", "Company")
                .field(FieldDefinition::char("name").required()),
        );
        registry.model((self.task)());
    }
}

fn task() -> ModelDefinition {
    ModelDefinition::new("project.task", "Task")
        .field(FieldDefinition::char("name").required())
        .field(FieldDefinition::integer("assignee"))
        .field(FieldDefinition::many2one("branch_id", "project.company"))
}

fn build(task: fn() -> ModelDefinition) -> Result<(), CrisolError> {
    RegistryBuilder::build(&[&OwnershipModule { task }], &["project".to_owned()]).map(|_| ())
}

#[test]
fn a_model_names_its_owner_and_company_fields() {
    let module = OwnershipModule {
        task: || task().owner("assignee").company("branch_id"),
    };
    let registry = RegistryBuilder::build(&[&module], &["project".to_owned()]).unwrap();
    let schema = registry.model("project.task").unwrap();
    assert_eq!(schema.owner_field(), "assignee");
    assert_eq!(schema.company_field(), Some("branch_id"));
    let company = registry.model("project.company").unwrap();
    assert_eq!(company.owner_field(), "create_uid");
    assert_eq!(company.company_field(), None);
}

#[test]
fn the_owner_must_be_a_stored_field() {
    assert!(matches!(
        build(|| task().owner("missing")),
        Err(CrisolError::InvalidDefinition(message)) if message.contains("owner `missing`")
    ));
}

#[test]
fn the_company_must_be_a_stored_many2one() {
    assert!(matches!(
        build(|| task().company("assignee")),
        Err(CrisolError::InvalidDefinition(message)) if message.contains("company `assignee`")
    ));
}

#[test]
fn a_stored_field_needs_a_valid_sql_identifier() {
    assert!(matches!(
        build(|| task().field(FieldDefinition::char("Bad Name"))),
        Err(CrisolError::InvalidDefinition(message)) if message.contains("invalid SQL identifier")
    ));
}
