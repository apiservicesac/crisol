use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use qrcode::QrCode;
use qrcode::render::svg;

use super::{Totp, TotpSecret};

pub struct TotpProvisioning;

impl TotpProvisioning {
    pub const QR_SIZE: u32 = 200;

    pub fn url(issuer: &str, login: &str, secret: &str) -> String {
        let label = format!("{}:{}", Self::encoded(issuer), Self::encoded(login));
        format!(
            "otpauth://totp/{label}?secret={}&issuer={}&algorithm={}&digits={}&period={}",
            TotpSecret::compact(secret),
            Self::encoded(issuer),
            Totp::ALGORITHM,
            Totp::DIGITS,
            Totp::TIMESTEP
        )
    }

    pub fn qr_code(url: &str) -> Option<String> {
        let code = QrCode::new(url.as_bytes()).ok()?;
        let image = code
            .render::<svg::Color<'_>>()
            .min_dimensions(Self::QR_SIZE, Self::QR_SIZE)
            .build();
        Some(format!(
            "data:image/svg+xml;base64,{}",
            STANDARD.encode(image.as_bytes())
        ))
    }

    fn encoded(text: &str) -> String {
        text.bytes()
            .map(|byte| match byte {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'@' => {
                    char::from(byte).to_string()
                }
                other => format!("%{other:02X}"),
            })
            .collect()
    }
}
