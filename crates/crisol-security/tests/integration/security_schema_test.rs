use std::collections::BTreeSet;

use crisol_core::FieldKind;
use crisol_module_base::BaseModule;
use crisol_orm::{ModelSchema, RegistryBuilder};
use crisol_security::SecuritySchema;

/// Every table and column the security SQL names exists in base's models:
/// a model's table and its columns, or a many2many relation table and its
/// two columns.
#[test]
fn the_security_sql_matches_base_models() {
    let registry = RegistryBuilder::build(&[&BaseModule], &[BaseModule::NAME.to_owned()]).unwrap();
    for (table, columns) in SecuritySchema::CONTRACT {
        let mut known: BTreeSet<String> = BTreeSet::new();
        for schema in registry.models() {
            if schema.table == table {
                known.extend(
                    [
                        ModelSchema::ID,
                        ModelSchema::CREATE_DATE,
                        ModelSchema::WRITE_DATE,
                        ModelSchema::CREATE_UID,
                        ModelSchema::WRITE_UID,
                    ]
                    .map(str::to_owned),
                );
                known.extend(schema.column_fields().map(|field| field.name.clone()));
            }
            for field in schema.fields() {
                if let FieldKind::Many2many {
                    relation,
                    column,
                    comodel_column,
                    ..
                } = &field.kind
                    && relation == table
                {
                    known.insert(column.clone());
                    known.insert(comodel_column.clone());
                }
            }
        }
        assert!(
            !known.is_empty(),
            "no model of base has the table `{table}`"
        );
        for column in columns.iter() {
            assert!(
                known.contains(*column),
                "`{table}` has no column `{column}`"
            );
        }
    }
}
