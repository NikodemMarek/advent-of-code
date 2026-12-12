#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Coord {
    pub x: isize,
    pub y: isize,
}
impl Coord {
    #[inline(always)]
    pub fn new(x: isize, y: isize) -> Self {
        Self { x, y }
    }
}
impl std::ops::Add for Coord {
    type Output = Coord;
    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}
impl From<&str> for Coord {
    fn from(value: &str) -> Self {
        let mut parts = value.splitn(2, ',').map(|v| v.parse::<isize>().unwrap());
        Self {
            x: parts.next().unwrap(),
            y: parts.next().unwrap(),
        }
    }
}
