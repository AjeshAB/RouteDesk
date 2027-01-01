//! Rebuilds this crate when a migration is added, because the migrations are
//! built into it.

fn main() {
    println!("cargo:rerun-if-changed=../../migrations");
}
