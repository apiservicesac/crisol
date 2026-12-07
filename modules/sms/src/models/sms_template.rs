use crisol_core::typed::Many2one;
use crisol_macros::model;
use crisol_module_base::models::ReflectedModel;

/// `sms.template`: a text message written once for the records of a model,
/// with `{{ object.field }}` placeholders (the renderer of
/// `mail.template`).
#[model(name = "sms.template", description = "SMS Templates", order = "name")]
pub struct SmsTemplate {
    pub id: i64,
    #[field(string = "Name", translate)]
    pub name: Option<String>,
    #[field(
        string = "Applies to",
        required,
        on_delete = "cascade",
        help = "The type of document this template can be used with"
    )]
    pub model_id: Many2one<ReflectedModel>,
    #[field(string = "Related Document Model", related = "model_id.model", store)]
    pub model: Option<String>,
    #[field(string = "Body", translate, required)]
    pub body: String,
    #[field(
        string = "Language",
        help = "Optional translation language (ISO code) to select when sending out an SMS. If not set, the original text is used. This should usually be a placeholder expression that provides the appropriate language, e.g. {{ object.partner_id.lang }}."
    )]
    pub lang: Option<String>,
}
