use crisol_expression::ComparisonOperator;
use std::cmp::Ordering;

use crate::{
    ExpressionEvaluator, QwebContext, QwebError, QwebRecords, QwebValue, ValueComparison,
    ValueDisplay,
};

/// The recordset methods templates use without reaching the database
/// themselves: `filtered`, `mapped` and `sorted` (with a lambda or a field
/// name) and `ensure_one`; any other goes to the `QwebContext`.
pub(crate) struct RecordsMethods;

impl RecordsMethods {
    pub(crate) async fn call(
        records: &QwebRecords,
        name: &str,
        arguments: Vec<QwebValue>,
        keywords: Vec<(String, QwebValue)>,
        context: &mut dyn QwebContext,
    ) -> Result<QwebValue, QwebError> {
        match name {
            "filtered" => Self::filtered(records, arguments.first(), context).await,
            "mapped" => Self::mapped(records, arguments.first(), context).await,
            "sorted" => {
                let key = arguments
                    .first()
                    .or_else(|| Self::keyword(&keywords, "key"));
                let reverse = Self::keyword(&keywords, "reverse").is_some_and(QwebValue::is_truthy);
                Self::sorted(records, key.cloned(), reverse, context).await
            }
            "ensure_one" => match records.len() {
                1 => Ok(QwebValue::Records(records.clone())),
                _ => Err(QwebError::evaluation(format!(
                    "Expected singleton: {}",
                    ValueDisplay::text(&QwebValue::Records(records.clone()))
                ))),
            },
            other => context
                .method(records, other, arguments)
                .await?
                .ok_or_else(|| {
                    QwebError::evaluation(format!(
                        "'{}' object has no attribute '{other}'",
                        records.model
                    ))
                }),
        }
    }

    async fn filtered(
        records: &QwebRecords,
        condition: Option<&QwebValue>,
        context: &mut dyn QwebContext,
    ) -> Result<QwebValue, QwebError> {
        let mut kept = Vec::new();
        for single in records.singles() {
            let value = Self::key_of(&single, condition, context).await?;
            if value.is_truthy() {
                kept.extend(single.ids.iter().copied());
            }
        }
        Ok(QwebValue::Records(records.browse(kept)))
    }

    /// Values of a field path or a lambda for each record: records of one
    /// model become one recordset, without duplicates; other values a list.
    async fn mapped(
        records: &QwebRecords,
        function: Option<&QwebValue>,
        context: &mut dyn QwebContext,
    ) -> Result<QwebValue, QwebError> {
        if let Some(QwebValue::Text(path)) = function
            && let Some((first, rest)) = path.split_once('.')
        {
            let first = QwebValue::from(first);
            let intermediate = Box::pin(Self::mapped(records, Some(&first), context)).await?;
            return match intermediate {
                QwebValue::Records(intermediate) => {
                    let rest_path = QwebValue::from(rest);
                    Box::pin(Self::mapped(&intermediate, Some(&rest_path), context)).await
                }
                other => Err(QwebError::evaluation(format!(
                    "cannot map `{rest}` on {}",
                    other.type_name()
                ))),
            };
        }
        let mut values = Vec::with_capacity(records.len());
        for single in records.singles() {
            values.push(Self::key_of(&single, function, context).await?);
        }
        let model = values.iter().find_map(|value| match value {
            QwebValue::Records(mapped) => Some(mapped.model.clone()),
            _ => None,
        });
        match model {
            Some(model)
                if values.iter().all(
                    |value| matches!(value, QwebValue::Records(mapped) if mapped.model == model),
                ) =>
            {
                let mut ids: Vec<i64> = Vec::new();
                for value in &values {
                    if let QwebValue::Records(mapped) = value {
                        for id in mapped.ids.iter() {
                            if !ids.contains(id) {
                                ids.push(*id);
                            }
                        }
                    }
                }
                Ok(QwebValue::Records(QwebRecords::new(&model, ids)))
            }
            _ => Ok(QwebValue::list(values)),
        }
    }

    async fn sorted(
        records: &QwebRecords,
        key: Option<QwebValue>,
        reverse: bool,
        context: &mut dyn QwebContext,
    ) -> Result<QwebValue, QwebError> {
        let Some(key) = key.filter(|key| !matches!(key, QwebValue::None)) else {
            return context
                .method(records, "sorted", Vec::new())
                .await?
                .ok_or_else(|| QwebError::evaluation("sorted() needs a key"));
        };
        let mut keyed: Vec<(QwebValue, i64)> = Vec::with_capacity(records.len());
        for single in records.singles() {
            let value = Self::key_of(&single, Some(&key), context).await?;
            keyed.push((value, single.ids[0]));
        }
        let mut failure = None;
        keyed.sort_by(|(left, _), (right, _)| {
            match ValueComparison::compare(ComparisonOperator::Less, left, right) {
                Ok(true) => Ordering::Less,
                Ok(false) if ValueComparison::equal(left, right) => Ordering::Equal,
                Ok(false) => Ordering::Greater,
                Err(error) => {
                    failure = Some(error);
                    Ordering::Equal
                }
            }
        });
        if let Some(error) = failure {
            return Err(error);
        }
        if reverse {
            keyed.reverse();
        }
        Ok(QwebValue::Records(
            records.browse(keyed.into_iter().map(|(_, id)| id).collect()),
        ))
    }

    /// A lambda's result or a field's value for one record; the record itself without a function.
    async fn key_of(
        single: &QwebRecords,
        function: Option<&QwebValue>,
        context: &mut dyn QwebContext,
    ) -> Result<QwebValue, QwebError> {
        match function {
            Some(QwebValue::Lambda(lambda)) => {
                ExpressionEvaluator::call_lambda(
                    lambda,
                    vec![QwebValue::Records(single.clone())],
                    context,
                )
                .await
            }
            Some(QwebValue::Text(field_name)) => {
                ExpressionEvaluator::attribute(
                    &QwebValue::Records(single.clone()),
                    field_name,
                    context,
                )
                .await
            }
            None => Ok(QwebValue::Records(single.clone())),
            Some(other) => Err(QwebError::evaluation(format!(
                "'{}' object is not callable",
                other.type_name()
            ))),
        }
    }

    fn keyword<'a>(keywords: &'a [(String, QwebValue)], name: &str) -> Option<&'a QwebValue> {
        keywords
            .iter()
            .find(|(keyword, _)| keyword == name)
            .map(|(_, value)| value)
    }
}
