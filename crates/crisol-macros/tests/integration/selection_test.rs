use crisol_core::typed::{Selection, TypedModel};
use crisol_core::{FieldDefault, FieldKind, FieldValues, SelectionOption, Value};
use crisol_macros::{Selection, model};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Selection)]
enum TicketState {
    Draft,
    InProgress,
    #[selection(code = "to close", label = "To be closed")]
    ToClose,
}

#[model(name = "test.ticket.selection", description = "Ticket")]
struct Ticket {
    pub id: i64,
    #[field(selection, default = TicketState::Draft, required)]
    pub state: TicketState,
    #[field(selection)]
    pub previous_state: Option<TicketState>,
}

#[test]
fn an_enum_gives_the_options_and_the_default_of_a_field() {
    assert_eq!(
        TicketState::OPTIONS,
        [
            ("draft", "Draft"),
            ("in_progress", "In Progress"),
            ("to close", "To be closed"),
        ]
    );
    assert_eq!(TicketState::parse("to close"), Some(TicketState::ToClose));
    assert_eq!(TicketState::parse("closed"), None);
    let definition = Ticket::definition();
    let state = definition
        .fields
        .iter()
        .find(|field| field.name == "state")
        .unwrap();
    assert_eq!(
        state.kind,
        FieldKind::Selection(
            TicketState::OPTIONS
                .iter()
                .map(|(code, label)| SelectionOption::new(code, label))
                .collect()
        )
    );
    assert_eq!(
        state.default,
        Some(FieldDefault::Value(Value::from("draft")))
    );
}

#[test]
fn selections_are_read_from_values_and_written_to_them() {
    let values = FieldValues::new()
        .with("id", 1)
        .with("state", TicketState::ToClose)
        .with("previous_state", Value::Null);
    assert_eq!(values.get("state"), Some(&Value::from("to close")));
    let ticket = Ticket::from_values(&values).unwrap();
    assert_eq!(
        (ticket.id, ticket.state, ticket.previous_state),
        (1, TicketState::ToClose, None)
    );
    let error = Ticket::from_values(&values.with("state", "closed"))
        .err()
        .unwrap()
        .to_string();
    assert!(
        error.contains("expected one of draft, in_progress, to close"),
        "{error}"
    );
}
