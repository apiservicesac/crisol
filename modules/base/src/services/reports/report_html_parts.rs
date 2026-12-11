use scraper::{Html, Selector};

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

    pub fn page(&self, content: &str) -> String {
        format!(
            "<!DOCTYPE html><html><head>{}</head><body class=\"o_body_pdf\">{content}</body></html>",
            self.head
        )
    }
}
