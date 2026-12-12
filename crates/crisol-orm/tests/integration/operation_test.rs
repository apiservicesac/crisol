use crisol_orm::{NamedPermission, Operation};

#[test]
fn operations_are_read_from_their_code() {
    for operation in Operation::STANDARD {
        assert!(operation.is_standard());
        assert_eq!(Operation::parse(operation.code()), Some(operation));
    }
    let confirm = Operation::parse("confirm").unwrap();
    assert_eq!((confirm.code(), confirm.is_standard()), ("confirm", false));
    for invalid in ["", "*", "Read", "2fa", "con firm", "a.b"] {
        assert_eq!(Operation::parse(invalid), None, "{invalid}");
    }
}

#[test]
fn named_permissions_split_the_model_from_the_operation() {
    const CONFIRM: NamedPermission = NamedPermission::from_static("sale.order.confirm");
    assert_eq!(NamedPermission::parse("sale.order.confirm"), Some(CONFIRM));
    assert_eq!(CONFIRM.model(), "sale.order");
    assert_eq!(CONFIRM.operation().code(), "confirm");
    assert_eq!(
        CONFIRM.for_model("sale.return").to_string(),
        "sale.return.confirm"
    );
    assert_eq!(
        NamedPermission::from_static("sale.order.write").operation(),
        Operation::Write
    );
    for invalid in ["confirm", ".confirm", "sale.order.", "sale.order.*"] {
        assert_eq!(NamedPermission::parse(invalid), None, "{invalid}");
    }
}
