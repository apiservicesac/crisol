use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use crisol_core::BoxFuture;
use crisol_module_base::models::Company;
use crisol_orm::{
    Environment, ModuleRoute, OrmError, RouteAnswer, RouteContract, RouteMethod, RouteRequest,
    RouteResponse,
};
use crisol_transport::MimeSniffer;
use serde_json::{Value as Json, json};

/// `GET /web/company_brand` (Odoo's `/web/binary/company_logo`): the name
/// and the logo of the main company, for the sign-in pages before anyone
/// signs in. Public and read-only: it answers nothing else of the company.
/// The logo is its 180 pixel copy (`logo_web`) as a data URI, null when the
/// company has none.
pub struct CompanyBrandRoute;

impl CompanyBrandRoute {
    pub const PATH: &'static str = "/web/company_brand";
    const MAIN_COMPANY: &'static str = "base.main_company";
    const LOGO_FIELD: &'static str = "logo_web";
    const NAME_FIELD: &'static str = "name";

    /// The logo's content as a data URI, null without a logo or a store.
    async fn logo(environment: &mut Environment, reference: &str) -> Result<Json, OrmError> {
        let Some(store) = environment.services().attachment_store.clone() else {
            return Ok(Json::Null);
        };
        let content = store.load(reference).await?;
        let mimetype = MimeSniffer::detect(&content, None);
        Ok(Json::from(format!(
            "data:{mimetype};base64,{}",
            STANDARD.encode(&content)
        )))
    }
}

impl ModuleRoute for CompanyBrandRoute {
    fn method(&self) -> RouteMethod {
        RouteMethod::Get
    }

    fn path(&self) -> &'static str {
        Self::PATH
    }

    fn summary(&self) -> &'static str {
        "The name and logo of the main company, for the sign-in pages"
    }

    fn contract(&self) -> RouteContract {
        RouteContract::new(
            None,
            RouteAnswer::Json(json!({
                "type": "object",
                "required": ["name", "logo"],
                "properties": {
                    "name": { "type": "string" },
                    "logo": { "type": ["string", "null"], "description": "A data URI of the logo, null without one" }
                }
            })),
        )
    }

    fn handle<'a>(
        &'a self,
        environment: &'a mut Environment,
        request: &'a RouteRequest,
    ) -> BoxFuture<'a, Result<RouteResponse, OrmError>> {
        let _ = request;
        Box::pin(async move {
            let company_id = environment.reference(Self::MAIN_COMPANY).await?;
            let records = environment
                .browse(Company::NAME, vec![company_id])
                .read(environment, &[Self::NAME_FIELD, Self::LOGO_FIELD])
                .await?;
            let Some(company) = records.first() else {
                return Ok(RouteResponse::NotFound(format!(
                    "{} does not exist",
                    Self::MAIN_COMPANY
                )));
            };
            let name = company
                .get(Self::NAME_FIELD)
                .and_then(|value| value.as_text())
                .unwrap_or_default()
                .to_owned();
            let logo = match company
                .get(Self::LOGO_FIELD)
                .and_then(|value| value.as_text())
            {
                Some(reference) if !reference.is_empty() => {
                    Self::logo(environment, reference).await?
                }
                _ => Json::Null,
            };
            Ok(RouteResponse::Json(json!({ "name": name, "logo": logo })))
        })
    }
}
