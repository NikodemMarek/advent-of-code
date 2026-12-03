use super::*;
use crate::prelude::*;

fn solution<'a>(input: &'a impl Input<'a>) -> usize {
    let path = get_path(input);

    let mut total_distance = 0;
    let mut current = Waypoint::Red;
    for waypoint in path {
        let distance = distance(current, waypoint);
        total_distance += distance;
        current = waypoint;
    }

    total_distance
}

crate::register!(2026, 2, 1, solution);
