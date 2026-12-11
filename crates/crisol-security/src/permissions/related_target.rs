#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RelatedTarget {
    Record { comodel: String, field: String },
    Document { field: String, model_field: String },
}
