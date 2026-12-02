use crate::prelude::*;

fn max_line_joltage(line: &str) -> u32 {
    let mut numbers_rev = line.chars().rev().map(|c| c.to_digit(10).unwrap());
    let starts = numbers_rev.next().unwrap();
    let startb = numbers_rev.next().unwrap();

    let (bigger, smaller) = numbers_rev.fold((startb, starts), |(bigger, smaller), current| {
        if current >= bigger {
            if smaller > bigger {
                (current, smaller)
            } else {
                (current, bigger)
            }
        } else {
            (bigger, smaller)
        }
    });

    bigger * 10 + smaller
}

fn solution<'a>(input: &'a impl Input<'a>) -> u32 {
    input.lines().map(max_line_joltage).sum()
}

crate::register!(2025, 3, 1, solution);
