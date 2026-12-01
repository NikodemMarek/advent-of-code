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
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!("Usage: {} <year> <day> <part> <input_file>", args[0]);
        return;
    }

    let year = args[1].parse::<usize>().expect("Invalid year!");
    let day = args[2].parse::<usize>().expect("Invalid day!");
    let part = args[3].parse::<usize>().expect("Invalid part!");
    let file_path = &args[4];

    let file_input = input::FileInput::new(file_path);
    let solution = match solution::get_solution(year, day, part) {
        Ok(solution) => solution,
        Err(error) => panic!("{}", error),
    };
    let result = solution(file_input);
    println!("Result -----------------------------------------------");
    println!("{result}");
    println!("------------------------------------------------------");
}
