use thiserror::Error;

/// Every error raised while parsing, inheriting or compiling views and data files.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum ViewError {
    #[error("invalid XML: {0}")]
    InvalidXml(String),
    #[error("element <{element}> requires the attribute `{attribute}`")]
    MissingAttribute { element: String, attribute: String },
    #[error("unsupported XPath `{expression}`: {reason}")]
    UnsupportedXPath { expression: String, reason: String },
    #[error("element `{expression}` cannot be located in the parent view")]
    TargetNotFound { expression: String },
    #[error("invalid inheritance spec: {0}")]
    InvalidSpec(String),
    #[error("cannot apply view `{xml_id}`: {source}")]
    Extension {
        xml_id: String,
        #[source]
        source: Box<Self>,
    },
    #[error("view `{xml_id}` does not exist")]
    UnknownView { xml_id: String },
    #[error("view inheritance cycle through `{xml_id}`")]
    InheritanceCycle { xml_id: String },
    #[error("invalid data file: {0}")]
    InvalidDataFile(String),
    #[error("invalid field `{field}` on model `{model}`: {reason}")]
    InvalidModelField {
        model: String,
        field: String,
        reason: String,
    },
    #[error("invalid view expression `{expression}`: {reason}")]
    InvalidExpression { expression: String, reason: String },
}

impl From<quick_xml::Error> for ViewError {
    fn from(error: quick_xml::Error) -> Self {
        Self::InvalidXml(error.to_string())
    }
}
