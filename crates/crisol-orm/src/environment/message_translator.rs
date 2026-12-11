use crisol_core::CodeTerm;

pub trait MessageTranslator: Send + Sync {
    fn translate(&self, term: &CodeTerm, language: &str) -> String;
}
