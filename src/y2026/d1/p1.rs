use std::collections::HashMap;

use crate::prelude::*;

struct NMostCommon(usize, HashMap<usize, usize>);
impl NMostCommon {
    fn insert(&mut self, id: usize, count: usize) {
        self.1.insert(id, count);

        if self.1.len() <= self.0 {
            return;
        }

        let Some((id, _)) = self.1.iter().min_by_key(|(_, count)| *count) else {
            return;
        };
        let id = *id;
        self.1.remove(&id);
    }
}

struct D1P1;
impl Solution<usize> for D1P1 {
    fn solution(input: impl Input) -> usize {
        let common = input.lines().map(|l| l.parse::<usize>().unwrap()).fold(
            (HashMap::new(), NMostCommon(3, HashMap::new())),
            |(mut ids, mut common), id| {
                let count = ids.entry(id).and_modify(|count| *count += 1).or_insert(1);

                common.insert(id, *count);
                (ids, common)
            },
        );

        common.1.1.keys().product()
    }
}

crate::register!(2026, 1, 1, D1P1::solution);
