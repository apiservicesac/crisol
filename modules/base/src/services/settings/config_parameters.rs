use crisol_core::{Domain, DomainOperator, FieldValues, Value};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::json;

use crate::models::ConfigParameter;

/// Typed access to system parameters, as Odoo 20's `get_str`, `get_int`,
/// `get_float`, `get_bool` and their `set_*`. A parameter that is missing,
/// blank or not of the asked type reads as `None`; setting `None` leaves it
/// blank (undefined). Values are stored as Odoo stores them (`True`, `42`,
/// `0.5`), so databases moved from Odoo read the same. Runs as the
/// superuser: callers check who may read or change the setting.
pub struct ConfigParameters;

impl ConfigParameters {
    /// Texts Odoo's `str2bool` reads as true and as false.
    pub const TRUE_TEXTS: [&'static str; 6] = ["true", "1", "yes", "y", "t", "on"];
    pub const FALSE_TEXTS: [&'static str; 6] = ["false", "0", "no", "n", "f", "off"];

    pub async fn get_str(
        environment: &mut Environment,
        key: &str,
    ) -> Result<Option<String>, OrmError> {
        Ok(Self::find(environment, key)
            .await?
            .and_then(|(_, value)| value)
            .filter(|value| !value.is_empty()))
    }

    pub async fn get_int(
        environment: &mut Environment,
        key: &str,
    ) -> Result<Option<i64>, OrmError> {
        Ok(Self::get_str(environment, key)
            .await?
            .and_then(|value| value.trim().parse().ok()))
    }

    pub async fn get_float(
        environment: &mut Environment,
        key: &str,
    ) -> Result<Option<f64>, OrmError> {
        Ok(Self::get_str(environment, key)
            .await?
            .and_then(|value| value.trim().parse().ok()))
    }

    pub async fn get_bool(
        environment: &mut Environment,
        key: &str,
    ) -> Result<Option<bool>, OrmError> {
        Ok(Self::get_str(environment, key).await?.and_then(|value| {
            let value = value.trim().to_lowercase();
            if Self::TRUE_TEXTS.contains(&value.as_str()) {
                Some(true)
            } else if Self::FALSE_TEXTS.contains(&value.as_str()) {
                Some(false)
            } else {
                None
            }
        }))
    }

    pub async fn set_str(
        environment: &mut Environment,
        key: &str,
        value: Option<&str>,
    ) -> Result<(), OrmError> {
        Self::set(environment, key, value.map(str::to_owned)).await
    }

    pub async fn set_int(
        environment: &mut Environment,
        key: &str,
        value: Option<i64>,
    ) -> Result<(), OrmError> {
        Self::set(environment, key, value.map(|number| number.to_string())).await
    }

    pub async fn set_float(
        environment: &mut Environment,
        key: &str,
        value: Option<f64>,
    ) -> Result<(), OrmError> {
        Self::set(environment, key, value.map(|number| format!("{number:?}"))).await
    }

    pub async fn set_bool(
        environment: &mut Environment,
        key: &str,
        value: Option<bool>,
    ) -> Result<(), OrmError> {
        let text = value.map(|flag| if flag { "True" } else { "False" }.to_owned());
        Self::set(environment, key, text).await
    }

    /// Creates the parameter or writes it when its value changes.
    async fn set(
        environment: &mut Environment,
        key: &str,
        value: Option<String>,
    ) -> Result<(), OrmError> {
        let stored = value.clone().map_or(Value::Null, Value::Text);
        environment
            .as_superuser(
                async |environment| match Self::find(environment, key).await? {
                    Some((_, current)) if current == value => Ok(()),
                    Some((id, _)) => {
                        environment
                            .browse(ConfigParameter::NAME, vec![id])
                            .write(environment, FieldValues::new().with("value", stored))
                            .await
                    }
                    None => environment
                        .create(
                            ConfigParameter::NAME,
                            vec![FieldValues::new().with("key", key).with("value", stored)],
                        )
                        .await
                        .map(|_| ()),
                },
            )
            .await
    }

    /// The id and value of a parameter, read as the superuser.
    async fn find(
        environment: &mut Environment,
        key: &str,
    ) -> Result<Option<(i64, Option<String>)>, OrmError> {
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        ConfigParameter::NAME,
                        &Domain::condition("key", DomainOperator::Equal, json!(key)),
                        &["value"],
                        &SearchOptions::new().limit(1),
                    )
                    .await
            })
            .await;
        Ok(rows?.first().and_then(|row| {
            let id = row.get("id").and_then(Value::as_integer)?;
            let value = row.get("value").and_then(Value::as_text).map(str::to_owned);
            Some((id, value))
        }))
    }
}
