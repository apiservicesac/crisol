use crisol_views::{XPathExpression, XmlDocumentParser};
use proptest::prelude::*;

proptest! {
    #[test]
    fn any_xml_parses_or_fails_cleanly(source in "(<[a-z]{1,3}( [a-z]{1,2}=\"[^\"<]{0,4}\")?/?>|</[a-z]{1,3}>|[^<]{0,4}){0,12}") {
        let _ = XmlDocumentParser::parse(&source);
    }

    #[test]
    fn any_xpath_parses_or_fails_cleanly(source in "(//?[a-z*]{0,4}(\\[@?[a-z]{0,3}(='[^']{0,3}')?\\])?|\\.\\.?|\\PC){0,6}") {
        let _ = XPathExpression::parse(&source);
    }
}
