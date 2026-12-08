use crate::prelude::*;

fn step_n_result(whole: &str, n: usize) -> Box<str> {
    whole[n..n + n + 1].chars().rev().collect()
}

fn solution<'a>(input: &'a impl Input<'a>) -> String {
    let mut parts = input.lines().map(|l| l.split(' ').next_back().unwrap());
    let seed = parts.next().unwrap();
    let password_start = parts.next().unwrap().parse::<usize>().unwrap();
    let password_len = parts.next().unwrap().parse::<usize>().unwrap();

    let required_len = password_start + password_len;
    let mut whole_string = String::with_capacity(required_len);
    whole_string.push_str(seed);

    let mut n = 0;
    loop {
        let extension = step_n_result(&whole_string, n);
        whole_string.push_str(&extension);
        n += 1;

        if required_len <= n * 2 {
            break;
        }
    }

    whole_string[password_start - 1..password_start + password_len - 1].to_string()
}

crate::register!(2026, 8, 1, solution);
