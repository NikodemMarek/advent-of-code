use std::collections::HashSet;

use super::*;
use crate::prelude::*;

fn solution<'a>(input: &'a impl Input<'a>) -> usize {
    let operations = input
        .split_delimeter(&' ')
        .map(Operation::from)
        .collect::<Box<[_]>>();

    let mut achieveable = HashSet::from([0]);
    loop {
        let new = achieveable
            .iter()
            .flat_map(|v| operations.iter().map(|o| apply(*o, *v)))
            .filter(|v| *v < 10000 && !achieveable.contains(v))
            .collect::<HashSet<_>>();
        if new.is_empty() {
            break;
        }
        achieveable.extend(new);
    }

    achieveable.iter().sum()
}

crate::register!(2026, 5, 2, solution);
