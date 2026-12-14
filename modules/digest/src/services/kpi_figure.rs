use serde_json::{Value as Json, json};

#[derive(Debug, Clone, PartialEq)]
pub struct KpiFigure {
    pub label: String,
    pub values: Vec<(String, f64, Option<f64>)>,
}

impl KpiFigure {
    pub fn to_json(&self) -> Json {
        json!({
            "label": self.label,
            "columns": self.values.iter().map(|(period, value, margin)| json!({
                "period": period,
                "value": Self::number(*value),
                "margin": margin.map(|margin| format!("{margin:+.1}%")),
            })).collect::<Vec<_>>(),
        })
    }

    fn number(value: f64) -> String {
        if value.fract() == 0.0 {
            format!("{value:.0}")
        } else {
            format!("{value:.2}")
        }
    }
}
