mod p1;

use std::collections::HashMap;

use crate::prelude::*;
use crate::utils::*;

#[derive(Debug, Clone)]
enum Clue {
    At { at: Coord },
    Offset { offset: Coord, from: Box<str> },
    Between { left: Box<str>, right: Box<str> },
}

#[derive(Debug, Clone)]
struct WaypointClue {
    waypoint: Box<str>,
    clue: Clue,
}
impl From<&str> for WaypointClue {
    fn from(value: &str) -> Self {
        let mut parts = value.split(' ');
        let waypoint = parts.next().unwrap().into();
        parts.next().unwrap(); // Skip "is"

        match parts.next().unwrap() {
            "at" => WaypointClue {
                waypoint,
                clue: Clue::At {
                    at: Coord::from(parts.next().unwrap()),
                },
            },
            "between" => {
                let left = parts.next().unwrap().into();
                parts.next().unwrap(); // Skip "and"
                let right = parts.next().unwrap().into();
                WaypointClue {
                    waypoint,
                    clue: Clue::Between { left, right },
                }
            }
            offset => {
                let offset = Coord::from(offset);
                parts.next().unwrap(); // Skip "from"
                let from = parts.next().unwrap().into();
                WaypointClue {
                    waypoint,
                    clue: Clue::Offset { offset, from },
                }
            }
        }
    }
}

fn clues<'a>(input: &'a impl Input<'a>) -> impl Iterator<Item = WaypointClue> {
    input.lines().map(WaypointClue::from)
}

fn get_waypoint_position(
    positions: &mut HashMap<Box<str>, Coord>,
    clues: &HashMap<Box<str>, Clue>,
    waypoint: &str,
) -> Coord {
    if let Some(position) = positions.get(waypoint) {
        return *position;
    };

    let position = match clues.get(waypoint).unwrap() {
        Clue::At { at } => *at,
        Clue::Offset { offset, from } => {
            let from_position = get_waypoint_position(positions, clues, from);
            from_position + *offset
        }
        Clue::Between { left, right } => {
            let left_position = get_waypoint_position(positions, clues, left);
            let right_position = get_waypoint_position(positions, clues, right);
            Coord {
                x: (left_position.x + right_position.x) / 2,
                y: (left_position.y + right_position.y) / 2,
            }
        }
    };
    positions.insert(waypoint.into(), position);
    position
}
