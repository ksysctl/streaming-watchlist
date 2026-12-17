//! Turns a [`Library`](crate::model::Library) into the page: unwatched
//! titles, grouped by provider.

mod groups;
mod item;
#[cfg(test)]
mod tests;

pub use groups::{Report, build};
