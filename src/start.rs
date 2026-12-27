//! What the start of the game takes, step by step.
//!
//! Nobody sees a frame of the city before all of it stands, and most of that happens on one
//! thread after the other. So each step says here when it is done, and when the city is seen the
//! log has one line with all of them, `[start]`. A test that builds a city has no such line.

use std::{
    sync::{Mutex, OnceLock, PoisonError},
    time::{Duration, Instant},
};

type Steps = Vec<(&'static str, Duration)>;

static BEGAN: OnceLock<Instant> = OnceLock::new();
/// None when they have been told. A save that is loaded later on is not the start.
static STEPS: Mutex<Option<Steps>> = Mutex::new(Some(Vec::new()));

/// The clock runs from here, the first line of the game.
pub fn begin() {
    BEGAN.get_or_init(Instant::now);
}

/// This step is done. Only the first time counts.
pub fn done(step: &'static str) {
    let Some(began) = BEGAN.get() else { return };
    let after = began.elapsed();
    if let Some(steps) = &mut *STEPS.lock().unwrap_or_else(PoisonError::into_inner) {
        note(steps, step, after);
    }
}

/// All steps so far, for whoever asks first.
pub fn told() -> Option<String> {
    let steps = STEPS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take()?;
    (!steps.is_empty()).then(|| line(&steps))
}

fn note(steps: &mut Steps, step: &'static str, after: Duration) {
    if steps.iter().all(|(known, _)| *known != step) {
        steps.push((step, after));
    }
}

/// Each step with the milliseconds from the first line of the game until it was done. Some run
/// beside each other, so the difference between two of them is not always the work of one.
fn line(steps: &[(&'static str, Duration)]) -> String {
    let told = steps
        .iter()
        .map(|(step, after)| format!("{step} {}", after.as_millis()));
    told.collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_step_is_told_once_and_in_order() {
        let mut steps = Vec::new();
        for (step, after) in [("ground", 1200), ("houses", 2500), ("ground", 9000)] {
            note(&mut steps, step, Duration::from_millis(after));
        }
        assert_eq!(line(&steps), "ground 1200, houses 2500");
    }
}
