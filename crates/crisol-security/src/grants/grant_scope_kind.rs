use crisol_macros::Selection;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Selection)]
pub enum GrantScopeKind {
    #[selection(label = "All records")]
    All,
    #[selection(label = "Current company")]
    Company,
    #[selection(label = "Own records")]
    Own,
    #[selection(label = "Following a related document")]
    Related,
}
