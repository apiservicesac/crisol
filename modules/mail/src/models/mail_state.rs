use crisol_macros::Selection;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Selection)]
pub enum MailState {
    Outgoing,
    Sent,
    Received,
    #[selection(label = "Delivery Failed")]
    Exception,
    #[selection(label = "Cancelled")]
    Cancel,
}
