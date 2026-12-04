mod p1;
mod p2;

use crate::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Any,
}
impl From<char> for Color {
    fn from(char: char) -> Self {
        match char {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            '?' => Color::Any,
            _ => unreachable!(),
        }
    }
}

#[derive(Clone)]
struct Code(Box<[Color]>);
impl Code {
    fn new(code: &[Color]) -> Self {
        Self(code.into())
    }
}
