#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Coord {
    pub(crate) x: isize,
    pub(crate) y: isize,
}
impl Coord {
    #[inline(always)]
    pub(crate) fn new(x: isize, y: isize) -> Self {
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

pub(crate) fn carth(m: usize, n: usize) -> impl Iterator<Item = Coord> {
    (0..m).flat_map(move |m| {
        (0..n).map(move |n| Coord {
            x: n as isize,
            y: m as isize,
        })
    })
}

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

pub fn merge_ranges(mut ranges: Vec<(isize, isize)>) -> Vec<(isize, isize)> {
    ranges.sort();
    let Some(first) = ranges.first() else {
        return Vec::new();
    };

    let first = *first;
    let (mut ranges, last) =
        ranges
            .into_iter()
            .fold((Vec::new(), first), |(mut ranges, mut prev), curr| {
                if prev.1 < curr.0 - 1 {
                    ranges.push(prev);
                    prev = curr;
                } else {
                    prev = (std::cmp::min(prev.0, curr.0), std::cmp::max(prev.1, curr.1));
                }

                (ranges, prev)
            });
    ranges.push(last);
    ranges
}
