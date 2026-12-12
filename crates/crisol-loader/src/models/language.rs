use crisol_macros::model;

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
}
