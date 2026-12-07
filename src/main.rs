mod bench;
mod cli;
mod input;
mod solution;
mod utils;
mod y2025;
mod y2026;

pub use solution::Entry;

pub mod prelude {
    pub use crate::input::{FileInput, Input};
    pub use crate::solution::Solution;
    // pub use crate::utils::*;
}

fn main() {
    cli::handle();
}
