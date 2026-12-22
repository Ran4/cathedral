//! The steered walk from wharf 05 through the gap between its sheds and the
//! River gate to node 29, then back out to wharf 06. The controller owns
//! every step, the tables hold only wishes. All expected values come from a
//! separate calculation and never from a previous run of this test.
use super::coverage::{cover, distance, expected};
use super::*;
use crate::city::terrain_trial::barrier;
use crate::controller::terrain_trial::{Reading, Sample, Walker, quay};
use bevy::math::{Vec2, Vec3};
use std::io::Write;

/// Fixed steps, forward key and the yaw in degrees at the end of the row.
type Row = (usize, i8, f64);
/// Step, place, position and the floor under the foot in A, B and Flat.
type Mark = (usize, &'static str, Xz, [f64; 3]);

const PITCH: f32 = -5.;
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
    (60, "05", [-419.600006, -85.5], [0.355, 0.355, 0.355]),
    (457, "T", [-419.600006, -104.49688], [0.355, 0.355, 0.355]),
    (
        1079,
        "sheds",
        [-385.596008, -104.500862],
        [0.387606, 0.387606, 0.],
    ),
    (1520, "seam366", [-366.009796, -94.630226], [0.8, 0.8, 0.]),
    (1822, "28", [-353.343567, -94.624474], [0.8, 0.8, 0.]),
    (
        2336,
        "29",
        [-335.907806, -93.627174],
        [0.805661, 0.809095, 0.],
    ),
    (2890, "28", [-353.343414, -94.62249], [0.8, 0.8, 0.]),
    (3192, "seam366", [-366.009644, -94.62532], [0.8, 0.8, 0.]),
    (
        3633,
        "sheds",
        [-385.595795, -104.496178],
        [0.387609, 0.387609, 0.],
    ),
    (
        3999,
        "seam402",
        [-402.529602, -104.500069],
        [0.355, 0.355, 0.355],
    ),
    (4367, "T", [-419.596771, -104.500069], [0.355, 0.355, 0.355]),
    (
        4904,
        "06",
        [-419.597382, -123.497147],
        [0.355, 0.355, 0.355],
    ),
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
    (60, "05", [-419.600006, -85.5], [0.355, 0.355, 0.355]),
    (457, "T", [-419.600006, -104.49688], [0.355, 0.355, 0.355]),
    (
        1079,
        "sheds",
        [-385.596008, -104.500862],
        [0.387606, 0.387606, 0.],
    ),
    (1520, "seam366", [-366.009796, -94.630226], [0.8, 0.8, 0.]),
    (2000, "gate", [-354.371979, -94.62291], [0.8, 0.8, 0.]),
    (2466, "seam366", [-365.971191, -94.625435], [0.8, 0.8, 0.]),
    (
        2908,
        "sheds",
        [-385.626831, -104.511169],
        [0.387158, 0.387158, 0.],
    ),
    (3530, "T", [-419.630951, -104.499626], [0.355, 0.355, 0.355]),
    (4067, "06", [-419.59729, -123.496704], [0.355, 0.355, 0.355]),
];

pub(super) struct Rig {
    pub ground: quay::Ground,
    names: Vec<String>,
    pub gate: wall::Barrier,
}

impl Rig {
    pub fn new(s: &Scene, model: Model, surface: &'static StreetSurface) -> Self {
        let mut names = Vec::new();
        let mut bodies = Vec::new();
        let mut add = |part: String, outline, square, y, lid| {
            bodies.push(quay::Body {
                id: names.len() as u32,
                outline,
                square,
                y,
                lid,
            });
            names.push(part);
        };
        for m in &s.quay.solids {
            add(
                format!("{:?}", m.part),
                m.footprint.outline().collect(),
                matches!(m.footprint, Footprint::Box(_)),
                [m.bottom_y, m.top_y],
                match m.lid {
                    Lid::Timber { support, .. } | Lid::Bank(support) | Lid::Pier(support) => {
                        Some(support)
                    }
                    Lid::Solid => None,
                },
            );
        }
        let mut old_prisms = Vec::new();
        for m in &s.wall.solids {
            let store = matches!(m.part, wall::Part::Store(_));
            let outline = m.footprint.map(|p| p.map(|v| v as f32)).to_vec();
            if !store {
                old_prisms.push(outline.clone());
            }
            let y = [m.bottom_y, m.top_y];
            add(format!("{:?}", m.part), outline, store, y, None);
        }
        assert_eq!(old_prisms.len(), 2);
        // The flat floor of the old city, its store above the gate and the
        // sheds that the new ones replace.
        let mut old_boxes = vec![
            [
                Vec3::new(crate::city::GROUND_MIN_X, -1.2, crate::city::GROUND_MIN_Z),
                Vec3::new(crate::city::GROUND_MAX_X, 0., crate::city::GROUND_MAX_Z),
            ],
            [Vec3::new(-357., 8.5, -135.5), Vec3::new(-350., 19., -53.5)],
        ];
        let landings = s.plan.landings();
        let decks = landings.iter().flat_map(|l| l.keys.reach.decks());
        old_boxes.extend(decks.map(|&n| {
            let z = deck_z(n) as f32;
            [
                Vec3::new(-409.6, 0., z - 13.5),
                Vec3::new(-385.6, 8.5, z + 13.5),
            ]
        }));
        let gate = names.len() as u32;
        names.push("River barrier".into());
        let k = keys(PAIR);
        Self {
            ground: quay::Ground {
                street: surface,
                keys: quay::Keys {
                    wood: k.wood,
                    land: k.land,
                    ashore: k.ashore,
                    aboard: k.aboard,
                },
                open: landings.iter().map(|l| l.keys.wood).collect(),
                bodies,
                gate,
                old_boxes,
                old_prisms,
            },
            names,
            gate: river_plan(model).gates[0].barrier.unwrap(),
        }
    }

    fn name(&self, id: u32) -> &str {
        if id == quay::SHUT {
            "closed edge"
        } else {
            &self.names[id as usize]
        }
    }

    /// Stops early when the visitor returns false.
    fn walk(
        &self,
        (support, start): (SupportId, Xz),
        closed: bool,
        rows: &[Row],
        mut visit: impl FnMut(&Sample, &Reading) -> bool,
    ) {
        let xz = Vec2::from_array(start.map(|v| v as f32));
        let mut body = Walker::on_quay(&self.ground, support, xz, barrier(closed, self.gate));
        let mut from = rows[0].2;
        for &(steps, forward, to) in rows {
            assert!((to - from).abs() <= 1.2 * steps as f64);
            for i in 1..=steps {
                let yaw = from + (to - from) * (i as f64 / steps as f64);
                let sample = body.step(forward, yaw.to_radians() as f32, PITCH.to_radians());
                if !visit(&sample, &sample.reading.unwrap()) {
                    return;
                }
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
fn borne(surface: &StreetSurface, sample: &Sample, reading: &Reading) {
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
        (foot.hi - f64::from(reading.floor)).abs() < 5e-5
            && (foot.hi + HEIGHT / 2. - f64::from(sample.at.y)).abs() < 5e-5,
        "{tick}: {foot:?} under {sample:?}"
    );
}

/// Optional evidence, never read back. An existing trace is not replaced.
fn trace(name: &str) -> Option<impl Write> {
    let folder = std::env::var_os("CATHEDRAL_QUAY_TRACE")?;
    let path = std::path::Path::new(&folder).join(format!("{name}.tsv"));
    let mut log = std::io::BufWriter::new(std::fs::File::create_new(path).unwrap());
    writeln!(log, "tick\tx\ty\tz\tfloor\tsupport\tvia\thit\ttime\tnx\tnz").unwrap();
    Some(log)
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
    let s = scene(MODELS[model], false);
    let rig = Rig::new(s, MODELS[model], &s.surface);
    let wood = keys(PAIR).wood;
    let name = format!(
        "{:?}-{}",
        MODELS[model],
        if closed { "shut" } else { "open" }
    );
    let mut log = trace(&name);
    let mut on = wood;
    let mut changes = Vec::new();
    let mut hits = Vec::new();
    let mut length = 0.;
    let mut marks = marks.iter();
    let mut next = marks.next();
    let mut last = 0;
    rig.walk((wood, [DECK_X, deck_z(5)]), closed, rows, |sample, r| {
        borne(&s.surface, sample, r);
        let tick = sample.tick;
        let at = plan_xz(sample.at);
        length += distance(plan_xz(sample.previous), at);
        if r.support != on {
            on = r.support;
            changes.push((tick, on));
        }
        if let Some((id, ..)) = r.hit {
            hits.push((tick, rig.name(id).to_owned(), at));
        }
        if let Some(log) = &mut log {
            let v = sample.at;
            write!(log, "{tick}\t{}\t{}\t{}\t{}\t", v.x, v.y, v.z, r.floor).unwrap();
            write!(log, "{}\t{:?}\t", r.support.0, r.via.map(|l| l.0)).unwrap();
            match r.hit {
                Some((id, t, n)) => writeln!(log, "{}\t{t}\t{}\t{}", rig.name(id), n.x, n.z),
                None => writeln!(log, "-\t-\t-\t-"),
            }
            .unwrap();
        }
        if let Some(&(when, place, want, floors)) = next
            && when == tick
        {
            let off = distance(at, want);
            let floor = f64::from(r.floor);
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
    let s = scene(Model::A, false);
    let w = river_plan(Model::A);
    let bare = street(&s.plan, &w, Model::A, Edit::NoReturn).unwrap();
    let rig = Rig::new(s, Model::A, Box::leak(Box::new(bare)));
    let wood = keys(PAIR).wood;
    let edge = BANK_X + R;
    let mut first = None;
    let mut ashore = false;
    // Up to the end of the last row towards the wharf.
    let rows = &THROUGH_ROWS[..21];
    let mut end = [0.; 2];
    rig.walk((wood, [DECK_X, deck_z(5)]), false, rows, |sample, r| {
        ashore |= r.support == LAND;
        assert!(!ashore || r.support == LAND, "{sample:?}");
        end = plan_xz(sample.at);
        if let Some((id, ..)) = r.hit {
            assert_eq!(rig.name(id), "closed edge", "{sample:?}");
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
    let s = scene(Model::A, false);
    let rig = Rig::new(s, Model::A, &s.surface);
    let start = nav().node_xz(28);
    for (n, axis, wall, other) in [(5, 0, -385.248, -90.233288), (6, 1, -109.648, -387.83035)] {
        let [dx, dz] = [DECK_X - start[0], deck_z(n) - start[1]];
        let yaw = (-dx).atan2(-dz).to_degrees();
        let mut met = None;
        rig.walk(
            (LAND, start),
            false,
            &[(60, 0, yaw), (650, 1, yaw)],
            |sample, r| {
                if let Some((id, ..)) = r.hit {
                    met = Some((rig.name(id).to_owned(), plan_xz(sample.at)));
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
        let s = scene(MODELS[model], false);
        let rig = Rig::new(s, MODELS[model], &s.surface);
        let wood = keys(PAIR).wood;
        for (n, first, z) in [(5, 213, -86.837593), (6, 224, -119.291611)] {
            let start = [DECK_X, deck_z(n)];
            let yaw = (start[0] - to[0]).atan2(start[1] - to[1]).to_degrees();
            let mut met = None;
            let rows = [(60, 0, yaw), (first + 30 - 60, 1, yaw)];
            rig.walk((wood, start), false, &rows, |sample, r| {
                assert_eq!(r.support, wood, "{sample:?}");
                assert!((r.floor - 0.355).abs() < 5e-5, "{sample:?}");
                if let Some((id, ..)) = r.hit {
                    assert_eq!(rig.name(id), format!("Shed({n})"), "{sample:?}");
                    let at = plan_xz(sample.at);
                    assert!((at[0] + 409.951996).abs() < 1e-4, "{at:?}");
                    met.get_or_insert((sample.tick, at[1]));
                } else {
                    assert!(met.is_none(), "{sample:?}");
                    borne(&s.surface, sample, r);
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
