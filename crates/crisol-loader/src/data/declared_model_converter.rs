use crisol_core::{CrisolError, FieldDefinition, ModelDefinition, ModelExtension};
use crisol_views::{DeclaredField, DeclaredModel};

/// Turns `<model>` declarations of XML modules into model definitions.
pub(crate) struct DeclaredModelConverter;

impl DeclaredModelConverter {
    pub(crate) fn definition(declared: &DeclaredModel) -> Result<ModelDefinition, CrisolError> {
        let mut definition = ModelDefinition::new(&declared.name, &declared.name);
        for field in &declared.fields {
            definition = definition.field(Self::field(&declared.name, field)?);
        }
        Ok(definition)
    }

    pub(crate) fn extension(declared: &DeclaredModel) -> Result<ModelExtension, CrisolError> {
        let mut extension = ModelExtension::new(&declared.name);
        for field in &declared.fields {
            extension = extension.field(Self::field(&declared.name, field)?);
        }
        Ok(extension)
    }

    fn field(model: &str, declared: &DeclaredField) -> Result<FieldDefinition, CrisolError> {
        let name = declared.name.as_str();
        let comodel = || {
            declared.comodel.clone().ok_or_else(|| {
                CrisolError::InvalidDefinition(format!("{model}.{name}: comodel is required"))
            })
        };
        let mut field = match declared.field_type.as_str() {
            "char" => FieldDefinition::char(name),
            "text" => FieldDefinition::text(name),
            "html" => FieldDefinition::html(name),
            "binary" => FieldDefinition::binary(name),
            "image" => FieldDefinition::image(name),
            "properties" => FieldDefinition::properties(name),
            "boolean" => FieldDefinition::boolean(name),
            "integer" => FieldDefinition::integer(name),
            "float" => FieldDefinition::float(name),
            "monetary" => FieldDefinition::monetary(name),
            "date" => FieldDefinition::date(name),
            "datetime" => FieldDefinition::datetime(name),
            "json" => FieldDefinition::json(name),
            "selection" => {
                let options: Vec<(&str, &str)> = declared
                    .options
                    .iter()
                    .map(|option| (option.value.as_str(), option.label.as_str()))
                    .collect();
                FieldDefinition::selection(name, &options)
            }
            "many2one" => FieldDefinition::many2one(name, &comodel()?),
            "one2many" => {
                let inverse = declared.inverse.clone().ok_or_else(|| {
                    CrisolError::InvalidDefinition(format!("{model}.{name}: inverse is required"))
                })?;
                FieldDefinition::one2many(name, &comodel()?, &inverse)
            }
            "many2many" => Self::many2many(model, name, &comodel()?),
            other => {
                return Err(CrisolError::InvalidDefinition(format!(
                    "{model}.{name}: unknown type `{other}`"
                )));
            }
        };
        if let Some(label) = &declared.string {
            field = field.string(label);
        }
        if let Some(help) = &declared.help {
            field = field.help(help);
        }
        if declared.required {
            field = field.required();
        }
        for (parameter, value) in &declared.settings {
            field = match parameter.as_str() {
                "config_parameter" => field.config_parameter(value),
                "implied_group" => field.implied_group(value),
                "group" => field.group(value),
                _ => field.default_model(value),
            };
        }
        Ok(field)
    }

    /// Odoo's default relation naming: tables sorted, `<table>_id` columns.
    fn many2many(model: &str, name: &str, comodel: &str) -> FieldDefinition {
        let table = model.replace('.', "_");
        let comodel_table = comodel.replace('.', "_");
        let (first, second) = if table <= comodel_table {
            (&table, &comodel_table)
        } else {
            (&comodel_table, &table)
        };
        let relation = format!("{first}_{second}_rel");
        let (column, comodel_column) = if table == comodel_table {
            (format!("{table}_id"), format!("{comodel_table}_related_id"))
        } else {
            (format!("{table}_id"), format!("{comodel_table}_id"))
        };
        FieldDefinition::many2many(name, comodel, &relation, &column, &comodel_column)
    }
}
