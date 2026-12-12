//! Procedural macros for declaring Crisol models and methods.

mod aggregate_expression;
mod api_arguments;
mod api_method;
mod constraint_arguments;
mod constraint_method;
mod default_kind;
mod dynamic_default;
mod extend_arguments;
mod extend_expansion;
mod field_default;
mod field_label;
mod field_option;
mod field_options;
mod field_type;
mod handler_name;
mod method_signature;
mod methods_expansion;
mod model_arguments;
mod model_check;
mod model_delegation;
mod model_expansion;
mod model_field;
mod model_order;
mod model_struct;
mod module_arguments;
mod module_expansion;
mod module_files;
mod override_arguments;
mod override_method;
mod selection_expansion;
mod selection_source;
mod selection_variant;
mod string_list;

use proc_macro::TokenStream;

use extend_expansion::ExtendExpansion;
use methods_expansion::MethodsExpansion;
use model_expansion::ModelExpansion;
use module_expansion::ModuleExpansion;
use selection_expansion::SelectionExpansion;

#[proc_macro_attribute]
pub fn model(arguments: TokenStream, item: TokenStream) -> TokenStream {
    ModelExpansion::expand(arguments.into(), item.into()).into()
}

#[proc_macro_attribute]
pub fn extend(arguments: TokenStream, item: TokenStream) -> TokenStream {
    ExtendExpansion::expand(arguments.into(), item.into()).into()
}

#[proc_macro_attribute]
pub fn methods(arguments: TokenStream, item: TokenStream) -> TokenStream {
    MethodsExpansion::expand(arguments.into(), item.into()).into()
}

#[proc_macro_attribute]
pub fn module(arguments: TokenStream, item: TokenStream) -> TokenStream {
    ModuleExpansion::expand(arguments.into(), item.into()).into()
}

#[proc_macro_derive(Selection, attributes(selection))]
pub fn selection(item: TokenStream) -> TokenStream {
    SelectionExpansion::expand(item.into()).into()
}
