use std::collections::HashSet;

use super::*;
use crate::prelude::*;

fn shortest_path(
    map: &Board<Tile>,
    from: Coord,
    to: Coord,
    explored: &mut HashSet<Coord>,
) -> Option<usize> {
    if from == to {
        return Some(0);
    }

    explored.insert(from);
    let shortest_path = map
        .neighbors_loc(from)
        .into_iter()
        .filter(|loc| Tile::Empty == *map.get(*loc) || Tile::Shelter == *map.get(*loc))
        .filter_map(|loc| {
            if explored.contains(&loc) {
                return None;
            }
            shortest_path(map, loc, to, explored).map(|p| p + 1)
        })
        .min();
    explored.remove(&from);
    shortest_path
}

fn explore(
    Region {
        map,
        shelters,
        robots,
    }: &Region,
) -> usize {
    std::iter::zip(robots.iter(), shelters.iter())
        .map(|(robot, shelter)| shortest_path(map, *robot, *shelter, &mut HashSet::new()).unwrap())
        .sum()
}

fn solution<'a>(input: &'a impl Input<'a>) -> usize {
    regions(input)
        .iter()
        .map(explore)
        .reduce(|acc, p| acc * p)
        .unwrap()
}

crate::register!(2026, 10, 1, solution);
