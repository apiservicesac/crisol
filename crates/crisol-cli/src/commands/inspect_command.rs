use crisol_core::{FieldComputation, FieldPath};
use crisol_orm::{Registry, RegistryBuilder};

use crate::module_catalog::ModuleCatalog;

pub(crate) struct InspectCommand;

impl InspectCommand {
    pub(crate) fn run(
        catalog: &ModuleCatalog,
        target: &str,
        modules: &[String],
    ) -> Result<(), Box<dyn std::error::Error>> {
        let registry = RegistryBuilder::build(&catalog.modules(), modules)?;
        if registry.model(target).is_ok() {
            Self::print_model(&registry, target)
        } else {
            let (model, method) = target
                .rsplit_once('.')
                .ok_or("expected a model or model.method")?;
            let chain = registry.method(model, method)?;
            println!(
                "{model}.{method} ({:?}): {}",
                chain.exposure, chain.description
            );
            println!("call order: {}", chain.call_order().join(" -> "));
            Ok(())
        }
    }

    fn print_model(registry: &Registry, name: &str) -> Result<(), Box<dyn std::error::Error>> {
        let schema = registry.model(name)?;
        println!(
            "{} ({}) table {} modules {}",
            schema.name(),
            schema.description(),
            schema.table(),
            schema.modules().join(", ")
        );
        for field in schema.fields() {
            let computation = match &field.computation {
                Some(FieldComputation::SameRecord { depends, .. }) => {
                    let depends: Vec<&str> = depends.iter().map(FieldPath::as_str).collect();
                    format!(" computed from {}", depends.join(", "))
                }
                Some(FieldComputation::Aggregate(aggregate)) => format!(
                    " aggregate {:?} of {}",
                    aggregate.function, aggregate.relation_field
                ),
                None => String::new(),
            };
            let required = if field.required { " required" } else { "" };
            println!(
                "  {:<16} {:<10}{required}{computation}  {}",
                field.name,
                field.kind.type_name(),
                field.string
            );
        }
        for chain in registry.methods_of(name) {
            println!(
                "  method {}: {}",
                chain.method,
                chain.call_order().join(" -> ")
            );
        }
        Ok(())
    }
}
