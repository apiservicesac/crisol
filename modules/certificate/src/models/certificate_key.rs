use crisol_core::typed::{Binary, Many2one};
use crisol_macros::model;
use crisol_module_base::models::Company;

#[model(
    name = "certificate.key",
    description = "Cryptographic Keys",
    order = "name, id"
)]
pub struct CertificateKey {
    pub id: i64,
    #[field(string = "Name", required)]
    pub name: String,
    #[field(
        string = "Key file",
        required,
        help = "A private key (PKCS#8 or PKCS#1, PEM or DER) or a public key (PEM)"
    )]
    pub content: Option<Binary>,
    #[field(string = "Public key", readonly)]
    pub public: bool,
    #[field(string = "Loading error", readonly)]
    pub loading_error: Option<String>,
    #[field(string = "Active", default = true)]
    pub active: bool,
    #[field(string = "Company", default = company(), on_delete = "cascade")]
    pub company_id: Option<Many2one<Company>>,
}
