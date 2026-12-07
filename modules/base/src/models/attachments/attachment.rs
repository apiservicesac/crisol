use crisol_core::typed::Many2one;
use crisol_macros::model;

use crate::models::Company;

/// `ir.attachment`: a file or a link, attached to a record (`res_model`,
/// `res_id`) or on its own. The content lives in the attachment store, found
/// by its `checksum`; binary and image fields of other models are
/// attachments too, with `res_field` naming the field.
#[model(name = "ir.attachment", description = "Attachment", order = "id desc")]
pub struct Attachment {
    pub id: i64,
    #[field(help = "File name of the attachment", required, index = "trigram")]
    pub name: String,
    #[field(text)]
    pub description: Option<String>,
    #[field(
        string = "Resource Model",
        help = "The database object this attachment will be attached to.",
        index
    )]
    pub res_model: Option<String>,
    #[field(
        string = "Resource Field",
        help = "The binary or image field whose content this is",
        index,
        readonly
    )]
    pub res_field: Option<String>,
    #[field(
        string = "Resource ID",
        help = "The record id this is attached to.",
        index,
        model_field = "res_model"
    )]
    pub res_id: Option<i64>,
    #[field(string = "Company")]
    pub company_id: Many2one<Company>,
    #[field(
        selection = [("url", "URL"), ("binary", "File")],
        default = "binary",
        required,
        help = "You can either upload a file from your computer or copy/paste an internet link to your file."
    )]
    pub r#type: String,
    #[field(string = "Url", index)]
    pub url: Option<String>,
    #[field(
        string = "Is public document",
        help = "Public attachments can be read by anyone, without access to the record",
        default = false
    )]
    pub public: bool,
    #[field(
        string = "Access Token",
        help = "Token giving read access to this attachment through its link",
        sensitive,
        readonly
    )]
    pub access_token: Option<String>,
    #[field(
        string = "Checksum/SHA256",
        help = "SHA-256 of the content: its address in the attachment store",
        index,
        readonly
    )]
    pub checksum: Option<String>,
    #[field(string = "File Size", help = "Size of the content in bytes", readonly)]
    pub file_size: Option<i64>,
    #[field(
        string = "Mime Type",
        help = "Type of the content, detected from its bytes",
        readonly
    )]
    pub mimetype: Option<String>,
}
