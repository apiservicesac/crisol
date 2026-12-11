use crisol_core::ContentHash;

pub(crate) struct AvatarPlaceholder;

impl AvatarPlaceholder {
    pub(crate) const MIMETYPE: &'static str = "image/svg+xml";
    pub(crate) const SIZE: u32 = 180;

    pub(crate) fn svg(name: &str, seed: &str) -> Vec<u8> {
        let initial = name
            .trim()
            .chars()
            .next()
            .map(|letter| letter.to_uppercase().collect::<String>())
            .unwrap_or_default();
        format!(
            "<?xml version='1.0' encoding='UTF-8' ?>\
             <svg height='{size}' width='{size}' xmlns='http://www.w3.org/2000/svg'>\
             <rect fill='{color}' height='{size}' width='{size}'/>\
             <text fill='#ffffff' font-size='96' text-anchor='middle' x='90' y='125' \
             font-family='sans-serif'>{}</text></svg>",
            Self::escape(&initial),
            size = Self::SIZE,
            color = Self::color(&format!("{name}{seed}")),
        )
        .into_bytes()
    }

    fn color(seed: &str) -> String {
        let digest = ContentHash::of(seed.as_bytes());
        let byte = |position: usize| {
            u32::from_str_radix(&digest[position * 2..position * 2 + 2], 16).unwrap_or(0)
        };
        let hue = byte(0) * 360 / 255;
        let saturation = 40 + byte(1) * 30 / 255;
        format!("hsl({hue}, {saturation}%, 45%)")
    }

    fn escape(text: &str) -> String {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('\'', "&apos;")
            .replace('"', "&quot;")
    }
}
