use std::collections::HashSet;

use crate::prelude::*;

#[derive(Debug, Clone, Copy)]
enum Operation {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Octify,
    Backspace,
}
impl From<&str> for Operation {
    fn from(value: &str) -> Self {
        if "[oct]" == value {
            Operation::Octify
        } else if "[bksp]" == value {
            Operation::Backspace
        } else if 6 == value.len() {
            Operation::Replace(value[1..2].parse().unwrap(), value[4..5].parse().unwrap())
        } else if "*" == &value[1..2] {
            Operation::Multiply(value[2..3].parse().unwrap())
        } else if "/" == &value[1..2] {
            Operation::Divide(value[2..3].parse().unwrap())
        } else {
            Operation::Append(value[1..2].parse().unwrap())
        }
    }
}

fn apply(operation: Operation, mut on: usize) -> usize {
    match operation {
        Operation::Append(d) => on * 10 + d as usize,
        Operation::Multiply(d) => on * d as usize,
        Operation::Divide(d) => on / d as usize,
        Operation::Replace(a, b) => {
            if 0 == on && 0 == a {
                return b as usize;
            }

            let mut i = 1;
            let mut res = 0;
            while on > 0 {
                res += if a as usize == on % 10 {
                    b as usize
                } else {
                    on % 10
                } * i;
                on /= 10;
                i *= 10;
            }
            res
        }
        Operation::Octify => {
            let mut power8 =
                std::iter::successors(Some(1), |n| (*n < on).then(|| n * 8)).collect::<Vec<_>>();

            let mut res = 0;
            while let Some(pow) = power8.pop() {
                res *= 10;
                for i in (0..8).rev() {
                    if pow * i <= on {
                        res += i;
                        on -= pow * i;
                        break;
                    }
                }
            }

            res
        }
        Operation::Backspace => on / 10,
    }
}

fn solution<'a>(input: &'a impl Input<'a>) -> usize {
    let operations = input
        .split_delimeter(&' ')
        .map(Operation::from)
        .collect::<Box<[_]>>();

    let mut achieveable = HashSet::from([0]);
    for _ in 0..3 {
        let new = achieveable
            .iter()
            .flat_map(|v| operations.iter().map(|o| apply(*o, *v)))
            .collect::<HashSet<_>>();
        achieveable.extend(new);
    }

    achieveable.iter().sum()
}

crate::register!(2026, 5, 1, solution);
