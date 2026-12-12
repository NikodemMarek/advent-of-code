mod p1;

use crate::{prelude::*, utils::*};

#[derive(Clone, Copy, PartialEq)]
enum Trace {
    Empty,
    Obstruction,
    Vertical,
    Horizontal,
    Corner1, // top left
    Corner2, // top right
    Corner3, // bottom right
    Corner4, // bottom left
}
impl Trace {
    fn print_time(&self) -> usize {
        match self {
            Trace::Empty => 0,
            Trace::Obstruction => 0,
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::Corner1 => 5,
            Trace::Corner2 => 7,
            Trace::Corner3 => 13,
            Trace::Corner4 => 11,
        }
    }
}
impl From<char> for Trace {
    fn from(v: char) -> Self {
        match v {
            '.' => Trace::Empty,
            '#' => Trace::Obstruction,
            '|' => Trace::Vertical,
            '-' => Trace::Horizontal,
            'F' => Trace::Corner1,
            '7' => Trace::Corner2,
            'J' => Trace::Corner3,
            'L' => Trace::Corner4,
            _ => unreachable!(),
        }
    }
}
impl std::fmt::Debug for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Trace::Empty => '.',
                Trace::Obstruction => '#',
                Trace::Vertical => '|',
                Trace::Horizontal => '-',
                Trace::Corner1 => 'F',
                Trace::Corner2 => '7',
                Trace::Corner3 => 'J',
                Trace::Corner4 => 'L',
            }
        )
    }
}

struct Mainboard {
    board: Board<Trace>,
    empty: Vec<Coord>,
}
impl Mainboard {
    fn new<'a>(n: usize, input: &'a impl Input<'a>) -> Self {
        let mut chars = input.chars();
        let mut board = Board::new_square(n + 2, Trace::Obstruction);
        let mut empty = Vec::new();
        for loc in carth(Coord::new(n as isize, n as isize)).map(|loc| Coord::new(1, 1) + loc) {
            let trace = Trace::from(chars.next().unwrap());
            board.set(loc, trace);
            if Trace::Empty == trace {
                empty.push(loc);
            }
        }

        Self { board, empty }
    }
}

fn determine_trace(left: Trace, top: Trace, right: Trace, bottom: Trace) -> Option<Trace> {
    let is_left_obstructed = Trace::Obstruction == left
        || Trace::Vertical == left
        || Trace::Corner2 == left
        || Trace::Corner3 == left;
    let is_top_obstructed = Trace::Obstruction == top
        || Trace::Horizontal == top
        || Trace::Corner3 == top
        || Trace::Corner4 == top;
    let is_right_obstructed = Trace::Obstruction == right
        || Trace::Vertical == right
        || Trace::Corner1 == right
        || Trace::Corner4 == right;
    let is_bottom_obstructed = Trace::Obstruction == bottom
        || Trace::Horizontal == bottom
        || Trace::Corner1 == bottom
        || Trace::Corner2 == bottom;

    let trace = match (
        is_left_obstructed,
        is_top_obstructed,
        is_right_obstructed,
        is_bottom_obstructed,
    ) {
        (true, true, false, false) => Some(Trace::Corner1),
        (false, true, true, false) => Some(Trace::Corner2),
        (false, false, true, true) => Some(Trace::Corner3),
        (true, false, false, true) => Some(Trace::Corner4),
        (true, false, true, false) => Some(Trace::Vertical),
        (false, true, false, true) => Some(Trace::Horizontal),
        _ => None,
    };
    if trace.is_some() {
        return trace;
    }

    let is_left_connectable =
        Trace::Horizontal == left || Trace::Corner1 == left || Trace::Corner4 == left;
    let is_top_connectable =
        Trace::Vertical == top || Trace::Corner1 == top || Trace::Corner2 == top;
    let is_right_connectable =
        Trace::Horizontal == right || Trace::Corner2 == right || Trace::Corner3 == right;
    let is_bottom_connectable =
        Trace::Vertical == bottom || Trace::Corner3 == bottom || Trace::Corner4 == bottom;

    match (
        is_left_connectable,
        is_top_connectable,
        is_right_connectable,
        is_bottom_connectable,
    ) {
        (true, true, _, _) => Some(Trace::Corner3),
        (_, true, true, _) => Some(Trace::Corner4),
        (_, _, true, true) => Some(Trace::Corner1),
        (true, _, _, true) => Some(Trace::Corner2),
        (true, _, true, _) => Some(Trace::Horizontal),
        (_, true, _, true) => Some(Trace::Vertical),
        _ => None,
    }
}

fn try_fill(board: &mut Board<Trace>, at: Coord) -> bool {
    if Trace::Obstruction == *board.get(at) {
        return true;
    }

    let left = board.get(at + Coord::new(-1, 0));
    let top = board.get(at + Coord::new(0, -1));
    let right = board.get(at + Coord::new(1, 0));
    let bottom = board.get(at + Coord::new(0, 1));
    let is = determine_trace(*left, *top, *right, *bottom);
    if let Some(trace) = is {
        board.set(at, trace);
        return true;
    }
    false
}

fn fill_obvious(Mainboard { board, empty }: &mut Mainboard) {
    while let Some(idx) = empty.iter().position(|&at| try_fill(board, at)) {
        empty.remove(idx);
    }
}

fn print_time(mainboard: &Mainboard) -> usize {
    carth(mainboard.board.size() + Coord::new(-2, -2))
        .map(|loc| Coord::new(1, 1) + loc)
        .map(|at| {
            let trace = mainboard.board.get(at);
            let time = trace.print_time();
            let factor = 1 + 1000 * (at.x - 1) + (at.y - 1);
            time * factor as usize
        })
        .sum()
}
