use std::sync::Arc;

/// A recordset of a model as expressions see it: iterating gives single
/// records, attributes read fields through the `QwebContext`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QwebRecords {
    pub model: Arc<str>,
    pub ids: Arc<Vec<i64>>,
}

impl QwebRecords {
    pub fn new(model: &str, ids: Vec<i64>) -> Self {
        Self {
            model: Arc::from(model),
            ids: Arc::new(ids),
        }
    }

    /// The same model with other ids.
    pub fn browse(&self, ids: Vec<i64>) -> Self {
        Self {
            model: self.model.clone(),
            ids: Arc::new(ids),
        }
    }

    pub fn len(&self) -> usize {
        self.ids.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    /// The single records, in order.
    pub(crate) fn singles(&self) -> Vec<Self> {
        self.ids.iter().map(|id| self.browse(vec![*id])).collect()
    }
}
