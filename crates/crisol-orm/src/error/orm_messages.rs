use crisol_core::CodeTerm;

pub struct OrmMessages;

impl OrmMessages {
    pub const REQUIRED: CodeTerm = CodeTerm::new("base", "The field %s is required.", file!());
    pub const NOT_AN_OPTION: CodeTerm = CodeTerm::new(
        "base",
        "%s is not a valid option for the field %s.",
        file!(),
    );
    pub const ALL: [CodeTerm; 2] = [Self::REQUIRED, Self::NOT_AN_OPTION];
}
