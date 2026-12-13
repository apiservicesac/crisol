use crisol_qweb::{HtmlEscaper, QwebValue, ValueDisplay};

pub struct QwebImage;

impl QwebImage {
    pub fn html(value: &QwebValue, options: &QwebValue) -> String {
        let content = ValueDisplay::text(value);
        let mime = Self::mime(&content);
        let alt = options
            .get("alt")
            .map(ValueDisplay::text)
            .unwrap_or_default();
        let style = options
            .get("style")
            .map(|style| {
                format!(
                    " style=\"{}\"",
                    HtmlEscaper::escape(&ValueDisplay::text(style))
                )
            })
            .unwrap_or_default();
        format!(
            "<img src=\"data:{mime};base64,{content}\" alt=\"{}\"{style}/>",
            HtmlEscaper::escape(&alt)
        )
    }

    pub fn mime(base64_content: &str) -> &'static str {
        match base64_content.get(..4) {
            Some("iVBO") => "image/png",
            Some("/9j/") => "image/jpeg",
            Some("R0lG") => "image/gif",
            Some("UklG") => "image/webp",
            Some("PD94" | "PHN2") => "image/svg+xml",
            _ => "image/png",
        }
    }
}
