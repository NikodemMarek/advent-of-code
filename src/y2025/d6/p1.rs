use crate::prelude::*;

fn get_column(line: &str) -> Vec<&str> {
    line.split(' ')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect()
}

fn solution<'a>(input: &'a impl Input<'a>) -> usize {
    let mut columns = input.lines().map(get_column).collect::<Vec<_>>();
    let operators = columns.pop().unwrap();

    let mut values = columns
        .into_iter()
        .map(|c| c.into_iter().map(|v| v.parse::<usize>().unwrap()));

    let initial_value = values.next().unwrap().collect::<Vec<_>>();
    values
        .fold(initial_value, move |prev, values| {
            std::iter::zip(operators.clone(), std::iter::zip(prev, values))
                .map(|(operator, (prev, value))| {
                    if operator == "*" {
                        prev * value
                    } else {
                        prev + value
                    }
                })
                .collect::<Vec<_>>()
        })
        .iter()
        .sum()
}

crate::register!(2025, 6, 1, solution);
