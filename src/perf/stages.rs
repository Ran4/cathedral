//! Where the time of a frame goes: every schedule of the main world by itself, and what lies
//! between two frames. That is the hand-over to the renderer and the wait for it.
//!
//! Every other second a line is added to `<session>/perf_stages.jsonl`, about those seconds
//! alone, so that a run can be taken apart place by place. All times are milliseconds for a
//! frame, and `slow` has them for the slow frames alone. With `CATHEDRAL_PERF=systems` the
//! first line lists the systems and the others have the time of each.
//!
//! A frame goes from its first schedule to the first of the next one, so what lies between
//! the two is the end of the first.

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

const WINDOW: Duration = Duration::from_secs(if cfg!(test) { 3600 } else { 2 });
/// A frame that takes longer is slow, as for the `[spike]` lines.
const SLOW: Duration = Duration::from_millis(super::SPIKE_MS as u64);

/// A small schedule between two others. A schedule is done before the next begins, so it
/// sees the whole of each.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
struct Mark(usize);

#[derive(Resource)]
struct Stages {
    stages: Vec<Stage>,
    /// None before the first frame.
    passed: Option<Instant>,
    frames: u32,
    slow_frames: u32,
    started: Instant,
    window: Instant,
    /// The processor time of the whole program, on all its threads.
    cpu: Duration,
    costs: Option<Costs>,
    listed: bool,
}

/// What ends at a mark, and the time that it has taken.
struct Stage {
    name: String,
    /// In the frame that is under way.
    now: Duration,
    /// In the frames of this window, and in the slow ones among them.
    all: Duration,
    slow: Duration,
}

pub(super) fn split(app: &mut App, costs: Option<Costs>) {
    let steps = app.world().resource::<MainScheduleOrder>().labels.clone();
    let names = steps.iter().map(|step| format!("{step:?}"));
    let names = iter::once("between frames".to_owned()).chain(names);
    let stages = names.map(|name| Stage {
        name,
        now: Duration::ZERO,
        all: Duration::ZERO,
        slow: Duration::ZERO,
    });
    let stages: Vec<_> = stages.collect();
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
        passed: None,
        frames: 0,
        slow_frames: 0,
        started: now,
        window: now,
        cpu: Duration::ZERO,
        costs,
        listed: false,
    });
}

impl Stages {
    fn pass(&mut self, stage: usize) {
        let now = Instant::now();
        let Some(passed) = self.passed.replace(now) else {
            // The start of the game is no frame.
            (self.started, self.window) = (now, now);
            self.cpu = cpu_time(libc::CLOCK_PROCESS_CPUTIME_ID);
            if let Some(costs) = &mut self.costs {
                costs.forget();
            }
            return;
        };
        self.stages[stage].now += now - passed;
        if stage > 0 {
            return;
        }
        self.end_frame();
        if now - self.window >= WINDOW {
            let line = self.take(now);
            self.write(&line);
        }
        // The counting and the writing belong to no stage.
        self.passed = Some(Instant::now());
    }

    fn end_frame(&mut self) {
        let slow = self.stages.iter().map(|stage| stage.now).sum::<Duration>() > SLOW;
        for stage in &mut self.stages {
            let spent = std::mem::take(&mut stage.now);
            stage.all += spent;
            if slow {
                stage.slow += spent;
            }
        }
        self.frames += 1;
        self.slow_frames += u32::from(slow);
        if let Some(costs) = &mut self.costs {
            costs.end_frame(slow);
        }
    }

    /// The window that ends now, and then a new one.
    fn take(&mut self, now: Instant) -> Value {
        let [frames, slow_frames] =
            [self.frames, self.slow_frames].map(|count| f64::from(count.max(1)));
        let ms = |time: Duration, frames: f64| time.as_secs_f64() * 1e3 / frames;
        let cpu = cpu_time(libc::CLOCK_PROCESS_CPUTIME_ID);
        let (mut stages, mut slow) = (Map::new(), Map::new());
        for stage in &mut self.stages {
            let [all, slowly] = [&mut stage.all, &mut stage.slow].map(std::mem::take);
            stages.insert(stage.name.clone(), ms(all, frames).into());
            slow.insert(stage.name.clone(), ms(slowly, slow_frames).into());
        }
        let mut line = json!({
            "from": (self.window - self.started).as_secs_f64(),
            "to": (now - self.started).as_secs_f64(),
            "ts_ms": session_time_ms(),
            "frames": self.frames,
            "cpu": ms(cpu.saturating_sub(self.cpu), frames),
            "stages": stages,
            "slow": {"frames": self.slow_frames, "stages": slow},
        });
        if let Some(costs) = &mut self.costs {
            let [all, slow] = costs.take([frames, slow_frames]);
            line["systems"] = all;
            line["slow"]["systems"] = slow;
        }
        self.window = now;
        self.frames = 0;
        self.slow_frames = 0;
        self.cpu = cpu;
        line
    }

    fn write(&mut self, line: &Value) {
        let Some(paths) = session_log::paths() else {
            return;
        };
        let mut text = format!("{line}\n");
        if let Some(costs) = self.costs.as_ref().filter(|_| !self.listed) {
            text = format!("{}\n{text}", costs.table());
        }
        self.listed = true;
        let path = paths.root.join("perf_stages.jsonl");
        let file = OpenOptions::new().create(true).append(true).open(&path);
        let result = file.and_then(|mut file| file.write_all(text.as_bytes()));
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

    const PAUSE: Duration = Duration::from_millis(40);

    fn taken(app: &mut App) -> Value {
        app.world_mut()
            .resource_mut::<Stages>()
            .take(Instant::now())
    }

    #[test]
    fn a_schedule_is_charged_for_its_own_time() {
        let mut app = App::new();
        app.add_systems(Update, || std::thread::sleep(PAUSE));
        let steps = app.world().resource::<MainScheduleOrder>().labels.len();
        split(&mut app, None);
        // The third has only begun, and it ends the second.
        for _ in 0..3 {
            app.update();
        }

        let line = taken(&mut app);
        assert_eq!(line["frames"], 2);
        assert!(line["cpu"].as_f64().unwrap() > 0.);
        let found = line["stages"].as_object().unwrap();
        assert!(found.contains_key("between frames") && found.contains_key("Last"));
        assert_eq!(found.len(), steps + 1);
        assert!(found["Update"].as_f64().unwrap() >= PAUSE.as_secs_f64() * 1e3);

        // A new window begins empty.
        let line = taken(&mut app);
        assert_eq!(
            (&line["frames"], &line["stages"]["Update"]),
            (&json!(0), &json!(0.))
        );
        assert!(line.get("systems").is_none());
    }

    /// The wait after a frame makes that frame long, not the next one. What was done in the
    /// long one is what is told of it.
    #[test]
    fn a_slow_frame_has_the_work_that_was_done_in_it() {
        #[derive(Resource, Default)]
        struct Turn(u32);

        let mut app = App::new();
        app.init_resource::<Turn>();
        app.add_systems(PreUpdate, |mut turn: ResMut<Turn>| turn.0 += 1);
        app.add_systems(Update, |turn: Res<Turn>| {
            if turn.0 == 3 {
                std::thread::sleep(PAUSE);
            }
        });
        split(&mut app, None);
        app.update();
        std::thread::sleep(PAUSE);
        for _ in 0..4 {
            app.update();
        }

        let line = taken(&mut app);
        assert_eq!(line["frames"], 4);
        let (slow, pause) = (&line["slow"], PAUSE.as_secs_f64() * 1e3);
        let of = |stage: &str| slow["stages"][stage].as_f64().unwrap();
        // The first for the wait after it and the third for its work. A busy computer can
        // make others slow too, and then the two are spread over more.
        let count = slow["frames"].as_f64().unwrap();
        assert!((2. ..=4.).contains(&count), "{slow}");
        for stage in ["between frames", "Update"] {
            assert!(of(stage) * count >= pause, "{stage}: {slow}");
        }
    }
}
