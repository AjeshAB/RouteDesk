//! The NOC wall: one board of the links that are down or weak, across all
//! projects, for a screen on the wall of the network team.

mod saved_filter;
mod wall;

pub use saved_filter::{WallFilter, WallFilterInput, WallFilterSettings};
pub use wall::{NocWall, WallLink, WallSort, WallStatus, WallTicket, count_locations};

/// Most links that the wall lists at once. More than this would not fit on a
/// screen anyway, and the counts above the board still cover all of them.
pub const MAX_WALL_LINKS: u32 = 500;
