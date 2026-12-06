use crisol_core::typed::Many2one;
use crisol_macros::model;

/// `mail.message.subtype`: what a message is about (a discussion, a note,
/// an activity done, a stage change), which followers choose to be told of.
#[model(
    name = "mail.message.subtype",
    description = "Message subtypes",
    order = "sequence, id"
)]
pub struct MessageSubtype {
    pub id: i64,
    #[field(
        string = "Message Type",
        required,
        translate,
        help = "Message subtype gives a more precise type on the message, especially for system notifications. For example, it can be a notification related to a new record (New), or to a stage change in a process (Stage change). Message subtypes allow to precisely tune the notifications the user want to receive on its wall."
    )]
    pub name: String,
    #[field(
        string = "Description",
        text,
        translate,
        help = "Description that will be added in the message posted for this subtype. If void, the name will be added instead."
    )]
    pub description: Option<String>,
    #[field(
        string = "Internal Only",
        help = "Messages with internal subtypes will be visible only by employees, aka members of base_user group"
    )]
    pub internal: bool,
    #[field(
        string = "Parent",
        on_delete = "set_null",
        help = "Parent subtype, used for automatic subscription. This field is not correctly named. For example on a project, the parent_id of project subtypes refers to task-related subtypes."
    )]
    pub parent_id: Option<Many2one<MessageSubtype>>,
    #[field(
        string = "Relation field",
        help = "Field used to link the related model to the subtype model when using automatic subscription on a related document. The field is used to compute getattr(related_document.relation_field)."
    )]
    pub relation_field: Option<String>,
    #[field(
        string = "Model",
        help = "Model the subtype applies to. If False, this subtype applies to all models."
    )]
    pub res_model: Option<String>,
    #[field(
        string = "Default",
        default = true,
        help = "Activated by default when subscribing."
    )]
    pub r#default: bool,
    #[field(string = "Sequence", default = 1, help = "Used to order subtypes.")]
    pub sequence: i64,
    #[field(string = "Hidden", help = "Hide the subtype in the follower options")]
    pub hidden: bool,
}
