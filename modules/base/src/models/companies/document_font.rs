use crisol_macros::Selection;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Selection)]
pub enum DocumentFont {
    #[selection(code = "Lato")]
    Lato,
    #[selection(code = "Roboto")]
    Roboto,
    #[selection(code = "Open_Sans")]
    OpenSans,
    #[selection(code = "Montserrat")]
    Montserrat,
    #[selection(code = "Oswald")]
    Oswald,
    #[selection(code = "Raleway")]
    Raleway,
    #[selection(code = "Tajawal")]
    Tajawal,
    #[selection(code = "Fira_Mono")]
    FiraMono,
}
