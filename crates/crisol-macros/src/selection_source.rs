use syn::LitStr;
use syn::meta::ParseNestedMeta;

use crate::string_list::StringList;

pub(crate) enum SelectionSource {
    FieldType,
    Method(LitStr),
    Options(Vec<(LitStr, LitStr)>),
}

impl SelectionSource {
    pub(crate) fn parse(meta: &ParseNestedMeta) -> syn::Result<Self> {
        if !meta.input.peek(syn::Token![=]) {
            return Ok(Self::FieldType);
        }
        let value = meta.value()?;
        if value.peek(LitStr) {
            Ok(Self::Method(value.parse()?))
        } else {
            Ok(Self::Options(StringList::parse_pairs(value)?))
        }
    }
}
