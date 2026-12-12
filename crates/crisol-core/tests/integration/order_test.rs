use crisol_core::{CrisolError, NullsPosition, Order, OrderDirection, OrderTerm};

#[test]
fn an_order_is_read_term_by_term() {
    let order =
        Order::parse("sequence, name DESC,  city asc nulls last, phone nulls first").unwrap();
    assert_eq!(
        order.terms(),
        [
            OrderTerm::new("sequence", OrderDirection::Ascending),
            OrderTerm::new("name", OrderDirection::Descending),
            OrderTerm::new("city", OrderDirection::Ascending).nulls(NullsPosition::Last),
            OrderTerm::new("phone", OrderDirection::Ascending).nulls(NullsPosition::First),
        ]
    );
    assert_eq!(
        order.to_string(),
        "sequence, name desc, city nulls last, phone nulls first"
    );
}

#[test]
fn the_builder_and_the_text_agree() {
    let order = Order::by("sequence").then_by_descending("id");
    assert_eq!(Order::parse("sequence, id desc").unwrap(), order);
    assert!(order.sorts_by("id") && !order.sorts_by("name"));
    assert_eq!(Order::parse(" , ").unwrap(), Order::default());
}

#[test]
fn malformed_terms_are_refused() {
    for text in [
        "name sideways",
        "name desc nulls",
        "name desc nulls middle",
        "name desc nulls last please",
        "name desc; drop table res_users",
    ] {
        assert!(
            matches!(Order::parse(text), Err(CrisolError::InvalidOrder(_))),
            "{text}"
        );
    }
}
