use crisol_core::BoxFuture;
use crisol_views::XmlElement;

use crate::{Environment, OrmError};

/// Changes the arch of a view before the client gets it, for the user and
/// company of the request (Odoo's overrides of `_get_view`): base labels
/// the tax ID as the company's country calls it, a sales module could hide
/// what its settings turn off. Registered with
/// `RegistryBuilder::view_processor`; processors run in module order.
pub trait ViewProcessor: Send + Sync {
    fn process<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        view_type: &'a str,
        arch: &'a mut XmlElement,
    ) -> BoxFuture<'a, Result<(), OrmError>>;
}
