use crisol_macros::Selection;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Selection)]
pub enum NotificationStatus {
    #[selection(label = "Ready to Send")]
    Ready,
    #[selection(label = "Processing")]
    Process,
    #[selection(label = "Sent")]
    Pending,
    #[selection(label = "Delivered")]
    Sent,
    #[selection(label = "Bounced")]
    Bounce,
    Exception,
    #[selection(label = "Cancelled")]
    Canceled,
}
