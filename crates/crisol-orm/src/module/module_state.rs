use crisol_macros::Selection;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Selection)]
pub enum ModuleState {
    Uninstallable,
    #[selection(label = "Not Installed")]
    Uninstalled,
    Installed,
    #[selection(code = "to upgrade", label = "To be upgraded")]
    ToUpgrade,
    #[selection(code = "to remove", label = "To be removed")]
    ToRemove,
    #[selection(code = "to install", label = "To be installed")]
    ToInstall,
}
