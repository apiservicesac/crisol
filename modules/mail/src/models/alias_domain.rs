use crisol_macros::model;

#[model(
    name = "mail.alias.domain",
    description = "Email Domain",
    order = "sequence, id",
    unique = "name"
)]
pub struct AliasDomain {
    pub id: i64,
    #[field(
        string = "Name",
        help = "Email domain e.g. 'example.com' in 'crisol@example.com'",
        required
    )]
    pub name: String,
    #[field(string = "Sequence", default = 10)]
    pub sequence: i64,
    #[field(
        string = "Bounce Alias",
        help = "Local-part of email used for Return-Path used when emails bounce e.g. 'bounce' in 'bounce@example.com'",
        default = "bounce",
        required
    )]
    pub bounce_alias: String,
    #[field(
        string = "Catchall Alias",
        help = "Local-part of email used for Reply-To to catch answers e.g. 'catchall' in 'catchall@example.com'",
        default = "catchall",
        required
    )]
    pub catchall_alias: String,
    #[field(
        string = "Default From Alias",
        help = "Default from when it does not match outgoing server filters. Can be either a local-part e.g. 'notifications' either a complete email address e.g. 'notifications@example.com' to override all outgoing emails.",
        default = "notifications"
    )]
    pub default_from: Option<String>,
}
