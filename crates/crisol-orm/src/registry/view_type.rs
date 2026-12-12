use crisol_macros::Selection;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Selection)]
pub enum ViewType {
    List,
    Form,
    Kanban,
    Search,
    #[selection(label = "QWeb")]
    Qweb,
}
