//! The ring dance in the dance hall of the Hungry Ox (`features/vardshuskvallen.md`, part 6), with the
//! shipped cast, in both cities.
use super::{
    evening::{before_the_bell, time, until},
    *,
};
use cathedral_sim::{
    evening::{
        self, EveningAct, Key, Part,
        ring::{Act, dances},
        seats::{self, seat},
    },
    music::Company,
};

/// What the log says of the evening, while it runs on for so many seconds.
fn run(city: &mut City, seconds: f64) -> Vec<String> {
    let mut lines = Vec::new();
    for _ in 0..(seconds / city.step_seconds).round() as usize {
        let at = evening::hours(time(city));
        for message in city.step(Vec::new()) {
            if let EngineMessage::Diagnostic(line) = message
                && (line.starts_with("[evening]") || line.starts_with("[music] Ox"))
            {
                println!("{:.3} {line}", at.unwrap_or(-1.0));
                lines.push(line);
            }
        }
    }
    lines
}

#[test]
fn look() {
    let mut city = before_the_bell(FAR_CORNER);
    until(&mut city, 1.4);
    city.step_seconds = STEP;
    run(&mut city, 300.0);
}
