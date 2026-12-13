use crisol_loader::Language;
use crisol_macros::extend;

#[extend(model = Language::NAME)]
pub struct LanguageFormatFields {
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
