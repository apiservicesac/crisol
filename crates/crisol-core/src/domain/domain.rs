use super::DomainCondition;

/// A search filter as a tree. Parsed from Odoo's prefix notation by `DomainParser`.
#[derive(Debug, Clone, PartialEq)]
pub enum Domain {
    True,
    False,
    And(Vec<Domain>),
    Or(Vec<Domain>),
    Not(Box<Domain>),
    Condition(DomainCondition),
}

impl Domain {
    pub fn all() -> Self {
        Domain::True
    }

    pub fn condition(
        path: &str,
        operator: super::DomainOperator,
        value: serde_json::Value,
    ) -> Self {
        Domain::Condition(DomainCondition::new(path, operator, value))
    }

    /// `[path, "=", value]`.
    pub fn equal(path: &str, value: serde_json::Value) -> Self {
        Self::condition(path, super::DomainOperator::Equal, value)
    }

    /// `[path, "in", values]`.
    pub fn is_in(path: &str, values: serde_json::Value) -> Self {
        Self::condition(path, super::DomainOperator::In, values)
    }

    /// Records matching either domain (`["|", self, other]`).
    pub fn or(self, other: Domain) -> Self {
        match (self, other) {
            (Domain::False, domain) | (domain, Domain::False) => domain,
            (Domain::Or(mut left), domain) => {
                left.push(domain);
                Domain::Or(left)
            }
            (left, right) => Domain::Or(vec![left, right]),
        }
    }

    pub fn and(self, other: Domain) -> Self {
        match (self, other) {
            (Domain::True, domain) | (domain, Domain::True) => domain,
            (Domain::And(mut left), Domain::And(right)) => {
                left.extend(right);
                Domain::And(left)
            }
            (Domain::And(mut left), domain) => {
                left.push(domain);
                Domain::And(left)
            }
            (left, right) => Domain::And(vec![left, right]),
        }
    }

    /// Odoo's prefix notation, the inverse of `DomainParser::parse`.
    pub fn to_json(&self) -> serde_json::Value {
        let mut items = Vec::new();
        self.push_json(&mut items);
        serde_json::Value::Array(items)
    }

    fn push_json(&self, items: &mut Vec<serde_json::Value>) {
        match self {
            Domain::True => items.push(serde_json::json!([1, "=", 1])),
            Domain::False => items.push(serde_json::json!([0, "=", 1])),
            Domain::And(terms) | Domain::Or(terms) => {
                let symbol = if matches!(self, Domain::And(_)) {
                    "&"
                } else {
                    "|"
                };
                if terms.is_empty() {
                    let neutral = if matches!(self, Domain::And(_)) {
                        Domain::True
                    } else {
                        Domain::False
                    };
                    return neutral.push_json(items);
                }
                for _ in 1..terms.len() {
                    items.push(serde_json::Value::from(symbol));
                }
                for term in terms {
                    term.push_json(items);
                }
            }
            Domain::Not(term) => {
                items.push(serde_json::Value::from("!"));
                term.push_json(items);
            }
            Domain::Condition(condition) => items.push(serde_json::json!([
                condition.path.join("."),
                condition.operator.symbol(),
                condition.value
            ])),
        }
    }

    /// Whether any condition starts with this field.
    pub fn mentions(&self, field_name: &str) -> bool {
        match self {
            Domain::True | Domain::False => false,
            Domain::And(terms) | Domain::Or(terms) => {
                terms.iter().any(|term| term.mentions(field_name))
            }
            Domain::Not(term) => term.mentions(field_name),
            Domain::Condition(condition) => condition
                .path
                .first()
                .is_some_and(|first| first == field_name),
        }
    }
}
