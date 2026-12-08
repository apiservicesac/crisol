use crisol_loader::{PoEntry, PoFile, PoReader, PoWriter};
use proptest::prelude::*;

fn entry() -> impl Strategy<Value = PoEntry> {
    (
        prop::option::of("[a-z ]{1,6}"),
        "\\PC{1,90}|[a-z\"\\\\\n\t ]{1,30}",
        "\\PC{0,90}|[a-z\"\\\\\n\t ]{0,30}",
    )
        .prop_map(|(context, source, translation)| PoEntry {
            modules: vec!["base".to_owned()],
            context,
            source,
            translation,
            ..PoEntry::default()
        })
}

proptest! {
    /// `.po` files come from translators: any text is a file or an error,
    /// never a panic.
    #[test]
    fn any_text_reads_or_fails_cleanly(content in "(msgid|msgstr|msgctxt|#[.:,]|\"|\\\\|\n|\\PC){0,40}") {
        let _ = PoReader::read("i18n/es.po", &content);
    }

    /// What the writer writes, the reader reads back: quotes, backslashes,
    /// line breaks and long lines included.
    #[test]
    fn written_entries_read_back(entries in prop::collection::vec(entry(), 1..4)) {
        let file = PoFile {
            entries,
            ..PoFile::default()
        };
        let read = PoReader::read("i18n/es.po", &PoWriter::write(&file)).expect("readable");
        let texts = |file: &PoFile| -> Vec<(Option<String>, String, String)> {
            file.entries
                .iter()
                .map(|entry| (entry.context.clone(), entry.source.clone(), entry.translation.clone()))
                .collect()
        };
        prop_assert_eq!(texts(&read), texts(&file));
    }
}
