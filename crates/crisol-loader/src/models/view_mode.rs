use crisol_macros::Selection;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Selection)]
pub enum ViewMode {
    #[selection(label = "Base view")]
    Primary,
    #[selection(label = "Extension View")]
    Extension,
}
