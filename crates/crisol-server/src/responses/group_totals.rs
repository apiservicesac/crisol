use std::collections::BTreeMap;

use crisol_core::{CrisolError, Value};
use crisol_orm::GroupRow;
use serde_json::{Map, Value as JsonValue, json};

#[derive(Default)]
pub(crate) struct GroupTotals<'a> {
    count: i64,
    sums: BTreeMap<&'a str, Value>,
}

impl<'a> GroupTotals<'a> {
    pub(crate) fn of(groups: &'a [GroupRow]) -> Result<Self, CrisolError> {
        let mut totals = Self::default();
        for group in groups {
            totals.count += group.count;
            for (field_name, sum) in &group.sums {
                let total = match totals.sums.get(field_name.as_str()) {
                    Some(accumulated) => accumulated.checked_add(sum).ok_or_else(|| {
                        CrisolError::Validation(format!("the total of `{field_name}` is too large"))
                    })?,
                    None => sum.clone(),
                };
                totals.sums.insert(field_name, total);
            }
        }
        Ok(totals)
    }

    pub(crate) fn to_json(&self) -> JsonValue {
        let sums: Map<String, JsonValue> = self
            .sums
            .iter()
            .map(|(field_name, total)| ((*field_name).to_owned(), total.to_json()))
            .collect();
        json!({ "count": self.count, "aggregates": sums })
    }
}
