//! Modules the test suites of several crates share.

mod sales;

pub use sales::{
    Company, LineSubtotal, Partner, SaleOrder, SaleOrderDelivery, SaleOrderLine, SalesModule,
    SalesStockModule,
};
