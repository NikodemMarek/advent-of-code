use std::collections::HashSet;

use super::*;
use crate::prelude::*;

struct Forrest(Vec<Vec<bool>>);
impl Forrest {
    fn new<'a>(input: &'a impl Input<'a>) -> Self {
        Self(
            input
                .lines()
                .map(|l| l.chars().map(|c| c == '#').collect())
                .collect(),
        )
    }

    fn has_tree_at(&self, Coord { x, y }: Coord) -> bool {
        if let Some(r) = self.0.get(y) {
            if let Some(p) = r.get(x) { *p } else { false }
        } else {
            false
        }
    }

    // Going from top to bottom
    fn trees(&self) -> impl Iterator<Item = Coord> {
        self.0.iter().enumerate().flat_map(|(y, r)| {
            r.iter()
                .enumerate()
                .filter(|&(_, p)| *p)
                .map(move |(x, _)| Coord { x, y })
        })
    }
}

fn get_comp(Coord { x: ax, y: ay }: Coord, Coord { x: bx, y: by }: Coord) -> (Coord, Coord) {
    let vy = -(bx as isize - ax as isize);
    let vx = by as isize - ay as isize;

    let d = Coord {
        x: (ax as isize + vx) as usize,
        y: (ay as isize + vy) as usize,
    };
    let c = Coord {
        x: (bx as isize + vx) as usize,
        y: (by as isize + vy) as usize,
    };
    (c, d)
}

fn is_rectangle(forrest: &Forrest, a: Coord, b: Coord, c: Coord, d: Coord) -> bool {
    forrest.has_tree_at(c) && forrest.has_tree_at(d)
}

fn solution<'a>(input: &'a impl Input<'a>) -> usize {
    let forrest = Forrest::new(input);

    let trees = forrest.trees().collect::<Vec<_>>();

    let pairs = trees
        .iter()
        .enumerate()
        .flat_map(|(i, a)| trees[i + 1..].iter().map(move |b| (*a, *b)));
    pairs
        .filter(|(a, b)| {
            if a.x > b.x || a.y >= b.y {
                return false;
            }

            let (c, d) = get_comp(*a, *b);
            if !is_rectangle(&forrest, *a, *b, c, d) {
                return false;
            }

            true
        })
        .count()
}

crate::register!(2026, 3, 2, solution);
