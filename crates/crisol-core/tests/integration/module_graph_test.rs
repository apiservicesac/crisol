use crisol_core::{ModuleGraph, ModuleManifest};

fn graph() -> ModuleGraph {
    ModuleGraph::new([
        ModuleManifest::new("base", "1.0.0", "Base"),
        ModuleManifest::new("product", "1.0.0", "Products").depends(&["base"]),
        ModuleManifest::new("sale", "1.0.0", "Sales").depends(&["product"]),
        ModuleManifest::new("stock", "1.0.0", "Inventory").depends(&["product"]),
        ModuleManifest::new("sale_stock", "1.0.0", "Bridge")
            .depends(&["sale", "stock"])
            .auto_install(),
    ])
}

#[test]
fn closure_adds_dependencies_and_auto_install_bridges() {
    let graph = graph();
    let only_sale = graph.closure(&["sale".into()]).unwrap();
    assert!(!only_sale.contains("sale_stock"));
    let both = graph.closure(&["sale".into(), "stock".into()]).unwrap();
    assert!(both.contains("sale_stock") && both.contains("base"));
}

#[test]
fn load_order_puts_dependencies_first_and_is_deterministic() {
    let graph = graph();
    let modules = graph.closure(&["sale".into(), "stock".into()]).unwrap();
    let order = graph.load_order(&modules).unwrap();
    assert_eq!(
        order,
        vec!["base", "product", "sale", "stock", "sale_stock"]
    );
}

#[test]
fn cycles_and_missing_modules_fail() {
    let cyclic = ModuleGraph::new([
        ModuleManifest::new("a", "1", "").depends(&["b"]),
        ModuleManifest::new("b", "1", "").depends(&["a"]),
    ]);
    let modules = ["a".to_string(), "b".to_string()].into_iter().collect();
    assert!(cyclic.load_order(&modules).is_err());
    assert!(graph().closure(&["accounting".into()]).is_err());
}
