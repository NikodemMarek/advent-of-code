use super::*;
use crate::prelude::*;

fn solution<'a>(input: &'a impl Input<'a>) -> usize {
    const N: usize = 140;

    let mut mainboard = Mainboard::new(N, input);

    fill_obvious(&mut mainboard);

    print_time(&mainboard)
}

crate::register!(2026, 9, 1, solution);
