mod p1;
mod p2;

use crate::prelude::*;

#[derive(Debug)]
enum Operation {
    AccPlusVal(isize),
    ValMinusAcc(isize),
}
impl Operation {
    fn eval(&self, acc: isize) -> isize {
        match self {
            Operation::AccPlusVal(v) => acc + v,
            Operation::ValMinusAcc(v) => v - acc,
        }
    }
}

#[derive(Debug)]
enum Condition {
    Less(isize),
    More(isize),
}
impl Condition {
    fn eval(&self, acc: isize) -> bool {
        match self {
            Condition::Less(v) => acc < *v,
            Condition::More(v) => acc > *v,
        }
    }
}

#[derive(Debug)]
struct Instruction(Operation, Option<Condition>);

impl From<&str> for Instruction {
    fn from(value: &str) -> Self {
        let mut parts = value.split(' ');
        parts.next();
        parts.next();
        let lhs = parts.next().unwrap();
        let operator = parts.next().unwrap();
        let rhs = parts.next().unwrap();

        let operation = match (lhs, rhs, operator) {
            ("acc", _, "+") => Operation::AccPlusVal(rhs.parse().unwrap()),
            (_, "acc", "-") => Operation::ValMinusAcc(lhs.parse().unwrap()),
            _ => unreachable!(),
        };

        let Some(_) = parts.next() else {
            return Instruction(operation, None);
        };

        parts.next();
        let operator = parts.next().unwrap();
        let rhs = parts.next().unwrap().parse().unwrap();
        let condition = match operator {
            ">" => Condition::More(rhs),
            "<" => Condition::Less(rhs),
            _ => unreachable!(),
        };

        Instruction(operation, Some(condition))
    }
}

fn instructions<'a>(input: &'a impl Input<'a>) -> impl DoubleEndedIterator<Item = Instruction> {
    input.lines().map(Instruction::from)
}
