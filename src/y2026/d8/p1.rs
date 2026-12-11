use super::*;
use crate::prelude::*;

fn solution<'a>(input: &'a impl Input<'a>) -> Box<str> {
    let mut parts = input.lines().map(|l| l.split(' ').next_back().unwrap());
    let seed = parts.next().unwrap();
    let password_start = parts.next().unwrap().parse::<usize>().unwrap();
    let password_len = parts.next().unwrap().parse::<usize>().unwrap();

    generate(seed, password_start, password_len)
}

crate::register!(2026, 8, 1, solution);
