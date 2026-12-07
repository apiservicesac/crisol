use crisol_core::{Domain, DomainCondition, DomainOperator, DomainParser};

use crate::Registry;

/// Every field a search reads, on the model it belongs to: the fields of
/// each segment of a condition's path, of `any` subdomains, of the paths
/// behind non-stored related and delegated fields, and of the order. The
/// models the search enters through relations are kept too, so their read
/// rules can join the subqueries. Unknown fields are skipped: compiling
/// the domain reports them.
#[derive(Debug, Default)]
pub(crate) struct SearchPaths {
    fields: Vec<(String, String)>,
    comodels: Vec<String>,
}

impl SearchPaths {
    pub(crate) fn collect(
        registry: &Registry,
        model: &str,
        domain: &Domain,
        order: Option<&str>,
    ) -> Self {
        let mut paths = Self::default();
        paths.domain(registry, model, domain);
        for term in order.unwrap_or_default().split(',') {
            if let Some(field_name) = term.split_whitespace().next() {
                paths.path(registry, model, &[field_name.to_owned()], None);
            }
        }
        paths
    }

    /// `(model, field)` pairs, in the order they were met, without repeats.
    pub(crate) fn fields(&self) -> &[(String, String)] {
        &self.fields
    }

    /// The models searched through relations, without repeats.
    pub(crate) fn comodels(&self) -> &[String] {
        &self.comodels
    }

    fn domain(&mut self, registry: &Registry, model: &str, domain: &Domain) {
        match domain {
            Domain::True | Domain::False => {}
            Domain::And(terms) | Domain::Or(terms) => {
                for term in terms {
                    self.domain(registry, model, term);
                }
            }
            Domain::Not(term) => self.domain(registry, model, term),
            Domain::Condition(condition) => {
                self.path(registry, model, &condition.path, Some(condition))
            }
        }
    }

    fn path(
        &mut self,
        registry: &Registry,
        model: &str,
        path: &[String],
        condition: Option<&DomainCondition>,
    ) {
        let Some(field_name) = path.first() else {
            return;
        };
        let Ok(field) = registry
            .model(model)
            .and_then(|schema| schema.field(field_name))
        else {
            return;
        };
        self.add_field(model, field_name);
        if let Some(related) = field.related.as_ref().filter(|related| !related.stored) {
            let mut through = related.path.clone();
            through.extend(path[1..].iter().cloned());
            self.path(registry, model, &through, condition);
            return;
        }
        let Some(comodel) = field.kind.comodel() else {
            return;
        };
        if path.len() > 1 {
            self.add_comodel(comodel);
            self.path(registry, comodel, &path[1..], condition);
            return;
        }
        let Some(condition) = condition else {
            return;
        };
        if matches!(
            condition.operator,
            DomainOperator::Any | DomainOperator::NotAny
        ) && let Ok(subdomain) = DomainParser::parse(&condition.value)
        {
            self.add_comodel(comodel);
            self.domain(registry, comodel, &subdomain);
        } else if !field.has_column() {
            self.add_comodel(comodel);
        }
    }

    fn add_field(&mut self, model: &str, field_name: &str) {
        if !self
            .fields
            .iter()
            .any(|(known_model, known_field)| known_model == model && known_field == field_name)
        {
            self.fields.push((model.to_owned(), field_name.to_owned()));
        }
    }

    fn add_comodel(&mut self, comodel: &str) {
        if !self.comodels.iter().any(|known| known == comodel) {
            self.comodels.push(comodel.to_owned());
        }
    }
}
