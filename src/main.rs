mod bench;
mod cli;
mod input;
mod solution;
mod y2025;
mod y2026;

pub use solution::Entry;

pub mod prelude {
    pub use crate::input::{FileInput, Input};
    pub use crate::solution::Solution;
}

fn main() {
    cli::handle();
}
