//! The record of who changed what.

mod changes;
mod entry;

pub use changes::Changes;
pub use entry::{ChangeAction, ChangeEntry, EntityType, HistoryEntry};
