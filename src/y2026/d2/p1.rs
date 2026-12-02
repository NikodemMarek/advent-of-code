use crate::prelude::*;

#[derive(Clone, Copy)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}
impl From<Waypoint> for usize {
    fn from(waypoint: Waypoint) -> Self {
        match waypoint {
            Waypoint::Red => 0,
            Waypoint::Orange => 1,
            Waypoint::Yellow => 2,
            Waypoint::Green => 3,
            Waypoint::Blue => 4,
            Waypoint::Violet => 5,
        }
    }
}
impl From<char> for Waypoint {
    fn from(char: char) -> Self {
        match char {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => unreachable!(),
        }
    }
}
impl Waypoint {
    #[inline(always)]
    fn len() -> usize {
        6
    }
}

fn get_path<'a>(input: &'a impl Input<'a>) -> impl Iterator<Item = Waypoint> {
    input.chars().map(Into::into)
}

fn distance(from: Waypoint, to: Waypoint) -> usize {
    let from = Into::<usize>::into(from);
    let to = Into::<usize>::into(to);
    if to == from {
        Waypoint::len()
    } else if to > from {
        to - from
    } else {
        to + Waypoint::len() - from
    }
}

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
