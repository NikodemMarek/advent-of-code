mod board;
mod coord;

pub use board::*;
pub use coord::*;

pub fn carth(Coord { x, y }: Coord) -> impl Iterator<Item = Coord> {
    (0..y as usize).flat_map(move |m| {
        (0..x as usize).map(move |n| Coord {
            x: n as isize,
            y: m as isize,
        })
    })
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
