use std::fs;
use std::path::{Path, PathBuf};

/// The data and translation files of every module, checked for invisible
/// formatting characters.
struct ModuleTextFiles;

impl ModuleTextFiles {
    /// Characters that sources such as CLDR leave in names and symbols
    /// (`د.إ.\u{200f}`): they cannot be seen in a review, make equal looking
    /// values differ and reorder the text around them.
    const INVISIBLE_CHARACTERS: [(char, &str); 17] = [
        ('\u{200b}', "ZERO WIDTH SPACE"),
        ('\u{200c}', "ZERO WIDTH NON-JOINER"),
        ('\u{200d}', "ZERO WIDTH JOINER"),
        ('\u{200e}', "LEFT-TO-RIGHT MARK"),
        ('\u{200f}', "RIGHT-TO-LEFT MARK"),
        ('\u{202a}', "LEFT-TO-RIGHT EMBEDDING"),
        ('\u{202b}', "RIGHT-TO-LEFT EMBEDDING"),
        ('\u{202c}', "POP DIRECTIONAL FORMATTING"),
        ('\u{202d}', "LEFT-TO-RIGHT OVERRIDE"),
        ('\u{202e}', "RIGHT-TO-LEFT OVERRIDE"),
        ('\u{2060}', "WORD JOINER"),
        ('\u{2066}', "LEFT-TO-RIGHT ISOLATE"),
        ('\u{2067}', "RIGHT-TO-LEFT ISOLATE"),
        ('\u{2068}', "FIRST STRONG ISOLATE"),
        ('\u{2069}', "POP DIRECTIONAL ISOLATE"),
        ('\u{061c}', "ARABIC LETTER MARK"),
        ('\u{feff}', "ZERO WIDTH NO-BREAK SPACE"),
    ];
    const CHECKED_FOLDERS: [&str; 3] = ["data", "i18n", "i18n_extra"];

    fn collect(directory: &Path, found: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(directory) else {
            return;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            if path.is_dir() {
                Self::collect(&path, found);
            } else {
                found.push(path);
            }
        }
    }
}

#[test]
fn module_data_and_translations_have_no_invisible_characters() {
    let modules = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    for module in fs::read_dir(&modules).unwrap() {
        let module = module.unwrap().path();
        for folder in ModuleTextFiles::CHECKED_FOLDERS {
            ModuleTextFiles::collect(&module.join(folder), &mut files);
        }
    }
    assert!(
        files
            .iter()
            .any(|file| file.ends_with("base/data/res_currency_data.xml")),
        "the module data files are found"
    );
    let mut problems = Vec::new();
    for file in &files {
        let Ok(content) = fs::read_to_string(file) else {
            continue;
        };
        for (number, line) in content.lines().enumerate() {
            for (character, name) in ModuleTextFiles::INVISIBLE_CHARACTERS {
                if line.contains(character) {
                    problems.push(format!(
                        "{}:{}: U+{:04X} {name}",
                        file.strip_prefix(&modules).unwrap_or(file).display(),
                        number + 1,
                        u32::from(character)
                    ));
                }
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
