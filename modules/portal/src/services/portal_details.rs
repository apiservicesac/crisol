use crisol_core::{CodeTerm, Domain, FieldValues, Order, Value};
use crisol_module_base::models::{Country, Partner, User};
use crisol_module_mail::services::EmailNormalizer;
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::{Map, Value as Json, json};

use crate::PortalModule;

pub struct PortalDetails;

impl PortalDetails {
    pub const FIELDS: [&'static str; 8] = [
        "name",
        "email",
        "phone",
        "street",
        "city",
        "zip",
        "country_id",
        "vat",
    ];
    const REQUIRED: [&'static str; 2] = ["name", "email"];

    pub const MISSING: CodeTerm =
        CodeTerm::new(PortalModule::NAME, "Write your name and email.", file!());
    pub const INVALID_EMAIL: CodeTerm =
        CodeTerm::new(PortalModule::NAME, "Write a valid email address.", file!());
    pub const MESSAGES: [CodeTerm; 2] = [Self::MISSING, Self::INVALID_EMAIL];

    pub async fn read(environment: &mut Environment) -> Result<Json, OrmError> {
        let partner = Self::partner(environment).await?;
        environment
            .as_superuser(async |environment| {
                let rows = environment
                    .browse(Partner::NAME, vec![partner])
                    .read(environment, &Self::FIELDS)
                    .await?;
                let mut details = Map::new();
                if let Some(row) = rows.first() {
                    for field in Self::FIELDS {
                        let value = match row.get(field) {
                            Some(Value::Text(text)) => json!(text),
                            Some(Value::Integer(id)) => json!(id),
                            _ => Json::Bool(false),
                        };
                        details.insert(field.to_owned(), value);
                    }
                }
                let countries = environment
                    .search_read(
                        Country::NAME,
                        &Domain::all(),
                        &["name"],
                        &SearchOptions::new().order(Order::by("name")),
                    )
                    .await?
                    .iter()
                    .map(|row| {
                        json!([
                            row.get("id").and_then(Value::as_integer),
                            row.get("name").and_then(Value::as_text)
                        ])
                    })
                    .collect::<Vec<_>>();
                Ok(json!({"details": details, "countries": countries}))
            })
            .await
    }

    pub async fn write(environment: &mut Environment, arguments: &Json) -> Result<Json, OrmError> {
        let given = arguments
            .get("details")
            .and_then(Json::as_object)
            .cloned()
            .unwrap_or_default();
        let text = |field: &str| {
            given
                .get(field)
                .and_then(Json::as_str)
                .map(str::trim)
                .unwrap_or_default()
                .to_owned()
        };
        if Self::REQUIRED.iter().any(|field| text(field).is_empty()) {
            return Err(environment.user_error(Self::MISSING));
        }
        let Some(email) = EmailNormalizer::normalize(&text("email")) else {
            return Err(environment.user_error(Self::INVALID_EMAIL));
        };
        let mut values = FieldValues::new().with("email", email.as_str());
        for field in Self::FIELDS
            .iter()
            .filter(|field| !matches!(**field, "email" | "country_id"))
        {
            let value = text(field);
            values = values.with(
                field,
                if value.is_empty() {
                    Value::Null
                } else {
                    Value::from(value.as_str())
                },
            );
        }
        values = values.with(
            "country_id",
            given
                .get("country_id")
                .and_then(Json::as_i64)
                .map_or(Value::Null, Value::Integer),
        );
        let partner = Self::partner(environment).await?;
        environment
            .as_superuser(async |environment| {
                environment
                    .browse(Partner::NAME, vec![partner])
                    .write(environment, values)
                    .await
            })
            .await?;
        Self::read(environment).await
    }

    async fn partner(environment: &mut Environment) -> Result<i64, OrmError> {
        let user = environment.context().user_id().unwrap_or_default();
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(User::NAME, vec![user])
                    .read(environment, &["partner_id"])
                    .await
            })
            .await?;
        Ok(rows
            .first()
            .and_then(|row| row.get("partner_id"))
            .and_then(Value::as_integer)
            .unwrap_or_default())
    }
}
