//! Lanterns on iron arms under the jetties of the Cut and of the streets in the east: by a tavern, a
//! well, a great gate, and where a street begins or ends. `scripts/tally/lanterns.py` says where, in
//! places that no knee, awning, sign or washing has, and over the heads of all who pass.
//!
//! One more hangs by each of the four maps of the roads (`route_boards.rs`), to read it by.
//!
//! In about every third open stall a small one hangs over the wares, for nothing on these streets is as
//! dark as a stall in the evening.
//!
//! They look like those of Tanners' Slip, and are lit and put out with them: lit with those of the
//! Wickmarket, and put out at the Snuffing. The glass of all of them shines, and only those nearest to
//! the camera throw light on the walls and on the street, as the windows do (`window_candles.rs`). The
//! seven of Tanners' Slip have a light each.
//!
//! `CATHEDRAL_NO_LANTERNS=harne_road,the_cut` leaves out those of the streets with these files, `maps`
//! those by the maps, and `all` every one, to measure what they cost.

use super::{CityMaterials, MeshData, route_boards, terrain_trial::View, wickmarket};
use crate::{controller::PlayerCamera, smart_actors::WorldClockState};
use bevy::{light::NotShadowCaster, math::vec3, prelude::*};
use cathedral_sim::Office;
use std::{collections::BTreeMap, f32::consts::TAU};

/// The street by its file, the house, the cities that it is for (1 the level one, 2 the one that climbs),
/// whether it hangs from an `arm`, in a `stall` or from a `hook` under something that the house has
/// there, where its ring is on the map and over the floor of the house, and the way out from the wall.
const LIST: &str = include_str!("../../assets/places/lanterns.tsv");
/// Leaves out the lanterns of the streets that it names.
const LEVER: &str = "CATHEDRAL_NO_LANTERNS";

/// So many of them throw light at a time.
const LIGHTS: usize = 8;
/// From farther off than this the pool under a lantern is not missed.
const SEEN_M: f32 = 90.0;
/// Over so many metres the light of the last of them comes and goes.
const FADE_M: f32 = 10.0;
/// How strong the light is beside the great lanterns of the Wickmarket, and how far it reaches. No wall
/// holds it back, so it must not go through a house. First of one on an arm, then of one in a stall.
const STRONG: [f32; 2] = [0.85, 0.24];
const REACH_M: [f32; 2] = [7.5, 4.5];
/// Out from the flame and down from it is where the light comes from, or the plaster beside one on an
/// arm and the boards behind one in a stall would be white. First of one on an arm, then in a stall.
const BEFORE_M: [[f32; 2]; 2] = [[0.20, 0.0], [0.34, 0.25]];
/// So many minutes it takes until all are out.
const PUT_OUT_MIN: f64 = 3.0;

/// How far out from the wall the ring is.
const ARM_M: f32 = 0.80;
/// How high it is by a map: the flame is a little over the middle of that, between two rows of windows.
const BY_MAP_M: f32 = 4.2;
/// The lantern of the Wickmarket is so much larger than these, and half of its breadth is this.
const SIZE: f32 = 0.85;
/// One in a stall is so large beside one on an arm. It must not stand out from the frame of the stall.
const SMALL: f32 = 0.42;
const HALF: f32 = 0.17;
/// The heights of its glass under the ring, before it is made smaller, and of its lowest point.
const GLASS: [f32; 2] = [-0.34 - 1.5 * HALF, -0.32];
const LOWEST: f32 = -0.40 - 1.5 * HALF;
const SIDES: usize = 6;
/// Black iron, beside the ironwork of the city.
const IRON: [f32; 3] = [0.75, 0.72, 0.70];

struct Told {
    street: &'static str,
    house: &'static str,
    cities: u8,
    /// Has it an arm of its own?
    arm: bool,
    stall: bool,
    ring: Vec3,
    out: Vec2,
}

fn told() -> impl Iterator<Item = Told> {
    LIST.lines().map(|line| {
        let mut words = line.split('\t');
        let mut word = || words.next().expect("a word in lanterns.tsv");
        let [street, house, cities, kind] = [(); 4].map(|()| word());
        let mut number = || -> f32 { word().parse().expect("a number in lanterns.tsv") };
        Told {
            street,
            house,
            cities: cities.parse().expect("the cities in lanterns.tsv"),
            arm: kind == "arm",
            stall: match kind {
                "arm" | "hook" => false,
                "stall" => true,
                other => panic!("{other} in lanterns.tsv"),
            },
            ring: vec3(number(), number(), number()),
            out: Vec2::new(number(), number()),
        }
    })
}

/// Those by the maps of the roads.
fn by_the_maps() -> impl Iterator<Item = Told> {
    route_boards::beside().map(|(house, wall, out)| {
        let ring = wall + out * ARM_M;
        Told {
            street: "maps",
            house,
            cities: 3,
            arm: true,
            stall: false,
            ring: vec3(ring.x, BY_MAP_M, ring.y),
            out,
        }
    })
}

impl Told {
    fn hangs(&self, trial: Option<&View>) -> bool {
        self.cities & if trial.is_some() { 2 } else { 1 } != 0
    }

    /// How far it is from the ring to the middle of the glass.
    fn drop(&self) -> f32 {
        let size = if self.stall { SIZE * SMALL } else { SIZE };
        -size * 0.5 * (GLASS[0] + GLASS[1])
    }
}

/// Where a light comes from, and whether it is that of a stall.
#[derive(Clone, Copy)]
struct Flame {
    at: Vec3,
    stall: bool,
}

#[derive(Resource)]
struct Hung {
    glass: Handle<StandardMaterial>,
    flames: Vec<Flame>,
}

/// One of the few lights. They go to the lanterns nearest to the camera.
#[derive(Component)]
struct Lent;

/// The light of one lantern alone, and how strong it is.
#[derive(Component)]
struct Own(f32);

/// The light of a lantern that has its own, as `wickmarket::lantern`, but put out at the Snuffing.
pub(super) fn lantern(at: Vec3, reach: f32, strong: f32) -> impl Bundle {
    (
        Own(wickmarket::LANTERN * strong),
        PointLight {
            color: wickmarket::WAXLIGHT,
            intensity: 0.0,
            range: reach,
            radius: 0.1,
            shadow_maps_enabled: false,
            contact_shadows_enabled: false,
            ..default()
        },
        Transform::from_translation(at),
    )
}

/// The glass of all that are put out at the Snuffing. That of the Wickmarket burns until the morning.
/// It is blue at night if it mirrors the sky as much as that does by day.
pub(super) fn glass(
    palette: &mut Assets<StandardMaterial>,
    chandlery: &wickmarket::Stuff,
) -> Handle<StandardMaterial> {
    let glass = palette.get(&chandlery.lit).cloned().unwrap_or_default();
    palette.add(StandardMaterial {
        reflectance: 0.1,
        ..glass
    })
}

pub(super) fn install(app: &mut App) {
    app.add_systems(Update, burn);
}

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    city: &CityMaterials,
    glass: Handle<StandardMaterial>,
    trial: Option<&View>,
) {
    let left_out = std::env::var(LEVER).unwrap_or_default();
    let left_out: Vec<&str> = left_out.split(',').map(str::trim).collect();
    if !left_out.concat().is_empty() {
        info!("[lanterns] {LEVER}: none along {}", left_out.join(", "));
    }
    let [arm, iron, panes] = [arm(), iron(), panes()];
    let mut flames = Vec::new();
    // The iron and the glass of each street.
    let mut streets: BTreeMap<&str, [MeshData; 2]> = BTreeMap::new();
    let all = told().chain(by_the_maps());
    for lantern in all.filter(|lantern| lantern.hangs(trial)) {
        if left_out.contains(&lantern.street) || left_out.contains(&"all") {
            continue;
        }
        let lift = trial.map_or(0.0, |view| view.town_lift(lantern.house));
        let ring = lantern.ring + Vec3::Y * lift;
        let turn = Quat::from_rotation_y(lantern.out.x.atan2(lantern.out.y));
        let mut place = Transform::from_translation(ring).with_rotation(turn);
        let [metal, glass] = streets.entry(lantern.street).or_default();
        metal.set_brush(IRON);
        let mut at = ring - Vec3::Y * lantern.drop();
        if lantern.stall {
            place.scale = Vec3::splat(SMALL);
        } else if lantern.arm {
            lay(metal, &arm, &place);
        }
        if lantern.stall || lantern.arm {
            let [before, below] = BEFORE_M[usize::from(lantern.stall)];
            at += vec3(lantern.out.x * before, -below, lantern.out.y * before);
        }
        lay(metal, &iron, &place);
        lay(glass, &panes, &place);
        flames.push(Flame {
            at,
            stall: lantern.stall,
        });
    }
    for (street, [metal, panes]) in streets {
        for (what, mesh, material) in [("iron", metal, &city.iron), ("glass", panes, &glass)] {
            commands.spawn((
                Name::new(format!("Lanterns on {street}: {what}")),
                Mesh3d(meshes.add(mesh.into_mesh())),
                MeshMaterial3d(material.clone()),
                Transform::default(),
                NotShadowCaster,
            ));
        }
    }
    for _ in 0..LIGHTS.min(flames.len()) {
        commands.spawn((
            Name::new("Light of a hung lantern"),
            Lent,
            PointLight {
                color: wickmarket::WAXLIGHT,
                intensity: 0.0,
                range: REACH_M[0],
                radius: 0.1,
                shadow_maps_enabled: false,
                contact_shadows_enabled: false,
                ..default()
            },
            Transform::default(),
            Visibility::Hidden,
        ));
    }
    commands.insert_resource(Hung { glass, flames });
}

/// How high the flames are. They are lit with those of the Wickmarket, and put out at the Snuffing.
fn flame(clock: Option<&WorldClockState>) -> f32 {
    let Some(clock) = clock.filter(|clock| clock.present) else {
        return 0.0;
    };
    // The night after the bell is the next day by the clock.
    if clock.fraction < 0.5 {
        return 0.0;
    }
    let since_min = (clock.fraction - Office::Snuffing.start_fraction()) * 24.0 * 60.0;
    let left = (1.0 - since_min / PUT_OUT_MIN).clamp(0.0, 1.0) as f32;
    // In steps, as those are.
    (wickmarket::flame(Some(clock)) * left * 32.0).round() / 32.0
}

fn burn(
    clock: Option<Res<WorldClockState>>,
    hung: Option<Res<Hung>>,
    palette: Option<ResMut<Assets<StandardMaterial>>>,
    camera: Query<&GlobalTransform, With<PlayerCamera>>,
    mut lights: Query<(&mut PointLight, &mut Transform, &mut Visibility), With<Lent>>,
    mut own: Query<(&Own, &mut PointLight), Without<Lent>>,
    mut last: Local<Option<f32>>,
) {
    let (Some(hung), Some(mut palette)) = (hung, palette) else {
        return;
    };
    let flame = flame(clock.as_deref());
    if *last != Some(flame) {
        if let Some(mut glass) = palette.get_mut(&hung.glass) {
            glass.emissive = wickmarket::GLOW * flame;
        }
        for (&Own(strong), mut light) in &mut own {
            light.intensity = strong * flame;
        }
        *last = Some(flame);
    } else if flame == 0.0 {
        // By day and by night there is nothing to do.
        return;
    }
    let mut near: Vec<(f32, Flame)> = Vec::new();
    if let Ok(camera) = camera.single()
        && flame > 0.0
    {
        let eye = camera.translation();
        near.extend(hung.flames.iter().map(|&one| (eye.distance(one.at), one)));
        near.retain(|(away, _)| *away < SEEN_M);
        near.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    }
    // The last of them has faded out before another takes its place.
    let rim = near.get(LIGHTS).map_or(SEEN_M, |next| next.0);
    let mut near = near.into_iter();
    for (mut light, mut transform, mut visibility) in &mut lights {
        let Some((away, Flame { at, stall })) = near.next() else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let shown = ((rim - away) / FADE_M).min(1.0);
        light.intensity = wickmarket::LANTERN * STRONG[usize::from(stall)] * flame * shown;
        light.range = REACH_M[usize::from(stall)];
        transform.translation = at;
        visibility.set_if_neq(Visibility::Inherited);
    }
}

/// Goes on with a piece, where `place` has it and as large.
fn lay(mesh: &mut MeshData, piece: &MeshData, place: &Transform) {
    let first = mesh.positions.len() as u32;
    for (at, normal) in piece.positions.iter().zip(&piece.normals) {
        let normal = place.rotation * Vec3::from(*normal);
        mesh.vertex(place.transform_point(Vec3::from(*at)), normal, Vec2::ZERO);
    }
    let corners = piece.indices.iter().map(|corner| first + corner);
    mesh.indices.extend(corners);
}

/// The arm, which comes out of the wall along +Z to the ring at the middle.
fn arm() -> MeshData {
    let mut mesh = MeshData::default();
    let wall = -ARM_M - 0.05;
    rod(
        &mut mesh,
        vec3(0.0, 0.0, wall),
        vec3(0.0, 0.04, 0.05),
        0.017,
    );
    rod(
        &mut mesh,
        vec3(0.0, -0.42, wall),
        vec3(0.0, 0.01, -0.28),
        0.012,
    );
    mesh
}

/// The lantern under the ring. It is that of the Wickmarket (`lamp` in `scripts/wickmarket/works.py`).
fn iron() -> MeshData {
    let mut mesh = MeshData::default();
    rod(
        &mut mesh,
        vec3(0.0, 0.03, 0.0),
        Vec3::Y * SIZE * -0.12,
        0.010,
    );
    let foot = [
        [0.004, LOWEST],
        [0.46 * HALF, LOWEST + 0.03],
        [0.50 * HALF, LOWEST + 0.07],
        [0.004, LOWEST + 0.071],
    ];
    turned(&mut mesh, &foot);
    // Its hood is shut from below, but for the glass.
    let hood = [
        [0.62 * HALF, -0.322],
        [0.78 * HALF, -0.33],
        [0.80 * HALF, -0.30],
        [0.34 * HALF, -0.17],
        [0.02, -0.12],
    ];
    turned(&mut mesh, &hood);
    for k in 0..SIDES {
        let turn = TAU * k as f32 / SIDES as f32;
        let at = |half: f32, y: f32| vec3(half * turn.cos(), y, half * turn.sin()) * SIZE;
        rod(
            &mut mesh,
            at(0.44 * HALF, GLASS[0]),
            at(0.68 * HALF, GLASS[1]),
            0.009,
        );
    }
    mesh
}

fn panes() -> MeshData {
    let mut mesh = MeshData::default();
    turned(
        &mut mesh,
        &[[0.42 * HALF, GLASS[0]], [0.65 * HALF, GLASS[1]]],
    );
    mesh
}

/// A piece with six sides that goes from ring to ring round the axis of the lantern: how far out, and
/// how high.
fn turned(mesh: &mut MeshData, rings: &[[f32; 2]]) {
    let corner = |k: usize, [out, y]: [f32; 2]| {
        let turn = TAU * k as f32 / SIDES as f32;
        vec3(out * turn.cos(), y, out * turn.sin()) * SIZE
    };
    for pair in rings.windows(2) {
        let [from, to] = [pair[0], pair[1]];
        for k in 0..SIDES {
            let turn = TAU * (k as f32 + 0.5) / SIDES as f32;
            let out = vec3(turn.cos(), 0.0, turn.sin());
            // From the middle of a side it is less far to the axis than from its corners.
            let flat = (0.5 * TAU / SIDES as f32).cos();
            let normal = out * (to[1] - from[1]) - Vec3::Y * (to[0] - from[0]) * flat;
            let corners = [
                corner(k, from),
                corner(k + 1, from),
                corner(k + 1, to),
                corner(k, to),
            ];
            mesh.facing_quad(corners, normal.normalize(), [Vec2::ZERO; 4]);
        }
    }
}

/// A bar with four sides.
fn rod(mesh: &mut MeshData, from: Vec3, to: Vec3, half: f32) {
    let (side, up) = (to - from).normalize().any_orthonormal_pair();
    for (out, along) in [(side, up), (up, side), (-side, up), (-up, side)] {
        let [a, b] = [(out - along) * half, (out + along) * half];
        mesh.facing_quad([from + a, from + b, to + b, to + a], out, [Vec2::ZERO; 4]);
    }
    // Its other end is in the wall or in a piece of the lantern.
    let end = [side + up, side - up, -side - up, up - side].map(|by| to + by * half);
    mesh.facing_quad(end, to - from, [Vec2::ZERO; 4]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use cathedral_sim::WorldClock;

    fn clock_at(hour: f64) -> WorldClockState {
        let clock = WorldClock::new(86_400.0, Office::HighWick, 2, 0.05);
        let now = (hour - 12.0) * 3_600.0;
        WorldClockState {
            present: true,
            fraction: clock.at(now).fraction,
            brightness: clock.brightness(now),
            ..default()
        }
    }

    #[test]
    fn they_burn_from_the_dusk_to_the_snuffing() {
        let at = |hour: f64| flame(Some(&clock_at(hour)));
        // From midnight to the next noon, and on to the dusk.
        for hour in [
            12.0, 17.0, 17.9, 21.06, 23.0, 24.0, 26.0, 28.9, 29.4, 35.9, 41.9,
        ] {
            assert_eq!(at(hour), 0.0, "{hour}");
        }
        for hour in [19.6, 20.0, 20.99, 43.6] {
            assert_eq!(at(hour), 1.0, "{hour}");
        }
        assert!((0.5..1.0).contains(&at(19.0)));
        assert!((0.2..0.8).contains(&at(21.025)));
        assert_eq!(flame(None), 0.0);
    }

    /// Where there is a gate between the houses (`scripts/tally/parish.py`).
    const CLOSE: &str = "parish_close";

    fn on_arms() -> impl Iterator<Item = Told> {
        told().filter(|lantern| lantern.arm)
    }

    /// Within the Wool Gate there are four, by Maren's Green two, by the Ilvane Chapel one, and one under the
    /// pole with the bush of the tavern across from the garden by the wall of the city, over the heads of all
    /// who pass in either city, and each before a wall of its own house.
    #[test]
    fn eight_hang_from_hooks() {
        let plan = super::super::plan::load();
        let mut houses = Vec::new();
        let hooks = told().filter(|lantern| !lantern.arm && !lantern.stall);
        for lantern in hooks.filter(|lantern| lantern.street != CLOSE) {
            let Told {
                house, ring, out, ..
            } = lantern;
            assert_eq!(lantern.cities, 3, "{house}");
            assert!((out.length() - 1.0).abs() < 1e-3, "{house}: {out}");
            for view in [None, Some(View::terraces())] {
                let ground =
                    view.map_or(0.0, |view| view.ground(ring.xz()) - view.town_lift(house));
                let low = ring.y + LOWEST * SIZE - ground;
                assert!(low > 2.58, "{house}: {low}");
            }
            let building = plan.buildings.iter().find(|b| b.id == house);
            let corners = &building.expect("a house of the plan").polygon;
            let walls = corners.iter().zip(corners.iter().cycle().skip(1));
            let before = walls.map(|(&a, &b)| [a, b].map(Vec2::from)).any(|[a, b]| {
                let (along, from) = ((b - a).normalize(), ring.xz() - a);
                let away = out.dot(from);
                along.dot(out).abs() < 1e-2
                    && (0.4..3.0).contains(&away)
                    && (0.3..a.distance(b) - 0.3).contains(&along.dot(from))
            });
            assert!(before, "{house}: {ring} {out}");
            houses.push(house);
        }
        houses.sort_unstable();
        let wanted = [
            "omb_f0020",
            "omb_f0057",
            "omb_f0230",
            "omb_f0231",
            "omb_i0088",
            "omb_i0245",
            "omb_i0379",
            "omb_i0389",
        ];
        assert_eq!(houses, wanted);
    }

    /// The small church in the north east has one light, under the roof of its gate. That stands on the ground, so it
    /// hangs at another height in each city.
    #[test]
    fn one_hangs_in_the_gate_of_the_close() {
        for terraced in [false, true] {
            let view = terraced.then(View::terraces);
            let here = told().filter(|lantern| lantern.street == CLOSE);
            let here: Vec<_> = here.filter(|one| one.hangs(view.as_ref())).collect();
            let [Told { house, ring, .. }] = here[..] else {
                panic!("{} lanterns", here.len());
            };
            let lift = view.as_ref().map_or(0.0, |view| view.town_lift(house));
            let ground = view.as_ref().map_or(0.0, |view| view.ground(ring.xz()));
            let low = ring.y + lift + LOWEST * SIZE - ground;
            assert!((2.58..3.0).contains(&low), "{low}");
            let roof = super::super::fronts::Roofs::new(terraced).over(ring.x, ring.z);
            let over = roof.expect("the roof of the gate") - lift - ring.y;
            assert!((0.0..1.0).contains(&over), "{over}");
        }
    }

    /// Two to four on each street, seven where it is longest, and never two together.
    #[test]
    fn every_street_has_a_few() {
        let mut streets: BTreeMap<&str, Vec<Vec3>> = BTreeMap::new();
        for lantern in on_arms() {
            assert_eq!(lantern.cities, 3, "{}", lantern.house);
            streets
                .entry(lantern.street)
                .or_default()
                .push(lantern.ring);
        }
        assert_eq!(streets.len(), 15, "{:?}", streets.keys());
        for (street, places) in streets {
            let most = if street == "bellfounder_spur" { 7 } else { 4 };
            assert!(
                (2..=most).contains(&places.len()),
                "{street}: {}",
                places.len()
            );
            for (k, a) in places.iter().enumerate() {
                for b in &places[k + 1..] {
                    assert!(a.xz().distance(b.xz()) > 12.0, "{street}: {a} {b}");
                }
            }
        }
    }

    /// Nobody walks into one, in either city, and its light still comes down to the street.
    #[test]
    fn they_hang_over_the_heads_of_all_who_pass() {
        for view in [None, Some(View::terraces())] {
            for Told {
                house, ring, out, ..
            } in on_arms()
            {
                assert!((out.length() - 1.0).abs() < 1e-3, "{house}: {out}");
                let ground = view
                    .as_ref()
                    .map_or(0.0, |view| view.ground(ring.xz()) - view.town_lift(house));
                let low = ring.y + LOWEST * SIZE - ground;
                // The street falls away beside some houses.
                assert!((2.58..4.3).contains(&low), "{house}: {low}");
            }
        }
    }

    /// The arm comes out of the wall of its own house, square to it.
    #[test]
    fn the_arm_comes_out_of_the_wall() {
        let plan = super::super::plan::load();
        for Told {
            house, ring, out, ..
        } in on_arms()
        {
            let building = plan.buildings.iter().find(|b| b.id == house);
            let corners = &building.expect("a house of the plan").polygon;
            let walls = corners.iter().zip(corners.iter().cycle().skip(1));
            let there = walls.map(|(&a, &b)| [a, b].map(Vec2::from)).any(|[a, b]| {
                let along = (b - a).normalize();
                let from = ring.xz() - out * ARM_M - a;
                along.dot(out).abs() < 1e-2
                    && along.perp_dot(from).abs() < 0.02
                    && (0.3..a.distance(b) - 0.3).contains(&along.dot(from))
            });
            assert!(there, "{house}: {ring} {out}");
        }
    }

    /// One is by each map, on an arm out of the same wall and over all heads.
    #[test]
    fn one_hangs_by_each_map() {
        let plan = super::super::plan::load();
        let mut hung = 0;
        for lantern in by_the_maps() {
            let Told {
                house, ring, out, ..
            } = lantern;
            for view in [None, Some(View::terraces())] {
                let ground =
                    view.map_or(0.0, |view| view.ground(ring.xz()) - view.town_lift(house));
                let low = ring.y + LOWEST * SIZE - ground;
                assert!((2.58..4.6).contains(&low), "{house}: {low}");
            }
            let building = plan.buildings.iter().find(|b| b.id == house);
            let corners = &building.expect("a house of the plan").polygon;
            let walls = corners.iter().zip(corners.iter().cycle().skip(1));
            let there = walls.map(|(&a, &b)| [a, b].map(Vec2::from)).any(|[a, b]| {
                let along = (b - a).normalize();
                let from = ring.xz() - out * ARM_M - a;
                along.dot(out).abs() < 1e-2
                    && along.perp_dot(from).abs() < 0.02
                    && (0.3..a.distance(b) - 0.3).contains(&along.dot(from))
            });
            assert!(there, "{house}: {ring} {out}");
            hung += 1;
        }
        assert_eq!(hung, 4);
    }

    /// The game leaves out what is seen from behind, and lights a face by its normal.
    #[test]
    fn every_face_is_wound_to_its_normal() {
        for (mesh, most) in [(arm(), 24), (iron(), 170), (panes(), 12)] {
            assert!(mesh.indices.len() / 3 <= most, "{}", mesh.indices.len() / 3);
            for face in mesh.indices.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(mesh.positions[face[k] as usize]));
                let wound = (b - a).cross(c - a).normalize();
                let normal = Vec3::from(mesh.normals[face[0] as usize]);
                assert!(wound.dot(normal) > 0.98, "{a} {b} {c}: {normal}");
            }
        }
    }

    /// It hangs under the lintel of a stall, inside the frame, and nobody can knock his head on it.
    #[test]
    fn those_of_the_stalls_are_in_their_frames() {
        let half = 0.80 * HALF * SIZE * SMALL;
        assert!(half < 0.065, "{half}");
        let plan = super::super::plan::load();
        for view in [None, Some(View::terraces())] {
            let view = view.as_ref();
            let mut stalls = 0;
            for lantern in told().filter(|one| one.stall && one.hangs(view)) {
                let Told {
                    house, ring, out, ..
                } = lantern;
                let ground =
                    view.map_or(0.0, |view| view.ground(ring.xz()) - view.town_lift(house));
                let over = ring.y - ground;
                // The path along the Cut lies 0.28 m over the level ground.
                assert!((1.9..2.7).contains(&over), "{house}: {over}");
                let building = plan.buildings.iter().find(|b| b.id == house);
                let corners = &building.expect("a house of the plan").polygon;
                let walls = corners.iter().zip(corners.iter().cycle().skip(1));
                let away = walls
                    .map(|(&a, &b)| [a, b].map(Vec2::from))
                    .filter_map(|[a, b]| {
                        let along = (b - a).normalize();
                        let from = ring.xz() - a;
                        let here = (0.5..a.distance(b) - 0.5).contains(&along.dot(from));
                        (along.dot(out).abs() < 1e-2 && here).then(|| along.perp_dot(from).abs())
                    });
                let away = away.fold(f32::INFINITY, f32::min);
                assert!(
                    away - half > 0.012 && away + half < 0.155,
                    "{house}: {away}"
                );
                stalls += 1;
            }
            assert!((20..=60).contains(&stalls), "{stalls}");
        }
    }

    /// Only those near by throw light, and by day none.
    #[test]
    fn the_lights_go_to_the_nearest() {
        let mut app = App::new();
        app.add_systems(Update, burn);
        let mut palette = Assets::<StandardMaterial>::default();
        let glass = palette.add(StandardMaterial::default());
        app.insert_resource(palette);
        // One every twenty metres along a street.
        let flames = (0..20).map(|k| Flame {
            at: Vec3::X * 20.0 * k as f32,
            stall: k == 9,
        });
        app.insert_resource(Hung {
            glass: glass.clone(),
            flames: flames.collect(),
        });
        app.insert_resource(clock_at(20.0));
        app.world_mut()
            .spawn((PlayerCamera, GlobalTransform::from_xyz(200.0, 1.6, 0.0)));
        for _ in 0..LIGHTS {
            app.world_mut().spawn((
                Lent,
                PointLight::default(),
                Transform::default(),
                Visibility::Hidden,
            ));
        }
        let lit = |app: &mut App| {
            app.update();
            let mut lights = app
                .world_mut()
                .query_filtered::<(&PointLight, &Transform, &Visibility), With<Lent>>();
            let all = lights.iter(app.world());
            let shown = all.filter(|(_, _, seen)| **seen != Visibility::Hidden);
            shown
                .map(|(light, at, _)| (at.translation.x, light.intensity))
                .collect::<Vec<_>>()
        };
        let glow = |app: &App| {
            let palette = app.world().resource::<Assets<StandardMaterial>>();
            palette.get(&glass).unwrap().emissive.red
        };
        let at_eight = lit(&mut app);
        assert_eq!(at_eight.len(), LIGHTS);
        assert!(at_eight.iter().all(|(x, _)| (x - 200.0).abs() < SEEN_M));
        for (place, strong) in [(200.0, STRONG[0]), (180.0, STRONG[1])] {
            let own = at_eight.iter().find(|(x, _)| *x == place).unwrap();
            let full = wickmarket::LANTERN * strong;
            assert!((own.1 / full - 1.0).abs() < 1e-3, "{own:?}");
        }
        assert!(glow(&app) > 1.0);
        // One with a light of its own burns with them, however far off it is.
        let one = lantern(Vec3::X * 900.0, 7.5, 1.5);
        let one = app.world_mut().spawn(one).id();
        let own = |app: &mut App, hour: f64| {
            app.insert_resource(clock_at(hour));
            app.update();
            app.world().get::<PointLight>(one).unwrap().intensity / wickmarket::LANTERN
        };
        for (hour, strong) in [
            (12.0, 0.0),
            (20.0, 1.5),
            (20.99, 1.5),
            (21.06, 0.0),
            (29.0, 0.0),
            (43.6, 1.5),
        ] {
            assert_eq!(own(&mut app, hour), strong, "{hour}");
        }
        app.insert_resource(clock_at(22.0));
        assert!(lit(&mut app).is_empty());
        assert_eq!(glow(&app), 0.0);
    }
}
