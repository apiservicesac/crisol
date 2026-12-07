use crate::{DataRecord, DeclaredModel};

/// Everything declared by one data file, in file order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DataFile {
    pub records: Vec<DataRecord>,
    pub models: Vec<DeclaredModel>,
}
