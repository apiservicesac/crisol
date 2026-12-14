use crisol_core::{Domain, Value};
use crisol_module_base::models::User;
use crisol_module_base::services::GroupImplication;
use crisol_orm::{Environment, OrmError, SearchOptions};

use crate::models::DigestTip;

pub struct DigestTips;

impl DigestTips {
    pub async fn next_for(
        environment: &mut Environment,
        user: i64,
    ) -> Result<Option<String>, OrmError> {
        environment
            .as_superuser(async |environment| {
                let users = environment
                    .browse(User::NAME, vec![user])
                    .read(environment, &["group_ids"])
                    .await?;
                let groups = match users.first().and_then(|row| row.get("group_ids")) {
                    Some(Value::Ids(ids)) => ids.clone(),
                    _ => Vec::new(),
                };
                let all_groups = GroupImplication::all_implied(environment, &groups).await?;
                let tips = environment
                    .search_read(
                        DigestTip::NAME,
                        &Domain::all(),
                        &["tip_description", "group_id", "user_ids"],
                        &SearchOptions::new(),
                    )
                    .await?;
                for tip in tips {
                    let received =
                        matches!(tip.get("user_ids"), Some(Value::Ids(ids)) if ids.contains(&user));
                    let allowed = tip
                        .get("group_id")
                        .and_then(Value::as_integer)
                        .is_none_or(|group| all_groups.contains(&group));
                    if received || !allowed {
                        continue;
                    }
                    let id = tip
                        .get("id")
                        .and_then(Value::as_integer)
                        .unwrap_or_default();
                    let mut recipients = match tip.get("user_ids") {
                        Some(Value::Ids(ids)) => ids.clone(),
                        _ => Vec::new(),
                    };
                    recipients.push(user);
                    environment
                        .browse(DigestTip::NAME, vec![id])
                        .write(
                            environment,
                            crisol_core::FieldValues::new()
                                .with("user_ids", Value::Ids(recipients)),
                        )
                        .await?;
                    return Ok(tip
                        .get("tip_description")
                        .and_then(Value::as_text)
                        .map(str::to_owned));
                }
                Ok(None)
            })
            .await
    }
}
