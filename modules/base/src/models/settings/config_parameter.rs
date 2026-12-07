use crisol_macros::model;

/// `ir.config_parameter`: per-database configuration, one text value per
/// key. Read and written with types through `ConfigParameters`.
#[model(
    name = "ir.config_parameter",
    description = "System Parameter",
    order = "key",
    unique = "key",
    rec_name = "key"
)]
pub struct ConfigParameter {
    pub id: i64,
    #[field(string = "Key", required)]
    pub key: String,
    #[field(
        string = "Value",
        help = "Stringified Python variable value. Supported types: str, bool, int, float. Blank means undefined.",
        text
    )]
    pub value: Option<String>,
}
