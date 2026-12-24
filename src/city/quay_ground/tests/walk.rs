//! The steered walk from wharf 05 through the gap between its sheds and the
//! River gate to node 29, then back out to wharf 06. The game's own walk makes
//! every step, the tables hold only wishes. All expected values come from a
//! separate calculation and never from a previous run of this test.
use super::coverage::{cover, distance, expected};
use super::shore::shore;
use super::*;
use crate::city::terrain_trial::barrier;
use crate::controller::{CollisionWorld, Game, Met, Step};
use crate::ground::Ground;
use bevy::math::{Vec2, Vec3};

/// Fixed steps, forward key and the yaw in degrees at the end of the row.
type Row = (usize, i8, f64);
/// Step, place, position and the floor under the foot in the terraced city and
/// the level one.
type Mark = (usize, &'static str, Xz, [f64; 2]);

/// The body against the outer face of the closed River barrier.
const GATE_X: f64 = -354.37197876;

const THROUGH_ROWS: [Row; 24] = [
    (60, 0, 0.),
    (277, 1, 0.),
    (120, 0, -89.9951),
    (502, 1, -89.9951),
    (120, 0, -116.7469),
    (321, 1, -116.7469),
    (120, 0, -90.0234),
    (182, 1, -90.0234),
    (120, 0, -93.2746),
    (254, 1, -93.2746),
    (260, 0, -93.2746),
    (180, 0, -273.2695),
    (254, 1, -273.2695),
    (120, 0, -270.0114),
    (182, 1, -270.0114),
    (120, 0, -296.7508),
    (321, 1, -296.7508),
    (120, 0, -270.0127),
    (246, 1, -270.0127),
    (120, 0, -269.9998),
    (248, 1, -269.9998),
    (120, 0, -359.9903),
    (277, 1, -359.9903),
    (260, 0, -359.9903),
];
const THROUGH_MARKS: [Mark; 12] = [
    (60, "05", [-419.600006, -85.5], [0.355, 0.355]),
    (457, "T", [-419.600006, -104.49688], [0.355, 0.355]),
    (1079, "sheds", [-385.596008, -104.500862], [0.432587, 0.]),
    (1520, "seam366", [-366.009796, -94.630226], [0.799961, 0.]),
    (1822, "28", [-353.343567, -94.624474], [0.799961, 0.]),
    (2336, "29", [-335.907806, -93.627174], [0.80818, 0.]),
    (2890, "28", [-353.343414, -94.62249], [0.799961, 0.]),
    (3192, "seam366", [-366.009644, -94.62532], [0.799961, 0.]),
    (3633, "sheds", [-385.595795, -104.496178], [0.432584, 0.]),
    (3999, "seam402", [-402.529602, -104.500069], [0.355, 0.355]),
    (4367, "T", [-419.596771, -104.500069], [0.355, 0.355]),
    (4904, "06", [-419.597382, -123.497147], [0.355, 0.355]),
];
const TURNED_ROWS: [Row; 18] = [
    (60, 0, 0.),
    (277, 1, 0.),
    (120, 0, -89.9951),
    (502, 1, -89.9951),
    (120, 0, -116.7469),
    (321, 1, -116.7469),
    (120, 0, -90.0234),
    (220, 1, -90.0234),
    (260, 0, -90.0234),
    (180, 0, -270.0103),
    (166, 1, -270.0103),
    (120, 0, -296.7054),
    (322, 1, -296.7054),
    (120, 0, -269.981),
    (502, 1, -269.981),
    (120, 0, -360.0934),
    (277, 1, -360.0934),
    (260, 0, -360.0934),
];
const TURNED_MARKS: [Mark; 9] = [
    (60, "05", [-419.600006, -85.5], [0.355, 0.355]),
    (457, "T", [-419.600006, -104.49688], [0.355, 0.355]),
    (1079, "sheds", [-385.596008, -104.500862], [0.432587, 0.]),
    (1520, "seam366", [-366.009796, -94.630226], [0.799961, 0.]),
    (2000, "gate", [-354.371979, -94.62291], [0.799961, 0.]),
    (2466, "seam366", [-365.971191, -94.625435], [0.799961, 0.]),
    (2908, "sheds", [-385.626831, -104.511169], [0.431938, 0.]),
    (3530, "T", [-419.630951, -104.499626], [0.355, 0.355]),
    (4067, "06", [-419.59729, -123.496704], [0.355, 0.355]),
];

/// The wharves and River Gate, and nothing else of the city.
pub(super) struct Rig {
    surface: &'static StreetSurface,
    boxes: Vec<(String, [Vec3; 2])>,
    prisms: Vec<(String, Vec<[f32; 2]>, [f32; 2])>,
    gate: wall::Barrier,
}

/// A step on the ground.
#[derive(Debug)]
struct Sample<'a> {
    tick: usize,
    previous: Vec3,
    at: Vec3,
    support: SupportId,
    /// The name of what was in the way.
    met: Option<&'a str>,
}

impl Sample<'_> {
    fn floor(&self) -> f64 {
        f64::from(self.at.y) - HEIGHT / 2.
    }
}

impl Rig {
    pub fn new(s: &Scene, surface: &'static StreetSurface) -> Self {
        let mut rig = Self {
            surface,
            boxes: Vec::new(),
            prisms: Vec::new(),
            gate: s.gate,
        };
        let block = |min: Xz, max: Xz, [low, high]: [f32; 2]| {
            let [[x0, z0], [x1, z1]] = [min, max].map(|p| p.map(|v| v as f32));
            [Vec3::new(x0, low, z0), Vec3::new(x1, high, z1)]
        };
        for m in &s.quay.solids {
            let (name, y) = (format!("{:?}", m.part), [m.bottom_y, m.top_y]);
            match &m.footprint {
                Footprint::Box(r) => rig.boxes.push((name, block(r.min, r.max, y))),
                Footprint::Prism(points) => rig.prisms.push((name, points.clone(), y)),
            }
        }
        for m in &s.stones {
            let name = m.name.to_owned();
            if m.name == STORE {
                let [min, _, max, _] = m.outline;
                rig.boxes.push((name, block(min, max, m.y)));
            } else {
                let outline = m.outline.map(|p| p.map(|v| v as f32));
                rig.prisms.push((name, outline.to_vec(), m.y));
            }
        }
        rig
    }

    /// A body at rest on a named support, with the gate open or shut.
    pub fn game(&self, support: SupportId, start: Xz, shut: bool) -> (Game, Step) {
        let mut world = CollisionWorld::default();
        for &(_, [lo, hi]) in &self.boxes {
            world.add_box(lo, hi);
        }
        for (_, outline, [bottom, top]) in &self.prisms {
            world.add_convex_prism(outline, *bottom, *top);
        }
        assert_eq!(world.len(), self.boxes.len() + self.prisms.len());
        let surface = self.surface;
        // The river has its bed for land.
        let land = Ground::on(move |p: Vec2| {
            let at = p.to_array().map(f64::from);
            let hit = surface.point_on(LAND, at);
            let hit = hit.or_else(|| surface.point_on(BED, at));
            hit.map_or(0., |hit| hit.world_y as f32)
        });
        let mut game = Game::on(surface, land, world, Some(barrier(shut, self.gate)));
        let feet = surface.point_on(support, start).unwrap().world_y;
        let [x, y, z] = [start[0], feet, start[1]].map(|v| v as f32);
        let first = game.stand(Vec3::new(x, y, z));
        (game, first)
    }

    fn name(&self, met: Met) -> &str {
        match met {
            Met::Box(i) => &self.boxes[i].0,
            Met::Prism(i) => &self.prisms[i].0,
            Met::Barrier(_) => "River barrier",
            Met::Edge => "closed edge",
            Met::Street => "the street",
        }
    }

    /// The body stays on the ground, and it gets from the wood to the land and back over
    /// their own links alone. Stops early when the visitor returns false.
    fn walk(
        &self,
        (support, start): (SupportId, Xz),
        shut: bool,
        rows: &[Row],
        mut visit: impl FnMut(&Sample) -> bool,
    ) {
        let k = keys(PAIR);
        let (mut game, first) = self.game(support, start, shut);
        assert_eq!(first.on.map(|(support, _)| support), Some(support));
        let (mut tick, mut previous, mut from) = (0, first.at, rows[0].2);
        for &(steps, forward, to) in rows {
            assert!((to - from).abs() <= 1.2 * steps as f64);
            for i in 1..=steps {
                let yaw = from + (to - from) * (i as f64 / steps as f64);
                let now = game.walk(f32::from(forward), yaw.to_radians() as f32, false);
                tick += 1;
                let Some((support, via)) = now.on else {
                    panic!("{tick}: in the air, {now:?}");
                };
                assert!([k.wood, k.land].contains(&support), "{tick}: {now:?}");
                let link = if support == k.land {
                    k.ashore
                } else {
                    k.aboard
                };
                assert!(via.is_none_or(|via| via == link), "{tick}: {now:?}");
                let middle = |id| self.surface.point_on(id, plan_xz(now.at)).is_some();
                assert!(middle(k.wood) || middle(k.land), "{tick}: {now:?}");
                let sample = Sample {
                    tick,
                    previous,
                    at: now.at,
                    support,
                    met: now.met.map(|met| self.name(met)),
                };
                if !visit(&sample) {
                    return;
                }
                previous = now.at;
            }
            from = to;
        }
    }
}

fn plan_xz(v: Vec3) -> Xz {
    [f64::from(v.x), f64::from(v.z)]
}

/// Whole foot on delivered ground during the step, and the body exactly on
/// the highest point under it afterwards. Measured without the solver.
fn borne(surface: &StreetSurface, sample: &Sample) {
    let supports = [keys(PAIR).wood, LAND];
    let [a, b] = [sample.previous, sample.at].map(plan_xz);
    let swept = cover(surface, &supports, a, b, R);
    let want = expected(a, b, R);
    let tick = sample.tick;
    assert!(
        (swept.area - want).abs() < 1e-8,
        "{tick}: {swept:?}, expected {want}"
    );
    let foot = cover(surface, &supports, b, b, R);
    assert!(
        (foot.hi - sample.floor()).abs() < 5e-5,
        "{tick}: {foot:?} under {sample:?}"
    );
}

/// One whole table. Returns every obstructed step.
///
/// The body leaves the wood when its last edge does, at X -402.148. On the
/// way back it is aboard from the first touch at that same X: the lid of the
/// slab lies 3e-8 above its own triangles, and the highest bearing wins.
fn steer(
    model: usize,
    closed: bool,
    rows: &[Row],
    marks: &[Mark],
    crossings: [usize; 2],
) -> Vec<(usize, String, Xz)> {
    let s = shore(MODELS[model]);
    let rig = Rig::new(s, &s.surface);
    let wood = keys(PAIR).wood;
    let name = format!(
        "{:?}-{}",
        MODELS[model],
        if closed { "shut" } else { "open" }
    );
    let mut on = wood;
    let mut changes = Vec::new();
    let mut hits = Vec::new();
    let mut length = 0.;
    let mut marks = marks.iter();
    let mut next = marks.next();
    let mut last = 0;
    rig.walk((wood, [DECK_X, deck_z(5)]), closed, rows, |sample| {
        borne(&s.surface, sample);
        let tick = sample.tick;
        let at = plan_xz(sample.at);
        length += distance(plan_xz(sample.previous), at);
        if sample.support != on {
            on = sample.support;
            changes.push((tick, on));
        }
        if let Some(name) = sample.met {
            hits.push((tick, name.to_owned(), at));
        }
        if let Some(&(when, place, want, floors)) = next
            && when == tick
        {
            let off = distance(at, want);
            let floor = sample.floor();
            eprintln!("M4A_QUAY {name} {tick} {place} at={at:?} off={off:.6} floor={floor}");
            assert!(off < 0.001, "{name} {place}: {at:?}, expected {want:?}");
            assert!(
                (floor - floors[model]).abs() < 5e-5,
                "{name} {place} {floor}"
            );
            next = marks.next();
        }
        last = tick;
        true
    });
    assert!(next.is_none());
    eprintln!(
        "M4A_QUAY {name} steps={last} length={length:.4} changes={changes:?} hits={}",
        hits.len()
    );
    assert_eq!(changes, [(crossings[0], LAND), (crossings[1], wood)]);
    hits
}

#[test]
fn steered_from_05_to_29_and_back_to_06_without_a_touch() {
    for model in 0..MODELS.len() {
        let hits = steer(model, false, &THROUGH_ROWS, &THROUGH_MARKS, [725, 3892]);
        assert!(hits.is_empty(), "{:?} {hits:?}", MODELS[model]);
    }
}

#[test]
fn steered_into_the_closed_gate_and_back_to_06() {
    for model in 0..MODELS.len() {
        let hits = steer(model, true, &TURNED_ROWS, &TURNED_MARKS, [725, 3162]);
        // Held against the leaves for as long as the key is down.
        assert_eq!(
            hits.iter().map(|h| h.0).collect::<Vec<_>>(),
            (1701..=1740).collect::<Vec<_>>()
        );
        for (tick, name, [x, _]) in hits {
            assert_eq!(name, "River barrier", "{tick}");
            assert!((x - GATE_X).abs() < 1e-4, "{tick}: {x}");
        }
    }
}

/// The same table on a mesh whose link back to the wood is missing. The
/// shared edge alone is no way aboard.
#[test]
fn without_the_return_link_the_walk_ends_at_the_bank() {
    let s = shore(Model::City);
    let gate = Gate::new(Model::City);
    let bare = ground(&s.plan, &gate, s.bed.as_ref(), Model::City, Edit::NoReturn).unwrap();
    let rig = Rig::new(s, Box::leak(Box::new(bare)));
    let wood = keys(PAIR).wood;
    let edge = BANK_X + R;
    let mut first = None;
    let mut ashore = false;
    // Up to the end of the last row towards the wharf.
    let rows = &THROUGH_ROWS[..21];
    let mut end = [0.; 2];
    rig.walk((wood, [DECK_X, deck_z(5)]), false, rows, |sample| {
        ashore |= sample.support == LAND;
        assert!(!ashore || sample.support == LAND, "{sample:?}");
        end = plan_xz(sample.at);
        if let Some(name) = sample.met {
            assert_eq!(name, "closed edge", "{sample:?}");
            first.get_or_insert(sample.tick);
        }
        true
    });
    assert_eq!(first, Some(3892));
    assert!((end[0] - edge).abs() < 1e-4, "{end:?}, expected x {edge}");
}

/// Why the route has corners. Straight from node 28 to either deck the
/// landward wall of its shed stops the body.
#[test]
fn a_straight_line_from_28_ends_at_the_shed() {
    let s = shore(Model::City);
    let rig = Rig::new(s, &s.surface);
    let start = nav().node_xz(28);
    for (n, axis, wall, other) in [(5, 0, -385.248, -90.233288), (6, 1, -109.648, -387.83035)] {
        let [dx, dz] = [DECK_X - start[0], deck_z(n) - start[1]];
        let yaw = (-dx).atan2(-dz).to_degrees();
        let mut met = None;
        rig.walk(
            (LAND, start),
            false,
            &[(60, 0, yaw), (650, 1, yaw)],
            |sample| {
                if let Some(name) = sample.met {
                    met = Some((name.to_owned(), plan_xz(sample.at)));
                }
                met.is_none()
            },
        );
        let (name, at) = met.unwrap();
        assert_eq!(name, format!("Shed({n})"));
        // The remainder of that step slides along the wall.
        assert!(
            (at[axis] - wall).abs() < 1e-4 && (at[1 - axis] - other).abs() < 0.067,
            "{name}: {at:?}"
        );
    }
}

/// Straight from the middle of a deck towards node 28. The boards carry the
/// body all the way to the shed and along its wall while the key stays down.
#[test]
fn a_straight_line_from_05_or_06_ends_dry_at_the_shed() {
    let to = nav().node_xz(28);
    for model in 0..MODELS.len() {
        let s = shore(MODELS[model]);
        let rig = Rig::new(s, &s.surface);
        let wood = keys(PAIR).wood;
        for (n, first, z) in [(5, 213, -86.837593), (6, 224, -119.291611)] {
            let start = [DECK_X, deck_z(n)];
            let yaw = (start[0] - to[0]).atan2(start[1] - to[1]).to_degrees();
            let mut met = None;
            let rows = [(60, 0, yaw), (first + 30 - 60, 1, yaw)];
            rig.walk((wood, start), false, &rows, |sample| {
                assert_eq!(sample.support, wood, "{sample:?}");
                assert!((sample.floor() - 0.355).abs() < 5e-5, "{sample:?}");
                if let Some(name) = sample.met {
                    assert_eq!(name, format!("Shed({n})"), "{sample:?}");
                    let at = plan_xz(sample.at);
                    assert!((at[0] + 409.951996).abs() < 1e-4, "{at:?}");
                    met.get_or_insert((sample.tick, at[1]));
                } else {
                    assert!(met.is_none(), "{sample:?}");
                    borne(&s.surface, sample);
                }
                true
            });
            let (tick, at) = met.unwrap();
            assert_eq!(tick, first);
            // The remainder of that step slides along the wall.
            assert!((at - z).abs() < 0.067, "{at}");
        }
    }
}
