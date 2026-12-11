use crate::{DataRecord, DeclaredModel};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct DataFile {
    pub records: Vec<DataRecord>,
    pub models: Vec<DeclaredModel>,
}
