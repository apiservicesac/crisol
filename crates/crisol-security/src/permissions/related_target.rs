/// What the `related` scope of a grant follows from a record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RelatedTarget {
    /// A stored many2one `field` to records of `comodel`.
    Record { comodel: String, field: String },
    /// A record reference (Odoo's `Many2oneReference`): the integer `field`
    /// holds the id of a record of the model named by `model_field`.
    Document { field: String, model_field: String },
}
