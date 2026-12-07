mod p1;
mod p2;

use std::collections::{HashMap, HashSet};

use crate::prelude::*;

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

struct Mesh<const N: usize>([[usize; N]; N]);
impl<const N: usize> Mesh<N> {
    fn new() -> Self {
        Self([[0; N]; N])
    }

    fn in_bounds(x: isize, y: isize) -> bool {
        !(x < 0 || x as usize >= N || y < 0 || y as usize >= N)
    }
    fn get(&self, x: usize, y: usize) -> usize {
        self.0[y][x]
    }
    fn get_mut(&mut self, x: usize, y: usize) -> &mut usize {
        &mut self.0[y][x]
    }

    fn get_two_mut(
        &mut self,
        (x0, y0): (usize, usize),
        (x1, y1): (usize, usize),
    ) -> (&mut usize, &mut usize) {
        debug_assert!((x0, y0) != (x1, y1));
        let base = self.0.as_mut_ptr().cast::<usize>();
        let idx0 = y0 * N + x0;
        let idx1 = y1 * N + x1;
        unsafe { (&mut *base.add(idx0), &mut *base.add(idx1)) }
    }

    fn get_neigh_loc(x: usize, y: usize) -> impl Iterator<Item = (usize, usize)> {
        [
            (x as isize - 1, y as isize),
            (x as isize, y as isize - 1),
            (x as isize + 1, y as isize),
            (x as isize, y as isize + 1),
        ]
        .into_iter()
        .filter(|(x, y)| Self::in_bounds(*x, *y))
        .map(|(x, y)| (x as usize, y as usize))
    }
}
impl<const N: usize> std::fmt::Debug for Mesh<N> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in 0..N {
            for x in 0..N {
                let _ = write!(f, "{:>5}", self.get(x, y));
            }
            let _ = writeln!(f);
        }
        Ok(())
    }
}

fn ring_top(size: usize) -> impl Iterator<Item = (usize, usize)> {
    (0..size - 2).map(|i| (i + 1, 0))
}
fn ring_right(size: usize) -> impl Iterator<Item = (usize, usize)> {
    (0..size - 2).map(move |i| (size - 1, i + 1))
}
fn ring_bottom(size: usize) -> impl Iterator<Item = (usize, usize)> {
    (0..size - 2).map(move |i| (size - 2 - i, size - 1))
}
fn ring_left(size: usize) -> impl Iterator<Item = (usize, usize)> {
    (0..size - 2).map(move |i| (0, size - 2 - i))
}
fn ring(size: usize, (ox, oy): (usize, usize)) -> impl Iterator<Item = (usize, usize)> {
    ring_top(size)
        .chain(ring_right(size))
        .chain(ring_bottom(size))
        .chain(ring_left(size))
        .map(move |(x, y)| (ox + x, oy + y))
}

fn do_light<const N: usize>(
    mesh: &mut Mesh<N>,
    connections: &mut HashMap<usize, Connection>,
    (x, y): (usize, usize),
) {
    let id = mesh.get(x, y);
    let connection = connections.remove(&id).unwrap();

    let mut neigh_ids = match connection {
        Connection::Corner(id0, id1) => HashSet::from([id0, id1]),
        Connection::Edge(id0, id1, id2) => HashSet::from([id0, id1, id2]),
        Connection::Middle(id0, id1, id2, id3) => HashSet::from([id0, id1, id2, id3]),
        _ => unreachable!(),
    };
    let mut neigh_locs = Mesh::<N>::get_neigh_loc(x, y).filter(|(x, y)| match mesh.get(*x, *y) {
        0 => true,
        id => {
            neigh_ids.remove(&id);
            false
        }
    });

    let (edge_loc, middle_loc) = match (neigh_locs.next(), neigh_locs.next()) {
        (Some((x, y)), None) => {
            // We are at the corner or in the middle
            let only_unknown_neigh = mesh.get_mut(x, y);
            *only_unknown_neigh = neigh_ids.drain().next().unwrap();
            return;
        }
        (Some(a_loc @ (ax, ay)), Some(b_loc))
            if 0 == ax || 0 == ay || N - 1 == ax || N - 1 == ay =>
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
    let (edge, middle) = mesh.get_two_mut(edge_loc, middle_loc);
    *middle = middle_id;
    *edge = edge_id;
}

fn mesh<const N: usize>(mut connections: HashMap<usize, Connection>) -> Mesh<N> {
    let mut mesh = Mesh::<N>::new();

    let (corner_id, connection) = connections
        .iter()
        .find(|(_, c)| matches!(c, Connection::Corner(_, _)))
        .unwrap();

    *mesh.get_mut(0, 0) = *corner_id;
    let Connection::Corner(id0, id1) = connection else {
        unreachable!();
    };
    *mesh.get_mut(1, 0) = *id0;
    *mesh.get_mut(0, 1) = *id1;

    for loc in ring_top(N) {
        do_light(&mut mesh, &mut connections, loc);
    }
    do_light(&mut mesh, &mut connections, (N - 1, 0));
    for loc in ring_right(N) {
        do_light(&mut mesh, &mut connections, loc);
    }
    do_light(&mut mesh, &mut connections, (N - 1, N - 1));
    for loc in ring_bottom(N) {
        do_light(&mut mesh, &mut connections, loc);
    }
    do_light(&mut mesh, &mut connections, (0, N - 1));
    for loc in ring_left(N) {
        do_light(&mut mesh, &mut connections, loc);
    }

    for r in 1..N / 2 {
        for loc in ring(N - r * 2, (r, r)) {
            do_light(&mut mesh, &mut connections, loc);
        }
    }

    mesh
}
