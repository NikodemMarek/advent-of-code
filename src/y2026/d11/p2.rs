use super::*;
use crate::{prelude::*, utils::*};

fn gen_possibilities(
    possibilities: Vec<(isize, isize)>,
    Instruction(operation, condition): Instruction,
) -> Vec<(isize, isize)> {
    let possibilities = possibilities
        .into_iter()
        .fold(Vec::new(), move |mut possibilities, (low, high)| {
            let (blow, bhigh) = match operation {
                Operation::AccPlusVal(v) => (low - v, high - v),
                Operation::ValMinusAcc(v) => (v - high, v - low),
            };

            let Some(ref condition) = condition else {
                possibilities.push((blow, bhigh));
                return possibilities;
            };

            match condition {
                Condition::Less(v) => {
                    possibilities.push((std::cmp::max(low, *v), high));
                    possibilities.push((blow, std::cmp::min(bhigh, v - 1)));
                }
                Condition::More(v) => {
                    possibilities.push((low, std::cmp::min(high, *v)));
                    possibilities.push((std::cmp::max(blow, v + 1), bhigh));
                }
            };

            possibilities
        })
        .into_iter()
        .filter(|(low, high)| low <= high)
        .collect::<Vec<_>>();

    merge_ranges(possibilities)
}

fn solution<'a>(input: &'a impl Input<'a>) -> usize {
    instructions(input)
        .rev()
        .fold(Vec::from([(2026, 2026)]), |possibilities, instruction| {
            gen_possibilities(possibilities, instruction)
        })
        .iter()
        .map(|(low, high)| (high - low + 1) as usize)
        .sum()
}

crate::register!(2026, 11, 2, solution);
