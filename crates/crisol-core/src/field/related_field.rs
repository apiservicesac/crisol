use super::FieldPath;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelatedField {
    pub path: FieldPath,
    pub stored: bool,
    pub delegated_through: Option<String>,
}

impl RelatedField {
    pub fn new(path: &str) -> Self {
        Self {
            path: FieldPath::new(path),
            stored: false,
            delegated_through: None,
        }
    }

    pub fn delegated(link: &str, field_name: &str) -> Self {
        Self {
            path: FieldPath::new(link).then(field_name),
            stored: false,
            delegated_through: Some(link.to_owned()),
        }
    }

    pub fn link(&self) -> &str {
        self.path.first()
    }

    pub fn write_target(&self, field_name: &str) -> Option<(&str, String)> {
        if let Some(link) = &self.delegated_through {
            return Some((link, field_name.to_owned()));
        }
        self.path
            .after_first()
            .filter(|target| !target.is_nested())
            .map(|target| (self.link(), target.to_string()))
    }
}
