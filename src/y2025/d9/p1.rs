use crate::prelude::*;

struct Coord(usize, usize);
impl From<&str> for Coord {
    fn from(value: &str) -> Self {
        let mut coords = value.split(',');
        Self(
            coords.next().unwrap().parse().unwrap(),
            coords.next().unwrap().parse().unwrap(),
        )
    }
}

fn get_points<'a>(input: &'a impl Input<'a>) -> Vec<Coord> {
    input.lines().map(Coord::from).collect()
}

fn area(Coord(c1x, c1y): &Coord, Coord(c2x, c2y): &Coord) -> usize {
    let lx = (*c1x).checked_sub(*c2x).unwrap_or_else(|| *c2x - *c1x);
    let ly = (*c1y).checked_sub(*c2y).unwrap_or_else(|| *c2y - *c1y);
    (lx + 1) * (ly + 1)
}

fn walk_non_repeating(n: usize) -> impl Iterator<Item = (usize, usize)> {
    (0..(n - 1)).flat_map(move |i| (i..n).map(move |j| (i, j)))
}

fn solution<'a>(input: &'a impl Input<'a>) -> usize {
    let points = get_points(input);

    walk_non_repeating(points.len())
        .map(|(i, j)| area(&points[i], &points[j]))
        .max()
        .unwrap()
}

crate::register!(2025, 9, 1, solution);
