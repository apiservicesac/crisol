use proc_macro2::TokenStream;
use quote::quote;

use crate::field_type::FieldType;

#[derive(Clone, Copy)]
pub(crate) enum DynamicDefault {
    User,
    Company,
    Today,
    Now,
    Language,
    Timezone,
}

impl DynamicDefault {
    pub(crate) fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "user" => Self::User,
            "company" => Self::Company,
            "today" => Self::Today,
            "now" => Self::Now,
            "lang" => Self::Language,
            "tz" => Self::Timezone,
            _ => return None,
        })
    }

    pub(crate) fn suits(self, field_type: &FieldType) -> bool {
        match self {
            Self::User | Self::Company => matches!(field_type, FieldType::Many2one(_)),
            Self::Today => matches!(field_type, FieldType::Date),
            Self::Now => matches!(field_type, FieldType::DateTime),
            Self::Language | Self::Timezone => matches!(field_type, FieldType::Char),
        }
    }

    pub(crate) fn builder_tokens(self) -> TokenStream {
        match self {
            Self::User => quote!(.default_user()),
            Self::Company => quote!(.default_company()),
            Self::Today => quote!(.default_today()),
            Self::Now => quote!(.default_now()),
            Self::Language => quote!(.default_language()),
            Self::Timezone => quote!(.default_timezone()),
        }
    }
}
