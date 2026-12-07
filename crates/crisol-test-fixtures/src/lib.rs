//! Modules the test suites of several crates share: the «sales» example
//! (company, partner, orders and lines, and a bridge module), declared with
//! the macros. Only tests depend on this crate.

mod sales;

pub use sales::{
    Company, LineSubtotal, OrderTotal, Partner, SaleOrder, SaleOrderDelivery, SaleOrderLine,
    SalesModule, SalesStockModule,
};
