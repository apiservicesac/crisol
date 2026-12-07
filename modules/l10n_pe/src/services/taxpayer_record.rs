use serde_json::Value as Json;

/// What the lookup service answered for a RUC or a DNI, read tolerantly:
/// SUNAT's own field names (`desRazonSocial`, `desDireccion`,
/// `ubigeo.codUbigeo`, `codEstado`, `codDomHabido`, under
/// `datosContribuyente` or not) and plain ones (`name`, `address`,
/// `ubigeo`, `state`, `condition`, `fullName`) are both understood.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaxpayerRecord {
    pub name: Option<String>,
    pub address: Option<String>,
    /// INEI ubigeo of the district (6 digits): department, province, district.
    pub ubigeo: Option<String>,
    /// SUNAT's taxpayer status (ACTIVO, BAJA DEFINITIVA…).
    pub status: Option<String>,
    /// SUNAT's domicile condition (HABIDO, NO HABIDO…).
    pub condition: Option<String>,
}

impl TaxpayerRecord {
    /// SUNAT's taxpayer status codes (`codEstado`).
    pub const STATUSES: [(&'static str, &'static str); 7] = [
        ("00", "ACTIVO"),
        ("01", "BAJA PROVISIONAL"),
        ("02", "BAJA PROV. POR OFICIO"),
        ("03", "SUSPENSION TEMPORAL"),
        ("10", "BAJA DEFINITIVA"),
        ("11", "BAJA DE OFICIO"),
        ("22", "INHABILITADO-VENT.UN"),
    ];
    /// SUNAT's domicile condition codes (`codDomHabido`).
    pub const CONDITIONS: [(&'static str, &'static str); 5] = [
        ("00", "HABIDO"),
        ("09", "PENDIENTE"),
        ("11", "POR VERIFICAR"),
        ("12", "NO HABIDO"),
        ("20", "NO HALLADO"),
    ];

    /// The record of a RUC from the service's `data`.
    pub fn of_company(data: &Json) -> Self {
        let taxpayer = data.get("datosContribuyente").unwrap_or(data);
        Self {
            name: Self::text(
                taxpayer,
                &["desRazonSocial", "razonSocial", "name", "nombre"],
            ),
            address: Self::text(taxpayer, &["desDireccion", "direccion", "address"]),
            ubigeo: Self::ubigeo(taxpayer),
            status: Self::coded(taxpayer, "codEstado", &Self::STATUSES)
                .or_else(|| Self::text(taxpayer, &["desEstado", "estado", "state", "status"])),
            condition: Self::coded(taxpayer, "codDomHabido", &Self::CONDITIONS)
                .or_else(|| Self::text(taxpayer, &["desDomHabido", "condicion", "condition"])),
        }
    }

    /// The record of a DNI from the service's `data`.
    pub fn of_person(data: &Json) -> Self {
        let name = Self::text(data, &["fullName", "nombreCompleto", "name"]).or_else(|| {
            let parts: Vec<String> = ["firstName", "paternalSurname", "maternalSurname"]
                .iter()
                .filter_map(|key| Self::text(data, &[key]))
                .collect();
            (!parts.is_empty()).then(|| parts.join(" "))
        });
        Self {
            name,
            address: Self::text(data, &["address", "direccion", "desDir"]),
            ubigeo: Self::ubigeo(data),
            status: None,
            condition: None,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.name.is_none() && self.address.is_none()
    }

    /// The department's two digits of the ubigeo (`15` for Lima).
    pub fn department(&self) -> Option<&str> {
        self.ubigeo.as_deref().and_then(|ubigeo| ubigeo.get(..2))
    }

    fn ubigeo(data: &Json) -> Option<String> {
        let value = data.get("ubigeo")?;
        let code = match value {
            Json::Object(_) => Self::text(value, &["codUbigeo", "code"]),
            Json::String(code) => Some(code.trim().to_owned()),
            Json::Number(number) => Some(number.to_string()),
            _ => None,
        }?;
        (code.len() >= 2 && code.chars().all(|character| character.is_ascii_digit()))
            .then(|| format!("{code:0>6}"))
    }

    fn coded(data: &Json, key: &str, codes: &[(&str, &str)]) -> Option<String> {
        let code = Self::text(data, &[key])?;
        codes
            .iter()
            .find(|(known, _)| *known == code)
            .map(|(_, label)| (*label).to_owned())
    }

    fn text(data: &Json, keys: &[&str]) -> Option<String> {
        keys.iter().find_map(|key| {
            data.get(*key)
                .and_then(Json::as_str)
                .map(str::trim)
                .filter(|text| !text.is_empty() && *text != "-")
                .map(str::to_owned)
        })
    }
}
