use crisol_macros::Selection;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Selection)]
pub enum AccessReason {
    #[selection(label = "A permission of the user gives the operation")]
    Granted,
    #[selection(label = "No permission of the user gives the operation")]
    NoGrant,
    #[selection(label = "A prohibition refuses the operation")]
    Prohibited,
    #[selection(label = "The record is outside the records the permissions cover")]
    OutsideScope,
    #[selection(label = "The record belongs to a company of which the user is not a member")]
    Company,
}
