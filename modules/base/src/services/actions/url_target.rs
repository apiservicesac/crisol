#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UrlTarget {
    NewWindow,
    ThisWindow,
    Download,
}

impl UrlTarget {
    pub const fn code(self) -> &'static str {
        match self {
            Self::NewWindow => "new",
            Self::ThisWindow => "self",
            Self::Download => "download",
        }
    }

    pub fn parse(code: &str) -> Self {
        match code {
            "self" => Self::ThisWindow,
            "download" => Self::Download,
            _ => Self::NewWindow,
        }
    }
}
