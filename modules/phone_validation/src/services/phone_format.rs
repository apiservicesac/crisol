use phonenumber::Mode;

/// How a phone number is written (Odoo's `force_format`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhoneFormat {
    /// `+51987654321`: what is stored to search and send.
    E164,
    /// `+51 987 654 321`.
    International,
    /// `987 654 321`, for a number of the country it is formatted for;
    /// numbers of another country stay international.
    National,
    /// `tel:+51-987-654-321`.
    Rfc3966,
}

impl PhoneFormat {
    pub fn mode(self) -> Mode {
        match self {
            Self::E164 => Mode::E164,
            Self::International => Mode::International,
            Self::National => Mode::National,
            Self::Rfc3966 => Mode::Rfc3966,
        }
    }
}
