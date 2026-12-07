use crisol_core::CodeTerm;
use crisol_core::typed::{Many2one, One2many};
use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};

use crate::models::{Company, SequenceDateRange};
use crate::services::SequenceNumber;

/// `ir.sequence`: numbering of documents (`INV/2026/00042`). A number is taken
/// with a short row lock when a document is confirmed, never for drafts;
/// sequences using date ranges number each range (a year by default) apart.
#[model(name = "ir.sequence", description = "Sequence", order = "name, id")]
pub struct Sequence {
    pub id: i64,
    #[field(string = "Name", help = "Name of the sequence", required)]
    pub name: String,
    #[field(
        string = "Sequence Code",
        help = "Code used by modules to find the sequence",
        index
    )]
    pub code: Option<String>,
    #[field(
        string = "Implementation",
        help = "While assigning a sequence number to a record, the 'no gap' sequence \
                implementation ensures that each previous sequence number has been assigned \
                already. While this sequence implementation will not skip any sequence number \
                upon assignment, there can still be gaps in the sequence if records are \
                deleted. The 'no gap' implementation is slower than the standard one.",
        selection = [("standard", "Standard"), ("no_gap", "No gap")],
        default = "standard",
        required
    )]
    pub implementation: String,
    #[field(
        string = "Active",
        help = "Archived sequences give no numbers",
        default = true
    )]
    pub active: bool,
    #[field(help = "Prefix value of the record for the sequence")]
    pub prefix: Option<String>,
    #[field(help = "Suffix value of the record for the sequence")]
    pub suffix: Option<String>,
    #[field(
        string = "Next Number",
        help = "Next number of this sequence",
        required,
        default = 1
    )]
    pub number_next: i64,
    #[field(
        string = "Step",
        help = "The next number of the sequence will be incremented by this number",
        required,
        default = 1
    )]
    pub number_increment: i64,
    #[field(
        string = "Sequence Size",
        help = "Crisol will automatically adds some '0' on the left of the 'Next Number' to \
                get the required padding size.",
        required,
        default = 0
    )]
    pub padding: i64,
    #[field(
        string = "Company",
        help = "Company using the sequence; empty means every company",
        default = company()
    )]
    pub company_id: Many2one<Company>,
    #[field(
        string = "Use subsequences per date_range",
        help = "Number every date range apart, a year by default",
        default = false
    )]
    pub use_date_range: bool,
    #[field(
        string = "Subsequences",
        help = "Date ranges with their own numbering",
        inverse = "sequence_id"
    )]
    pub date_range_ids: One2many<SequenceDateRange>,
}

#[methods]
impl Sequence {
    pub const INVALID_AFFIX: CodeTerm =
        CodeTerm::new("base", "Invalid prefix or suffix for the sequence", file!());
    pub const MESSAGES: [CodeTerm; 1] = [Self::INVALID_AFFIX];

    /// Draw the next number of each sequence
    #[api(write)]
    async fn next_by_id(
        environment: &mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        let _ = arguments;
        let mut numbers = Vec::with_capacity(records.len());
        for id in records.ids() {
            numbers.push(SequenceNumber::next_by_id(environment, *id, None).await?);
        }
        Ok(serde_json::Value::from(numbers))
    }
}
