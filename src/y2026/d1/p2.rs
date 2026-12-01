use std::collections::HashMap;

use crate::prelude::*;

struct NLeastCommon(usize, HashMap<usize, usize>);
impl NLeastCommon {
    fn insert(&mut self, id: usize, count: usize) {
        self.1.insert(id, count);

        if self.1.len() <= self.0 {
            return;
        }

        let Some((id, _)) = self.1.iter().max_by_key(|(_, count)| *count) else {
            return;
        };
        let id = *id;
        self.1.remove(&id);
    }
}

struct D1P2;
impl Solution<usize> for D1P2 {
    fn solution(input: impl Input) -> usize {
        let all = input.lines().map(|l| l.parse::<usize>().unwrap()).fold(
            HashMap::new(),
            |mut ids, id| {
                ids.entry(id).and_modify(|count| *count += 1).or_insert(1);
                ids
            },
        );

        let mut common = NLeastCommon(3, HashMap::new());
        for (id, count) in all.into_iter() {
            common.insert(id, count);
        }

        common.1.keys().product()
    }
}

crate::register!(2026, 1, 2, D1P2::solution);
