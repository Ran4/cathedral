//! How fast the computer goes just then, and what else it is at.
//!
//! The same frame can take a third longer for some seconds, though the game does nothing more in it.
//! Then every part of it is slower, by as much. That is so when the threads have to fight for the
//! large cores of the processor. One can be moved to a small core, where work in memory takes half as
//! long again, or have to share a large one with another thread, which gives each of them little more
//! than half of it.
//!
//! So there are two yardsticks, sums that are always the same, and laid on the main thread now and
//! then. In the one each step waits for the one before. It takes more than twice as long on a small
//! core, and longer when the clock is low, but does not notice who shares the core. The other has as
//! much to do at once as a core can take, and does notice. Beside them it says how often the main
//! thread was on a small core, what other programs took, and for how long the heat slowed the
//! processor down.
//!
//! What this computer does not tell is null.

use std::{fs, hint::black_box, time::Duration, time::Instant};

use serde_json::{Value, json};

/// The yardsticks are laid on one frame in so many. Together they take some fifteen microseconds.
const EVERY: u32 = 4;
/// How long the whole processor has been slowed down for its heat since the start, in ms.
const THROTTLED: &str =
    "/sys/devices/system/cpu/cpu0/thermal_throttle/package_throttle_total_time_ms";
/// The small cores, as in "12-19", on a processor that has two kinds.
const SMALL_CORES: &str = "/sys/devices/cpu_atom/cpus";

pub(super) struct Machine {
    frame: u32,
    /// What each of the yardsticks took, in microseconds.
    chain: Vec<f64>,
    wide: Vec<f64>,
    small_cores: Vec<usize>,
    /// How many of those times the main thread was on one of them.
    on_small: usize,
    /// Where the heat of the processor is told.
    heat: Option<String>,
    /// The processor time of all programs, and that in which the heat slowed it, until now.
    all: Option<Duration>,
    throttled: Option<u64>,
}

impl Machine {
    pub(super) fn new() -> Self {
        let zones = fs::read_dir("/sys/class/thermal")
            .into_iter()
            .flatten()
            .flatten();
        let mut zones = zones.map(|zone| zone.path().display().to_string());
        let heat = zones.find(|zone| {
            let kind = fs::read_to_string(format!("{zone}/type"));
            kind.is_ok_and(|kind| kind.trim() == "x86_pkg_temp")
        });
        let small_cores = fs::read_to_string(SMALL_CORES).unwrap_or_default();
        let mut machine = Self {
            frame: 0,
            chain: Vec::new(),
            wide: Vec::new(),
            small_cores: listed(&small_cores),
            on_small: 0,
            heat: heat.map(|zone| format!("{zone}/temp")),
            all: None,
            throttled: None,
        };
        machine.begin();
        machine
    }

    /// A new window begins.
    pub(super) fn begin(&mut self) {
        self.chain.clear();
        self.wide.clear();
        self.on_small = 0;
        self.all = fs::read_to_string("/proc/stat")
            .ok()
            .and_then(|told| busy(&told));
        self.throttled = number(THROTTLED);
    }

    /// Once a frame. This has to be called on the main thread, for it is of that one.
    pub(super) fn measure(&mut self) {
        self.frame += 1;
        if self.frame.is_multiple_of(EVERY) {
            self.chain.push(chain().as_secs_f64() * 1e6);
            self.wide.push(wide().as_secs_f64() * 1e6);
            let small = core().is_some_and(|core| self.small_cores.contains(&core));
            self.on_small += usize::from(small);
        }
    }

    /// The window that ends now, and then a new one. The game itself has had `own` of the
    /// processor in it.
    pub(super) fn take(&mut self, length: Duration, own: Duration) -> Value {
        let (all, throttled) = (self.all, self.throttled);
        let on_small = self.on_small as f64 / self.chain.len().max(1) as f64;
        let [chain, wide] = [&mut self.chain, &mut self.wide].map(|times| upper_quarter(times));
        self.begin();
        let since = self
            .all
            .zip(all)
            .map(|(now, then)| now.saturating_sub(then));
        let others = since.map(|all| all.saturating_sub(own).as_secs_f64() / length.as_secs_f64());
        let throttled = self.throttled.zip(throttled);
        json!({
            "chain_us": chain,
            "wide_us": wide,
            "on_small_cores": (!self.small_cores.is_empty()).then_some(on_small),
            "cores_of_others": others,
            "throttled_ms": throttled.map(|(now, then)| now.saturating_sub(then)),
            "degrees": self.heat.as_deref().and_then(number).map(|heat| heat / 1000),
        })
    }
}

/// A quarter of the times are longer than this. A spell shows in it when it takes about a third of
/// the window, for there are fewer frames in it.
fn upper_quarter(times: &mut [f64]) -> Option<f64> {
    times.sort_by(f64::total_cmp);
    times.get(times.len() * 3 / 4).copied()
}

/// Each step has to wait for the one before it.
fn chain() -> Duration {
    let started = Instant::now();
    let mut sum = 1_u64;
    for _ in 0..4_000 {
        sum = black_box(sum.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1));
    }
    black_box(sum);
    started.elapsed()
}

/// Sixteen of them side by side, more than a core has hands for.
fn wide() -> Duration {
    let started = Instant::now();
    let mut lanes: [u64; 16] = black_box(std::array::from_fn(|lane| lane as u64 + 1));
    for _ in 0..1_000 {
        for lane in &mut lanes {
            *lane ^= *lane << 13;
            *lane ^= *lane >> 7;
            *lane ^= *lane << 17;
        }
    }
    black_box(lanes);
    started.elapsed()
}

fn number(path: &str) -> Option<u64> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

/// The core that this thread is on.
#[cfg(target_os = "linux")]
fn core() -> Option<usize> {
    // SAFETY: the call takes nothing and only gives a number back.
    usize::try_from(unsafe { libc::sched_getcpu() }).ok()
}

#[cfg(not(target_os = "linux"))]
fn core() -> Option<usize> {
    None
}

/// The cores in a list such as "0-3,8".
fn listed(text: &str) -> Vec<usize> {
    let parts = text.trim().split(',').filter_map(|part| {
        let (from, to) = part.split_once('-').unwrap_or((part, part));
        Some(from.parse::<usize>().ok()?..=to.parse().ok()?)
    });
    parts.flatten().collect()
}

/// The time that all cores together have worked since the start, from the first line of
/// `/proc/stat`: for programs, for those that are nice, and for the system, then idle, waiting for
/// a disk, and three more kinds of work. The guests after that are among the programs already.
fn busy(told: &str) -> Option<Duration> {
    let parts = told
        .lines()
        .next()?
        .strip_prefix("cpu ")?
        .split_whitespace();
    let parts: Vec<u64> = parts.map_while(|part| part.parse().ok()).collect();
    let [programs, nice, system, _, _, rest @ ..] = &parts[..] else {
        return None;
    };
    let ticks = programs + nice + system + rest.iter().take(3).sum::<u64>();
    // SAFETY: the call only gives a number back.
    let second = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    (second > 0).then(|| Duration::from_secs_f64(ticks as f64 / second as f64))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lists_of_the_system_are_read() {
        assert_eq!(listed("12-14\n"), [12, 13, 14]);
        assert_eq!(listed("0-1,8"), [0, 1, 8]);
        assert!(listed("").is_empty());
        let second = unsafe { libc::sysconf(libc::_SC_CLK_TCK) } as u64;
        let [work, idle] = [second, 1000 * second];
        let told = format!("cpu  {work} {work} {work} {idle} {idle} {work} 0 0 {work} 0\ncpu0 1 1");
        assert_eq!(busy(&told), Some(Duration::from_secs(4)));
        assert_eq!(busy("intr 5"), None);
    }

    #[test]
    fn a_short_spell_shows_in_the_upper_quarter() {
        assert_eq!(
            upper_quarter(&mut [2.0, 9.0, 2.0, 2.0, 2.0, 2.0, 9.0, 2.0]),
            Some(9.0)
        );
        assert_eq!(
            upper_quarter(&mut [2.0, 9.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0]),
            Some(2.0)
        );
        assert_eq!(upper_quarter(&mut []), None);
    }

    #[test]
    fn a_window_has_its_own_yardsticks() {
        let mut machine = Machine::new();
        for _ in 0..3 * EVERY {
            machine.measure();
        }
        assert_eq!([machine.chain.len(), machine.wide.len()], [3; 2]);
        let second = Duration::from_secs(1);
        let line = machine.take(second, Duration::ZERO);
        for yardstick in ["chain_us", "wide_us"] {
            assert!(line[yardstick].as_f64().unwrap() > 0.0, "{line}");
        }
        // The game cannot have had more than all of them together.
        let line = machine.take(second, Duration::from_secs(1_000_000));
        assert!(
            line["chain_us"].is_null() && line["wide_us"].is_null(),
            "{line}"
        );
        assert!(
            line["cores_of_others"]
                .as_f64()
                .is_none_or(|cores| cores == 0.0)
        );
    }
}
