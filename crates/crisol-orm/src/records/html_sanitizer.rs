use std::collections::{HashMap, HashSet};

use ammonia::Builder;

/// Cleans the markup written to `html` fields with an allow-list (ammonia):
/// formatting, lists, tables, links and images survive; scripts, styles,
/// event handlers, forms, frames, SVG and MathML are removed, links get
/// `rel="noopener noreferrer"` and only web, mail and phone URLs are kept.
pub struct HtmlSanitizer {
    builder: Builder<'static>,
}

impl HtmlSanitizer {
    pub(crate) const TAGS: [&'static str; 36] = [
        "a",
        "b",
        "blockquote",
        "br",
        "code",
        "div",
        "em",
        "h1",
        "h2",
        "h3",
        "h4",
        "h5",
        "h6",
        "hr",
        "i",
        "img",
        "li",
        "ol",
        "p",
        "pre",
        "s",
        "small",
        "span",
        "strike",
        "strong",
        "sub",
        "sup",
        "table",
        "tbody",
        "td",
        "tfoot",
        "th",
        "thead",
        "tr",
        "u",
        "ul",
    ];
    pub(crate) const GENERIC_ATTRIBUTES: [&'static str; 3] = ["class", "style", "title"];
    pub(crate) const LINK_ATTRIBUTES: [&'static str; 2] = ["href", "target"];
    pub(crate) const IMAGE_ATTRIBUTES: [&'static str; 4] = ["src", "alt", "width", "height"];
    pub(crate) const CELL_ATTRIBUTES: [&'static str; 2] = ["colspan", "rowspan"];
    pub(crate) const STYLE_PROPERTIES: [&'static str; 8] = [
        "background-color",
        "color",
        "font-size",
        "font-style",
        "font-weight",
        "text-align",
        "text-decoration",
        "vertical-align",
    ];
    pub(crate) const URL_SCHEMES: [&'static str; 4] = ["http", "https", "mailto", "tel"];
    /// Elements removed together with their content, not just unwrapped.
    pub(crate) const REMOVED_WITH_CONTENT: [&'static str; 2] = ["script", "style"];
    pub(crate) const LINK_REL: &'static str = "noopener noreferrer";

    pub fn new() -> Self {
        let mut builder = Builder::empty();
        builder
            .tags(HashSet::from(Self::TAGS))
            .clean_content_tags(HashSet::from(Self::REMOVED_WITH_CONTENT))
            .generic_attributes(HashSet::from(Self::GENERIC_ATTRIBUTES))
            .tag_attributes(HashMap::from([
                ("a", HashSet::from(Self::LINK_ATTRIBUTES)),
                ("img", HashSet::from(Self::IMAGE_ATTRIBUTES)),
                ("td", HashSet::from(Self::CELL_ATTRIBUTES)),
                ("th", HashSet::from(Self::CELL_ATTRIBUTES)),
            ]))
            .filter_style_properties(HashSet::from(Self::STYLE_PROPERTIES))
            .url_schemes(HashSet::from(Self::URL_SCHEMES))
            .link_rel(Some(Self::LINK_REL))
            .strip_comments(true);
        Self { builder }
    }

    pub fn sanitize(&self, markup: &str) -> String {
        self.builder.clean(markup).to_string()
    }
}

impl Default for HtmlSanitizer {
    fn default() -> Self {
        Self::new()
    }
}
