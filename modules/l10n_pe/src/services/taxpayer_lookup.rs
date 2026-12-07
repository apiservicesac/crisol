use crisol_core::{CodeTerm, CrisolError};
use crisol_module_base::services::ConfigParameters;
use crisol_orm::{Environment, OrmError};
use crisol_transport::{HttpClient, HttpRequest};
use serde_json::{Value as Json, json};

use super::TaxpayerRecord;

/// Looks a RUC (11 digits) or a DNI (8 digits) up in the company's
/// SUNAT/RENIEC query service, instead of Odoo's paid partner autocomplete.
/// The service is the one of `l10n_pe.lookup_url` (none: the feature is
/// off): `POST {url}/api/v1/ruc` `{"ruc"}` and `POST {url}/api/v1/dni`
/// `{"dni"}`, with the key of `l10n_pe.lookup_api_key` in `X-API-Key`,
/// answering `{"status": "success", "message", "data": {..}}`.
pub struct TaxpayerLookup;

impl TaxpayerLookup {
    pub const URL_PARAMETER: &'static str = "l10n_pe.lookup_url";
    pub const API_KEY_PARAMETER: &'static str = "l10n_pe.lookup_api_key";
    pub const API_KEY_HEADER: &'static str = "X-API-Key";
    pub const RUC_PATH: &'static str = "/api/v1/ruc";
    pub const DNI_PATH: &'static str = "/api/v1/dni";
    pub const RUC_LENGTH: usize = 11;
    pub const DNI_LENGTH: usize = 8;
    pub const NOT_CONFIGURED: CodeTerm = CodeTerm::new(
        "l10n_pe",
        "Set the RUC/DNI lookup service in Settings > General Settings > Peru.",
        file!(),
    );
    pub const INVALID_NUMBER: CodeTerm = CodeTerm::new(
        "l10n_pe",
        "Type a RUC of 11 digits or a DNI of 8 digits.",
        file!(),
    );
    pub const NOT_FOUND: CodeTerm =
        CodeTerm::new("l10n_pe", "No taxpayer was found for %s.", file!());
    pub const UNREACHABLE: CodeTerm = CodeTerm::new(
        "l10n_pe",
        "The RUC/DNI lookup service could not answer: %s",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 4] = [
        Self::NOT_CONFIGURED,
        Self::INVALID_NUMBER,
        Self::NOT_FOUND,
        Self::UNREACHABLE,
    ];

    /// Whether a lookup service is configured.
    pub async fn enabled(environment: &mut Environment) -> Result<bool, OrmError> {
        Ok(ConfigParameters::get_str(environment, Self::URL_PARAMETER)
            .await?
            .is_some())
    }

    /// The number typed, digits only, and whether it is a RUC.
    pub fn number(text: &str) -> Option<(String, bool)> {
        let digits: String = text.chars().filter(char::is_ascii_digit).collect();
        let only_digits = text.chars().all(|character| {
            character.is_ascii_digit() || character.is_whitespace() || character == '-'
        });
        match digits.len() {
            Self::RUC_LENGTH if only_digits => Some((digits, true)),
            Self::DNI_LENGTH if only_digits => Some((digits, false)),
            _ => None,
        }
    }

    /// The taxpayer of a RUC or a DNI.
    pub async fn find(
        environment: &mut Environment,
        text: &str,
    ) -> Result<TaxpayerRecord, OrmError> {
        let Some(base) = ConfigParameters::get_str(environment, Self::URL_PARAMETER).await? else {
            return Err(Self::refused(environment, Self::NOT_CONFIGURED, ""));
        };
        let Some((number, is_ruc)) = Self::number(text) else {
            return Err(Self::refused(environment, Self::INVALID_NUMBER, ""));
        };
        let (path, key) = if is_ruc {
            (Self::RUC_PATH, "ruc")
        } else {
            (Self::DNI_PATH, "dni")
        };
        let mut request =
            HttpRequest::new("POST", &format!("{}{path}", base.trim_end_matches('/')))
                .json(&json!({ key: number }));
        if let Some(api_key) =
            ConfigParameters::get_str(environment, Self::API_KEY_PARAMETER).await?
        {
            request = request.header(Self::API_KEY_HEADER, &api_key);
        }
        let response = match HttpClient::send(&request).await {
            Ok(response) => response,
            Err(failure) => {
                return Err(Self::refused(
                    environment,
                    Self::UNREACHABLE,
                    &failure.reason,
                ));
            }
        };
        if response.status == 404 {
            return Err(Self::refused(environment, Self::NOT_FOUND, &number));
        }
        if !response.is_success() {
            let reply: String = response.text().chars().take(200).collect();
            return Err(Self::refused(
                environment,
                Self::UNREACHABLE,
                &format!("{} {}", response.status, reply.trim()),
            ));
        }
        let answer = response.json().unwrap_or_default();
        let data = answer.get("data").cloned().unwrap_or(Json::Null);
        let failed = answer
            .get("status")
            .and_then(Json::as_str)
            .is_some_and(|status| status != "success");
        let record = if is_ruc {
            TaxpayerRecord::of_company(&data)
        } else {
            TaxpayerRecord::of_person(&data)
        };
        if failed || !data.is_object() || record.is_empty() {
            return Err(Self::refused(environment, Self::NOT_FOUND, &number));
        }
        Ok(record)
    }

    fn refused(environment: &Environment, term: CodeTerm, detail: &str) -> OrmError {
        OrmError::Core(CrisolError::Validation(
            environment.translate(&term).replace("%s", detail),
        ))
    }
}
