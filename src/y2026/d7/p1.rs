use std::collections::HashMap;

use super::*;
use crate::prelude::*;

fn solution<'a>(input: &'a impl Input<'a>) -> String {
    let clues = clues(input)
        .map(|clue| (clue.waypoint, clue.clue))
        .collect::<HashMap<_, _>>();

    let mut positions = HashMap::with_capacity(64);
    let Coord { x, y } = get_waypoint_position(&mut positions, &clues, "SHOVEL");
    format!("{},{}", x, y)
}

crate::register!(2026, 7, 1, solution);
