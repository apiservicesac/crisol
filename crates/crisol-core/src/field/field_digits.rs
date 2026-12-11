#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldDigits {
    Fixed { precision: u32, scale: u32 },
    Named(String),
}

impl FieldDigits {
    pub const NAMED_PRECISION: u32 = 16;
    pub const DEFAULT_SCALE: u32 = 2;
}
