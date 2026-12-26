//! Where the time of a frame goes: every schedule of the main world by itself, and what lies
//! between two frames. That is the hand-over to the renderer and the wait for it.
//!
//! Every other second a line is added to `<session>/perf_stages.jsonl`, about those seconds
//! alone, so that a run can be taken apart place by place. All times are milliseconds for a
//! frame, and `slow` has them for the slow frames alone. With `CATHEDRAL_PERF=systems` the
//! first line lists the systems and the others have the time of each.
//!
//! A frame goes from its first schedule to the first of the next one, so what lies between
//! the two is the end of the first. It is told of in three parts too: the wait for the thread
//! of the renderer to be done with the frame before, the hand-over to it, and the rest.
//!
//! The same line has what the passes took of the graphics card (`gpu`) and how fast the computer
//! went (`machine`). `scripts/perf_places.py` reads it place by place.

use std::fs::OpenOptions;
use std::io::Write;
use std::iter;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use bevy::app::MainScheduleOrder;
use bevy::diagnostic::DiagnosticsStore;
use bevy::ecs::schedule::{ScheduleLabel, SingleThreadedExecutor};
use bevy::prelude::*;
use bevy::render::RenderApp;
use serde_json::{Map, Value, json};

use super::gpu::Passes;
use super::machine::Machine;
use super::systems::{Costs, cpu_time};
use crate::session_log;

const WINDOW: Duration = Duration::from_secs(if cfg!(test) { 3600 } else { 2 });
/// A frame that takes longer is slow, as for the `[spike]` lines.
const SLOW: Duration = Duration::from_millis(super::SPIKE_MS as u64);

/// When the last hand-over to the renderer began and when it was done.
static HAND_OVER: Mutex<Option<[Instant; 2]>> = Mutex::new(None);
const BETWEEN: [&str; 3] = ["wait for the renderer", "hand-over", "rest"];

/// Put a clock on the hand-over to the renderer. The renderer has to be here still: it goes
/// to a thread of its own when the plugins clean up.
pub(super) fn time_hand_over(app: &mut App) {
    let Some(renderer) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    let Some(mut hand_over) = renderer.take_extract() else {
        return;
    };
    renderer.set_extract(move |main, render| {
        let began = Instant::now();
        hand_over(main, render);
        *HAND_OVER.lock().unwrap() = Some([began, Instant::now()]);
    });
}

/// A small schedule between two others. A schedule is done before the next begins, so it
/// sees the whole of each.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
struct Mark(usize);

#[derive(Resource)]
struct Stages {
    stages: Vec<Stage>,
    /// The first of those in its three parts.
    between: Vec<Stage>,
    /// None before the first frame.
    passed: Option<Instant>,
    frames: u32,
    slow_frames: u32,
    started: Instant,
    window: Instant,
    /// The processor time of the whole program, on all its threads.
    cpu: Duration,
    gpu: Passes,
    machine: Machine,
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

impl Stage {
    fn new(name: String) -> Self {
        Self {
            name,
            now: Duration::ZERO,
            all: Duration::ZERO,
            slow: Duration::ZERO,
        }
    }
}

pub(super) fn split(app: &mut App, costs: Option<Costs>) {
    let steps = app.world().resource::<MainScheduleOrder>().labels.clone();
    let names = steps.iter().map(|step| format!("{step:?}"));
    let names = iter::once("between frames".to_owned()).chain(names);
    let stages: Vec<_> = names.map(Stage::new).collect();
    let between = BETWEEN.map(|name| Stage::new(name.to_owned())).into();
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
    app.add_systems(Last, gather.run_if(resource_exists::<DiagnosticsStore>));
    let now = Instant::now();
    app.insert_resource(Stages {
        stages,
        between,
        passed: None,
        frames: 0,
        slow_frames: 0,
        started: now,
        window: now,
        cpu: Duration::ZERO,
        gpu: Passes::default(),
        machine: Machine::new(),
        costs,
        listed: false,
    });
}

/// Once a frame.
fn gather(mut stages: ResMut<Stages>, store: Res<DiagnosticsStore>) {
    stages.gpu.gather(&store);
}

impl Stages {
    fn pass(&mut self, stage: usize) {
        let now = Instant::now();
        let Some(passed) = self.passed.replace(now) else {
            // The start of the game is no frame.
            (self.started, self.window) = (now, now);
            self.cpu = cpu_time(libc::CLOCK_PROCESS_CPUTIME_ID);
            self.machine.begin();
            if let Some(costs) = &mut self.costs {
                costs.forget();
            }
            return;
        };
        self.stages[stage].now += now - passed;
        if stage > 0 {
            return;
        }
        let hand_over = HAND_OVER.lock().unwrap().take();
        self.part(passed, hand_over, now);
        self.end_frame();
        if now - self.window >= WINDOW {
            let line = self.take(now);
            self.write(&line);
        }
        // Here, for the marks are on the main thread, and a system in `Last` is on any.
        self.machine.measure();
        // The counting and the writing belong to no stage.
        self.passed = Some(Instant::now());
    }

    /// What lies between two frames, from `passed` until `now`, in its three parts.
    fn part(&mut self, passed: Instant, hand_over: Option<[Instant; 2]>, now: Instant) {
        // Without a renderer, or with one that was handed an older frame, all of it is rest.
        let hand_over = hand_over.filter(|[began, _]| *began >= passed);
        let [began, done] = hand_over.unwrap_or([passed; 2]);
        let parts = [began - passed, done - began, now - done];
        for (stage, time) in self.between.iter_mut().zip(parts) {
            stage.now += time;
        }
    }

    fn end_frame(&mut self) {
        let slow = self.stages.iter().map(|stage| stage.now).sum::<Duration>() > SLOW;
        for stage in self.stages.iter_mut().chain(&mut self.between) {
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
        let spent = cpu.saturating_sub(self.cpu);
        let told = |stages: &mut [Stage]| {
            let (mut told, mut slow) = (Map::new(), Map::new());
            for stage in stages {
                let [all, slowly] = [&mut stage.all, &mut stage.slow].map(std::mem::take);
                told.insert(stage.name.clone(), ms(all, frames).into());
                slow.insert(stage.name.clone(), ms(slowly, slow_frames).into());
            }
            [told, slow]
        };
        let [stages, slow] = told(&mut self.stages);
        let [between, slow_between] = told(&mut self.between);
        let mut line = json!({
            "from": (self.window - self.started).as_secs_f64(),
            "to": (now - self.started).as_secs_f64(),
            "ts_ms": session_time_ms(),
            "frames": self.frames,
            "cpu": ms(spent, frames),
            "stages": stages,
            "between": between,
            "gpu": self.gpu.take(),
            "machine": self.machine.take(now - self.window, spent),
            "slow": {"frames": self.slow_frames, "stages": slow, "between": slow_between},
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

    #[test]
    fn what_lies_between_two_frames_has_three_parts() {
        let mut app = App::new();
        split(&mut app, None);
        let mut stages = app.world_mut().resource_mut::<Stages>();
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        stages.part(at(10), Some([at(13), at(15)]), at(16));
        stages.end_frame();
        // One that was not handed over, and one after an older hand-over.
        stages.part(at(20), None, at(25));
        stages.part(at(30), Some([at(26), at(27)]), at(31));
        stages.end_frame();
        let line = stages.take(at(40));
        let parts = BETWEEN.map(|name| line["between"][name].as_f64().unwrap() * 2.);
        assert_eq!(parts.map(f64::round), [3., 2., 7.], "{line}");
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
