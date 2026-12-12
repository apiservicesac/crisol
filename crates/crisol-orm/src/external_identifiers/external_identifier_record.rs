use crisol_core::ExternalIdentifier;
use crisol_macros::model;

#[model(
    name = "ir.model.data",
    description = "External identifier",
    order = "module, name",
    unique = "module, name"
)]
pub struct ExternalIdentifierRecord {
    pub id: i64,
    #[field(help = "Module that owns the identifier", required)]
    pub module: String,
    #[field(help = "Identifier inside the module", required)]
    pub name: String,
    #[field(help = "Model of the record", required)]
    pub model: String,
    #[field(string = "Record ID", help = "Id of the record", required)]
    pub res_id: i64,
    #[field(
        string = "Non Updatable",
        help = "Module updates neither write the record nor overwrite its translations",
        default = false
    )]
    pub noupdate: bool,
}

impl ExternalIdentifierRecord {
    pub fn identifier(&self) -> ExternalIdentifier {
        ExternalIdentifier::new(self.module.clone(), self.name.clone())
    }
}
