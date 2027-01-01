//! `--frame-rate`: what the polls of a game cost, and which part of them.

use std::time::Instant;

use cathedral_sim::engine::{Engine, EngineCommand, EngineMessage, PollPart};

const PARTS: [PollPart; 6] = [
    PollPart::Movement,
    PollPart::Law,
    PollPart::Rumours,
    PollPart::Round,
    PollPart::Turns,
    PollPart::Publishing,
];

/// How many of the longest polls are named.
const WORST: usize = 12;

/// The ms of each part of every poll.
#[derive(Default)]
pub struct Costs {
    polls: Vec<[f64; PARTS.len()]>,
}

impl Costs {
    pub fn poll(
        &mut self,
        engine: &mut Engine,
        now: f64,
        commands: Vec<EngineCommand>,
    ) -> Vec<EngineMessage> {
        let mut took = [0.0; PARTS.len()];
        let mut last = Instant::now();
        let messages = engine.poll_in_parts(now, commands, &mut |part| {
            let now = Instant::now();
            let at = PARTS.iter().position(|one| *one == part).unwrap();
            took[at] += (now - last).as_secs_f64() * 1e3;
            last = now;
        });
        self.polls.push(took);
        messages
    }

    pub fn report(self) {
        let line = |name: String, mut ms: Vec<f64>| {
            ms.sort_by(f64::total_cmp);
            let at = |share: f64| ms[((ms.len() - 1) as f64 * share) as usize];
            println!(
                "[cost] {name:12} mean {:.4}  median {:.4}  p95 {:.4}  p99 {:.4}  max {:.4}",
                ms.iter().sum::<f64>() / ms.len() as f64,
                at(0.5),
                at(0.95),
                at(0.99),
                at(1.0),
            );
        };
        if self.polls.is_empty() {
            return;
        }
        println!("[cost] {} polls, in ms", self.polls.len());
        line("whole".into(), self.polls.iter().map(|poll| poll.iter().sum()).collect());
        for (at, part) in PARTS.iter().enumerate() {
            let name = format!("{part:?}").to_lowercase();
            line(name, self.polls.iter().map(|poll| poll[at]).collect());
        }
        let mut worst: Vec<_> = self.polls.iter().enumerate().collect();
        worst.sort_by(|(_, a), (_, b)| b.iter().sum::<f64>().total_cmp(&a.iter().sum()));
        for (at, poll) in worst.iter().take(WORST) {
            let whole: f64 = poll.iter().sum();
            let parts = PARTS.iter().zip(*poll).filter(|(_, ms)| **ms >= 0.1);
            let parts: Vec<_> = parts.map(|(part, ms)| format!("{part:?} {ms:.2}")).collect();
            println!("[cost] poll {at} took {whole:.2}: {}", parts.join(", "));
        }
    }
}
