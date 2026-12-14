use std::collections::HashMap;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use crisol_core::Value;
use crisol_core::typed::ContentHash;
use crisol_module_base::models::Company;
use crisol_orm::{Environment, OrmError};
use serde_json::Value as Json;

pub struct LogoColors {
    pub primary: String,
    pub secondary: String,
}

impl LogoColors {
    const SAMPLE_SIZE: u32 = 64;
    const OPAQUE: u8 = 128;
    const LIGHT: u8 = 215;
    const DISTINCT: u32 = 90;
    const BUCKET_SHIFT: u8 = 4;

    pub fn extract(bytes: &[u8]) -> Option<Self> {
        let image = image::load_from_memory(bytes).ok()?;
        let sample = image
            .thumbnail(Self::SAMPLE_SIZE, Self::SAMPLE_SIZE)
            .to_rgba8();
        let mut buckets: HashMap<[u8; 3], (u32, [u64; 3])> = HashMap::new();
        for pixel in sample.pixels() {
            let [red, green, blue, alpha] = pixel.0;
            if alpha < Self::OPAQUE
                || (red > Self::LIGHT && green > Self::LIGHT && blue > Self::LIGHT)
            {
                continue;
            }
            let key = [
                red >> Self::BUCKET_SHIFT,
                green >> Self::BUCKET_SHIFT,
                blue >> Self::BUCKET_SHIFT,
            ];
            let bucket = buckets.entry(key).or_insert((0, [0; 3]));
            bucket.0 += 1;
            bucket.1[0] += u64::from(red);
            bucket.1[1] += u64::from(green);
            bucket.1[2] += u64::from(blue);
        }
        let mut ranked: Vec<(u32, [u8; 3])> = buckets
            .into_values()
            .map(|(count, sums)| (count, sums.map(|sum| (sum / u64::from(count)) as u8)))
            .collect();
        ranked.sort_by(|left, right| right.0.cmp(&left.0).then(left.1.cmp(&right.1)));
        let primary = ranked.first()?.1;
        let secondary = ranked
            .iter()
            .map(|(_, color)| *color)
            .find(|color| Self::distance(*color, primary) >= Self::DISTINCT)
            .unwrap_or_else(|| primary.map(|channel| (u16::from(channel) * 6 / 10) as u8));
        Some(Self {
            primary: Self::hex(primary),
            secondary: Self::hex(secondary),
        })
    }

    pub async fn of_record(
        environment: &mut Environment,
        record: &Json,
    ) -> Result<Option<Self>, OrmError> {
        if let Some(text) = record.get("logo").and_then(Json::as_str) {
            let bytes = Self::content(environment, text).await;
            return Ok(bytes.and_then(|bytes| Self::extract(&bytes)));
        }
        if record
            .get("logo")
            .is_some_and(|logo| logo == &Json::Bool(false) || logo.is_null())
        {
            return Ok(None);
        }
        let Some(company_id) = record.get("company_id").and_then(Json::as_i64) else {
            return Ok(None);
        };
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Company::NAME, vec![company_id])
                    .read(environment, &["logo"])
                    .await
            })
            .await?;
        Ok(match rows.first().and_then(|row| row.get("logo")) {
            Some(Value::Bytes(bytes)) => Self::extract(bytes),
            Some(Value::Text(text)) => Self::content(environment, text)
                .await
                .and_then(|bytes| Self::extract(&bytes)),
            _ => None,
        })
    }

    async fn content(environment: &Environment, text: &str) -> Option<Vec<u8>> {
        if !ContentHash::is_valid(text) {
            return Self::decode(text);
        }
        let store = environment.services().attachment_store.clone()?;
        store.load(text).await.ok()
    }

    fn decode(text: &str) -> Option<Vec<u8>> {
        let data = text.split_once(";base64,").map_or(text, |(_, data)| data);
        STANDARD
            .decode(data.trim())
            .ok()
            .filter(|bytes| !bytes.is_empty())
    }

    fn distance(left: [u8; 3], right: [u8; 3]) -> u32 {
        left.iter()
            .zip(right)
            .map(|(left, right)| u32::from(left.abs_diff(right)))
            .sum()
    }

    fn hex(color: [u8; 3]) -> String {
        format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2])
    }
}
