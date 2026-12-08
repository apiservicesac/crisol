use std::collections::{BTreeMap, HashMap};

use crisol_core::{CrisolError, FieldComputation, FieldKind};

use super::{AggregateTrigger, ModelSchema, RelatedTrigger};

/// What a change to a model must refresh elsewhere: the aggregates of the
/// parents summing it and the stored related fields copying it, by the
/// changed model.
pub(crate) struct TriggerIndex {
    pub(crate) aggregate_triggers: HashMap<String, Vec<AggregateTrigger>>,
    pub(crate) related_triggers: HashMap<String, Vec<RelatedTrigger>>,
}

impl TriggerIndex {
    pub(crate) fn build(models: &BTreeMap<String, ModelSchema>) -> Result<Self, CrisolError> {
        Ok(Self {
            aggregate_triggers: Self::aggregate_triggers(models)?,
            related_triggers: Self::related_triggers(models)?,
        })
    }

    fn aggregate_triggers(
        models: &BTreeMap<String, ModelSchema>,
    ) -> Result<HashMap<String, Vec<AggregateTrigger>>, CrisolError> {
        let mut triggers: HashMap<String, Vec<AggregateTrigger>> = HashMap::new();
        for schema in models.values() {
            for field in schema.fields() {
                let Some(FieldComputation::Aggregate(aggregate)) = &field.computation else {
                    continue;
                };
                let relation = schema.field(&aggregate.relation_field)?;
                let FieldKind::One2many { comodel, inverse } = &relation.kind else {
                    return Err(CrisolError::InvalidDefinition(format!(
                        "{}.{}: aggregates need a one2many, `{}` is not one",
                        schema.name, field.name, aggregate.relation_field
                    )));
                };
                if let Some(target) = &aggregate.target_field {
                    models[comodel].field(target)?;
                }
                triggers
                    .entry(comodel.clone())
                    .or_default()
                    .push(AggregateTrigger {
                        parent_model: schema.name.clone(),
                        parent_field: field.name.clone(),
                        child_model: comodel.clone(),
                        inverse_field: inverse.clone(),
                        function: aggregate.function,
                        target_field: aggregate.target_field.clone(),
                    });
            }
        }
        Ok(triggers)
    }

    /// For every stored related field, one trigger per hop of its path.
    fn related_triggers(
        models: &BTreeMap<String, ModelSchema>,
    ) -> Result<HashMap<String, Vec<RelatedTrigger>>, CrisolError> {
        let mut triggers: HashMap<String, Vec<RelatedTrigger>> = HashMap::new();
        for schema in models.values() {
            for field in schema.fields() {
                let Some(related) = field.related.as_ref().filter(|related| related.stored) else {
                    continue;
                };
                let mut current = schema;
                for (hop, watched_field) in related.path.iter().enumerate() {
                    triggers
                        .entry(current.name.clone())
                        .or_default()
                        .push(RelatedTrigger {
                            watched_model: current.name.clone(),
                            watched_field: watched_field.clone(),
                            model: schema.name.clone(),
                            field: field.name.clone(),
                            hop,
                        });
                    if let Some(comodel) = current.field(watched_field)?.kind.comodel() {
                        current = models
                            .get(comodel)
                            .ok_or_else(|| CrisolError::UnknownModel(comodel.to_owned()))?;
                    }
                }
            }
        }
        Ok(triggers)
    }
}
