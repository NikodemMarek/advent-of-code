use std::{
    alloc::{GlobalAlloc, Layout, System},
    collections::HashSet,
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};

use crate::{input, solution};

pub(crate) struct Counting;
static CUR: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let now = CUR.fetch_add(l.size(), Ordering::Relaxed) + l.size();
        PEAK.fetch_max(now, Ordering::Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        CUR.fetch_sub(l.size(), Ordering::Relaxed);
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static A: Counting = Counting;

pub(crate) enum ExecutionResult<T: std::fmt::Display> {
    Standard {
        result: T,
        execution_time: Duration,
        memory: usize,
    },
    Benchmark {
        samples: usize,
        results: Vec<T>,
        shortest_execution_time: Duration,
        longest_execution_time: Duration,
        median_execution_time: Duration,
        average_execution_time: Duration,
        lowest_memory: usize,
        highest_memory: usize,
        median_memory: usize,
        average_memory: usize,
    },
}
impl<T: std::fmt::Display + Eq + std::hash::Hash> ExecutionResult<T> {
    fn benchmark(results: Vec<T>, times: &mut [Duration], peaks: &mut [usize]) -> Self {
        assert!(results.len() == times.len() && results.len() == peaks.len());
        assert!(times.len() > 1);

        let results = results.into_iter().collect::<HashSet<T>>();
        let samples = times.len();
        times.sort();
        peaks.sort();
        Self::Benchmark {
            samples,
            results: results.into_iter().collect(),
            shortest_execution_time: *times.first().unwrap(),
            longest_execution_time: *times.last().unwrap(),
            median_execution_time: times[samples / 2],
            average_execution_time: times.iter().sum::<Duration>() / samples as u32,
            lowest_memory: *peaks.first().unwrap(),
            highest_memory: *peaks.last().unwrap(),
            median_memory: peaks[samples / 2],
            average_memory: peaks.iter().sum::<usize>() / samples,
        }
    }
}

fn measure(input: &input::StrInput, solution: solution::SolutionFn) -> (String, Duration, usize) {
    let sample_input = input.clone();
    let base = CUR.load(Ordering::Relaxed);
    PEAK.store(base, Ordering::Relaxed);
    let start = std::time::Instant::now();

    let result = std::hint::black_box(solution(&sample_input));

    let time = start.elapsed();
    (result, time, PEAK.load(Ordering::Relaxed) - base)
}

pub(crate) fn run(
    input: input::StrInput,
    solution: solution::SolutionFn,
    samples: usize,
) -> ExecutionResult<String> {
    if samples == 1 {
        let (result, execution_time, memory) = measure(&input, solution);
        ExecutionResult::Standard {
            result,
            execution_time,
            memory,
        }
    } else {
        let mut results = Vec::with_capacity(samples);
        let mut times = Vec::with_capacity(samples);
        let mut peaks = Vec::with_capacity(samples);

        for _ in 0..samples {
            let (result, time, peak) = measure(&input, solution);
            results.push(result);
            times.push(time);
            peaks.push(peak);
        }

        ExecutionResult::benchmark(results, &mut times, &mut peaks)
    }
}
