use crisol_macros::model;

/// `res.lang`: languages with the formats used to show dates, times and
/// numbers. Only active languages can be chosen by users.
#[model(
    name = "res.lang",
    description = "Languages",
    order = "active desc, name",
    unique = "code"
)]
pub struct Language {
    pub id: i64,
    #[field(string = "Name", help = "English and native name", required)]
    pub name: String,
    #[field(
        string = "Locale Code",
        help = "This field is used to set/get locales for user",
        required
    )]
    pub code: String,
    #[field(
        string = "ISO code",
        help = "This ISO code is the name of po files to use for translations"
    )]
    pub iso_code: Option<String>,
    #[field(help = "Only active languages can be chosen", default = false)]
    pub active: bool,
    #[field(
        string = "Direction",
        help = "Writing direction of the language",
        selection = [("ltr", "Left-to-Right"), ("rtl", "Right-to-Left")],
        default = "ltr",
        required
    )]
    pub direction: String,
    #[field(
        string = "Date Format",
        help = "strftime format of dates, e.g. %d/%m/%Y",
        default = "%m/%d/%Y",
        required
    )]
    pub date_format: String,
    #[field(
        string = "Time Format",
        help = "strftime format of times, e.g. %H:%M:%S",
        default = "%H:%M:%S",
        required
    )]
    pub time_format: String,
    #[field(
        string = "Decimal Separator",
        help = "Character between the integer and the decimal part",
        default = ".",
        required
    )]
    pub decimal_point: String,
    #[field(
        string = "Thousands Separator",
        help = "Character between groups of digits",
        default = ","
    )]
    pub thousands_sep: Option<String>,
    #[field(
        string = "Separator Format",
        help = "The International Grouping will represent 123456789 to be 123,456,789.00; \
                The Indian Grouping will represent it as 12,34,56,789.00",
        selection = [("[3,0]", "International Grouping"), ("[3,2,0]", "Indian Grouping")],
        default = "[3,0]",
        required
    )]
    pub grouping: String,
    #[field(
        string = "First Day of Week",
        help = "Day weeks start on in calendars",
        selection = [
            ("1", "Monday"),
            ("2", "Tuesday"),
            ("3", "Wednesday"),
            ("4", "Thursday"),
            ("5", "Friday"),
            ("6", "Saturday"),
            ("7", "Sunday")
        ],
        default = "7",
        required
    )]
    pub week_start: String,
}
