pub struct ServerDateFormat;

impl ServerDateFormat {
    pub const DATE: &'static str = "%Y-%m-%d";
    pub const DATETIME: &'static str = "%Y-%m-%d %H:%M:%S";
    pub const LANGUAGE_DATE: &'static str = "%m/%d/%Y";
    pub const LANGUAGE_TIME: &'static str = "%H:%M:%S";
}
