mod p1;
mod p2;

use std::collections::{HashMap, HashSet};

use crate::{prelude::*, utils::*};

#[derive(Debug, Clone, Copy)]
enum Connection {
    None,
    Unknown(usize),
    Corner(usize, usize),
    Edge(usize, usize, usize),
    Middle(usize, usize, usize, usize),
}
impl Connection {
    fn add(self, to: usize) -> Self {
        let mut c = HashSet::with_capacity(4);
        c.insert(to);
        match self {
            Connection::None => {}
            Connection::Unknown(n0) => c.extend([n0]),
            Connection::Corner(n0, n1) => c.extend([n0, n1]),
            Connection::Edge(n0, n1, n2) => c.extend([n0, n1, n2]),
            Connection::Middle(n0, n1, n2, n3) => c.extend([n0, n1, n2, n3]),
        };

        let mut c = c.into_iter();
        match (c.next(), c.next(), c.next(), c.next()) {
            (Some(n1), None, None, None) => Connection::Unknown(n1),
            (Some(n0), Some(n1), None, None) => Connection::Corner(n0, n1),
            (Some(n0), Some(n1), Some(n2), None) => Connection::Edge(n0, n1, n2),
            (Some(n0), Some(n1), Some(n2), Some(n3)) => Connection::Middle(n0, n1, n2, n3),
            _ => unreachable!(),
        }
    }
}

fn connections<'a>(input: &'a impl Input<'a>) -> HashMap<usize, Connection> {
    input.lines().fold(HashMap::new(), |mut connections, l| {
        let add_connection = |(a, b): (usize, usize)| {
            connections.insert(
                a,
                if let Some(existing) = connections.get(&a) {
                    existing
                } else {
                    &Connection::None
                }
                .add(b),
            );
        };

        let mut from_to = l.splitn(2, '-');
        let from = from_to.next().unwrap().parse::<usize>().unwrap();
        from_to
            .next()
            .unwrap()
            .split(',')
            .map(|c| c.parse::<usize>().unwrap())
            .flat_map(|c| [(from, c), (c, from)])
            .for_each(add_connection);

        connections
    })
}

type Mesh = Board<usize>;
fn in_bounds(mesh: &Mesh, Coord { x, y }: Coord) -> bool {
    !(x < 0 || x as usize >= mesh.size() || y < 0 || y as usize >= mesh.size())
}
fn get_neigh_loc(mesh: &Mesh, loc: Coord) -> impl Iterator<Item = Coord> {
    let left = loc + Coord::new(-1, 0);
    let top = loc + Coord::new(0, -1);
    let right = loc + Coord::new(1, 0);
    let bottom = loc + Coord::new(0, 1);
    [left, top, bottom, right]
        .into_iter()
        .filter(|loc| in_bounds(mesh, *loc))
}

fn ring_top(size: usize) -> impl Iterator<Item = Coord> {
    (0..size - 2).map(|i| Coord::new(i as isize + 1, 0))
}
fn ring_right(size: usize) -> impl Iterator<Item = Coord> {
    (0..size - 2).map(move |i| Coord::new(size as isize - 1, i as isize + 1))
}
fn ring_bottom(size: usize) -> impl Iterator<Item = Coord> {
    (0..size - 2).map(move |i| Coord::new(size as isize - 2 - i as isize, size as isize - 1))
}
fn ring_left(size: usize) -> impl Iterator<Item = Coord> {
    (0..size - 2).map(move |i| Coord::new(0, size as isize - 2 - i as isize))
}
fn ring(size: usize, o: Coord) -> impl Iterator<Item = Coord> {
    ring_top(size)
        .chain(ring_right(size))
        .chain(ring_bottom(size))
        .chain(ring_left(size))
        .map(move |loc| o + loc)
}

fn do_light(mesh: &mut Mesh, connections: &mut HashMap<usize, Connection>, loc: Coord) {
    let id = mesh.get(loc);
    let connection = connections.remove(&id).unwrap();

    let mut neigh_ids = match connection {
        Connection::Corner(id0, id1) => HashSet::from([id0, id1]),
        Connection::Edge(id0, id1, id2) => HashSet::from([id0, id1, id2]),
        Connection::Middle(id0, id1, id2, id3) => HashSet::from([id0, id1, id2, id3]),
        _ => unreachable!(),
    };
    let mut neigh_locs = get_neigh_loc(mesh, loc).filter(|loc| match mesh.get(*loc) {
        0 => true,
        id => {
            neigh_ids.remove(&id);
            false
        }
    });

    let (edge_loc, middle_loc) = match (neigh_locs.next(), neigh_locs.next()) {
        (Some(loc), None) => {
            // We are at the corner or in the middle
            drop(neigh_locs);
            mesh.set(loc, neigh_ids.drain().next().unwrap());
            return;
        }
        (Some(a_loc @ Coord { x: ax, y: ay }), Some(b_loc))
            if 0 == ax
                || 0 == ay
                || mesh.size() as isize - 1 == ax
                || mesh.size() as isize - 1 == ay =>
        {
            (a_loc, b_loc)
        }
        (Some(b_loc), Some(a_loc)) => (a_loc, b_loc),
        (None, None) => {
            // We already know all the neighbours (eg. after corner turn)
            return;
        }
        _ => unreachable!(),
    };
    neigh_locs.last();

    let mut ids_left = neigh_ids.drain();
    // We are at the edge
    let (aid, bid) = (ids_left.next().unwrap(), ids_left.next().unwrap());
    let (edge_id, middle_id) = if matches!(
        connections.get(&aid).unwrap(),
        Connection::Middle(_, _, _, _)
    ) {
        (bid, aid)
    } else {
        (aid, bid)
    };

    mesh.set(edge_loc, edge_id);
    mesh.set(middle_loc, middle_id);
}

fn mesh(n: usize, mut connections: HashMap<usize, Connection>) -> Mesh {
    let mut mesh = Mesh::new(n, 0usize);

    let (corner_id, connection) = connections
        .iter()
        .find(|(_, c)| matches!(c, Connection::Corner(_, _)))
        .unwrap();

    mesh.set(Coord::new(0, 0), *corner_id);
    let Connection::Corner(id0, id1) = connection else {
        unreachable!();
    };
    mesh.set(Coord::new(1, 0), *id0);
    mesh.set(Coord::new(0, 1), *id1);

    for loc in ring_top(n) {
        do_light(&mut mesh, &mut connections, loc);
    }
    do_light(&mut mesh, &mut connections, Coord::new(n as isize - 1, 0));
    for loc in ring_right(n) {
        do_light(&mut mesh, &mut connections, loc);
    }
    do_light(
        &mut mesh,
        &mut connections,
        Coord::new(n as isize - 1, n as isize - 1),
    );
    for loc in ring_bottom(n) {
        do_light(&mut mesh, &mut connections, loc);
    }
    do_light(&mut mesh, &mut connections, Coord::new(0, n as isize - 1));
    for loc in ring_left(n) {
        do_light(&mut mesh, &mut connections, loc);
    }

    for r in 1..n / 2 {
        for loc in ring(
            n - r * 2,
            Coord::new(
                Into::<usize>::into(r) as isize,
                Into::<usize>::into(r) as isize,
            ),
        ) {
            do_light(&mut mesh, &mut connections, loc);
        }
    }

    mesh
}
