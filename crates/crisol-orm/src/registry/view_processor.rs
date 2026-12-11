use crisol_core::BoxFuture;
use crisol_views::XmlElement;

use crate::{Environment, OrmError};

pub trait ViewProcessor: Send + Sync {
    fn process<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        view_type: &'a str,
        arch: &'a mut XmlElement,
    ) -> BoxFuture<'a, Result<(), OrmError>>;
}
