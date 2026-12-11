mod p1;
mod p2;

fn iteration_to_len(seed_len: usize, until: usize) -> Box<[usize]> {
    std::iter::successors(Some((seed_len + 1, 2)), |(prev_len, prev_iteration)| {
        if until < *prev_len {
            return None;
        }

        Some((
            seed_len + (prev_iteration * (prev_iteration + 1)) / 2,
            prev_iteration + 1,
        ))
    })
    .map(|(len, _)| len)
    .collect()
}

fn iteration(iteration_to_len: &[usize], index: usize) -> usize {
    for (iteration, len) in iteration_to_len.iter().enumerate() {
        if *len > index {
            return iteration + 1;
        }
    }
    unreachable!()
}

fn get_index_char(iteration_to_len: &[usize], seed_len: usize, mut index: usize) -> usize {
    while index > seed_len {
        let current_iteration = iteration(iteration_to_len, index);
        let relative_index = index - iteration_to_len[current_iteration - 2];
        index = (2 * current_iteration - 2) - relative_index;
    }
    index
}

fn generate(seed: &str, password_start: usize, password_len: usize) -> Box<str> {
    let seed_len = seed.len();
    let iteration_to_len = iteration_to_len(seed_len, password_start + password_len);
    (password_start - 1..password_start + password_len - 1)
        .map(|password_index| get_index_char(&iteration_to_len, seed_len, password_index))
        .map(|seed_index| seed.as_bytes()[seed_index % seed_len] as char)
        .collect()
}
