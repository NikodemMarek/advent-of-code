mod p1;
mod p2;

struct Coord(usize, usize, usize);
impl From<&str> for Coord {
    fn from(value: &str) -> Self {
        let mut coords = value.split(',');
        Self(
            coords.next().unwrap().parse().unwrap(),
            coords.next().unwrap().parse().unwrap(),
            coords.next().unwrap().parse().unwrap(),
        )
    }
}

fn get_points<'a>(lines: impl Iterator<Item = &'a str>) -> Vec<Coord> {
    lines.map(Coord::from).collect()
}

impl Coord {
    fn distance(&self, other: &Self) -> f64 {
        let x = self
            .0
            .checked_sub(other.0)
            .unwrap_or_else(|| other.0 - self.0);
        let y = self
            .1
            .checked_sub(other.1)
            .unwrap_or_else(|| other.1 - self.1);
        let z = self
            .2
            .checked_sub(other.2)
            .unwrap_or_else(|| other.2 - self.2);
        ((x * x + y * y + z * z) as f64).sqrt()
    }
}
