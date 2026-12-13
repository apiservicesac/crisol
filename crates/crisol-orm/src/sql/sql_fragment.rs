use super::{SqlParameters, SqlPiece};

#[derive(Debug, Clone)]
pub struct SqlFragment {
    pieces: Vec<SqlPiece>,
    parameters: SqlParameters,
}

impl SqlFragment {
    pub const ALIAS: &'static str = "crisol_rule_target";
    const TRUE: &'static str = "TRUE";
    const FALSE: &'static str = "FALSE";

    pub fn new(sql: String, parameters: SqlParameters) -> Self {
        Self {
            pieces: Self::pieces(&sql),
            parameters,
        }
    }

    pub fn constant(value: bool) -> Self {
        Self::new(
            if value { Self::TRUE } else { Self::FALSE }.to_owned(),
            SqlParameters::new(),
        )
    }

    pub fn is_true(&self) -> bool {
        self.pieces == [SqlPiece::Text(Self::TRUE.to_owned())]
    }

    pub fn is_false(&self) -> bool {
        self.pieces == [SqlPiece::Text(Self::FALSE.to_owned())]
    }

    pub fn sql(&self) -> String {
        self.render(0, Self::ALIAS)
    }

    pub(crate) fn parameters(&self) -> &SqlParameters {
        &self.parameters
    }

    pub(crate) fn render(&self, offset: usize, alias: &str) -> String {
        let mut sql = String::new();
        for piece in &self.pieces {
            match piece {
                SqlPiece::Text(text) => sql.push_str(text),
                SqlPiece::Parameter(position) => {
                    sql.push('$');
                    sql.push_str(&(position + offset).to_string());
                }
                SqlPiece::Alias => sql.push_str(alias),
            }
        }
        sql
    }

    fn pieces(sql: &str) -> Vec<SqlPiece> {
        let mut pieces = Vec::new();
        let mut text = String::new();
        let mut rest = sql;
        while let Some(character) = rest.chars().next() {
            if let Some(after) = rest.strip_prefix(Self::ALIAS) {
                Self::flush(&mut pieces, &mut text);
                pieces.push(SqlPiece::Alias);
                rest = after;
                continue;
            }
            rest = &rest[character.len_utf8()..];
            if character != '$' {
                text.push(character);
                continue;
            }
            let digits = rest.len()
                - rest
                    .trim_start_matches(|digit: char| digit.is_ascii_digit())
                    .len();
            match rest[..digits].parse::<usize>() {
                Ok(position) => {
                    Self::flush(&mut pieces, &mut text);
                    pieces.push(SqlPiece::Parameter(position));
                    rest = &rest[digits..];
                }
                Err(_) => text.push(character),
            }
        }
        Self::flush(&mut pieces, &mut text);
        pieces
    }

    fn flush(pieces: &mut Vec<SqlPiece>, text: &mut String) {
        if !text.is_empty() {
            pieces.push(SqlPiece::Text(std::mem::take(text)));
        }
    }
}
