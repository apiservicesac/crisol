use crisol_core::{
    CrisolError, Domain, DomainCondition, DomainOperator, DomainParser, FieldComputation,
    FieldDefinition, FieldKind, Value,
};
use serde_json::Value as Json;

use super::{ColumnValues, JsonValueReader, SqlIdentifier, SqlParameters, TranslatedText};
use crate::access::ReadAccess;
use crate::{FieldAttachments, ModelSchema, OrmError, Registry};

/// Compiles a domain into a SQL condition with bound parameters.
/// Relations become `IN (SELECT ...)` or `EXISTS (...)` subqueries that the
/// planner handles well; there is no implicit join explosion. Related and
/// delegated fields compile through their path: `link IN (SELECT ...)`.
pub struct DomainCompiler<'a> {
    registry: &'a Registry,
    parameters: &'a mut SqlParameters,
    /// Language of translatable fields.
    language: &'a str,
    alias_count: usize,
    /// The user's read rules for the subqueries on comodels; `None` (grant
    /// domains, the superuser) compiles relations over every record.
    read_access: Option<&'a ReadAccess>,
}

impl<'a> DomainCompiler<'a> {
    pub fn new(
        registry: &'a Registry,
        parameters: &'a mut SqlParameters,
        language: &'a str,
    ) -> Self {
        Self {
            registry,
            parameters,
            language,
            alias_count: 0,
            read_access: None,
        }
    }

    /// Relations only match the comodel records the user may read.
    pub fn with_read_access(mut self, read_access: &'a ReadAccess) -> Self {
        self.read_access = Some(read_access);
        self
    }

    pub fn compile(
        &mut self,
        schema: &ModelSchema,
        alias: &str,
        domain: &Domain,
    ) -> Result<String, OrmError> {
        Ok(match domain {
            Domain::True => "TRUE".to_owned(),
            Domain::False => "FALSE".to_owned(),
            Domain::And(terms) => self.join(schema, alias, terms, " AND ")?,
            Domain::Or(terms) => self.join(schema, alias, terms, " OR ")?,
            Domain::Not(term) => format!("NOT ({})", self.compile(schema, alias, term)?),
            Domain::Condition(condition) => self.condition(schema, alias, condition)?,
        })
    }

    fn join(
        &mut self,
        schema: &ModelSchema,
        alias: &str,
        terms: &[Domain],
        separator: &str,
    ) -> Result<String, OrmError> {
        let parts = terms
            .iter()
            .map(|term| self.compile(schema, alias, term))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(format!("({})", parts.join(separator)))
    }

    fn condition(
        &mut self,
        schema: &ModelSchema,
        alias: &str,
        condition: &DomainCondition,
    ) -> Result<String, OrmError> {
        let field = schema.field(&condition.path[0])?;
        if let Some(related) = field.related.as_ref().filter(|related| !related.stored) {
            let mut path = related.path.clone();
            path.extend(condition.path[1..].iter().cloned());
            let through_path = DomainCondition {
                path,
                operator: condition.operator,
                value: condition.value.clone(),
            };
            return self.condition(schema, alias, &through_path);
        }
        if field.is_computed_on_read() {
            return match &field.computation {
                Some(FieldComputation::SameRecord {
                    search: Some(searcher),
                    ..
                }) if condition.path.len() == 1 => {
                    let domain = searcher.search(condition.operator, &condition.value)?;
                    self.compile(schema, alias, &domain)
                }
                _ => Err(CrisolError::InvalidDomain(format!(
                    "`{}.{}` is computed without being stored and cannot be searched",
                    schema.name, field.name
                ))
                .into()),
            };
        }
        if condition.path.len() > 1 {
            let rest = DomainCondition {
                path: condition.path[1..].to_vec(),
                operator: condition.operator,
                value: condition.value.clone(),
            };
            return self.relation(schema, alias, field, &Domain::Condition(rest), false);
        }
        match condition.operator {
            DomainOperator::Any | DomainOperator::NotAny => {
                let subdomain = DomainParser::parse(&condition.value)?;
                self.relation(
                    schema,
                    alias,
                    field,
                    &subdomain,
                    condition.operator == DomainOperator::NotAny,
                )
            }
            _ if field.kind.is_binary() => {
                Self::check_operator(field, condition.operator, &condition.value)?;
                let is_set = condition.operator == DomainOperator::NotEqual;
                FieldAttachments::exists_condition(schema, alias, field, !is_set, self.parameters)
            }
            _ if !field.has_column() => self.relation_ids(schema, alias, field, condition),
            _ => {
                let mut column = SqlIdentifier::qualified(alias, &field.name)?;
                if field.translate {
                    column = TranslatedText::expression(&column, self.language, self.parameters);
                }
                self.column(&column, field, condition.operator, &condition.value)
            }
        }
    }

    /// `partner_id.name = x`, `order_line any [...]`: a subquery on the comodel.
    fn relation(
        &mut self,
        schema: &ModelSchema,
        alias: &str,
        field: &FieldDefinition,
        subdomain: &Domain,
        negate: bool,
    ) -> Result<String, OrmError> {
        let comodel = field.kind.comodel().ok_or_else(|| {
            CrisolError::InvalidDomain(format!(
                "`{}.{}` is not a relation",
                schema.name, field.name
            ))
        })?;
        let target = self.registry.model(comodel)?;
        let sub_alias = self.next_alias();
        let mut condition = self.compile(target, &sub_alias, subdomain)?;
        if let Some(read_access) = self.read_access
            && let Some(rule) =
                read_access.relation_condition(target, &sub_alias, self.parameters)?
        {
            condition = format!("({condition}) AND {rule}");
        }
        let table = SqlIdentifier::quote(&target.table)?;
        let own_id = SqlIdentifier::qualified(alias, ModelSchema::ID)?;
        let sub_id = SqlIdentifier::qualified(&sub_alias, ModelSchema::ID)?;
        let positive = match &field.kind {
            FieldKind::Many2one { .. } => {
                let column = SqlIdentifier::qualified(alias, &field.name)?;
                format!("{column} IN (SELECT {sub_id} FROM {table} {sub_alias} WHERE {condition})")
            }
            FieldKind::One2many { inverse, .. } => {
                let inverse = SqlIdentifier::qualified(&sub_alias, inverse)?;
                format!(
                    "EXISTS (SELECT 1 FROM {table} {sub_alias} WHERE {inverse} = {own_id} AND {condition})"
                )
            }
            FieldKind::Many2many {
                relation,
                column,
                comodel_column,
                ..
            } => {
                let relation_alias = self.next_alias();
                format!(
                    "EXISTS (SELECT 1 FROM {} {relation_alias} JOIN {table} {sub_alias} ON {sub_id} = {} WHERE {} = {own_id} AND {condition})",
                    SqlIdentifier::quote(relation)?,
                    SqlIdentifier::qualified(&relation_alias, comodel_column)?,
                    SqlIdentifier::qualified(&relation_alias, column)?,
                )
            }
            _ => {
                return Err(CrisolError::InvalidDomain(format!(
                    "`{}` is not a relational field",
                    field.name
                ))
                .into());
            }
        };
        Ok(if negate {
            format!("NOT ({positive})")
        } else {
            positive
        })
    }

    /// `('line_ids', 'in', [1, 2])` or `('tag_ids', '=', false)` on x2many fields.
    fn relation_ids(
        &mut self,
        schema: &ModelSchema,
        alias: &str,
        field: &FieldDefinition,
        condition: &DomainCondition,
    ) -> Result<String, OrmError> {
        let is_empty_check = matches!(condition.value, Json::Bool(false) | Json::Null);
        let subdomain = if is_empty_check {
            Domain::True
        } else {
            Domain::condition(ModelSchema::ID, DomainOperator::In, condition.value.clone())
        };
        let negate = match (condition.operator, is_empty_check) {
            (DomainOperator::Equal | DomainOperator::In, true) => true,
            (DomainOperator::Equal | DomainOperator::In, false) => false,
            (DomainOperator::NotEqual | DomainOperator::NotIn, true) => false,
            (DomainOperator::NotEqual | DomainOperator::NotIn, false) => true,
            (operator, _) => {
                return Err(CrisolError::InvalidDomain(format!(
                    "operator {operator:?} is not supported on `{}`",
                    field.name
                ))
                .into());
            }
        };
        self.relation(schema, alias, field, &subdomain, negate)
    }

    fn column(
        &mut self,
        column: &str,
        field: &FieldDefinition,
        operator: DomainOperator,
        operand: &Json,
    ) -> Result<String, OrmError> {
        let kind = &field.kind;
        Self::check_operator(field, operator, operand)?;
        Ok(match operator {
            DomainOperator::Equal | DomainOperator::NotEqual => {
                let value = JsonValueReader::read(kind, operand)?;
                let equal = operator == DomainOperator::Equal;
                match (&value, equal) {
                    (Value::Null, true) => format!("{column} IS NULL"),
                    (Value::Null, false) => format!("{column} IS NOT NULL"),
                    (Value::Boolean(false), true) => {
                        format!("({column} IS NULL OR {column} = FALSE)")
                    }
                    (Value::Boolean(false), false) => format!("{column} = TRUE"),
                    (_, true) => {
                        format!("{column} = {}", self.parameters.push_value(kind, &value)?)
                    }
                    (_, false) => format!(
                        "({column} <> {} OR {column} IS NULL)",
                        self.parameters.push_value(kind, &value)?
                    ),
                }
            }
            DomainOperator::Less
            | DomainOperator::LessOrEqual
            | DomainOperator::Greater
            | DomainOperator::GreaterOrEqual => {
                let value = JsonValueReader::read(kind, operand)?;
                if value.is_null() {
                    return Ok("FALSE".to_owned());
                }
                let symbol = match operator {
                    DomainOperator::Less => "<",
                    DomainOperator::LessOrEqual => "<=",
                    DomainOperator::Greater => ">",
                    _ => ">=",
                };
                format!(
                    "{column} {symbol} {}",
                    self.parameters.push_value(kind, &value)?
                )
            }
            DomainOperator::In | DomainOperator::NotIn => {
                self.membership(column, kind, operator == DomainOperator::In, operand)?
            }
            DomainOperator::Like
            | DomainOperator::NotLike
            | DomainOperator::InsensitiveLike
            | DomainOperator::NotInsensitiveLike
            | DomainOperator::RawLike
            | DomainOperator::RawInsensitiveLike => {
                self.pattern(column, field, operator, operand)?
            }
            DomainOperator::Any | DomainOperator::NotAny => {
                return Err(CrisolError::InvalidDomain(format!(
                    "`{operator:?}` applies to relational fields only"
                ))
                .into());
            }
            DomainOperator::ChildOf | DomainOperator::ParentOf => {
                return Err(CrisolError::InvalidDomain(format!(
                    "`{}` on `{}` must be resolved before compiling (searches do it)",
                    operator.symbol(),
                    field.name
                ))
                .into());
            }
        })
    }

    /// Binary columns hold content references and properties are free-form
    /// JSON: both can only be tested for being set (`!= false`) or empty (`= false`).
    fn check_operator(
        field: &FieldDefinition,
        operator: DomainOperator,
        operand: &Json,
    ) -> Result<(), CrisolError> {
        let is_emptiness_test =
            matches!(operator, DomainOperator::Equal | DomainOperator::NotEqual)
                && matches!(operand, Json::Bool(false) | Json::Null);
        let only_emptiness = field.kind.is_binary() || field.kind == FieldKind::Properties;
        if only_emptiness && !is_emptiness_test {
            return Err(CrisolError::InvalidDomain(format!(
                "`{}` can only be compared with false",
                field.name
            )));
        }
        Ok(())
    }

    fn membership(
        &mut self,
        column: &str,
        kind: &FieldKind,
        positive: bool,
        operand: &Json,
    ) -> Result<String, OrmError> {
        let values = JsonValueReader::read_list(kind, operand)?;
        let includes_null = values.iter().any(Value::is_null);
        let mut array = ColumnValues::for_kind(kind)?;
        for value in values.iter().filter(|value| !value.is_null()) {
            array.push(value)?;
        }
        let has_values = !array.is_empty();
        let placeholder = if has_values {
            Some(self.parameters.push_array(array))
        } else {
            None
        };
        Ok(match (positive, placeholder, includes_null) {
            (true, None, false) => "FALSE".to_owned(),
            (true, None, true) => format!("{column} IS NULL"),
            (true, Some(parameter), false) => format!("{column} = ANY({parameter})"),
            (true, Some(parameter), true) => {
                format!("({column} = ANY({parameter}) OR {column} IS NULL)")
            }
            (false, None, false) => "TRUE".to_owned(),
            (false, None, true) => format!("{column} IS NOT NULL"),
            (false, Some(parameter), false) => {
                format!("({column} <> ALL({parameter}) OR {column} IS NULL)")
            }
            (false, Some(parameter), true) => {
                format!("({column} <> ALL({parameter}) AND {column} IS NOT NULL)")
            }
        })
    }

    fn pattern(
        &mut self,
        column: &str,
        field: &FieldDefinition,
        operator: DomainOperator,
        operand: &Json,
    ) -> Result<String, OrmError> {
        if !field.kind.is_textual() {
            return Err(CrisolError::InvalidDomain(format!(
                "`{}` is not a text field",
                field.name
            ))
            .into());
        }
        let text = operand.as_str().ok_or_else(|| {
            CrisolError::InvalidDomain(format!("pattern for `{}` must be text", field.name))
        })?;
        let raw = matches!(
            operator,
            DomainOperator::RawLike | DomainOperator::RawInsensitiveLike
        );
        let pattern = if raw {
            text.to_owned()
        } else {
            format!("%{}%", Self::escape_pattern(text))
        };
        let parameter = self.parameters.push_text(&pattern);
        Ok(match operator {
            DomainOperator::Like | DomainOperator::RawLike => format!("{column} LIKE {parameter}"),
            DomainOperator::InsensitiveLike | DomainOperator::RawInsensitiveLike => {
                format!("{column} ILIKE {parameter}")
            }
            DomainOperator::NotLike => {
                format!("({column} NOT LIKE {parameter} OR {column} IS NULL)")
            }
            _ => format!("({column} NOT ILIKE {parameter} OR {column} IS NULL)"),
        })
    }

    fn escape_pattern(text: &str) -> String {
        text.replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_")
    }

    fn next_alias(&mut self) -> String {
        self.alias_count += 1;
        format!("s{}", self.alias_count)
    }
}
