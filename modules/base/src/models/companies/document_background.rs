use crisol_macros::Selection;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Selection)]
pub enum DocumentBackground {
    #[selection(code = "Blank")]
    Blank,
    #[selection(code = "Demo logo", label = "Demo logo")]
    DemoLogo,
    #[selection(code = "Custom")]
    Custom,
}
