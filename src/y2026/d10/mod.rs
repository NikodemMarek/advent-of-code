mod p1;

use crate::prelude::*;
use crate::utils::*;

#[derive(Copy, Clone, PartialEq)]
enum Tile {
    Empty,
    TimeCrystal,
    Shelter,
    Robot,
}
impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '.' => Self::Empty,
            '#' => Self::TimeCrystal,
            'S' => Self::Shelter,
            '@' => Self::Robot,
            _ => unreachable!(),
        }
    }
}
impl std::fmt::Debug for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::Empty => '.',
                Self::TimeCrystal => '#',
                Self::Shelter => 'S',
                Self::Robot => '@',
            }
        )
    }
}

struct Region {
    map: Board<Tile>,
    shelters: Box<[Coord]>,
    robots: Box<[Coord]>,
}

fn regions<'a>(input: &'a impl Input<'a>) -> Vec<Region> {
    input
        .blob()
        .trim_matches('\n')
        .split("\n\n")
        .map(|region| {
            let mut rows = 0;
            let mut shelters = Vec::new();
            let mut robots = Vec::new();
            let tiles = region
                .chars()
                .filter(|c| {
                    if *c == '\n' {
                        rows += 1;
                        false
                    } else {
                        true
                    }
                })
                .enumerate()
                .map(|(i, c)| {
                    let tile = Tile::from(c);
                    if Tile::Shelter == tile {
                        shelters.push(i);
                    } else if Tile::Robot == tile {
                        robots.push(i);
                    }
                    tile
                })
                .collect::<Box<_>>();
            rows += 1;
            let columns = tiles.len() / rows;
            Region {
                map: Board::raw(columns, rows, tiles),
                shelters: shelters
                    .iter()
                    .map(|i| Coord::new((i % columns) as isize, (i / columns) as isize))
                    .collect(),
                robots: robots
                    .iter()
                    .map(|i| Coord::new((i % columns) as isize, (i / columns) as isize))
                    .collect(),
            }
        })
        .collect()
}
