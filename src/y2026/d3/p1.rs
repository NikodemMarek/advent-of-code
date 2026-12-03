use std::collections::HashSet;

use super::*;
use crate::prelude::*;

fn edge_coords(size: usize) -> impl Iterator<Item = Coord> {
    std::iter::once(Coord {
        x: size - 1,
        y: size - 1,
    })
    .chain(std::iter::successors(
        Some(Coord {
            x: size - 2,
            y: size - 1,
        }),
        |prev| {
            (1 < prev.x).then(|| Coord {
                x: prev.x - 1,
                y: prev.y,
            })
        },
    ))
    .chain(std::iter::successors(
        Some(Coord {
            x: size - 1,
            y: size - 2,
        }),
        |prev| {
            (1 < prev.y).then(|| Coord {
                x: prev.x,
                y: prev.y - 1,
            })
        },
    ))
}

fn is_rectangle(
    tree_coords: &HashSet<Coord>,
    tl @ Coord { x: left, y: top }: Coord,
    _br @ Coord {
        x: right,
        y: bottom,
    }: Coord,
) -> bool {
    tree_coords.contains(&tl)
        // Branch pruned early.
        // && tree_coords.contains(&br)
        && tree_coords.contains(&Coord { x: right, y: top })
        && tree_coords.contains(&Coord { x: left, y: bottom })
}

fn count_squares(
    tree_coords: &HashSet<Coord>,
    br @ Coord {
        x: right,
        y: bottom,
    }: Coord,
) -> usize {
    if 0 == right || 0 == bottom {
        return 0;
    }
    let subsequent_count = count_squares(
        tree_coords,
        Coord {
            x: right - 1,
            y: bottom - 1,
        },
    );
    // Early branch pruning.
    if !tree_coords.contains(&br) {
        return subsequent_count;
    }

    std::iter::successors(
        Some(Coord {
            x: right - 1,
            y: bottom - 1,
        }),
        |Coord {
             x: prev_x,
             y: prev_y,
         }| {
            (0 < *prev_x && 0 < *prev_y).then(|| Coord {
                x: prev_x - 1,
                y: prev_y - 1,
            })
        },
    )
    .filter(|tl| is_rectangle(tree_coords, *tl, br))
    .count()
        + subsequent_count
}

fn get_tree_coords<'a>(input: &'a impl Input<'a>) -> HashSet<Coord> {
    input
        .lines()
        .enumerate()
        .flat_map(|(line, l)| {
            l.chars()
                .enumerate()
                .filter(|(_, c)| *c == '#')
                .map(move |(column, _)| Coord { x: line, y: column })
        })
        .collect()
}

fn solution<'a>(input: &'a impl Input<'a>) -> usize {
    // We assume the forrest is square.
    let size = input.lines().next().unwrap().len();

    let tree_coords = get_tree_coords(input);

    edge_coords(size)
        .map(|corner| count_squares(&tree_coords, corner))
        .sum()
}

crate::register!(2026, 3, 1, solution);
