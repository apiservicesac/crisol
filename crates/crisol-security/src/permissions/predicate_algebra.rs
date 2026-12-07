use crisol_orm::sql::{SqlFragment, SqlParameters};

/// Combines record predicates with AND, OR and NOT, folding constants and
/// treating an unknown (NULL) result as false.
pub struct PredicateAlgebra;

impl PredicateAlgebra {
    pub fn all(parts: &[SqlFragment]) -> SqlFragment {
        if parts.iter().any(SqlFragment::is_false) {
            return SqlFragment::constant(false);
        }
        Self::join(parts.iter().filter(|part| !part.is_true()), " AND ", true)
    }

    pub fn any(parts: &[SqlFragment]) -> SqlFragment {
        if parts.iter().any(SqlFragment::is_true) {
            return SqlFragment::constant(true);
        }
        Self::join(parts.iter().filter(|part| !part.is_false()), " OR ", false)
    }

    pub fn not(part: &SqlFragment) -> SqlFragment {
        if part.is_true() {
            return SqlFragment::constant(false);
        }
        if part.is_false() {
            return SqlFragment::constant(true);
        }
        let mut parameters = SqlParameters::new();
        let sql = parameters.append(part, SqlFragment::ALIAS);
        SqlFragment::new(format!("NOT COALESCE(({sql}), FALSE)"), parameters)
    }

    fn join<'a>(
        parts: impl Iterator<Item = &'a SqlFragment>,
        separator: &str,
        empty: bool,
    ) -> SqlFragment {
        let mut parameters = SqlParameters::new();
        let terms: Vec<String> = parts
            .map(|part| {
                format!(
                    "COALESCE(({}), FALSE)",
                    parameters.append(part, SqlFragment::ALIAS)
                )
            })
            .collect();
        match terms.len() {
            0 => SqlFragment::constant(empty),
            _ => SqlFragment::new(format!("({})", terms.join(separator)), parameters),
        }
    }
}
