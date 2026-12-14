#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MailRoute {
    Thread { model: String, res_id: i64 },
    NewRecord { model: String, defaults: String },
}
