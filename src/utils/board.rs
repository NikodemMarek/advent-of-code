use crate::utils::*;

pub struct Board<T>(Box<[T]>, usize, usize);
impl<T: Clone> Board<T> {
    pub fn raw(n: usize, m: usize, raw: Box<[T]>) -> Self {
        Self(raw, n, m)
    }
    pub fn new_square(n: usize, fill: T) -> Self {
        Self(vec![fill; n * n].into_boxed_slice(), n, n)
    }
    pub fn new_rect(n: usize, m: usize, fill: T) -> Self {
        Self(vec![fill; n * m].into_boxed_slice(), n, m)
    }
}
impl<T> Board<T> {
    #[inline(always)]
    pub fn size(&self) -> Coord {
        Coord::new(self.1 as isize, self.2 as isize)
    }
    fn in_bounds(&self, Coord { x, y }: Coord) -> bool {
        !(x < 0 || x >= self.size().x || y < 0 || y >= self.size().y)
    }

    #[inline(always)]
    fn idx(&self, loc @ Coord { x, y }: Coord) -> usize {
        debug_assert!(self.in_bounds(loc));
        y as usize * self.1 + x as usize
    }
    #[inline(always)]
    pub fn get(&self, loc: Coord) -> &T {
        &self.0[self.idx(loc)]
    }
    #[inline(always)]
    pub fn set(&mut self, loc: Coord, t: T) {
        self.0[self.idx(loc)] = t;
    }

    pub fn neighbors_loc(&self, loc: Coord) -> [Coord; 4] {
        [
            loc + Coord::new(-1, 0),
            loc + Coord::new(0, -1),
            loc + Coord::new(0, 1),
            loc + Coord::new(1, 0),
        ]
    }
}
impl<T: std::fmt::Debug> std::fmt::Debug for Board<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for at in carth(self.size()) {
            write!(f, "{:?}", self.get(at))?;
            if at.x == self.size().x - 1 {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}
