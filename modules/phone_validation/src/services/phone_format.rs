use phonenumber::Mode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhoneFormat {
    E164,
    International,
    National,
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
