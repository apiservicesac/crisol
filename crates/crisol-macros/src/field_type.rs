use syn::{GenericArgument, PathArguments, Type};

pub(crate) enum FieldType {
    Char,
    Boolean,
    Integer,
    Float,
    Monetary,
    Date,
    DateTime,
    Json,
    Html,
    Binary,
    Image,
    Properties,
    Selection(Type),
    Many2one(Type),
    One2many(Type),
    Many2many(Type),
}

impl FieldType {
    const SUPPORTED: &'static str = "String, bool, i64, f64, Decimal, NaiveDate, DateTime<Utc>, \
        serde_json::Value, Html, Binary, Image, Properties, Many2one<T>, One2many<T>, \
        Many2many<T>, an enum deriving Selection marked with `#[field(selection)]`, or an Option of one of them";

    pub(crate) fn from_type(field_type: &Type) -> syn::Result<Self> {
        let unknown = || {
            syn::Error::new_spanned(
                field_type,
                format!("unsupported field type; expected {}", Self::SUPPORTED),
            )
        };
        let Type::Path(type_path) = field_type else {
            return Err(unknown());
        };
        if type_path.qself.is_some() {
            return Err(unknown());
        }
        let segment = type_path.path.segments.last().ok_or_else(unknown)?;
        let generic = Self::single_generic(&segment.arguments);
        let name = segment.ident.to_string();
        match (name.as_str(), generic) {
            ("Option", Some(inner)) => Self::from_type(inner),
            ("String", None) => Ok(Self::Char),
            ("bool", None) => Ok(Self::Boolean),
            ("i64", None) => Ok(Self::Integer),
            ("f64", None) => Ok(Self::Float),
            ("Decimal", None) => Ok(Self::Monetary),
            ("NaiveDate", None) => Ok(Self::Date),
            ("DateTime", _) => Ok(Self::DateTime),
            ("Value", None) => Ok(Self::Json),
            ("Html", None) => Ok(Self::Html),
            ("Binary", None) => Ok(Self::Binary),
            ("Image", None) => Ok(Self::Image),
            ("Properties", None) => Ok(Self::Properties),
            ("Many2one", Some(comodel)) => Ok(Self::Many2one(comodel.clone())),
            ("One2many", Some(comodel)) => Ok(Self::One2many(comodel.clone())),
            ("Many2many", Some(comodel)) => Ok(Self::Many2many(comodel.clone())),
            _ => Err(unknown()),
        }
    }

    pub(crate) fn selection(field_type: &Type) -> Self {
        let optional = match field_type {
            Type::Path(path) => path
                .path
                .segments
                .last()
                .filter(|segment| segment.ident == "Option")
                .and_then(|segment| Self::single_generic(&segment.arguments)),
            _ => None,
        };
        Self::Selection(optional.unwrap_or(field_type).clone())
    }

    pub(crate) fn type_name(&self) -> &'static str {
        match self {
            Self::Char => "char",
            Self::Boolean => "boolean",
            Self::Integer => "integer",
            Self::Float => "float",
            Self::Monetary => "monetary",
            Self::Date => "date",
            Self::DateTime => "datetime",
            Self::Json => "json",
            Self::Html => "html",
            Self::Binary => "binary",
            Self::Image => "image",
            Self::Properties => "properties",
            Self::Selection(_) => "selection",
            Self::Many2one(_) => "many2one",
            Self::One2many(_) => "one2many",
            Self::Many2many(_) => "many2many",
        }
    }

    pub(crate) fn many2one_target(&self) -> Option<String> {
        let Self::Many2one(Type::Path(target)) = self else {
            return None;
        };
        target
            .path
            .segments
            .last()
            .map(|segment| segment.ident.to_string())
    }

    fn single_generic(arguments: &PathArguments) -> Option<&Type> {
        let PathArguments::AngleBracketed(bracketed) = arguments else {
            return None;
        };
        if bracketed.args.len() != 1 {
            return None;
        }
        match bracketed.args.first() {
            Some(GenericArgument::Type(inner)) => Some(inner),
            _ => None,
        }
    }
}
