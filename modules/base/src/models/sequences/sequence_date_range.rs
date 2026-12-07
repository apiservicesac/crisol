use chrono::NaiveDate;
use crisol_core::typed::Many2one;
use crisol_macros::model;

use crate::models::Sequence;

/// `ir.sequence.date_range`: the numbering of a sequence over a period, such
/// as one fiscal year.
#[model(
    name = "ir.sequence.date_range",
    description = "Sequence Date Range",
    order = "date_from, id",
    rec_name = "sequence_id"
)]
pub struct SequenceDateRange {
    pub id: i64,
    #[field(string = "From", help = "First day of the range", required)]
    pub date_from: NaiveDate,
    #[field(string = "To", help = "Last day of the range", required)]
    pub date_to: NaiveDate,
    #[field(
        string = "Main Sequence",
        help = "Sequence the range belongs to",
        required,
        index,
        on_delete = "cascade"
    )]
    pub sequence_id: Many2one<Sequence>,
    #[field(
        string = "Next Number",
        help = "Next number of this sequence",
        required,
        default = 1
    )]
    pub number_next: i64,
}
