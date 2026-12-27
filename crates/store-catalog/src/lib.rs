//! What the Infinity store sells, the words it sells it with, and what a cart
//! costs. The website and the Infinity Manager both build on this crate, so
//! the two stores can't drift apart: change the store here, then release both.
//!
//! - [`types`]: the website catalog, as the worker serves it.
//! - [`builtin`]: the copy that catalog doesn't carry.
//! - [`catalog`]: the two merged into families, editions and bundles.
//! - [`pricing`]: a cart's quote. The worker prices the real checkout.

pub mod builtin;
pub mod catalog;
pub mod pricing;
pub mod types;

pub use types::*;
