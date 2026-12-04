use super::*;
use crate::prelude::*;

fn shortest_printing(code: &Code) -> usize {
    for len in 1..=code.0.len() {
        if prints(code, len) {
            return len;
        }
    }
    unreachable!("{:?}", code.0)
}
fn prints(code: &Code, pattern_len: usize) -> bool {
    let ep = (0..pattern_len).map(|_| Color::Any).collect::<Box<[_]>>();
    code.0
        .chunks(pattern_len)
        .try_fold(ep, |mut prev, chunk| {
            for (i, cc) in chunk.iter().enumerate() {
                if Color::Any == prev[i] {
                    prev[i] = *cc;
                } else if prev[i] != *cc && Color::Any != *cc {
                    return Err(());
                }
            }
            Ok(prev)
        })
        .is_ok()
}

fn get_codes<'a>(input: &'a impl Input<'a>) -> impl Iterator<Item = Box<[Color]>> {
    input.lines().map(|l| l.chars().map(Color::from).collect())
}

fn solution<'a>(input: &'a impl Input<'a>) -> usize {
    get_codes(input)
        .map(|c| shortest_printing(&Code::new(&c)))
        .sum()
}

crate::register!(2026, 4, 1, solution);
