use crisol_macros::Selection;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Selection)]
pub enum DeviceType {
    Computer,
    Mobile,
}
