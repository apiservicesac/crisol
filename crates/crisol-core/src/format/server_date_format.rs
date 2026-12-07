/// How dates and datetimes are written between the server, the database
/// and clients (Odoo's `DEFAULT_SERVER_DATE_FORMAT` and
/// `DEFAULT_SERVER_DATETIME_FORMAT`), and the display formats of a language
/// that sets none (Odoo's `en_US`).
pub struct ServerDateFormat;

impl ServerDateFormat {
    pub const DATE: &'static str = "%Y-%m-%d";
    pub const DATETIME: &'static str = "%Y-%m-%d %H:%M:%S";
    pub const LANGUAGE_DATE: &'static str = "%m/%d/%Y";
    pub const LANGUAGE_TIME: &'static str = "%H:%M:%S";
}
