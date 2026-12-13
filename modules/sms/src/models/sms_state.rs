use crisol_macros::Selection;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Selection)]
pub enum SmsState {
    #[selection(label = "In Queue")]
    Outgoing,
    #[selection(label = "Processing")]
    Process,
    #[selection(label = "Sent")]
    Pending,
    #[selection(label = "Delivered")]
    Sent,
    Error,
    #[selection(label = "Cancelled")]
    Canceled,
}
