use std::fmt::Write;

use crisol_core::{CodeTerm, FieldValues, Value};
use crisol_orm::{Environment, OrmError};

use super::{ActivityStates, EmailLayout, MessagePoster, PostedMessage};
use crate::models::{Activity, ActivityType};

/// Marks activities done (Odoo's `_action_done`): logs on each record which
/// activity was done, with its note and the feedback, under the Activities
/// subtype, then archives the activity with its done date. Users assigned
/// to an activity may mark it done without access to the record.
pub struct ActivityCompletion;

impl ActivityCompletion {
    pub const DONE: CodeTerm = CodeTerm::new(
        "mail",
        "%s done",
        "modules/mail/src/services/activity_completion.rs",
    );
    pub const ORIGINAL_NOTE: CodeTerm = CodeTerm::new(
        "mail",
        "Original note:",
        "modules/mail/src/services/activity_completion.rs",
    );
    pub const FEEDBACK: CodeTerm = CodeTerm::new(
        "mail",
        "Feedback:",
        "modules/mail/src/services/activity_completion.rs",
    );
    pub const MESSAGES: [CodeTerm; 3] = [Self::DONE, Self::ORIGINAL_NOTE, Self::FEEDBACK];

    pub async fn complete(
        environment: &mut Environment,
        ids: &[i64],
        feedback: Option<String>,
    ) -> Result<(), OrmError> {
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Activity::NAME, ids.to_vec())
                    .read(
                        environment,
                        &[
                            "id",
                            "res_model",
                            "res_id",
                            "activity_type_id",
                            "summary",
                            "note",
                            "active",
                        ],
                    )
                    .await
            })
            .await;
        let today = ActivityStates::today(environment).await?;
        for row in rows? {
            if row.get("active") == Some(&Value::Boolean(false)) {
                continue;
            }
            let (Some(model), Some(res_id)) = (
                row.get("res_model")
                    .and_then(Value::as_text)
                    .map(str::to_owned),
                row.get("res_id").and_then(Value::as_integer),
            ) else {
                continue;
            };
            let activity_type_id = row.get("activity_type_id").and_then(Value::as_integer);
            let body = Self::body(environment, &row, activity_type_id, feedback.as_deref()).await?;
            if environment.registry().model(&model).is_ok() {
                let posted = PostedMessage::new(&body, PostedMessage::ACTIVITIES_SUBTYPE)
                    .message_type(PostedMessage::NOTIFICATION)
                    .activity_type(activity_type_id);
                MessagePoster::post(environment, &model, res_id, &posted).await?;
            }
            let mut values = FieldValues::new()
                .with("active", false)
                .with("date_done", Value::Date(today));
            if let Some(feedback) = &feedback {
                values.insert("feedback", Value::Text(feedback.clone()));
            }
            let archived = environment
                .as_superuser(async |environment| {
                    environment
                        .browse(
                            Activity::NAME,
                            vec![
                                row.get("id")
                                    .and_then(Value::as_integer)
                                    .unwrap_or_default(),
                            ],
                        )
                        .write(environment, values)
                        .await
                })
                .await;
            archived?;
        }
        Ok(())
    }

    async fn body(
        environment: &mut Environment,
        activity: &FieldValues,
        activity_type_id: Option<i64>,
        feedback: Option<&str>,
    ) -> Result<String, OrmError> {
        let type_name = match activity_type_id {
            Some(type_id) => environment
                .display_names(ActivityType::NAME, &[type_id])
                .await?
                .remove(&type_id)
                .unwrap_or_default(),
            None => String::new(),
        };
        let mut body = format!(
            "<p>{}",
            EmailLayout::escape(&environment.translate(&Self::DONE).replace("%s", &type_name))
        );
        if let Some(summary) = activity.get("summary").and_then(Value::as_text) {
            let _ = write!(body, ": {}", EmailLayout::escape(summary));
        }
        body.push_str("</p>");
        let note = activity
            .get("note")
            .and_then(Value::as_text)
            .unwrap_or_default();
        if !note.trim().is_empty() && note.trim() != "<p><br></p>" {
            let _ = write!(
                body,
                "<p><b>{}</b></p>{note}",
                EmailLayout::escape(&environment.translate(&Self::ORIGINAL_NOTE))
            );
        }
        if let Some(feedback) = feedback.filter(|feedback| !feedback.trim().is_empty()) {
            let lines: Vec<String> = feedback.lines().map(EmailLayout::escape).collect();
            let _ = write!(
                body,
                "<p><b>{}</b></p><p>{}</p>",
                EmailLayout::escape(&environment.translate(&Self::FEEDBACK)),
                lines.join("<br>")
            );
        }
        Ok(body)
    }
}
