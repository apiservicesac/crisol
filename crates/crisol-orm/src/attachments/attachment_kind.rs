use crisol_macros::Selection;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Selection)]
pub enum AttachmentKind {
    #[selection(label = "URL")]
    Url,
    #[selection(label = "File")]
    Binary,
}
