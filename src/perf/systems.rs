//! The time of every single system, for `CATHEDRAL_PERF=systems`.
//!
//! Bevy times its systems only with its `trace` feature, which is another build of the whole
//! engine. Here every system of the main world is put in a shell with a clock, once all
//! plugins have added theirs. Nothing is asked of the systems themselves.
//!
//! The systems of a schedule do not add up to it. Their conditions, the commands that they
//! leave behind and the scheduler itself are in no shell. Some of them run whole schedules,
//! so what is in those counts twice.
//!
//! Bevy leaves out their names too, without its `debug` feature. Most are still among the
//! symbols of the program, where `scripts/perf_stages.py` looks for them.

use std::any::TypeId;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use bevy::ecs::schedule::{ApplyDeferred, Schedules, SystemWithAccess};
use bevy::ecs::system::{
    Adapt, AdapterSystem, RunSystemError, ScheduleSystem, System, SystemIn, SystemInput,
};
use bevy::prelude::*;
use serde_json::{Value, json};

/// What one system has cost since it was last asked.
struct Cost {
    schedule: String,
    /// Its place in the schedule, in the order that the systems were added.
    place: usize,
    methods: usize,
    wall_ns: AtomicU64,
    cpu_ns: AtomicU64,
    runs: AtomicU64,
}

/// The clock of one system. The wall clock also counts what other threads do for it, and the
/// time that it is kept waiting for a processor. The other clock counts its own thread alone.
/// A system that shares out its work helps with any task while it waits for the rest, another
/// system too, and both clocks go on then.
struct Timed(Arc<Cost>);

impl Adapt<SystemWithAccess> for Timed {
    type In = ();
    type Out = ();

    fn adapt(
        &mut self,
        input: <Self::In as SystemInput>::Inner<'_>,
        run_system: impl FnOnce(SystemIn<'_, SystemWithAccess>) -> Result<(), RunSystemError>,
    ) -> Result<(), RunSystemError> {
        let (wall, cpu) = (Instant::now(), cpu_time(libc::CLOCK_THREAD_CPUTIME_ID));
        let result = run_system(input);
        let cpu = cpu_time(libc::CLOCK_THREAD_CPUTIME_ID).saturating_sub(cpu);
        let Self(cost) = self;
        for (total, spent) in [(&cost.wall_ns, wall.elapsed()), (&cost.cpu_ns, cpu)] {
            total.fetch_add(spent.as_nanos() as u64, Ordering::Relaxed);
        }
        cost.runs.fetch_add(1, Ordering::Relaxed);
        result
    }
}

/// The processor time that a thread or the whole process has had.
pub(super) fn cpu_time(clock: libc::clockid_t) -> Duration {
    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: the call writes to `time` and keeps nothing.
    unsafe { libc::clock_gettime(clock, &mut time) };
    Duration::new(time.tv_sec as u64, time.tv_nsec as u32)
}

/// The address of the methods of a system's type, by which it is known again among the symbols
/// of the program.
fn methods(system: &ScheduleSystem) -> usize {
    let system: &dyn System<In = (), Out = ()> = &**system;
    // SAFETY: a reference to a trait object is two words, the value and its methods. Here
    // they are only numbers.
    let [_, methods] =
        unsafe { std::mem::transmute::<&dyn System<In = (), Out = ()>, [usize; 2]>(system) };
    methods
}

/// Wall clock and processor in nanoseconds, and the number of runs.
type Spent = [u64; 3];

pub(super) struct Costs {
    systems: Vec<Arc<Cost>>,
    /// Of each system since the last window: in all frames, and in the slow ones.
    spent: Vec<[Spent; 2]>,
}

/// Put every system in its shell. A schedule that has run before is left alone, since its
/// systems know the world already and the shell would have to learn it again.
pub(super) fn time_each(app: &mut App) -> Costs {
    let mut costs = Vec::new();
    let mut schedules = app.world_mut().resource_mut::<Schedules>();
    for (label, schedule) in schedules.iter_mut() {
        if schedule.systems().is_ok() {
            continue;
        }
        let schedule_name = format!("{label:?}");
        let systems = &mut schedule.graph_mut().systems;
        let keys: Vec<_> = systems.iter().map(|(key, ..)| key).collect();
        for (place, key) in keys.into_iter().enumerate() {
            let Some(slot) = systems.get_mut(key) else {
                continue;
            };
            // Bevy knows this one by its type.
            if slot.system_type() == TypeId::of::<ApplyDeferred>() {
                continue;
            }
            let system = std::mem::replace(slot, SystemWithAccess::new(Box::new(ApplyDeferred)));
            let cost = Arc::new(Cost {
                schedule: schedule_name.clone(),
                place,
                methods: methods(system.system()),
                wall_ns: AtomicU64::new(0),
                cpu_ns: AtomicU64::new(0),
                runs: AtomicU64::new(0),
            });
            let name = system.name();
            let timed = AdapterSystem::new(Timed(cost.clone()), system, name);
            *slot = SystemWithAccess::new(Box::new(timed));
            costs.push(cost);
        }
    }
    let spent = vec![[[0; 3]; 2]; costs.len()];
    Costs {
        systems: costs,
        spent,
    }
}

impl Costs {
    /// Who they are, in the order that `take` numbers them. The address of a function with a
    /// known name says where in memory the program lies.
    pub(super) fn table(&self) -> Value {
        let known: fn(&mut App) -> Costs = time_each;
        let rows = self.systems.iter().map(
            |cost| json!({"schedule": cost.schedule, "place": cost.place, "methods": cost.methods}),
        );
        json!({"time_each": known as usize, "systems": rows.collect::<Vec<_>>()})
    }

    /// Leave out what they have done so far. Only `Main` itself is still at it, and has the
    /// start of the game in its first frame.
    pub(super) fn forget(&mut self) {
        self.end_frame(false);
        self.spent.fill([[0; 3]; 2]);
    }

    /// Put what each has done in this frame with that of the others.
    pub(super) fn end_frame(&mut self, slow: bool) {
        for (cost, [all, slowly]) in self.systems.iter().zip(&mut self.spent) {
            let frame = [&cost.wall_ns, &cost.cpu_ns, &cost.runs];
            for (part, total) in frame.into_iter().enumerate() {
                let spent = total.swap(0, Ordering::Relaxed);
                all[part] += spent;
                if slow {
                    slowly[part] += spent;
                }
            }
        }
    }

    /// Everyone who has run since the last time, as [number, wall ms, processor ms, runs],
    /// each for a frame. First of all frames, then of the slow ones, so many of each.
    pub(super) fn take(&mut self, frames: [f64; 2]) -> [Value; 2] {
        let spent = std::mem::take(&mut self.spent);
        self.spent = vec![[[0; 3]; 2]; spent.len()];
        [0, 1].map(|kind| {
            let rows = spent.iter().enumerate().filter_map(|(number, spent)| {
                let [wall, cpu, runs] = spent[kind].map(|total| total as f64 / frames[kind]);
                (runs > 0.).then(|| json!([number, wall / 1e6, cpu / 1e6, runs]))
            });
            Value::from(rows.collect::<Vec<_>>())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Component)]
    struct Made;

    #[derive(Resource, Default)]
    struct Seen(Vec<usize>);

    fn make(mut commands: Commands) {
        commands.spawn(Made);
    }

    fn count(made: Query<&Made>, mut seen: ResMut<Seen>) {
        seen.0.push(made.iter().len());
    }

    fn make_at_once(world: &mut World) {
        world.spawn(Made);
    }

    fn town() -> App {
        let mut app = App::new();
        app.init_resource::<Seen>();
        let order = (make, count, ApplyDeferred, make_at_once, count).chain();
        app.add_systems(Update, order);
        app
    }

    fn of_update(costs: &Costs) -> Vec<&Arc<Cost>> {
        let costs = costs.systems.iter();
        costs.filter(|cost| cost.schedule == "Update").collect()
    }

    #[test]
    fn a_timed_system_does_its_work_in_its_order() {
        let mut app = town();
        let mut costs = time_each(&mut app);
        app.update();
        app.update();
        // What a system has asked for is done before the next, shell or no shell.
        assert_eq!(app.world().resource::<Seen>().0, [1, 2, 3, 4]);
        let update = of_update(&costs);
        let places: Vec<_> = update.iter().map(|cost| cost.place).collect();
        assert_eq!(places, [0, 1, 3, 4]);
        let runs = update.iter().map(|cost| cost.runs.load(Ordering::Relaxed));
        assert_eq!(runs.collect::<Vec<_>>(), [2; 4]);
        assert!(
            update
                .iter()
                .all(|cost| cost.wall_ns.load(Ordering::Relaxed) > 0)
        );
        // Two types have two names.
        assert_ne!(update[0].methods, update[1].methods);

        let (first, all) = (update[0].clone(), costs.systems.len());
        let number = costs.systems.iter().position(|c| Arc::ptr_eq(c, &first));
        // Both runs were in one slow frame, and then there is a quick one with none.
        costs.end_frame(true);
        costs.end_frame(false);
        for (rows, wanted) in costs.take([2., 1.]).iter().zip([1., 2.]) {
            let mut rows = rows.as_array().unwrap().iter();
            let row = rows.find(|row| row[0] == json!(number.unwrap()));
            assert_eq!(row.unwrap()[3], wanted);
        }
        assert_eq!(costs.take([2., 1.]), [json!([]), json!([])]);

        // What is quick is not told of the slow ones, and nothing is told of the start.
        app.update();
        costs.end_frame(false);
        let [some, none] = costs.take([1.; 2]);
        assert!(!some.as_array().unwrap().is_empty() && none == json!([]));
        app.update();
        costs.forget();
        assert_eq!(costs.take([1.; 2]), [json!([]), json!([])]);
        assert_eq!(costs.table()["systems"].as_array().unwrap().len(), all);
    }

    #[test]
    fn a_schedule_that_has_run_is_left_alone() {
        let mut app = town();
        app.update();
        let costs = time_each(&mut app);
        assert!(of_update(&costs).is_empty());
        app.update();
        assert_eq!(app.world().resource::<Seen>().0, [1, 2, 3, 4]);
    }

    #[test]
    fn the_clock_of_a_thread_goes_only_while_it_works() {
        let clock = || cpu_time(libc::CLOCK_THREAD_CPUTIME_ID);
        let start = clock();
        std::thread::sleep(Duration::from_millis(30));
        assert!(clock() - start < Duration::from_millis(15));
        let (start, wall) = (clock(), Instant::now());
        while clock() - start < Duration::from_millis(2) {
            assert!(wall.elapsed() < Duration::from_secs(20));
        }
    }
}
