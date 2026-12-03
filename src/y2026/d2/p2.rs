use std::collections::HashMap;

use super::*;
use crate::prelude::*;

fn solution<'a>(input: &'a impl Input<'a>) -> usize {
    let mut counted_waypoints = get_path(input).fold(HashMap::with_capacity(6), |mut ws, w| {
        ws.entry(w).and_modify(|c| *c += 1).or_insert(1);
        ws
    });

    [
        Waypoint::Red,
        Waypoint::Violet,
        Waypoint::Blue,
        Waypoint::Green,
        Waypoint::Yellow,
        Waypoint::Orange,
    ]
    .into_iter()
    .fold(
        (0, Waypoint::Red),
        |(total_distance, last_waypoint), currrent_waypoint| {
            if let Some(wt_count) = counted_waypoints.remove(&currrent_waypoint) {
                (
                    total_distance
                        + (wt_count - 1) * Waypoint::len()
                        + distance(last_waypoint, currrent_waypoint),
                    currrent_waypoint,
                )
            } else {
                (total_distance, last_waypoint)
            }
        },
    )
    .0
}

crate::register!(2026, 2, 2, solution);
