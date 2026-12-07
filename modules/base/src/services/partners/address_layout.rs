use std::collections::HashMap;

/// A country's address format (`res.country.address_format`), such as
/// `%(street)s\n%(city)s %(zip)s\n%(country_name)s`, filled with the values
/// of an address. Unknown placeholders are left empty and empty lines are
/// dropped. A company name, when given, goes on the first line, as Odoo does.
pub struct AddressLayout {
    format: String,
}

impl AddressLayout {
    /// Odoo's default format, for countries without one.
    pub const DEFAULT_FORMAT: &'static str =
        "%(street)s\n%(street2)s\n%(city)s %(state_code)s %(zip)s\n%(country_name)s";
    pub const COMPANY_NAME: &'static str = "company_name";

    pub fn new(format: Option<&str>) -> Self {
        Self {
            format: format
                .filter(|format| !format.trim().is_empty())
                .unwrap_or(Self::DEFAULT_FORMAT)
                .to_owned(),
        }
    }

    pub fn render(&self, values: &HashMap<&str, &str>) -> String {
        let has_company = values
            .get(Self::COMPANY_NAME)
            .is_some_and(|name| !name.is_empty());
        let format = if has_company && !self.format.contains("%(company_name)s") {
            format!("%(company_name)s\n{}", self.format)
        } else {
            self.format.clone()
        };
        format
            .lines()
            .map(|line| Self::fill(line, values))
            .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
            .map(|line| {
                line.trim_matches(|character| character == ',' || character == ' ')
                    .to_owned()
            })
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn fill(line: &str, values: &HashMap<&str, &str>) -> String {
        let mut filled = String::with_capacity(line.len());
        let mut rest = line;
        while let Some(start) = rest.find("%(") {
            filled.push_str(&rest[..start]);
            let after = &rest[start + 2..];
            match after.find(")s") {
                Some(end) => {
                    filled.push_str(values.get(&after[..end]).copied().unwrap_or_default());
                    rest = &after[end + 2..];
                }
                None => {
                    filled.push_str(&rest[start..]);
                    rest = "";
                }
            }
        }
        filled.push_str(rest);
        filled
    }
}
