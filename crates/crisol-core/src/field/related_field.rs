#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelatedField {
    pub path: Vec<String>,
    pub stored: bool,
    pub delegated_through: Option<String>,
}

impl RelatedField {
    pub fn new(path: &str) -> Self {
        Self {
            path: path.split('.').map(str::to_owned).collect(),
            stored: false,
            delegated_through: None,
        }
    }

    pub fn delegated(link: &str, field_name: &str) -> Self {
        Self {
            path: vec![link.to_owned(), field_name.to_owned()],
            stored: false,
            delegated_through: Some(link.to_owned()),
        }
    }

    pub fn link(&self) -> &str {
        self.path.first().map_or("", String::as_str)
    }

    pub fn write_target(&self, field_name: &str) -> Option<(&str, String)> {
        match (&self.delegated_through, self.path.as_slice()) {
            (Some(link), _) => Some((link, field_name.to_owned())),
            (None, [link, target]) => Some((link, target.clone())),
            _ => None,
        }
    }
}
