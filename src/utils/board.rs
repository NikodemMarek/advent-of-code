use crate::utils::*;

pub struct Board<T>(Box<[T]>, usize);
impl<T: Clone> Board<T> {
    pub fn new(n: usize, fill: T) -> Self {
        Self(vec![fill; n * n].into_boxed_slice(), n)
    }
}
impl<T> Board<T> {
    #[inline(always)]
    pub fn size(&self) -> usize {
        self.1
    }
    #[inline(always)]
    fn idx(&self, Coord { x, y }: Coord) -> usize {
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
}
impl<T: std::fmt::Debug> std::fmt::Debug for Board<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for at in carth(self.1, self.1) {
            if at.x as usize == self.size() - 1 {
                writeln!(f)?;
            }
            write!(f, "{:?}", self.get(at))?;
        }
        Ok(())
    }
}
