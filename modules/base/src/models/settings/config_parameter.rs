use crisol_macros::model;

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
