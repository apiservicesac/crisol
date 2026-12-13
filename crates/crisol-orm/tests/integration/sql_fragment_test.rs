use crisol_orm::sql::TableAlias;
use crisol_orm::sql::{SqlFragment, SqlParameters};

#[test]
fn a_fragment_renumbers_its_parameters_and_names_its_alias_where_it_is_embedded() {
    let mut own = SqlParameters::new();
    let first = own.push_integer(7);
    let second = own.push_text("Lima");
    let fragment = SqlFragment::new(
        format!(
            "{alias}.\"id\" = {first} AND {alias}.\"city\" = {second}",
            alias = TableAlias::RULE_TARGET
        ),
        own,
    );
    let mut parameters = SqlParameters::new();
    parameters.push_integer(1);
    let embedded = parameters.append(&fragment, "t0");
    assert_eq!(embedded, "t0.\"id\" = $2 AND t0.\"city\" = $3");
    assert_eq!(parameters.len(), 3);
    assert_eq!(
        fragment.sql(),
        format!(
            "{alias}.\"id\" = $1 AND {alias}.\"city\" = $2",
            alias = TableAlias::RULE_TARGET
        )
    );
}

#[test]
fn a_dollar_without_a_number_stays_text() {
    let fragment = SqlFragment::new("price > $ AND TRUE".to_owned(), SqlParameters::new());
    let mut parameters = SqlParameters::new();
    assert_eq!(parameters.append(&fragment, "t0"), "price > $ AND TRUE");
    assert!(SqlFragment::constant(true).is_true());
    assert!(SqlFragment::constant(false).is_false());
}
