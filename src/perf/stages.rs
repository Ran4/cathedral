//! Where the time of a frame goes: every schedule of the main world by itself, and what lies
//! between two frames. That is the hand-over to the renderer and the wait for it.
//!
//! Every five seconds a line is added to `<session>/perf_stages.jsonl`, about those seconds
//! alone, so that a run can be taken apart place by place. All times are milliseconds for a
//! frame. With `CATHEDRAL_PERF=systems` the first line lists the systems and the others have
//! the time of each.

use std::fs::OpenOptions;
use std::io::Write;
use std::iter;
use std::time::{Duration, Instant};

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::{ScheduleLabel, SingleThreadedExecutor};
use bevy::prelude::*;
use serde_json::{Map, Value, json};

use super::systems::{Costs, cpu_time};
use crate::session_log;

const WINDOW: Duration = Duration::from_secs(5);

/// A small schedule between two others. A schedule is done before the next begins, so it
/// sees the whole of each.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
struct Mark(usize);

#[derive(Resource)]
struct Stages {
    /// What ends at each mark, and the time that it has taken in this window.
    stages: Vec<(String, Duration)>,
    passed: Instant,
    frames: u32,
    started: Instant,
    window: Instant,
    /// The processor time of the whole program, on all its threads.
    cpu: Duration,
    costs: Option<Costs>,
    listed: bool,
}

pub(super) fn split(app: &mut App, costs: Option<Costs>) {
    let steps = app.world().resource::<MainScheduleOrder>().labels.clone();
    let names = steps.iter().map(|step| format!("{step:?}"));
    let names = iter::once("between frames".to_owned()).chain(names);
    let stages: Vec<_> = names.map(|name| (name, Duration::ZERO)).collect();
    for stage in 0..stages.len() {
        let mut mark = Schedule::new(Mark(stage));
        mark.set_executor(SingleThreadedExecutor::new());
        mark.add_systems(move |mut stages: ResMut<Stages>| stages.pass(stage));
        app.add_schedule(mark);
    }
    let marked = (1..).zip(steps);
    let marked = marked.flat_map(|(stage, step)| [step, Mark(stage).intern()]);
    let order = iter::once(Mark(0).intern()).chain(marked).collect();
    app.world_mut().resource_mut::<MainScheduleOrder>().labels = order;
    let now = Instant::now();
    app.insert_resource(Stages {
        stages,
        passed: now,
        frames: 0,
        started: now,
        window: now,
        cpu: cpu_time(libc::CLOCK_PROCESS_CPUTIME_ID),
        costs,
        listed: false,
    });
}

impl Stages {
    fn pass(&mut self, stage: usize) {
        let now = Instant::now();
        self.stages[stage].1 += now - self.passed;
        self.passed = now;
        if stage + 1 < self.stages.len() {
            return;
        }
        self.frames += 1;
        if now - self.window >= WINDOW {
            let line = self.take(now);
            self.write(&line);
            // The writing belongs to no stage.
            self.passed = Instant::now();
        }
    }

    /// The window that ends now, and then a new one.
    fn take(&mut self, now: Instant) -> Value {
        let frames = f64::from(self.frames.max(1));
        let ms = |time: Duration| time.as_secs_f64() * 1e3 / frames;
        let cpu = cpu_time(libc::CLOCK_PROCESS_CPUTIME_ID);
        let stages = self.stages.iter_mut().map(|(name, spent)| {
            let spent = std::mem::take(spent);
            (name.clone(), Value::from(ms(spent)))
        });
        let mut line = json!({
            "from": (self.window - self.started).as_secs_f64(),
            "to": (now - self.started).as_secs_f64(),
            "ts_ms": session_time_ms(),
            "frames": self.frames,
            "cpu": ms(cpu.saturating_sub(self.cpu)),
            "stages": stages.collect::<Map<_, _>>(),
        });
        if let Some(costs) = &self.costs {
            line["systems"] = costs.take(frames);
        }
        self.window = now;
        self.frames = 0;
        self.cpu = cpu;
        line
    }

    fn write(&mut self, line: &Value) {
        let Some(paths) = session_log::paths() else {
            return;
        };
        let path = paths.root.join("perf_stages.jsonl");
        let file = OpenOptions::new().create(true).append(true).open(&path);
        let result = file.and_then(|mut file| {
            if let Some(costs) = self.costs.as_ref().filter(|_| !self.listed) {
                writeln!(file, "{}", costs.table())?;
            }
            writeln!(file, "{line}")
        });
        self.listed = true;
        if let Err(error) = result {
            warn!("perf: could not append {}: {error}", path.display());
        }
    }
}

/// As in `logs.jsonl`, to find a place in the script of a drive.
fn session_time_ms() -> u64 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    now.unwrap_or_default().as_millis() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slow_schedule_is_charged_and_no_other() {
        const SLOW: Duration = Duration::from_millis(40);
        let mut app = App::new();
        app.add_systems(Update, || std::thread::sleep(SLOW));
        let steps = app.world().resource::<MainScheduleOrder>().labels.len();
        split(&mut app, None);
        app.update();
        app.update();

        let mut stages = app.world_mut().resource_mut::<Stages>();
        assert_eq!((stages.frames, stages.stages.len()), (2, steps + 1));
        let line = stages.take(Instant::now());
        assert_eq!(line["frames"], 2);
        assert!(line["cpu"].as_f64().unwrap() > 0.);
        let found = line["stages"].as_object().unwrap();
        assert!(found.contains_key("between frames") && found.contains_key("Last"));
        let slowest = found.iter().max_by(|a, b| {
            let [a, b] = [a.1, b.1].map(|ms| ms.as_f64().unwrap());
            a.total_cmp(&b)
        });
        let (name, ms) = slowest.unwrap();
        assert_eq!(name, "Update");
        assert!(ms.as_f64().unwrap() >= SLOW.as_secs_f64() * 1e3);

        // A new window begins empty.
        let line = stages.take(Instant::now());
        assert_eq!(
            (&line["frames"], &line["stages"]["Update"]),
            (&json!(0), &json!(0.))
        );
        assert!(line.get("systems").is_none());
    }
}
