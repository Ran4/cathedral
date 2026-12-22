//! In-memory host for the gated River trial. This module is test-only.
//! One spawn and a continuous controller loop per itinerary. No save,
//! actor engine, drive runtime, offscreen picture or window is needed.
//! [`host`] takes the same itinerary through the whole game for pictures.

use crate::{
    city::terrain_trial::navigation,
    controller::terrain_trial::{Sample, Walker, at_node, site},
};
use bevy::math::{DVec2, Vec2, Vec3, Vec3Swizzles};
use cathedral_sim::{NavData, terrain::Profile};
use input::{Route, Wish};
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::time::Instant;

mod census;
mod host;
pub(crate) mod input;
mod measures;
mod turning;

fn directory(key: &str) -> PathBuf {
    let dir = PathBuf::from(
        std::env::var_os(key)
            .unwrap_or_else(|| panic!("{key} must point to a dedicated service mount")),
    );
    assert!(dir.is_absolute() && dir.is_dir());
    assert_eq!(dir.canonicalize().unwrap(), dir);
    dir
}

fn point(nav: &NavData, node: usize) -> DVec2 {
    DVec2::from_array(nav.node_xz(node))
}

fn side(tangent: DVec2) -> DVec2 {
    DVec2::new(-tangent.y, tangent.x)
}

fn label(profile: Option<Profile>) -> &'static str {
    match profile {
        None => "N0-loop",
        Some(Profile::Flat) => "N",
        Some(Profile::A) => "A",
        Some(Profile::B) => "B",
    }
}

fn output(name: &str, head: &str) -> BufWriter<std::fs::File> {
    assert!(
        name.bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
    );
    let path = directory("CATHEDRAL_TERRAIN_TRACE").join(format!("{name}.tsv"));
    let mut log = BufWriter::new(std::fs::File::create_new(path).unwrap());
    writeln!(log, "{}", head.replace(' ', "\t")).unwrap();
    log
}

fn xyz(p: Vec3) -> String {
    format!("{}\t{}\t{}", p.x, p.y, p.z)
}

const TRACK: &str = "tick sim_ns wall_ns marker key yaw_rad pitch_rad prev_x prev_y prev_z wish_x wish_y wish_z x y z dx dy dz vx vy vz eye_x eye_y eye_z gaze_x gaze_y gaze_z skin_min_y skin_max_y support bearing patch floor middle ceiling id time nx ny nz candidates sweeps grade";

fn track(log: &mut impl Write, s: &Sample, row: Wish, marker: &str, elapsed: u128) {
    let eye = xyz(s.eye);
    let gaze = xyz(s.facing);
    let expanded = 0.9f32 + 0.002;
    let delta = s.at - s.previous;
    write!(
        log,
        "{}\t{}\t{elapsed}\t{marker}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{eye}\t{gaze}\t{}\t{}\t",
        s.tick,
        8_333_333u64 * s.tick as u64,
        row.w,
        row.yaw,
        row.pitch,
        xyz(s.previous),
        xyz(s.requested),
        xyz(s.at),
        xyz(delta),
        xyz(s.velocity),
        s.at.y - expanded,
        s.at.y + expanded
    )
    .unwrap();
    if let Some(r) = s.reading {
        let ceiling = r.ceiling.map_or_else(|| "-".into(), |h| h.to_string());
        let hit = r.hit.map_or_else(
            || "-\t-\t-\t-\t-".into(),
            |(id, t, n)| format!("{id}\t{t}\t{}", xyz(n)),
        );
        writeln!(
            log,
            "{}\t{}\t{}\t{}\t{}\t{ceiling}\t{hit}\t{}\t{}\t{}",
            crate::city::terrain_trial::STREET.0,
            r.triangle,
            r.patch,
            r.floor,
            r.middle,
            r.triangles,
            r.sweeps,
            r.grade
        )
        .unwrap();
    } else {
        writeln!(log, "old\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-").unwrap();
    }
}

struct Walk {
    log: BufWriter<std::fs::File>,
    samples: Vec<Sample>,
    player: Walker,
    name: String,
    initial: Vec3,
    started: Instant,
}

impl Walk {
    fn new(nav: &NavData, profile: Option<Profile>, name: &str, xz: Vec2, closed: bool) -> Self {
        let name = format!("{}-{name}", label(profile));
        let player = Walker::new(profile.map(|p| site(p, nav)), xz, closed);
        let initial = player.position();
        let log = output(&name, TRACK);
        eprintln!("M2_START {name} closed={closed} xyz={initial:?}");
        Self {
            player,
            log,
            samples: Vec::new(),
            name,
            initial,
            started: Instant::now(),
        }
    }
    fn step(&mut self, row: Wish, marker: &str) -> Sample {
        let s = self.player.step(row.w, row.yaw, row.pitch);
        assert_eq!(s.tick, self.samples.len() + 1);
        assert_eq!(
            s.previous,
            self.samples.last().map_or(self.initial, |m| m.at)
        );
        let elapsed = self.started.elapsed().as_nanos();
        self.samples.push(s);
        track(&mut self.log, &s, row, marker, elapsed);
        if marker != "-" {
            eprintln!(
                "M2_MARK {} {marker} tick={} body={:?} eye={:?} gaze={:?}",
                self.name, s.tick, s.at, s.eye, s.facing
            );
        }
        s
    }
    fn apply(&mut self, route: &Route) {
        for (i, &row) in route.rows.iter().enumerate() {
            let marker = route.ids.get(&(i + 1)).map_or("-", String::as_str);
            self.step(row, marker);
        }
        self.flush();
    }
    fn flush(&mut self) {
        self.log.flush().unwrap();
        let mut length = 0.;
        let mut distance = 0.;
        let mut contacts = 0;
        let mut candidates = 0;
        let mut max_diff = 0f64;
        for s in &self.samples {
            let v = s.at.as_dvec3() - s.previous.as_dvec3();
            length += v.xz().length();
            distance += v.length();
            if let Some(r) = s.reading {
                contacts += usize::from(r.hit.is_some());
                candidates = candidates.max(r.triangles);
                max_diff = max_diff.max((f64::from(r.floor) - r.middle).abs());
            }
        }
        eprintln!(
            "M2_TRACE {} ticks={} xz={length:.9} xyz={distance:.9} physical_contacts={contacts} candidates={candidates} max_body_point={max_diff:.9} final={:?} elapsed_ms={}",
            self.name,
            self.samples.len(),
            self.player.position(),
            self.started.elapsed().as_millis()
        );
    }
}

fn run(profile: Option<Profile>, closed: bool) {
    let nav = navigation();
    let route = input::route(&nav, closed);
    let mut walk = Walk::new(
        &nav,
        profile,
        route.name,
        at_node(&nav, route.start),
        closed,
    );
    walk.apply(&route);
    if closed {
        measures::retreat(&nav, &mut walk);
    } else {
        measures::entire(&nav, &route, &walk);
    }
}

// Independently repeat the same actor and controls with no camera updates
// between multiple ticks. Grouping by simulated wall time does not measure FPS.
#[test]
fn same_physical_track_when_updates_are_batched() {
    let nav = navigation();
    let route = input::route(&nav, false);
    let at = at_node(&nav, route.start);
    let trial = site(Profile::A, &nav);
    let mut single = Walker::new(Some(trial), at, false);
    let mut grouped = Walker::new(Some(trial), at, false);
    let mut carry = 0u64;
    let mut consumed = 0;
    let mut frames = 0;
    let mut counts = [0usize; 14];
    let dt = 8_333_333;
    for interval in [
        8_333_332u64,
        100_000_000,
        0,
        1_000_000,
        31_000_000,
        8_333_333,
        16_666_667,
    ]
    .into_iter()
    .cycle()
    {
        frames += 1;
        carry += interval;
        let step_count = ((carry / dt) as usize).min(route.rows.len() - consumed);
        carry %= dt;
        counts[step_count] += 1;
        let mut last = None;
        for row in &route.rows[consumed..consumed + step_count] {
            let frame = single.step(row.w, row.yaw, row.pitch);
            grouped.fixed(row.w, row.yaw, row.pitch);
            assert_eq!(frame.at, grouped.position());
            last = Some(frame);
        }
        let published = grouped.publish();
        consumed += step_count;
        assert_eq!(published.tick, consumed);
        if let Some(frame) = last {
            assert_eq!(published.previous, frame.previous);
            assert_eq!(published.eye, frame.eye);
            assert_eq!(published.facing, frame.facing);
            assert_eq!(published.velocity, frame.velocity);
            assert_eq!(published.requested, frame.requested);
        }
        if consumed == route.rows.len() {
            break;
        }
    }
    assert!(counts[0] > 0 && counts[1] > 0 && counts[13] > 0);
    eprintln!("M2_BATCH rows={consumed} schedule_groups={frames} counts={counts:?}");
}

// Separate tests preserve each failure and the other profiles' evidence.
#[test]
fn hel_00_original_loop() {
    run(None, false)
}
#[test]
fn hel_01_flat() {
    run(Some(Profile::Flat), false)
}
#[test]
fn hel_02_primary() {
    run(Some(Profile::A), false)
}
#[test]
fn hel_03_steep() {
    run(Some(Profile::B), false)
}
#[test]
fn watch_00_original_loop() {
    run(None, true)
}
#[test]
fn watch_01_flat() {
    run(Some(Profile::Flat), true)
}
#[test]
fn watch_02_primary() {
    run(Some(Profile::A), true)
}
#[test]
fn watch_03_steep() {
    run(Some(Profile::B), true)
}
