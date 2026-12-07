/// What a sequence needs to give a number.
pub(crate) struct SequenceSettings {
    pub(crate) prefix: Option<String>,
    pub(crate) suffix: Option<String>,
    pub(crate) padding: i64,
    pub(crate) number_increment: i64,
    pub(crate) use_date_range: bool,
}
