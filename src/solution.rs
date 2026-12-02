use std::fmt::Display;

use crate::input::{Input, StrInput};

pub trait Solution<T: Display>: Fn(&mut dyn Input) -> T {}
impl<T: Display, F: Fn(&mut dyn Input) -> T> Solution<T> for F {}

pub(crate) type SolutionFn = fn(&StrInput<'_>) -> String;

#[repr(C)]
pub struct Entry {
    pub year: usize,
    pub day: usize,
    pub part: usize,
    pub solution: SolutionFn,
}

#[inline(always)]
fn solutions() -> &'static [Entry] {
    unsafe extern "C" {
        static __start_aoc_solutions: Entry;
        static __stop_aoc_solutions: Entry;
    }
    unsafe {
        let start = &raw const __start_aoc_solutions;
        let stop = &raw const __stop_aoc_solutions;
        std::slice::from_raw_parts(start, stop.offset_from(start) as usize)
    }
}

#[derive(Debug)]
pub(crate) enum GetSolutionErrors {
    MissingYear(usize),
    MissingDay(usize, usize),
    MissingPart(usize, usize, usize),
    MultipleSolutions(usize, usize, usize),
}
impl std::error::Error for GetSolutionErrors {}
impl Display for GetSolutionErrors {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GetSolutionErrors::MissingYear(year) => write!(f, "Year {year} is missing"),
            GetSolutionErrors::MissingDay(year, day) => write!(f, "Day {year}/{day:02} is missing"),
            GetSolutionErrors::MissingPart(year, day, part) => {
                write!(f, "Part {part} for {year}/{day:02} is missing")
            }
            GetSolutionErrors::MultipleSolutions(year, day, part) => {
                write!(
                    f,
                    "Multiple solutions for part {part} day {year}/{day:02} found"
                )
            }
        }
    }
}
impl From<GetSolutionErrors> for String {
    fn from(err: GetSolutionErrors) -> Self {
        format!("{}", err)
    }
}

pub(crate) fn get_solution(
    year: usize,
    day: usize,
    part: usize,
) -> Result<SolutionFn, GetSolutionErrors> {
    let solutions = solutions();
    let year_solutions = solutions
        .iter()
        .filter(|solution| solution.year == year)
        .collect::<Vec<_>>();
    if year_solutions.is_empty() {
        return Err(GetSolutionErrors::MissingYear(year));
    }

    let day_solutions = year_solutions
        .iter()
        .filter(|solution| solution.day == day)
        .collect::<Vec<_>>();
    if day_solutions.is_empty() {
        return Err(GetSolutionErrors::MissingDay(year, day));
    }

    let part_solutions = day_solutions
        .iter()
        .filter(|solution| solution.part == part)
        .collect::<Vec<_>>();
    if part_solutions.len() > 1 {
        return Err(GetSolutionErrors::MultipleSolutions(year, day, part));
    }
    part_solutions
        .last()
        .map(|solution| solution.solution)
        .ok_or(GetSolutionErrors::MissingPart(year, day, part))
}

#[macro_export]
macro_rules! register {
    ($year:literal, $day:literal, $part:literal, $solution:path) => {
        const _: () = {
            #[unsafe(link_section = "aoc_solutions")]
            #[used]
            static E: $crate::Entry = $crate::Entry {
                year: $year,
                day: $day,
                part: $part,
                solution: |input| $solution(input).to_string(),
            };
        };
    };
}
