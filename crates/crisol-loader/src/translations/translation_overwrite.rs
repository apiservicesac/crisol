/// What a translation import does with translations already in the database.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TranslationOverwrite {
    /// Replace translations, except on `noupdate` records, which keep the
    /// ones they have (module install and update, language activation).
    UpdatableRecords,
    /// Replace every translation, `noupdate` records included.
    Everything,
}
