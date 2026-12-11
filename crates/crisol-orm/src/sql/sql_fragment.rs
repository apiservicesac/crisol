use super::SqlParameters;

#[derive(Debug, Clone)]
pub struct SqlFragment {
    pub sql: String,
    pub parameters: SqlParameters,
}

impl SqlFragment {
    pub const ALIAS: &'static str = "crisol_rule_target";

    pub fn new(sql: String, parameters: SqlParameters) -> Self {
        Self { sql, parameters }
    }

    pub fn constant(value: bool) -> Self {
        Self::new(
            if value { "TRUE" } else { "FALSE" }.to_owned(),
            SqlParameters::new(),
        )
    }

    pub fn is_true(&self) -> bool {
        self.sql == "TRUE"
    }

    pub fn is_false(&self) -> bool {
        self.sql == "FALSE"
    }
}
