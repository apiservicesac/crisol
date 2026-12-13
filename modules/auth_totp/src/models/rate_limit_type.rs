use crisol_macros::Selection;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Selection)]
pub enum RateLimitType {
    SendEmail,
    #[selection(label = "Code Checking")]
    CodeCheck,
}
