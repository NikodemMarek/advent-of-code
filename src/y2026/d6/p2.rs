use super::*;
use crate::prelude::*;

fn translate((x, y): (usize, usize), (bx, by): (isize, isize)) -> (usize, usize) {
    ((x as isize + bx) as usize, (y as isize + by) as usize)
}
fn rotate<const N: usize>((x, y): (usize, usize)) -> (usize, usize) {
    (y, N - 1 - x)
}
fn flip<const N: usize>((x, y): (usize, usize)) -> (usize, usize) {
    (N - 1 - x, y)
}

impl<const N: usize> Mesh<N> {
    fn id_loc(&mut self, id: usize) -> Option<(usize, usize)> {
        (0..N)
            .flat_map(|y| (0..N).map(move |x| (x, y)))
            .find(|(x, y)| id == self.get(*x, *y))
    }
}

fn solution<'a>(input: &'a impl Input<'a>) -> Box<str> {
    let connections = connections(input);
    let mut mesh = mesh::<41>(connections);

    let mut id1_loc = mesh.id_loc(1).unwrap();
    let mut id2_loc = mesh.id_loc(2).unwrap();
    let mut id3_loc = mesh.id_loc(3).unwrap();
    let mut id2026_loc = mesh.id_loc(2026).unwrap();

    let final_translation = (20, 26);
    loop {
        id1_loc = rotate::<41>(id1_loc);
        id2_loc = rotate::<41>(id2_loc);
        id3_loc = rotate::<41>(id3_loc);
        id2026_loc = rotate::<41>(id2026_loc);

        if (47, 30) == translate(id1_loc, final_translation) {
            break;
        }

        id1_loc = flip::<41>(id1_loc);
        id2_loc = flip::<41>(id2_loc);
        id3_loc = flip::<41>(id3_loc);
        id2026_loc = flip::<41>(id2026_loc);

        if (47, 30) == translate(id1_loc, final_translation) {
            break;
        }

        id1_loc = flip::<41>(id1_loc);
        id2_loc = flip::<41>(id2_loc);
        id3_loc = flip::<41>(id3_loc);
        id2026_loc = flip::<41>(id2026_loc);
    }

    let final2026_loc = translate(id2026_loc, final_translation);
    format!("{},{}", final2026_loc.0, final2026_loc.1).into()
}

crate::register!(2026, 6, 2, solution);
