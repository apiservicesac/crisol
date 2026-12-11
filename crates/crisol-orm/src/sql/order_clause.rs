use crisol_core::{CrisolError, FieldDefinition};

use super::{SqlIdentifier, SqlParameters, TranslatedText};
use crate::{ModelSchema, Registry};

/// Compiles an Odoo-style order (`"date_order desc, id"`) into SQL, checking
/// every field. `id` is appended when missing so pagination is stable.
/// Translatable fields order by their text in the environment's language;
/// related and delegated fields add one `LEFT JOIN` per many2one hop (on the
/// primary key, so rows never multiply).
pub(crate) struct OrderClause<'a> {
    registry: &'a Registry,
    parameters: &'a mut SqlParameters,
    language: &'a str,
    /// Joins already added, by the path of many2one fields they follow.
    joins: Vec<(Vec<String>, String)>,
    join_sql: Vec<String>,
}

impl<'a> OrderClause<'a> {
    pub(crate) const JOIN_ALIAS_PREFIX: &'static str = "o";

    pub(crate) fn new(
        registry: &'a Registry,
        parameters: &'a mut SqlParameters,
        language: &'a str,
    ) -> Self {
        Self {
            registry,
            parameters,
            language,
            joins: Vec::new(),
            join_sql: Vec::new(),
        }
    }

    /// The ORDER BY terms; `joins()` then gives the joins they need.
    pub(crate) fn compile(
        &mut self,
        schema: &ModelSchema,
        alias: &str,
        order: &str,
    ) -> Result<String, CrisolError> {
        let mut terms = Vec::new();
        let mut has_id = false;
        for term in order
            .split(',')
            .map(str::trim)
            .filter(|term| !term.is_empty())
        {
            let mut words = term.split_whitespace();
            let field_name = words.next().unwrap_or_default();
            let field = schema.field(field_name)?;
            let direction = match words.next().map(str::to_ascii_lowercase).as_deref() {
                None | Some("asc") => "ASC",
                Some("desc") => "DESC",
                Some(other) => {
                    return Err(CrisolError::InvalidDomain(format!(
                        "invalid order direction `{other}`"
                    )));
                }
            };
            let nulls = Self::nulls(words.next(), words.next(), term)?;
            has_id |= field_name == ModelSchema::ID;
            let column = self.column(schema, alias, field)?;
            terms.push(format!("{column} {direction}{nulls}"));
        }
        if !has_id {
            terms.push(format!(
                "{} ASC",
                SqlIdentifier::qualified(alias, ModelSchema::ID)?
            ));
        }
        Ok(terms.join(", "))
    }

    /// `LEFT JOIN` clauses for the related fields of the compiled order.
    pub(crate) fn joins(&self) -> String {
        self.join_sql
            .iter()
            .map(|join| format!(" {join}"))
            .collect()
    }

    fn column(
        &mut self,
        schema: &ModelSchema,
        alias: &str,
        field: &FieldDefinition,
    ) -> Result<String, CrisolError> {
        if let Some(related) = field.related.as_ref().filter(|related| !related.stored) {
            let (target_schema, target_alias) = self.join_path(schema, alias, &related.path)?;
            let last = related.path.last().map_or("", String::as_str);
            let target = target_schema.field(last)?;
            return self.column(target_schema, &target_alias, target);
        }
        if !field.has_column() {
            return Err(CrisolError::InvalidDomain(format!(
                "cannot order by `{}`",
                field.name
            )));
        }
        let column = SqlIdentifier::qualified(alias, &field.name)?;
        Ok(if field.translation.is_translated() {
            TranslatedText::expression(&column, self.language, self.parameters)
        } else {
            column
        })
    }

    /// Joins every many2one of the path but the last field; returns the last
    /// model and its alias.
    fn join_path(
        &mut self,
        schema: &ModelSchema,
        alias: &str,
        path: &[String],
    ) -> Result<(&'a ModelSchema, String), CrisolError> {
        let mut current = self.registry.model(&schema.name)?;
        let mut current_alias = alias.to_owned();
        for depth in 0..path.len().saturating_sub(1) {
            let hop = current.field(&path[depth])?;
            let comodel = hop.kind.comodel().ok_or_else(|| {
                CrisolError::InvalidDomain(format!("`{}` is not a many2one", hop.name))
            })?;
            let target = self.registry.model(comodel)?;
            let prefix = path[..=depth].to_vec();
            let known = self
                .joins
                .iter()
                .find(|(joined, _)| joined == &prefix)
                .map(|(_, joined_alias)| joined_alias.clone());
            current_alias = match known {
                Some(joined_alias) => joined_alias,
                None => {
                    let join_alias = format!("{}{}", Self::JOIN_ALIAS_PREFIX, self.joins.len() + 1);
                    self.join_sql.push(format!(
                        "LEFT JOIN {} {join_alias} ON {join_alias}.\"id\" = {}",
                        SqlIdentifier::quote(&target.table)?,
                        SqlIdentifier::qualified(&current_alias, &hop.name)?
                    ));
                    self.joins.push((prefix, join_alias.clone()));
                    join_alias
                }
            };
            current = target;
        }
        Ok((current, current_alias))
    }

    fn nulls(
        keyword: Option<&str>,
        position: Option<&str>,
        term: &str,
    ) -> Result<&'static str, CrisolError> {
        match (keyword, position) {
            (None, _) => Ok(""),
            (Some(keyword), Some(position)) if keyword.eq_ignore_ascii_case("nulls") => {
                match position.to_ascii_lowercase().as_str() {
                    "first" => Ok(" NULLS FIRST"),
                    "last" => Ok(" NULLS LAST"),
                    other => Err(CrisolError::InvalidDomain(format!(
                        "invalid nulls position `{other}`"
                    ))),
                }
            }
            _ => Err(CrisolError::InvalidDomain(format!(
                "invalid order term `{term}`"
            ))),
        }
    }
}
