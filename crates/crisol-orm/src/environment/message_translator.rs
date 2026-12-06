use crisol_core::CodeTerm;

/// Translates the messages modules write into records (a chatter note, an
/// email subject) into a language, Odoo's `_()` at runtime. The server and
/// the job workers give environments the translation catalog; without one,
/// messages stay in English.
pub trait MessageTranslator: Send + Sync {
    fn translate(&self, term: &CodeTerm, language: &str) -> String;
}
