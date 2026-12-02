use crate::prelude::*;

const DIAL_START: i16 = 50;
const DIAL_MAX: i16 = 100;

#[derive(PartialEq, Debug)]
struct Rotation(bool, u16);
impl From<&str> for Rotation {
    fn from(val: &str) -> Self {
        Rotation(val.as_bytes()[0] as char == 'R', val[1..].parse().unwrap())
    }
}
impl From<Rotation> for i16 {
    fn from(Rotation(is_right, by): Rotation) -> Self {
        if is_right { by as i16 } else { -(by as i16) }
    }
}

fn solution<'a>(input: &'a impl Input<'a>) -> usize {
    input
        .lines()
        .map(Into::<Rotation>::into)
        .map(Into::into)
        .fold((DIAL_START, 0), |(position, zeros), r: i16| {
            let mut full_turns = (r / DIAL_MAX).abs();
            let reminder = r % DIAL_MAX;

            let new_position = (position
                + if reminder > 0 {
                    reminder
                } else {
                    DIAL_MAX + reminder
                })
                % DIAL_MAX;
            if reminder > 0 {
                // 3 -> 6 = false
                if position != 0 && new_position < position || new_position == 0 {
                    full_turns += 1;
                }
                // 3 -> 1 = true
                // 0 -> 5 = false
                // 5 -> 0 = true
            } else if reminder < 0 {
                // 1 <- 3 = false
                // 6 <- 3 = true
                if position != 0 && new_position > position || new_position == 0 {
                    full_turns += 1;
                }
                // 5 <- 0 = false
                // 0 <- 5 = true
            }

            (new_position, zeros + full_turns as usize)
        })
        .1
}

crate::register!(2025, 1, 2, solution);
