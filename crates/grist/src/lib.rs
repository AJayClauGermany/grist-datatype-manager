//! Reads Grist documents, and saves changed choices. A document is a file with an SQLite database.

mod read;
mod save;
mod usage;

pub use read::{OpenError, read};
pub use save::{SaveError, Saved, save};
