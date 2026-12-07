use crisol_core::BoxFuture;

use super::MethodChain;
use crate::{Environment, OrmError, RecordSet};

/// Handle to the next implementation in a chain (Odoo's `super()`).
pub struct NextMethod {
    chain: MethodChain,
    position: Option<usize>,
}

impl NextMethod {
    /// Entry point of a chain: the outermost override.
    pub fn entry(chain: MethodChain) -> Self {
        let position = chain.len().checked_sub(1);
        Self { chain, position }
    }

    pub fn call(
        self,
        environment: &mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
    ) -> BoxFuture<'_, Result<serde_json::Value, OrmError>> {
        Box::pin(async move {
            let position = self.position.ok_or_else(|| OrmError::NoParentMethod {
                model: self.chain.model.clone(),
                method: self.chain.method.clone(),
            })?;
            let handler = self.chain.link(position).handler.clone();
            let next = NextMethod {
                chain: self.chain,
                position: position.checked_sub(1),
            };
            handler.call(environment, records, arguments, next).await
        })
    }
}
