//! One search over everything.
//!
//! - [`SearchText`]: what somebody typed, as words
//! - [`SearchState`]: where the records should stand, such as open tickets
//! - [`SearchKind`]: what can be found, and who may find it
//! - [`SearchPage`]: the pages that results open
//! - [`FoundRecord`]: a match as the database returns it
//! - [`SearchHit`]: a match as people see it, with the reason it matched

mod fact_labels;
mod hit;
mod kind;
mod page;
mod state;
mod text;

pub use hit::{FoundRecord, SearchGroup, SearchHit, SearchReason, SearchTarget, sort_groups};
pub use kind::SearchKind;
pub use page::SearchPage;
pub use state::SearchState;
pub use text::SearchText;
