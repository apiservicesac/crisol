#[derive(Debug, Default)]
pub struct ImapResponse {
    pub untagged: Vec<String>,
    pub literals: Vec<Vec<u8>>,
}

impl ImapResponse {
    pub fn search_ids(&self) -> Vec<u32> {
        self.untagged
            .iter()
            .filter_map(|line| line.strip_prefix("* SEARCH"))
            .flat_map(|ids| ids.split_whitespace().filter_map(|id| id.parse().ok()))
            .collect()
    }
}
