//! Threads for the large jobs at the start of the terraced city.
//!
//! They are not those of Bevy. A thread that waits for its share of a Bevy pool runs
//! other tasks of that pool meanwhile, and one of those may ask for the very ground that
//! is being built.

use std::{
    num::NonZero,
    panic,
    sync::atomic::{AtomicUsize, Ordering},
    thread,
};

use cathedral_sim::street_surface::Crew;

/// One thread to each core, for as long as the job takes.
pub(super) struct Threads;

impl Crew for Threads {
    fn each<T: Send>(&self, count: usize, part: impl Fn(usize) -> T + Sync) -> Vec<T> {
        let cores = thread::available_parallelism().map_or(1, NonZero::get);
        let next = AtomicUsize::new(0);
        // The parts differ much in size, so each thread takes one at a time.
        let work = || {
            let mut done = Vec::new();
            loop {
                let number = next.fetch_add(1, Ordering::Relaxed);
                if number >= count {
                    return done;
                }
                done.push((number, part(number)));
            }
        };
        let mut found = thread::scope(|scope| {
            let others: Vec<_> = (1..cores.min(count)).map(|_| scope.spawn(&work)).collect();
            let mut found = work();
            for other in others {
                let done = other.join();
                found.extend(done.unwrap_or_else(|fault| panic::resume_unwind(fault)));
            }
            found
        });
        found.sort_unstable_by_key(|&(number, _)| number);
        found.into_iter().map(|(_, part)| part).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_is_done_once_and_keeps_its_place() {
        for count in [0, 1, 2, 1000] {
            let calls = AtomicUsize::new(0);
            let found = Threads.each(count, |number| {
                calls.fetch_add(1, Ordering::Relaxed);
                // The first parts are the slowest, and would come last.
                thread::sleep(std::time::Duration::from_micros(200 / (number as u64 + 1)));
                number * 3
            });
            assert_eq!(found, (0..count).map(|n| n * 3).collect::<Vec<_>>());
            assert_eq!(calls.into_inner(), count);
        }
    }

    #[test]
    #[should_panic(expected = "part 7")]
    fn a_fault_in_one_part_is_not_lost() {
        Threads.each(20, |number| assert!(number != 7, "part {number}"));
    }
}
