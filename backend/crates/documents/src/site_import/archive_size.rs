//! Refusing files that are small to send and huge to open.

use std::io::{self, Cursor, Read};

use zip::{ZipArchive, result::ZipError};

/// Most that the parts of a file may take once they are unpacked. A full
/// file needs about 1 MB.
const MAX_UNPACKED_BYTES: u64 = 50 * 1024 * 1024;

/// Unpacks a file without keeping the result, and returns whether it stays
/// within the limit. The sizes that the file states itself can be wrong.
pub(super) fn is_reasonable_size(file: &[u8]) -> Result<bool, ZipError> {
    let mut archive = ZipArchive::new(Cursor::new(file))?;
    let mut left = MAX_UNPACKED_BYTES;
    for index in 0..archive.len() {
        let part = archive.by_index(index)?;
        let size = io::copy(&mut part.take(left + 1), &mut io::sink())?;
        if size > left {
            return Ok(false);
        }
        left -= size;
    }
    Ok(true)
}
