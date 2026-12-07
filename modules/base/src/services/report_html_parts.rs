use scraper::{Html, Selector};

/// A rendered report split as Odoo's `_prepare_html` does: the page's
/// `<head>`, and the `div.header`, `div.article` and `div.footer` of its
/// layout. A template without a layout is all article.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportHtmlParts {
    pub head: String,
    pub header: Option<String>,
    pub article: String,
    pub footer: Option<String>,
}

impl ReportHtmlParts {
    pub fn split(html: &str) -> Self {
        let document = Html::parse_document(html);
        let first = |css: &str| {
            Selector::parse(css).ok().and_then(|selector| {
                document
                    .select(&selector)
                    .next()
                    .map(|element| element.html())
            })
        };
        let head = Selector::parse("head")
            .ok()
            .and_then(|selector| {
                document
                    .select(&selector)
                    .next()
                    .map(|head| head.inner_html())
            })
            .unwrap_or_default();
        match first("div.article") {
            Some(article) => Self {
                head,
                header: first("div.header"),
                article,
                footer: first("div.footer"),
            },
            None => Self {
                head,
                header: None,
                article: Selector::parse("body")
                    .ok()
                    .and_then(|selector| {
                        document
                            .select(&selector)
                            .next()
                            .map(|body| body.inner_html())
                    })
                    .unwrap_or_default(),
                footer: None,
            },
        }
    }

    /// A complete page with the report's `<head>` around some content.
    pub fn page(&self, content: &str) -> String {
        format!(
            "<!DOCTYPE html><html><head>{}</head><body class=\"o_body_pdf\">{content}</body></html>",
            self.head
        )
    }
}
