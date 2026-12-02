use std::process::exit;

use crate::{input, solution};

pub(crate) struct Params {
    year: usize,
    day: usize,
    part: usize,
    pub file_path: Box<str>,
}

pub(crate) fn params() -> Result<Params, String> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!("Usage: {} <year> <day> <part> <input_file>", args[0]);
        return Err(format!(
            "Usage: {} <year> <day> <part> <input_file>",
            args[0]
        ));
    }

    let year = args[1]
        .parse::<usize>()
        .map_err(|_| "Year must be a number!")?;
    let day = args[2]
        .parse::<usize>()
        .map_err(|_| "Day must be a number!")?;
    let part = args[3]
        .parse::<usize>()
        .map_err(|_| "Part must be a number!")?;
    let file_path = &args[4];

    Ok(Params {
        year,
        day,
        part,
        file_path: file_path.to_string().into(),
    })
}

fn handle_err() -> Result<(), String> {
    let Params {
        year,
        day,
        part,
        file_path,
    } = params()?;

    let input = input::FileInput::new(&file_path).map_err(|_| "Could not read input file!")?;
    let solution = solution::get_solution(year, day, part)?;

    let result = solution(&(&input).into());
    println!("Result -----------------------------------------------");
    println!("{result}");
    println!("------------------------------------------------------");

    Ok(())
}

pub(crate) fn handle() {
    handle_err().unwrap_or_else(|err| {
        eprintln!("{}", err);
        exit(1);
    })
}
