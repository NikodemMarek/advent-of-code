use crate::{prelude::*, y2026::d8::generate};

fn solution<'a>(input: &'a impl Input<'a>) -> Box<str> {
    let security_offset = 100000000000000;

    let mut parts = input.lines().map(|l| l.split(' ').next_back().unwrap());
    let seed = parts.next().unwrap();
    let password_start = parts.next().unwrap().parse::<usize>().unwrap() + security_offset;
    let password_len = parts.next().unwrap().parse::<usize>().unwrap();

    generate(seed, password_start, password_len)
}

crate::register!(2026, 8, 2, solution);
