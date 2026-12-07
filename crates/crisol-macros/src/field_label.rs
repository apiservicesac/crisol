/// Derives a field label from its name like Odoo does:
/// `partner_id` becomes "Partner", `amount_total` becomes "Amount Total".
pub(crate) struct FieldLabel;

impl FieldLabel {
    const RELATION_SUFFIXES: [&'static str; 2] = ["_ids", "_id"];

    pub(crate) fn from_field_name(field_name: &str) -> String {
        let base = Self::RELATION_SUFFIXES
            .iter()
            .find_map(|suffix| field_name.strip_suffix(suffix))
            .filter(|base| !base.is_empty())
            .unwrap_or(field_name);
        base.split('_')
            .filter(|word| !word.is_empty())
            .map(Self::capitalize)
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn capitalize(word: &str) -> String {
        let mut characters = word.chars();
        match characters.next() {
            Some(first) => first.to_uppercase().chain(characters).collect(),
            None => String::new(),
        }
    }
}
