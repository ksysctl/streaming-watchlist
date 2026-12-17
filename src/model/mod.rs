//! Normalized data the app works with, independent of JustWatch's API shape.
//!
//! `jw` maps JustWatch responses into a [`Library`]; `report` turns a
//! [`Library`] into what the page shows. A `Library` can also be loaded from a
//! JSON file (`--fixture`), which is how the page is developed and tested
//! without a token.

mod library;
mod offer;
mod provider;
mod title;

pub use library::Library;
pub use offer::{Monetization, Offer};
pub use provider::Provider;
pub use title::{Kind, Origin, Season, Title};
