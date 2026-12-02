use std::{fmt::Display, process::exit};

use crate::{
    bench, input,
    solution::{self, GetSolutionErrors},
};

const DEFAULT_SAMPLES: usize = 20;

pub(crate) struct Params {
    year: usize,
    day: usize,
    part: usize,
    file_path: Box<str>,
    samples: usize,
}

#[derive(Debug)]
pub(crate) enum ParamsError {
    InvalidNumber(&'static str, String),
    MissingArgument(&'static str),
    UnexpectedArgument(String),
}
impl std::error::Error for ParamsError {}
impl Display for ParamsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParamsError::InvalidNumber(name, value) => {
                write!(f, "{name} must be a number, got '{value}'")
            }
            ParamsError::MissingArgument(name) => write!(f, "missing {name}"),
            ParamsError::UnexpectedArgument(arg) => write!(f, "unexpected argument '{arg}'"),
        }
    }
}

#[derive(Debug)]
enum Error {
    Params(ParamsError),
    InputFile(Box<str>, std::io::Error),
    Solution(GetSolutionErrors),
}
impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Params(err) => write!(f, "error: {err}\n\n{}", usage()),
            Error::InputFile(path, err) => write!(f, "error: cannot read '{path}': {err}"),
            Error::Solution(err) => write!(f, "error: {err}"),
        }
    }
}

fn usage() -> String {
    let bin = std::env::args().next().unwrap_or_else(|| "aoc".into());
    format!(
        "Usage: {bin} [options] <year> <day> <part> <input_file>\n\
         \n\
         Options:\n  \
         --bench         run the solution several times and show statistics\n  \
         -n <samples>    number of benchmark runs, implies --bench (default {DEFAULT_SAMPLES})"
    )
}

fn parse_number(name: &'static str, value: Option<String>) -> Result<usize, ParamsError> {
    let value = value.ok_or(ParamsError::MissingArgument(name))?;
    value
        .parse()
        .map_err(|_| ParamsError::InvalidNumber(name, value))
}

pub(crate) fn params() -> Result<Params, ParamsError> {
    let mut bench = false;
    let mut samples = None;
    let mut positional = Vec::new();

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--bench" => bench = true,
            "-n" => samples = Some(parse_number("samples", args.next())?),
            _ => positional.push(arg),
        }
    }

    let mut positional = positional.into_iter();
    let year = parse_number("year", positional.next())?;
    let day = parse_number("day", positional.next())?;
    let part = parse_number("part", positional.next())?;
    let file_path = positional
        .next()
        .ok_or(ParamsError::MissingArgument("input file"))?
        .into();
    if let Some(arg) = positional.next() {
        return Err(ParamsError::UnexpectedArgument(arg));
    }

    let samples = match (bench, samples) {
        (_, Some(samples)) => samples,
        (true, None) => DEFAULT_SAMPLES,
        (false, None) => 1,
    };

    Ok(Params {
        year,
        day,
        part,
        file_path,
        samples,
    })
}

const HEADER_WIDTH: usize = 54;

fn header(title: &str) -> String {
    format!(
        "{title} {}",
        "-".repeat(HEADER_WIDTH.saturating_sub(title.len() + 1))
    )
}

fn format_bytes(bytes: usize) -> String {
    const UNITS: [&str; 4] = ["B", "KiB", "MiB", "GiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.2} {}", UNITS[unit])
    }
}

fn handle_err() -> Result<(), Error> {
    let Params {
        year,
        day,
        part,
        file_path,
        samples,
    } = params().map_err(Error::Params)?;

    let input =
        input::FileInput::new(&file_path).map_err(|err| Error::InputFile(file_path, err))?;
    let solution = solution::get_solution(year, day, part).map_err(Error::Solution)?;

    match bench::run((&input).into(), solution, samples) {
        bench::ExecutionResult::Standard {
            result,
            execution_time,
            memory,
        } => {
            println!("{}", header("Result"));
            println!("{result}");
            println!("{}", header("Stats"));
            println!("Execution time:  {:?}", execution_time);
            println!("Peak heap:       {}", format_bytes(memory));
            println!("{}", "-".repeat(HEADER_WIDTH));
        }
        bench::ExecutionResult::Benchmark {
            samples,
            results,
            shortest_execution_time,
            longest_execution_time,
            median_execution_time,
            average_execution_time,
            lowest_memory,
            highest_memory,
            median_memory,
            average_memory,
        } => {
            println!("{}", header(&format!("Result ({samples} samples)")));
            println!("{}", results.join(" | "));
            println!("{}", header("Stats"));
            println!("Execution time:  Minimum {:?}", shortest_execution_time);
            println!("                 Maximum {:?}", longest_execution_time);
            println!("                 Median  {:?}", median_execution_time);
            println!("                 Average {:?}", average_execution_time);
            println!("Peak heap:       Minimum {}", format_bytes(lowest_memory));
            println!("                 Maximum {}", format_bytes(highest_memory));
            println!("                 Median  {}", format_bytes(median_memory));
            println!("                 Average {}", format_bytes(average_memory));
            println!("{}", "-".repeat(HEADER_WIDTH));
        }
    }

    Ok(())
}

pub(crate) fn handle() {
    handle_err().unwrap_or_else(|err| {
        eprintln!("{}", err);
        exit(1);
    })
}
