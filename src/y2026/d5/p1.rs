use std::collections::HashSet;

use super::*;
use crate::prelude::*;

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
