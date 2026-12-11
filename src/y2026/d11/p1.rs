use super::*;
use crate::prelude::*;

fn eval(acc: isize, Instruction(operation, condition): &Instruction) -> isize {
    let Some(condition) = condition else {
        return operation.eval(acc);
    };

    if condition.eval(acc) {
        operation.eval(acc)
    } else {
        acc
    }
}

fn solution<'a>(input: &'a impl Input<'a>) -> isize {
    let acc = 2026;
    instructions(input).fold(acc, |acc, i| eval(acc, &i))
}

crate::register!(2026, 11, 1, solution);
