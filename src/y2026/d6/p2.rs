use super::*;
use crate::{prelude::*, utils::*};

fn translate(Coord { x, y }: Coord, Coord { x: bx, y: by }: Coord) -> Coord {
    Coord::new(x + bx, y + by)
}
fn rotate<const N: isize>(Coord { x, y }: Coord) -> Coord {
    Coord::new(y, N - 1 - x)
}
fn flip<const N: isize>(Coord { x, y }: Coord) -> Coord {
    Coord::new(N - 1 - x, y)
}

fn id_loc(mesh: &mut Mesh, id: usize) -> Option<Coord> {
    let n = mesh.size();
    carth(n, n).find(|loc| id == *mesh.get(*loc))
}

fn solution<'a>(input: &'a impl Input<'a>) -> Box<str> {
    let connections = connections(input);
    let mut mesh = mesh(41, connections);

    let mut id1_loc = id_loc(&mut mesh, 1).unwrap();
    let mut id2_loc = id_loc(&mut mesh, 2).unwrap();
    let mut id3_loc = id_loc(&mut mesh, 3).unwrap();
    let mut id2026_loc = id_loc(&mut mesh, 2026).unwrap();

    let final_translation = Coord::new(20, 26);
    loop {
        id1_loc = rotate::<41>(id1_loc);
        id2_loc = rotate::<41>(id2_loc);
        id3_loc = rotate::<41>(id3_loc);
        id2026_loc = rotate::<41>(id2026_loc);

        if Coord::new(47, 30) == translate(id1_loc, final_translation) {
            break;
        }

        id1_loc = flip::<41>(id1_loc);
        id2_loc = flip::<41>(id2_loc);
        id3_loc = flip::<41>(id3_loc);
        id2026_loc = flip::<41>(id2026_loc);

        if Coord::new(47, 30) == translate(id1_loc, final_translation) {
            break;
        }

        id1_loc = flip::<41>(id1_loc);
        id2_loc = flip::<41>(id2_loc);
        id3_loc = flip::<41>(id3_loc);
        id2026_loc = flip::<41>(id2026_loc);
    }

    let final2026_loc = translate(id2026_loc, final_translation);
    format!("{},{}", final2026_loc.x, final2026_loc.y).into()
}

crate::register!(2026, 6, 2, solution);
