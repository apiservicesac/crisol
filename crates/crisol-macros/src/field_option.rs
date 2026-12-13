macro_rules! field_options {
    ($($option:ident => $name:literal,)+) => {
        #[derive(Clone, Copy)]
        pub(crate) enum FieldOption {
            $($option,)+
        }

        impl FieldOption {
            const NAMES: &'static [&'static str] = &[$($name),+];

            pub(crate) fn parse(name: &str) -> Option<Self> {
                match name {
                    $($name => Some(Self::$option),)+
                    _ => None,
                }
            }

            pub(crate) fn names() -> String {
                Self::NAMES.join(", ")
            }
        }
    };
}

field_options! {
    String => "string",
    Help => "help",
    Required => "required",
    Readonly => "readonly",
    Index => "index",
    Sensitive => "sensitive",
    Secret => "secret",
    Tracking => "tracking",
    ModelField => "model_field",
    Text => "text",
    Selection => "selection",
    Default => "default",
    OnDelete => "on_delete",
    Inverse => "inverse",
    Search => "search",
    Relation => "relation",
    Column => "column",
    ComodelColumn => "comodel_column",
    Compute => "compute",
    Depends => "depends",
    Aggregate => "aggregate",
    Related => "related",
    Store => "store",
    Translate => "translate",
    MaxBytes => "max_bytes",
    MaxWidth => "max_width",
    MaxHeight => "max_height",
    ConfigParameter => "config_parameter",
    ImpliedGroup => "implied_group",
    Group => "group",
    DefaultModel => "default_model",
    Digits => "digits",
    CurrencyField => "currency_field",
    Copy => "copy",
}
