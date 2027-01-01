//! Files of projects, locations, ISPs and links, such as photos and invoices.

mod audience;
mod format;
mod input;
mod record;

pub use audience::FileAudience;
pub use format::FileFormat;
pub use input::FileInput;
pub use record::StoredFile;

/// Largest file that can be uploaded. Photos of phones have up to 15 MB.
pub const MAX_FILE_BYTES: usize = 20 * 1024 * 1024;
