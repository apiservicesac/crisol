//! Procedural macros for declaring Crisol models and methods.
//!
//! - `#[model(name = "sale.order", ...)]` declares a new model from a struct.
//! - `#[extend(model = "sale.order")]` adds fields to an existing model.
//! - `#[methods]` turns `#[api(...)]`, `#[override_of(...)]` and
//!   `#[constraint(...)]` functions of an `impl` block into model methods,
//!   overrides and constraints.
//! - `#[module(manifest = "manifest.toml")]` declares a module's manifest,
//!   data and translation files from its `manifest.toml`.

mod aggregate_expression;
mod api_arguments;
mod api_method;
mod constraint_arguments;
mod constraint_method;
mod extend_arguments;
mod extend_expansion;
mod field_default;
mod field_label;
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
mod model_struct;
mod module_arguments;
mod module_expansion;
mod module_files;
mod override_arguments;
mod override_method;
mod string_list;

use proc_macro::TokenStream;

use extend_expansion::ExtendExpansion;
use methods_expansion::MethodsExpansion;
use model_expansion::ModelExpansion;
use module_expansion::ModuleExpansion;

/// Declares a new model: `#[model(name = "sale.order", description = "Sales order", order = "id desc")]`.
///
/// Model options (see `docs/06-orm-reference.md`): `inherits = "res.partner:partner_id"`,
/// `parent_store`, `parent_name = ".."`, `rec_name = ".."`, `owner = ".."`, `unique = "a, b"`,
/// `abstract_model` (a mixin without table), `inherit = "mail.thread"` (take a mixin's fields and
/// methods) and `check(name = "..", sql = "..", message = "..")`. Mistakes are compile errors:
///
/// ```
/// use crisol_core::typed::{Html, Many2one};
/// use crisol_macros::model;
///
/// #[model(name = "doc.category", parent_store, rec_name = "name")]
/// pub struct Category {
///     #[field(translate)]
///     pub name: String,
///     pub parent_id: Option<Many2one<Category>>,
///     #[field(related = "parent_id.name", store)]
///     pub parent_label: Option<String>,
///     #[field(default = today())]
///     pub opened_on: Option<chrono::NaiveDate>,
///     pub note: Option<Html>,
/// }
/// ```
///
/// `store` without `related` nor `compute`:
/// ```compile_fail
/// #[crisol_macros::model(name = "doc.item")]
/// pub struct Item { #[field(store)] pub name: String }
/// ```
/// `readonly = false` on a field that is not a stored computed field:
/// ```compile_fail
/// #[crisol_macros::model(name = "doc.item")]
/// pub struct Item { #[field(readonly = false)] pub name: String }
/// ```
/// `translate` on a number:
/// ```compile_fail
/// #[crisol_macros::model(name = "doc.item")]
/// pub struct Item { #[field(translate)] pub count: i64 }
/// ```
/// `max_bytes` on a binary that is not an image:
/// ```compile_fail
/// #[crisol_macros::model(name = "doc.item")]
/// pub struct Item { #[field(max_bytes = 10)] pub file: crisol_core::typed::Binary }
/// ```
/// `max_width` on a binary that is not an image, or a one-field `related` on anything but an image:
/// ```compile_fail
/// #[crisol_macros::model(name = "doc.item")]
/// pub struct Item { #[field(max_width = 128)] pub file: crisol_core::typed::Binary }
/// ```
/// ```compile_fail
/// #[crisol_macros::model(name = "doc.item")]
/// pub struct Item { pub name: String, #[field(related = "name")] pub label: String }
/// ```
/// `today()` on a text field:
/// ```compile_fail
/// #[crisol_macros::model(name = "doc.item")]
/// pub struct Item { #[field(default = today())] pub name: String }
/// ```
/// `parent_store` without a parent many2one to the model:
/// ```compile_fail
/// #[crisol_macros::model(name = "doc.item", parent_store)]
/// pub struct Item { pub name: String }
/// ```
/// `inherits` without the link field:
/// ```compile_fail
/// #[crisol_macros::model(name = "doc.item", inherits = "res.partner")]
/// pub struct Item { pub name: String }
/// ```
/// `rec_name` naming no field:
/// ```compile_fail
/// #[crisol_macros::model(name = "doc.item", rec_name = "title")]
/// pub struct Item { pub name: String }
/// ```
#[proc_macro_attribute]
pub fn model(arguments: TokenStream, item: TokenStream) -> TokenStream {
    ModelExpansion::expand(arguments.into(), item.into()).into()
}

/// Adds fields to an existing model: `#[extend(model = "sale.order")]`; `inherit = "mail.thread"`
/// (repeatable) also gives it the fields and methods of an abstract model.
#[proc_macro_attribute]
pub fn extend(arguments: TokenStream, item: TokenStream) -> TokenStream {
    ExtendExpansion::expand(arguments.into(), item.into()).into()
}

/// Registers the `#[api]` methods, `#[override_of]` overrides and
/// `#[constraint]` validators of an `impl` block.
#[proc_macro_attribute]
pub fn methods(arguments: TokenStream, item: TokenStream) -> TokenStream {
    MethodsExpansion::expand(arguments.into(), item.into()).into()
}

/// Completes a module's `impl Module` from its manifest:
/// `#[module(manifest = "manifest.toml")] impl Module for SaleModule { fn register(..) }`.
/// `manifest()`, `data_files()`, `renamed_identifiers()` and
/// `translation_files()` (every `.po`/`.pot` of `i18n/` and `i18n_extra/`)
/// are generated, the files embedded with `include_str!`, and the module
/// type gets `NAME`. A missing file is a compile error.
#[proc_macro_attribute]
pub fn module(arguments: TokenStream, item: TokenStream) -> TokenStream {
    ModuleExpansion::expand(arguments.into(), item.into()).into()
}
