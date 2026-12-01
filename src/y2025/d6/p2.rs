use crate::prelude::*;

fn get_column(lines: &[Box<str>]) -> impl Iterator<Item = Option<usize>> {
    (0..lines[0].len())
        .map(move |i| {
            String::into_boxed_str(
                lines
                    .iter()
                    .map(|l| l.as_bytes()[i] as char)
                    .collect::<String>()
                    .trim()
                    .to_string(),
            )
        })
        .map(|c| c.parse().ok())
}

pub(crate) struct D6P2;
impl Solution<usize> for D6P2 {
    fn solution(input: impl Input) -> usize {
        let mut lines = input.lines().collect::<Vec<_>>();
        let opers = lines.pop().unwrap();
        let mut operators = opers
            .split(' ')
            .map(|op| op.trim())
            .filter(|op| !op.is_empty())
            .map(|op| op == "+");
        let mut op = operators.next().unwrap();
        get_column(&lines)
            .chain(std::iter::once(None))
            .fold(
                (if op { 0 } else { 1 }, Vec::new()),
                move |(cr, mut results), num| {
                    let Some(num) = num else {
                        results.push(cr);
                        op = operators.next().unwrap_or(false);
                        return (if op { 0 } else { 1 }, results);
                    };

                    (if op { cr + num } else { cr * num }, results)
                },
            )
            .1
            .iter()
            .sum()
    }
}

crate::register!(2025, 6, 2, D6P2::solution);
