use crisol_core::{FieldDefinition, ModelDefinition, ModuleManifest, Order};
use crisol_orm::{Module, RegistryBuilder};

struct ShelfModule {
    order: Order,
}

impl Module for ShelfModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("shelf", "1.0.0", "Shelf")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("shelf.box", "Box")
                .field(FieldDefinition::char("name"))
                .field(FieldDefinition::one2many(
                    "child_ids",
                    "shelf.box",
                    "parent_id",
                ))
                .field(FieldDefinition::many2one("parent_id", "shelf.box"))
                .order(self.order.clone()),
        );
    }
}

#[test]
fn the_default_order_of_a_model_names_fields_it_stores() {
    let build = |order: Order| {
        RegistryBuilder::build(&[&ShelfModule { order }], &["shelf".to_owned()])
            .map(|registry| registry.model("shelf.box").unwrap().order().clone())
            .map_err(|error| error.to_string())
    };
    let order = Order::by("name").then_by_descending("create_date");
    assert_eq!(build(order.clone()), Ok(order));
    for field_name in ["title", "child_ids"] {
        let error = build(Order::by(field_name)).unwrap_err();
        assert!(
            error.contains("shelf.box") && error.contains(field_name),
            "{error}"
        );
    }
}
