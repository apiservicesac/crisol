/// A record rule domain of Odoo after translation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OdooDomain {
    /// A Crisol JSON domain with `${...}` placeholders; `None` for every record.
    Records(Option<String>),
    /// Odoo 20's `(field, 'access', operation)`: follows a related document.
    Related(String),
}
