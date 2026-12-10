use super::*;
use crate::prelude::*;

fn solution<'a>(input: &'a impl Input<'a>) -> usize {
    let connections = connections(input);
    let mesh = mesh(41, connections);
    *mesh.get(Coord::new(41 / 2, 41 / 2))
}

crate::register!(2026, 6, 1, solution);
