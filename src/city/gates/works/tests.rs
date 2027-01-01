use super::*;
use crate::city::{
    Building, FacadeOpening, building_verticals,
    coswald::tests::cities,
    door_edges,
    footings::Foot,
    gates::{
        LEAF_HEIGHT, MEETING_GAP, RIVER_BAR_LOCKED_Y, RIVER_BAR_RAISED_Y, RIVER_BAR_X, RIVER_MAX_Z,
        RIVER_MIN_Z, STONE_MAX_Z, STONE_MIN_Z, spawn_gate_mechanisms,
    },
    plan, plan_facade_openings,
};
use std::f32::consts::FRAC_PI_2;

/// What the tests know of a gate.
struct Rules {
    key: &'static str,
    /// Half the passage.
    half: f32,
    /// Whether it has leaves, and how high the spikes on them go.
    shuts: bool,
    spikes: Option<f32>,
    /// How far down its grate comes when it is up.
    grate: Option<f32>,
    /// How high the walls of the passage go straight up, and how high the arch is three metres from its middle.
    arch: [f32; 2],
}

const RULES: [Rules; 4] = [
    Rules {
        key: "river",
        half: (RIVER_MAX_Z - RIVER_MIN_Z) * 0.5,
        shuts: true,
        spikes: None,
        grate: None,
        arch: [3.0, 7.0],
    },
    Rules {
        key: "stone",
        half: (STONE_MAX_Z - STONE_MIN_Z) * 0.5,
        shuts: true,
        spikes: Some(7.76),
        grate: None,
        arch: [3.0, 7.0],
    },
    Rules {
        key: "wool",
        half: 7.0,
        shuts: false,
        spikes: None,
        grate: Some(7.0),
        arch: [5.9, 7.8],
    },
    Rules {
        key: "harne",
        half: 7.0,
        shuts: false,
        spikes: None,
        grate: Some(7.6),
        arch: [3.3, 10.0],
    },
];

/// A way through a wall that the city hangs no door in.
#[derive(Clone, Copy)]
pub(in crate::city) struct Doorway {
    pub(in crate::city) house: &'static str,
    /// The side of the house, where it is along that, and half its width.
    pub(in crate::city) side: usize,
    pub(in crate::city) middle: f32,
    pub(in crate::city) half: f32,
    /// How high its arch springs, and how much that rises.
    pub(in crate::city) high: f32,
    pub(in crate::city) rise: f32,
}

impl Doorway {
    /// The stones of the arch are laid before the wall, that ends behind them.
    fn takes(&self, u: f32, y: f32) -> bool {
        let far = (u - self.middle).abs();
        if y < self.high {
            return far < self.half + 0.02;
        }
        let r = (self.half.powi(2) + self.rise.powi(2)) / (2.0 * self.rise.max(0.001));
        self.rise > 0.0 && Vec2::new(far, y - (self.high + self.rise - r)).length() < r + 0.26
    }
}

/// The wicket of the Stone Gate.
const WICKET: Doorway = Doorway {
    house: "gate_stone_1",
    side: 2,
    middle: 7.25,
    half: 0.56,
    high: 2.12,
    rise: 0.0,
};

fn part(key: &str, what: &str) -> Hall {
    let own = parts(true)
        .into_iter()
        .find(|(site, own, _)| site.key == key && *own == what);
    own.unwrap_or_else(|| panic!("no {key} {what}")).2
}

fn triangles(batch: &Batch) -> impl Iterator<Item = [Vec3; 3]> {
    let mesh = &batch.mesh;
    let faces = mesh.indices.chunks_exact(3);
    faces.map(|face| [0, 1, 2].map(|k| Vec3::from(mesh.positions[face[k] as usize])))
}

fn bounds(batches: &[Batch], which: impl Fn(&str) -> bool) -> [Vec3; 2] {
    let own = batches.iter().filter(|batch| which(batch.name));
    let corners = own.flat_map(|batch| batch.mesh.positions.iter());
    corners.fold([Vec3::INFINITY, Vec3::NEG_INFINITY], |[low, high], &at| {
        [low.min(at.into()), high.max(at.into())]
    })
}

/// Whoever stands at one gate has the others in their plain form.
#[test]
fn a_gate_has_few_faces_and_hardly_any_from_afar() {
    for site in &SITES {
        let [mut near, mut afar] = [0, 0];
        for (_, _, part) in parts(true)
            .into_iter()
            .filter(|(own, _, _)| own.key == site.key)
        {
            assert_eq!(part.solids.len() + part.lamps.len(), 0, "{}", part.house);
            for batch in &part.batches {
                let count = batch.mesh.indices.len() / 3;
                if batch.name.starts_with('~') {
                    afar += count;
                } else {
                    near += count;
                }
            }
        }
        println!("{} near={near} afar={afar}", site.title);
        assert!((8_000..=30_000).contains(&near), "{}: {near}", site.title);
        assert!((300..=2_000).contains(&afar), "{}: {afar}", site.title);
    }
}

/// The mechanism is measured by its old planks (`wall_ground/tests/mechanisms.rs`), so what is seen of it has to
/// be just as large.
#[test]
fn the_leaves_and_the_bar_are_as_large_as_what_the_clock_moves() {
    for rules in RULES.iter().filter(|rules| rules.shuts) {
        for (what, side) in [("south", 1.0), ("north", -1.0)] {
            let name = format!("{} {what}", rules.key);
            let leaf = part(rules.key, what);
            for afar in [false, true] {
                let [low, high] = bounds(&leaf.batches, |name| {
                    let own = !name.ends_with("iron") && !name.ends_with("lath");
                    name.starts_with('~') == afar && own
                });
                let [from, to] = if side > 0.0 {
                    [low.z, high.z]
                } else {
                    [-high.z, -low.z]
                };
                assert!(from.abs() < 0.02, "{name} begins at {from}");
                let long = rules.half - MEETING_GAP * 0.5;
                assert!((to - long).abs() < 0.02, "{name} is {to} long");
                assert!(low.y >= 0.0 && low.y < 0.15, "{name} hangs at {}", low.y);
                assert!((high.y - LEAF_HEIGHT).abs() < 0.03, "{name}: {}", high.y);
                // The planks were 23 cm to each side, and the irons behind them went out to 44.
                assert!(low.x > -0.24 && low.x < -0.15, "{name}: {}", low.x);
                assert!(high.x < 0.443 && high.x > 0.15, "{name}: {}", high.x);
            }
            let [low, high] = bounds(&leaf.batches, |name| name == "iron");
            assert!(low.x > -0.27 && low.y >= 0.0, "{name}: {low}");
            let top = rules.spikes.unwrap_or(LEAF_HEIGHT);
            assert!(high.y < top, "{name}: {}", high.y);
        }
    }
    let bar = part("river", "bar");
    let half = RULES[0].half + 0.9;
    for wood in ["oak", "~oak"] {
        let [low, high] = bounds(&bar.batches, |name| name == wood);
        let half = Vec3::new(0.31, 0.24, half);
        assert!((high - half).abs().max_element() < 0.02, "{wood}: {high}");
        assert!((low + half).abs().max_element() < 0.02, "{wood}: {low}");
    }
    // Its chains go up into the vault also when it is down.
    let [low, high] = bounds(&bar.batches, |name| name == "iron");
    assert!(low.y > -0.3 && low.x.min(-high.x) > -0.35, "{low} {high}");
    let [locked, raised] = [RIVER_BAR_LOCKED_Y, RIVER_BAR_RAISED_Y].map(|y| y + high.y);
    // And when it is up they end under the slates, which are 18 m high over it.
    assert!(locked > 10.8 && raised < 17.5, "{locked} {raised}");
}

/// One sees no sky between the leaves when they are shut, and the lath that covers the gap never strikes the other
/// leaf as both of them swing.
#[test]
fn a_lath_covers_the_gap_and_goes_clear_of_the_other_leaf() {
    // How near a point of the one leaf comes to the outside of the other, as far along and as far out as this.
    // They swing alike, so the other is what one would see in a mirror that stands between them.
    let nearest = |half: f32, along: f32, out: f32| {
        let long = half - MEETING_GAP * 0.5;
        let steps = (0..=900).map(|step| FRAC_PI_2 * step as f32 / 900.0);
        let apart = steps.filter_map(|yaw| {
            let (sin, cos) = yaw.sin_cos();
            let at = Vec2::new(along * sin - out * cos, along * cos + out * sin);
            let seen = Vec2::new(at.x, 2.0 * half - at.y);
            let there = seen.x * sin + seen.y * cos;
            (there < long).then_some(-(seen.x * cos - seen.y * sin) - 0.23)
        });
        apart.fold(f32::MAX, f32::min)
    };
    for rules in RULES.iter().filter(|rules| rules.shuts) {
        let long = rules.half - MEETING_GAP * 0.5;
        let named = |what: &str, name: &str| {
            let leaf = part(rules.key, what);
            leaf.batches.iter().any(|batch| batch.name == name)
        };
        for name in ["lath", "~lath"] {
            assert!(!named("south", name) && named("north", name), "{name}");
            let [low, high] = bounds(&part(rules.key, "north").batches, |own| own == name);
            // This one goes the other way along the wall.
            let [from, to] = [-high.z, -low.z];
            assert!(
                from < long - 0.04 && to > long + MEETING_GAP + 0.04,
                "{from} {to}"
            );
            assert!(low.y < 0.15 && high.y > LEAF_HEIGHT - 0.03, "{low} {high}");
            assert!(low.x > -0.33, "{}: {low}", rules.key);
        }
        // Its inner side is 25 mm out from the wood. If it lay on it, it would strike.
        let edge = long + MEETING_GAP + 0.05;
        assert!(nearest(rules.half, edge, 0.255) > 0.005, "{}", rules.key);
        assert!(nearest(rules.half, edge, 0.23) < 0.0, "{}", rules.key);
    }
}

/// Whether any of these faces comes into a box. It is asked of points a hand apart.
fn meets(faces: &[[Vec3; 3]], within: impl Fn(Vec3) -> bool) -> Option<Vec3> {
    faces.iter().find_map(|&[a, b, c]| {
        let long = a.distance(b).max(b.distance(c)).max(c.distance(a));
        let steps = (long / 0.1).ceil().max(1.0) as usize;
        (0..=steps).find_map(|i| {
            (0..=steps - i).find_map(|j| {
                let [u, v] = [i, j].map(|k| k as f32 / steps as f32);
                let at = a + (b - a) * u + (c - a) * v;
                within(at).then_some(at)
            })
        })
    })
}

/// The masonry of a gate that is drawn near by, but for what lies in the ground and what is only in the walls of
/// the towers.
fn in_the_passage(rules: &Rules) -> Vec<[Vec3; 3]> {
    let stone = part(rules.key, "stone");
    let near = stone.batches.iter();
    let near = near.filter(|batch| !batch.name.starts_with('~'));
    near.flat_map(triangles)
        .filter(|face| {
            let [low, high] = [f32::min, f32::max].map(|end| {
                let far = face.iter().map(|at| at.z);
                far.reduce(end).unwrap()
            });
            let half = rules.half - 0.02;
            face.iter().any(|at| at.y > 0.05) && low < half && high > -half
        })
        .collect()
}

/// Where something first strikes on the leaves as they swing: what is this high up, this far out of their
/// middle, and at least so far from the walls. When they stand open they are half in the wall of the towers, as
/// ever.
fn struck(
    faces: &[[Vec3; 3]],
    half: f32,
    [low, high]: [f32; 2],
    [from, to]: [f32; 2],
    aside: f32,
) -> Option<(usize, Vec3)> {
    (0..=24).find_map(|step| {
        let yaw = FRAC_PI_2 * step as f32 / 24.0;
        let own = [1.0, -1.0].map(|side| (side, Quat::from_rotation_y(-side * yaw)));
        meets(faces, |at| {
            if at.z.abs() > half - aside || !(low..high).contains(&at.y) {
                return false;
            }
            own.iter().any(|&(side, back)| {
                let own = back * (at + Vec3::Z * side * half);
                (0.3..half - MEETING_GAP * 0.5).contains(&(own.z * side))
                    && (from..to).contains(&own.x)
            })
        })
        .map(|at| (step, at))
    })
}

/// The leaves swing free of the arches from one stop to the other, and the bar goes up and down between
/// them.
#[test]
fn nothing_is_in_the_way_of_the_leaves_and_the_bar() {
    for rules in RULES.iter().filter(|rules| rules.shuts) {
        let (key, half) = (rules.key, rules.half);
        let faces = in_the_passage(rules);
        let wood = [-0.24, 0.24];
        let top = LEAF_HEIGHT + 0.2;
        assert_eq!(struck(&faces, half, [0.06, top], wood, 0.3), None, "{key}");
        // Control: leaves two metres higher would meet the arch.
        let higher = [0.06, top + 1.8];
        assert!(struck(&faces, half, higher, wood, 0.3).is_some(), "{key}");
        if let Some(tip) = rules.spikes {
            let out = [-0.17, -0.09];
            let spikes = |tip: f32| struck(&faces, half, [LEAF_HEIGHT, tip], out, 0.0);
            assert_eq!(spikes(tip), None, "{key}");
            // Control: longer ones would meet the stones that the arch comes down on.
            assert!(spikes(tip + 0.4).is_some(), "{key}");
        }
        if key != "river" {
            continue;
        }
        let across = RIVER_BAR_X - part(key, "stone").place.x;
        let bar = |high: f32| {
            meets(&faces, |at| {
                (at.x - across).abs() < 0.32
                    && at.z.abs() < half - 0.02
                    && (RIVER_BAR_LOCKED_Y - 0.25..high).contains(&at.y)
            })
        };
        assert_eq!(bar(RIVER_BAR_RAISED_Y + 0.25), None);
        // Control: half a metre higher it is in the vault.
        assert!(bar(RIVER_BAR_RAISED_Y + 0.75).is_some());
    }
}

/// People walk along the walls and carts go through the middle, and nothing here stops them. So nothing is in
/// their way.
#[test]
fn nobody_walks_into_what_a_gate_has_on_its_walls() {
    for rules in &RULES {
        let faces = in_the_passage(rules);
        let stone = part(rules.key, "stone");
        // From the ground up to a head, and from there to the top of a load.
        for (from, to, out) in [(0.05, 1.81, 0.19), (1.81, 2.55, 0.30)] {
            let far = meets(&faces, |at| {
                (from..to).contains(&at.y) && at.z.abs() < rules.half - out && at.x.abs() < 12.0
            });
            assert_eq!(far, None, "{} {from}", stone.house);
        }
    }
}

/// The flags in the ground are of the stone of the squares, that the rain makes dark. The cut stones stay as light
/// as they are.
#[test]
fn what_lies_in_the_ground_is_of_a_stone_that_gets_wet() {
    let flat = |face: &[Vec3; 3]| {
        let up = (face[1] - face[0]).cross(face[2] - face[0]).normalize();
        up.y > 0.95 && face.iter().all(|at| at.y < 0.05)
    };
    for site in &SITES {
        let stone = part(site.key, "stone");
        for batch in stone.batches.iter().filter(|b| !b.name.starts_with('~')) {
            let floor: Vec<_> = triangles(batch).filter(flat).collect();
            if batch.name == "paving" {
                assert!(floor.len() > 50, "{}: {}", site.title, floor.len());
                // The cobbles of the street that goes in through the gate lie at 0.024.
                let low = floor.iter().flatten().map(|at| at.y).fold(1.0, f32::min);
                assert!(low > 0.025, "{}: a flag under the street", site.title);
            } else {
                assert!(floor.is_empty(), "{}: {}", site.title, batch.name);
            }
        }
    }
}

/// By day the grates of the Wool Gate and the Harne Gate are out of everybody's way, and at night they fill the arch
/// from the ground up to where no man climbs in over them. `grates.rs` moves them, and has their measures again.
#[test]
fn a_grate_goes_up_out_of_the_way_and_comes_down_to_the_ground() {
    for rules in &RULES {
        let faces = in_the_passage(rules);
        let site = grates::SITES.iter().find(|site| site.key == rules.key);
        assert_eq!(site.is_some(), rules.grate.is_some());
        let grate = site.map(|_| part(rules.key, "grate"));
        let bars: Vec<_> = grate.iter().flat_map(|grate| &grate.batches).collect();
        // The masonry, and the bars where they hang by day.
        let up = |at: Vec3| at + Vec3::Y * site.map_or(0.0, |site| site.lift_m);
        let bars = bars.iter().filter(|batch| !batch.name.starts_with('~'));
        let bars = bars
            .flat_map(|batch| triangles(batch))
            .map(|face| face.map(up));
        let faces: Vec<_> = faces.into_iter().chain(bars).collect();
        // Nothing but the arch is lower than this in the middle of the passage, over the ground.
        let hangs = |low: f32, high: f32| {
            meets(&faces, |at| {
                at.x.abs() < 3.0 && at.z.abs() < 4.0 && (low..high).contains(&at.y)
            })
        };
        assert_eq!(
            hangs(0.05, rules.grate.unwrap_or(6.0)),
            None,
            "{}",
            rules.key
        );
        let Some(low) = rules.grate else { continue };
        // And the points are right over that.
        assert!(hangs(low, low + 0.5).is_some(), "{}", rules.key);

        let (site, grate) = (site.unwrap(), grate.unwrap());
        for afar in [false, true] {
            let [low, high] = bounds(&grate.batches, |name| name.starts_with('~') == afar);
            let name = format!("{}, afar: {afar}: {low} {high}", rules.key);
            println!("{name}");
            // Down in the hollow of the sill, and as high as what stops a body. From afar it has no beam on top.
            assert!((0.0..0.12).contains(&low.y), "{name}");
            let beam = if afar { 0.45 } else { 0.05 };
            assert!((high.y - low.y - site.high_m).abs() < beam, "{name}");
            // Between its grooves in the walls.
            assert!(
                low.z < -6.6 && high.z > 6.6 && low.z.min(-high.z) > -7.3,
                "{name}"
            );
            // It is no thicker than that either.
            assert!(low.x > -0.17 && high.x < 0.17, "{name}");
        }
        // The stone has a slot for it right over the line where it comes down.
        let turned = Site::of(rules.key).turned();
        let stone = part(rules.key, "stone");
        let line = turned.inverse() * (site.at - stone.place).extend(0.0).xzy();
        assert!(line.z.abs() < 1e-3, "{line}");
        let slot = stone.batches.iter().filter(|batch| batch.name == "dark");
        let slot = slot.flat_map(triangles).flatten();
        let slot = slot.filter(|at| (at.x - line.x).abs() < 0.3 && at.z.abs() < 7.3 && at.y > 0.5);
        assert!(slot.count() > 8, "{}: no slot at {}", rules.key, line.x);
        // Nothing is in its way as it goes up and down: neither the stones that the arch comes down on, nor the bars in
        // the point of the arch.
        let masonry = in_the_passage(rules);
        let [low, high] = bounds(&grate.batches, |name| !name.starts_with('~'));
        let struck = |from: f32, to: f32| {
            meets(&masonry, |at| {
                let along = (low.x + from..high.x + to).contains(&(at.x - line.x));
                let [wall, vault] = rules.arch;
                let wide = at.z.abs() < 6.9 && at.y < wall || at.z.abs() < 3.0 && at.y < vault;
                along && wide && at.y > 0.1
            })
        };
        assert_eq!(struck(0.0, 0.0), None, "{}", rules.key);
        // Control: one that hung a hand further in would meet them.
        assert!(struck(0.2, 0.2).is_some(), "{}", rules.key);

        // The point of a high arch has bars that begin behind the top of a grate that is down.
        for name in ["oak", "~oak"] {
            let bars = stone.batches.iter().filter(|batch| batch.name == name);
            let bars = bars.flat_map(triangles).filter(|face| {
                let within = |at: &Vec3| (at.x - line.x - grates::BEHIND_M).abs() < 0.13;
                // Over them on the wall stands the house of the watch.
                face.iter()
                    .all(|at| within(at) && (7.0..13.9).contains(&at.y))
            });
            let bars: Vec<_> = bars.flatten().collect();
            assert_eq!(bars.is_empty(), site.crest.is_none(), "{name}");
            let Some([from, to]) = site.crest else {
                continue;
            };
            let [low, top] = [f32::min, f32::max].map(|end| bars.iter().map(|at| at.y).reduce(end));
            let (low, top) = (low.unwrap(), top.unwrap());
            println!("{} {name}: bars from {low} to {top}", rules.key);
            assert!((low - from).abs() < 0.03 && low < high.y, "{name}: {low}");
            assert!(top > 12.4 && top < to + 0.15, "{name}: {top}");
        }
        // It hides nobody: one sees through more than half of it.
        let wood = grate
            .batches
            .iter()
            .filter(|batch| !batch.name.starts_with('~'));
        let wood: Vec<_> = wood.flat_map(triangles).collect();
        let seen = (0..2_000).filter(|step| {
            let [i, j] = [step % 50, step / 50].map(|k| k as f32);
            let from = Vec3::new(-2.0, 0.5 + j * 0.141, -5.0 + i * 0.203);
            let ray = |face: &[Vec3; 3]| {
                let plan = face.map(|at| Vec2::new(at.z, at.y));
                covered(&[plan], Vec2::new(from.z, from.y))
            };
            !wood.iter().any(ray)
        });
        let seen = seen.count();
        println!("{}: one sees through {} percent", rules.key, seen / 20);
        assert!(seen > 1_000, "{}: {seen}", rules.key);
    }
}

/// In the plain form each side of a gate is whole from its arch up to the walk. The wall once began over the band of the
/// arch, and one saw the sky between them.
#[test]
fn one_sees_no_sky_over_an_arch_from_afar() {
    for rules in &RULES {
        let stone = part(rules.key, "stone");
        let far = |name: &str| name.starts_with('~') && name != "~oak";
        let faces = stone.batches.iter().filter(|batch| far(batch.name));
        let faces: Vec<_> = faces.flat_map(triangles).collect();
        for side in [-3.5, 3.5] {
            let own = faces
                .iter()
                .filter(|face| face.iter().all(|at| (at.x - side).abs() < 0.75));
            let own: Vec<_> = own
                .map(|face| face.map(|at| Vec2::new(at.z, at.y)))
                .collect();
            let half = rules.half - 0.3;
            let columns = (0..=(half * 10.0) as usize).map(|k| k as f32 * 0.2 - half);
            for z in columns.filter(|z| *z < half) {
                // From the string course down to where the arch is open there is no gap.
                let walk = match rules.key {
                    "wool" => 9.5,
                    "harne" => 13.9,
                    _ => 11.9,
                };
                let row = (0..110).map(|k| walk - 0.1 * k as f32).filter(|y| *y > 3.0);
                let row: Vec<_> = row.map(|y| covered(&own, Vec2::new(z, y))).collect();
                let open = row.iter().position(|there| !there).unwrap_or(row.len());
                assert!(open > 0, "{}: no wall at {z}", rules.key);
                let again = row[open..].iter().position(|there| *there);
                assert_eq!(again, None, "{}, side {side}: a gap at {z}", rules.key);
            }
        }
    }
}

/// The smoke of the watch comes out of the stack that is drawn, in both cities.
#[test]
fn the_smoke_comes_out_of_the_hut_on_the_wall() {
    let cities = cities();
    for (city, view, _) in &cities {
        let anchors = chimneys(view.as_ref());
        assert_eq!(anchors.len(), 1, "{city:?}");
        let stone = part("harne", "stone");
        let site = SITES.iter().find(|site| site.key == "harne").unwrap();
        let foot = view
            .as_ref()
            .map_or(0.0, |view| view.town_lift(&site.tower()));
        let middle = Vec3::new(stone.place.x, foot, stone.place.y);
        let top = site.turned().inverse() * (anchors[0].top - middle);
        // Between the four sides of the stack, and as high as the highest of its stones.
        let near = stone.batches.iter().filter(|batch| batch.name == "cut");
        let corners = near.flat_map(triangles).flatten();
        let stack: Vec<Vec3> = corners.filter(|at| at.distance(top) < 0.8).collect();
        for way in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            let beside = stack.iter().any(|at| (*at - top).dot(way) > 0.25);
            assert!(beside, "{city:?}: no stone at {way} of {top}");
        }
        let high = stack.iter().map(|at| at.y).fold(f32::MIN, f32::max);
        assert!((high - top.y).abs() < 0.05, "{city:?}: {high} {top}");
        assert_eq!(anchors[0].seed % 4, 0);
    }
}

/// Whether one of these faces of a wall covers this point of it.
fn covered(faces: &[[Vec2; 3]], at: Vec2) -> bool {
    faces.iter().any(|face| {
        let [a, b, c] = face.map(|corner| corner - at);
        let [u, v, w] = [a.perp_dot(b), b.perp_dot(c), c.perp_dot(a)];
        (u >= 0.0 && v >= 0.0 && w >= 0.0) || (u <= 0.0 && v <= 0.0 && w <= 0.0)
    })
}

/// The windows and the doors of a house as the city hangs them.
fn openings(house: &Building, view: Option<&View>) -> Vec<Vec<FacadeOpening>> {
    let (base, eave) = building_verticals(house);
    let door = door_edges().get(&house.id).copied();
    let mut openings = plan_facade_openings(house, door, base, eave);
    let ground = |at: Vec2| view.map_or(0.0, |view| view.ground(at));
    let lift = view.map_or(0.0, |view| view.town_lift(&house.id));
    let landing = view.and_then(|view| view.town_landing(&house.id));
    Foot::new(house, lift, &ground).fit(&mut openings, landing, |_| 0.0);
    openings
}

/// Whether the walls of this house of the plan have a hole where the city hangs a window or a door, and are whole
/// everywhere else. They are as they stand in the plan, over the floor of the house. This many are open.
pub(in crate::city) fn pierced(
    walls: &[[Vec3; 3]],
    tower: &Building,
    view: Option<&View>,
    name: &str,
    ways: &[Doorway],
) -> usize {
    let mut seen = 0;
    let ring: Vec<Vec2> = tower.polygon.iter().map(|&at| Vec2::from(at)).collect();
    let inside = ring.iter().sum::<Vec2>() / ring.len() as f32;
    for (edge, row) in openings(tower, view).iter().enumerate() {
        let [a, b] = [ring[edge], ring[(edge + 1) % ring.len()]];
        let (along, long) = (b - a).normalize_and_length();
        let out = (a - inside).reject_from_normalized(along).normalize();
        // Those in the plane of this side, as they lie along it and up.
        let own = walls
            .iter()
            .filter(|face| face.iter().all(|at| (at.xz() - a).dot(out).abs() < 0.015));
        let own: Vec<_> = own
            .map(|face| face.map(|at| Vec2::new((at.xz() - a).dot(along), at.y)))
            .collect();
        let at = |u: f32, y: f32| covered(&own, Vec2::new(u, y));
        let name = format!("{name}, {} side {edge}", tower.id);
        for hole in row {
            let [u, y] = [hole.along, hole.center_y];
            let [w, h] = [hole.width, hole.height].map(|size| size * 0.5 - 0.03);
            for (x, up) in [(0.0, 0.0), (w, h), (-w, h), (w, -h), (-w, -h)] {
                assert!(
                    !at(u + x, y + up),
                    "{name}: stone in the window at {u}, {y}"
                );
            }
            seen += 1;
        }
        let ways = ways.iter();
        let ways: Vec<_> = ways
            .filter(|way| tower.id == way.house && edge == way.side)
            .collect();
        for way in &ways {
            let crown = (way.high + way.rise - 0.06) / way.high;
            for (u, y) in [
                (0.0, crown),
                (0.9, 0.1),
                (-0.9, 0.1),
                (0.9, 0.95),
                (-0.9, 0.95),
            ] {
                let [u, y] = [way.middle + u * way.half, y * way.high];
                assert!(!at(u, y), "{name}: the way at {u}, {y} is walled up");
            }
        }
        // The slits at the top are the only other holes.
        for i in 1..(long * 2.0) as usize {
            for j in 1..30 {
                let [u, y] = [i, j].map(|k| k as f32 * 0.5 - 0.13);
                let open = row.iter().any(|hole| {
                    (hole.along - u).abs() < hole.width * 0.5 + 0.02
                        && (hole.center_y - y).abs() < hole.height * 0.5 + 0.02
                });
                let open = open || ways.iter().any(|way| way.takes(u, y));
                assert!(open || at(u, y), "{name}: no wall at {u}, {y}");
            }
        }
    }
    seen
}

/// The city hangs its windows and doors in holes that `scripts/gates` left by the same rule, and
/// everywhere else there is stone.
/// The panes hang behind the wall, and one sees them from four hundred metres off, so the plain form has the holes too.
#[test]
fn the_towers_have_a_hole_for_every_window_and_no_other() {
    let plan = plan::load();
    let cities = cities();
    for (site, afar) in SITES.iter().flat_map(|site| [(site, false), (site, true)]) {
        let stone = part(site.key, "stone");
        let middle = Vec3::new(stone.place.x, 0.0, stone.place.y);
        // As they stand in the plan. An old wall has boulders in it.
        let walls = stone.batches.iter();
        let walls = walls.filter(|batch| match batch.name.strip_prefix('~') {
            Some(name) => afar && matches!(name, "wall" | "stone"),
            None => !afar && matches!(batch.name, "wall" | "stone"),
        });
        let walls: Vec<_> = walls
            .flat_map(triangles)
            .map(|face| face.map(|at| site.turned() * at + middle))
            .collect();
        let whose = format!("gate_{}_", site.key);
        for (city, view, _) in &cities {
            let towers = plan.buildings.iter();
            let towers = towers.filter(|house| house.id.starts_with(&whose));
            let mut seen = 0;
            for tower in towers {
                assert!(carves(&tower.id));
                let name = format!("{city:?}, afar: {afar}");
                // From afar nobody sees that it is open.
                let ways = [WICKET];
                seen += pierced(
                    &walls,
                    tower,
                    view.as_ref(),
                    &name,
                    if afar { &[] } else { &ways },
                );
            }
            // One or two doors, and up to sixteen windows on each of eight sides.
            println!("{city:?}: {seen} windows and doors at the {}", site.title);
            assert!((70..=130).contains(&seen), "{}: {seen}", site.title);
        }
    }
}

/// The clock turns the same hinges and lifts the same bar and the grates. Only what hangs on them is other.
#[test]
fn what_is_seen_hangs_on_what_the_clock_moves() {
    let mut app = App::new();
    app.add_systems(Startup, |mut commands: Commands| {
        let (mesh, finish) = (Handle::default(), Handle::default());
        spawn_gate_mechanisms(&mut commands, &mesh, &mesh, &finish, &finish, &finish);
        grates::spawn(&mut commands, None);
        let sites = SITES.iter().filter(|site| site.leaves.is_some());
        let leaves = sites.flat_map(|site| [(site, "south"), (site, "north")]);
        let grates = grates::SITES.iter();
        let grates = grates.map(|site| (Site::of(site.key), "grate"));
        let pieces = leaves.chain([(&SITES[0], "bar")]).chain(grates);
        let pieces: Vec<_> = pieces
            .map(|(site, what)| Piece {
                site,
                what,
                name: site.named(what, "oak", false),
                mesh: Handle::default(),
                material: Handle::default(),
                range: VisibilityRange::abrupt(0.0, NEAR_M),
                shadow: true,
            })
            .collect();
        commands.queue(move |world: &mut World| dress(world, pieces));
    });
    app.update();
    let world = app.world_mut();
    let mut hinges = world.query::<(&GateLeaf, &Transform, &Children)>();
    let mut seen = 0;
    for (leaf, hinge, wood) in hinges.iter(world) {
        let site = SITES.iter().find(|site| site.leaves == Some(leaf.gate));
        let site = site.unwrap();
        let what = if leaf.open_yaw > 0.0 {
            "south"
        } else {
            "north"
        };
        assert_eq!(wood.len(), 1);
        let name = world.get::<Name>(wood[0]).unwrap();
        assert_eq!(name.as_str(), site.named(what, "oak", false));
        // As it is shut it goes from its hinge over the passage, and it opens towards the city.
        let pose = world.get::<Transform>(wood[0]).unwrap().rotation;
        let along = pose
            * if what == "south" {
                Vec3::Z
            } else {
                Vec3::NEG_Z
            };
        let [from, to] = match leaf.gate {
            GateKind::River => [RIVER_MIN_Z, RIVER_MAX_Z],
            GateKind::Stone => [STONE_MIN_Z, STONE_MAX_Z],
        };
        let toe = hinge.translation.z + along.z * (to - from) * 0.5;
        assert!((toe - (from + to) * 0.5).abs() < 1e-3, "{name}: {toe}");
        let open = Quat::from_rotation_y(leaf.open_yaw) * along;
        assert!(open.dot(pose * Vec3::X) > 0.999, "{name} opens {open}");
        seen += 1;
    }
    assert_eq!(seen, 4);
    let mut bars =
        world.query_filtered::<(&Transform, &Children, Has<Mesh3d>), With<RiverGateBar>>();
    let (bar, wood, drawn) = bars.single(world).unwrap();
    assert!(!drawn && wood.len() == 1);
    let own = world.get::<Transform>(wood[0]).unwrap();
    let size = bar.scale * own.scale;
    assert!((size - Vec3::ONE).abs().max_element() < 1e-5, "{size}");
    let mut grates = world.query::<(&Grate, &Transform, &Children)>();
    let mut seen = 0;
    for (grate, pose, wood) in grates.iter(world) {
        assert_eq!(wood.len(), 1);
        let own = world.get::<Transform>(wood[0]).unwrap();
        // Up, so far over the ground from where its form is counted.
        let foot = pose.transform_point(own.translation);
        assert!((foot.y - grate.site.lift_m).abs() < 1e-4, "{foot}");
        assert_eq!(foot.xz(), pose.translation.xz());
        assert_eq!(own.rotation, Site::of(grate.site.key).turned());
        seen += 1;
    }
    assert_eq!(seen, 2);
    let mut sockets = world.query_filtered::<&Visibility, With<RiverSocket>>();
    assert!(sockets.iter(world).all(|seen| *seen == Visibility::Hidden));
}
