use crisol_core::typed::Many2many;
use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use crate::models::{FormOnlyValue, User};
use crate::services::{ActionResponse, IdentityCheck, PasswordReset};

#[model(
    name = "change.password.wizard",
    description = "Change Password Wizard",
    transient
)]
pub struct ChangePasswordWizard {
    pub id: i64,
    #[field(
        string = "Users",
        relation = "change_password_wizard_user_rel",
        column = "wizard_id",
        comodel_column = "user_id"
    )]
    pub user_ids: Many2many<User>,
    #[field(
        string = "New Passwords",
        help = "The new password of each user, by user id; users left blank keep theirs",
        compute = FormOnlyValue,
        inverse = FormOnlyValue,
        depends = ["id"]
    )]
    pub new_passwords: Option<serde_json::Value>,
}

#[methods]
impl ChangePasswordWizard {
    #[api(
        write,
        description = "Set the new passwords and close the users' sessions"
    )]
    async fn change_password_button(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let passwords = PasswordReset::from_arguments(&arguments);
        if let Some(check) =
            IdentityCheck::require(environment, &records, "change_password_button", &arguments)
                .await?
        {
            return Ok(check);
        }
        PasswordReset::apply(environment, &passwords).await?;
        records.unlink(environment).await?;
        Ok(ActionResponse::CloseWindow.into())
    }
}
