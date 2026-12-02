use crate::prelude::*;

const DIAL_START: u8 = 50;
const DIAL_MAX: u8 = 100;

#[derive(PartialEq, Debug)]
struct Rotation(bool, u16);
impl From<&str> for Rotation {
    fn from(val: &str) -> Self {
        Rotation(val.as_bytes()[0] as char == 'R', val[1..].parse().unwrap())
    }
}
impl From<Rotation> for u8 {
    fn from(rotation: Rotation) -> Self {
        let max: u16 = DIAL_MAX as u16;
        (if rotation.0 {
            rotation.1
        } else {
            max - (rotation.1 % max)
        } % max) as u8
    }
}

fn solution<'a>(input: &'a impl Input<'a>) -> usize {
    input
        .lines()
        .map(Into::<Rotation>::into)
        .map(Into::into)
        .fold((DIAL_START, 0), |(position, zeros), r: u8| {
            let position = (position + r) % DIAL_MAX;
            (position, if position == 0 { zeros + 1 } else { zeros })
        })
        .1
}

crate::register!(2025, 1, 1, solution);
