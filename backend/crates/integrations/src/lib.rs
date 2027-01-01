//! Connections to outside systems.
//!
//! Each kind of system has a trait that the rest of the code uses, and one file
//! per real provider behind it. Swapping a provider changes nothing elsewhere.

pub mod files;
pub mod mail;
pub mod ping;
