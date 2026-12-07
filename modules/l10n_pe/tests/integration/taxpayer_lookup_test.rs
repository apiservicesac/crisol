use std::sync::{Arc, Mutex};

use crisol_core::FieldValues;
use crisol_module_base::BaseModule;
use crisol_module_base::services::{ConfigParameters, EgressPolicy};
use crisol_module_l10n_pe::PeruLocalizationModule;
use crisol_module_l10n_pe::services::{TaxpayerLookup, TaxpayerRecord};
use crisol_orm::Environment;
use crisol_testkit::TestDatabase;
use serde_json::{Value as Json, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// A stand-in for the company's SUNAT query service on a local port: a RUC
/// answer as SUNAT's taxpayer registry gives it, a DNI answer, 404 for the
/// rest. Tests never query the real service.
struct LookupService {
    url: String,
    requests: Arc<Mutex<Vec<String>>>,
}

impl LookupService {
    async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let requests = Arc::new(Mutex::new(Vec::new()));
        let received = requests.clone();
        tokio::spawn(async move {
            while let Ok((mut socket, _)) = listener.accept().await {
                let mut raw = Vec::new();
                let mut buffer = [0u8; 4096];
                while let Ok(read) = socket.read(&mut buffer).await {
                    raw.extend_from_slice(&buffer[..read]);
                    let text = String::from_utf8_lossy(&raw).to_string();
                    if read == 0 || text.ends_with('}') {
                        break;
                    }
                }
                let request = String::from_utf8_lossy(&raw).to_string();
                received.lock().unwrap().push(request.clone());
                let (status, body) = Self::answer(&request);
                let reply = format!(
                    "HTTP/1.1 {status} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = socket.write_all(reply.as_bytes()).await;
                let _ = socket.shutdown().await;
            }
        });
        Self { url, requests }
    }

    fn answer(request: &str) -> (u16, String) {
        if request.contains("\"ruc\":\"20100070970\"") {
            let data = json!({"datosContribuyente": {
                "numRuc": "20100070970",
                "desRazonSocial": "SUPERMERCADOS PERUANOS SOCIEDAD ANONIMA",
                "codEstado": "00",
                "codDomHabido": "00",
                "desDireccion": "CAL. MORELLI NRO. 181 INT. P-2",
                "ubigeo": {"codUbigeo": "150130"}
            }});
            return (
                200,
                json!({"status": "success", "message": "RUC retrieved successfully", "data": data})
                    .to_string(),
            );
        }
        if request.contains("\"dni\":\"71858088\"") {
            let data = json!({"fullName": "ANA MARIA QUISPE ROJAS", "firstName": "ANA MARIA", "address": "AV. SOL 123"});
            return (
                200,
                json!({"status": "success", "message": "DNI retrieved successfully", "data": data})
                    .to_string(),
            );
        }
        (404, json!({"detail": "Not Found"}).to_string())
    }

    fn requests(&self) -> Vec<String> {
        self.requests.lock().unwrap().clone()
    }
}

async fn database(label: &str) -> (TestDatabase, Environment) {
    EgressPolicy::allow_private_networks();
    let database = TestDatabase::installed_from_template(
        "l10n_pe",
        label,
        &[&BaseModule, &PeruLocalizationModule],
        &["l10n_pe"],
    )
    .await;
    let environment = database
        .environment()
        .await
        .with_companies(vec![1])
        .with_company(1);
    (database, environment)
}

async fn lookup(environment: &mut Environment, number: &str) -> Result<Json, String> {
    environment
        .browse("res.partner", Vec::new())
        .call(environment, "l10n_pe_lookup", json!({"number": number}))
        .await
        .map_err(|error| error.to_string())
}

#[tokio::test]
async fn a_ruc_fills_the_company_its_address_department_and_status() {
    let service = LookupService::start().await;
    let (_database, mut environment) = database("l10n_pe_lookup_ruc").await;
    let disabled = lookup(&mut environment, "20100070970").await.unwrap_err();
    assert!(disabled.contains("Settings"), "{disabled}");
    let enabled = environment
        .onchange("res.partner", FieldValues::new().with("name", "x"), None)
        .await
        .unwrap();
    assert_eq!(
        enabled.get("l10n_pe_lookup_enabled"),
        Some(&crisol_core::Value::Boolean(false))
    );

    ConfigParameters::set_str(
        &mut environment,
        TaxpayerLookup::URL_PARAMETER,
        Some(&format!("{}/", service.url)),
    )
    .await
    .unwrap();
    ConfigParameters::set_str(
        &mut environment,
        TaxpayerLookup::API_KEY_PARAMETER,
        Some("secret-key"),
    )
    .await
    .unwrap();
    let answer = lookup(&mut environment, "20100070970").await.unwrap();
    let values = &answer["values"];
    assert_eq!(values["name"], "SUPERMERCADOS PERUANOS SOCIEDAD ANONIMA");
    assert_eq!(values["vat"], "20100070970");
    assert_eq!(values["company_type"], "company");
    assert_eq!(values["street"], "CAL. MORELLI NRO. 181 INT. P-2");
    assert_eq!(values["zip"], "150130");
    assert_eq!(values["l10n_pe_taxpayer_state"], "ACTIVO");
    assert_eq!(values["l10n_pe_domicile_condition"], "HABIDO");
    assert_eq!(values["country_id"][1], "Peru");
    assert!(
        values["state_id"][1].as_str().unwrap().contains("Lima"),
        "{values}"
    );
    let request = &service.requests()[0];
    assert!(
        request.starts_with("POST /api/v1/ruc HTTP/1.1\r\n"),
        "{request}"
    );
    assert!(
        request
            .to_ascii_lowercase()
            .contains("x-api-key: secret-key\r\n"),
        "{request}"
    );
}

#[tokio::test]
async fn a_dni_fills_the_person_and_unknown_or_wrong_numbers_are_refused() {
    let service = LookupService::start().await;
    let (_database, mut environment) = database("l10n_pe_lookup_dni").await;
    ConfigParameters::set_str(
        &mut environment,
        TaxpayerLookup::URL_PARAMETER,
        Some(&service.url),
    )
    .await
    .unwrap();
    let answer = lookup(&mut environment, "7185 8088").await.unwrap();
    assert_eq!(answer["values"]["name"], "ANA MARIA QUISPE ROJAS");
    assert_eq!(answer["values"]["company_type"], "person");
    assert_eq!(answer["values"]["street"], "AV. SOL 123");
    assert!(answer["values"].get("l10n_pe_taxpayer_state").is_none());
    let unknown = lookup(&mut environment, "20999999999").await.unwrap_err();
    assert!(
        unknown.contains("No taxpayer was found for 20999999999"),
        "{unknown}"
    );
    let wrong = lookup(&mut environment, "12345").await.unwrap_err();
    assert!(wrong.contains("11 digits"), "{wrong}");
    let enabled = environment
        .onchange("res.partner", FieldValues::new().with("name", "x"), None)
        .await
        .unwrap();
    assert_eq!(
        enabled.get("l10n_pe_lookup_enabled"),
        Some(&crisol_core::Value::Boolean(true))
    );
}

#[test]
fn records_are_read_from_sunat_names_or_plain_ones() {
    let plain = TaxpayerRecord::of_company(&json!({
        "name": "ACME S.A.C.", "address": "AV. LIMA 1", "ubigeo": "40101", "state": "ACTIVO", "condition": "HABIDO"
    }));
    assert_eq!(plain.name.as_deref(), Some("ACME S.A.C."));
    assert_eq!(plain.ubigeo.as_deref(), Some("040101"));
    assert_eq!(plain.department(), Some("04"));
    assert_eq!(plain.status.as_deref(), Some("ACTIVO"));
    let person = TaxpayerRecord::of_person(
        &json!({"firstName": "ANA", "paternalSurname": "QUISPE", "maternalSurname": "-"}),
    );
    assert_eq!(person.name.as_deref(), Some("ANA QUISPE"));
    assert_eq!(
        TaxpayerLookup::number("20-100070970"),
        Some(("20100070970".to_owned(), true))
    );
    assert_eq!(TaxpayerLookup::number("ABC12345"), None);
}
