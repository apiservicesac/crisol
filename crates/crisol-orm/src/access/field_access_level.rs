use crisol_macros::Selection;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Selection)]
pub enum FieldAccessLevel {
    Hidden,
    #[selection(code = "readonly", label = "Read-only")]
    ReadOnly,
    Editable,
}
