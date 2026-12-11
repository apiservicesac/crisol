use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::{Path, PathBuf};

/// The module words the kernel crates still spell, file by file
/// (`module_literal_allowlist.txt`): what is left to move into modules.
/// Each line is `<count> <file> <word>`; `#` starts a comment.
pub(crate) struct ModuleLiteralAllowlist {
    file: PathBuf,
    header: String,
    entries: BTreeMap<(String, String), usize>,
}

impl ModuleLiteralAllowlist {
    /// Rewrites the list with the entries that shrank or went away when set
    /// to `1`; an entry is never added or raised this way.
    pub(crate) const UPDATE_VARIABLE: &'static str = "CRISOL_UPDATE_SNAPSHOTS";

    pub(crate) fn read(file: &Path) -> Self {
        let content = std::fs::read_to_string(file).unwrap();
        let mut header = String::new();
        let mut entries = BTreeMap::new();
        for line in content.lines() {
            if line.starts_with('#') || line.trim().is_empty() {
                if entries.is_empty() {
                    header.push_str(line);
                    header.push('\n');
                }
                continue;
            }
            let mut parts = line.split_whitespace();
            let (Some(count), Some(path), Some(word), None) =
                (parts.next(), parts.next(), parts.next(), parts.next())
            else {
                panic!("malformed line of {}: {line}", file.display());
            };
            entries.insert((path.to_owned(), word.to_owned()), count.parse().unwrap());
        }
        Self {
            file: file.to_owned(),
            header,
            entries,
        }
    }

    /// Words found more often than allowed: new dependencies on a module.
    pub(crate) fn exceeded_by(&self, found: &BTreeMap<(String, String), usize>) -> Vec<String> {
        found
            .iter()
            .filter(|(key, count)| **count > self.entries.get(*key).copied().unwrap_or(0))
            .map(|((path, word), count)| format!("{count} {path} {word}"))
            .collect()
    }

    /// Entries above what is found: moved out already, the list must shrink.
    pub(crate) fn stale_for(&self, found: &BTreeMap<(String, String), usize>) -> Vec<String> {
        self.entries
            .iter()
            .filter(|(key, count)| **count > found.get(*key).copied().unwrap_or(0))
            .map(|((path, word), count)| format!("{count} {path} {word}"))
            .collect()
    }

    /// Lowers each entry to what is found, never above what it allowed.
    pub(crate) fn shrink_to(&self, found: &BTreeMap<(String, String), usize>) {
        let mut content = self.header.clone();
        for (key, allowed) in &self.entries {
            let count = (*allowed).min(found.get(key).copied().unwrap_or(0));
            if count > 0 {
                writeln!(content, "{count} {} {}", key.0, key.1).unwrap();
            }
        }
        std::fs::write(&self.file, content).unwrap();
    }
}
