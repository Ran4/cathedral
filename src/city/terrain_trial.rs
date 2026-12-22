//! Host-side delivery for the River trial and its private renderer. No regional default,
//! permanent support ids, save changes or street-graph edits.

use super::{CityPlan, foundations as f, gates, plan, terrain_binding, wall_ground as w};
use crate::{controller::DynamicBarrier, smart_actors::WorldClockState, soundscape::SoundscapeCue};
use bevy::prelude::*;
use cathedral_sim::{
    NavData, Office, WorldClock,
    street_surface::{StreetSurface, Xz},
    terrain::{Profile, Terrain},
};

mod heights;
mod hill;
mod land;
mod light;
pub(super) mod parcels;
mod patches;
pub(super) mod props;
mod render;
mod row;
mod seats;

pub(super) use heights::BANK_X;
pub(super) use light::{light, wall_bottom};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Scope {
    Control,
    Display,
}
pub(crate) const STREET: cathedral_sim::street_surface::SupportId = terrain_binding::STREET;
pub(crate) const BALCONY: u32 = 0x3000_0082;

// A named solid with its original XZ footprint. The closure from the
// foundation to the original shell may extend down, never out into the lane.
pub(crate) struct Shell {
    pub id: u32,
    pub polygon: Vec<Vec2>,
    pub lift: f32,
    pub bottom: f32,
}

// The thresholds and wall strips here have already been placed in world
// coordinates. A consumer of the display geometry must not add the lift again.
pub(super) struct Frontage {
    pub building: String,
    pub solid: u32,
    pub datum_y: f64,
    pub threshold: super::home_doors::Threshold,
    pub fit: f::FoundationFit,
}

pub(super) struct Delivery {
    pub site: Site,
    pub top: super::terrain_mesh::TerrainMesh,
    pub entrances: Vec<Frontage>,
    pub neighbours: Vec<Frontage>,
}
impl Delivery {
    pub fn houses(&self) -> impl Iterator<Item = &Frontage> {
        self.entrances.iter().chain(&self.neighbours)
    }
}

/// The trial process uses exactly one profile. Once built, both controller and
/// renderer hold the same immutable surface, even during startup systems.
#[derive(Resource)]
pub(crate) struct View {
    pub(crate) closed: bool,
    /// The gate and the level ground it stands on.
    pub(crate) river: w::stand::River,
    pub(super) nav: NavData,
    delivery: &'static Delivery,
    mask: render::Mask,
    /// Only the whole city has these. See [`View::town`].
    heights: Option<heights::Heights>,
}

impl View {
    pub(crate) fn new(profile: Profile, closed: bool) -> Self {
        use std::sync::OnceLock;
        static N: OnceLock<Delivery> = OnceLock::new();
        static A: OnceLock<Delivery> = OnceLock::new();
        static B: OnceLock<Delivery> = OnceLock::new();
        let nav = navigation();
        let data = match profile {
            Profile::Flat => &N,
            Profile::A => &A,
            Profile::B => &B,
        };
        let delivery = data.get_or_init(|| display(profile, &nav));
        // Doors use the same validated household register as a live city;
        // the street construction above uses the unextended 03 graph.
        let nav = nav.with_rooms(cathedral_sim::rooms::ROOMS_JSON).unwrap();
        let mask = render::Mask::from_site(&delivery.site);
        assert_eq!(delivery.site.scope, Scope::Display);
        assert_eq!(delivery.houses().count(), 14);
        let field = Terrain::new(profile).unwrap();
        Self {
            closed,
            river: w::stand::river(&plan::load(), &field),
            nav,
            delivery,
            mask,
            heights: None,
        }
    }
    pub(crate) fn site(&self) -> &'static Site {
        &self.delivery.site
    }
    pub(super) fn house(&self, id: &str) -> Option<&Frontage> {
        self.delivery.houses().find(|h| h.building == id)
    }
    pub(super) fn lift(&self, id: &str) -> Option<f32> {
        if matches!(id, "gate_river_1" | "gate_river_2") {
            return Some(self.river.gate.bottom_y);
        }
        if let Some(town) = &self.heights {
            return Some(town.lift(id));
        }
        self.house(id).map(|h| h.datum_y as f32)
    }
}

pub(crate) struct Site {
    pub scope: Scope,
    pub street: StreetSurface,
    pub shells: Vec<Shell>,
    pub gate: w::Barrier,
    /// The gate's level plate, towers included, as its two extreme corners.
    pub plate: [Vec2; 2],
    pub store: w::SolidFit,
    pub balcony: [Vec3; 2],
    pub balcony_lift: f32,
    pub ground_box: [Vec3; 2],
    pub profile: Profile,
}

fn portal(plan: &CityPlan, field: &Terrain, nav: &NavData) -> w::WallPlan {
    use w::{Gate::River, Part};
    let c = nav.node_xz(28)[1];
    let request = w::GateRequest {
        gate: River,
        support: STREET,
        pad_id: 28,
        blend_m: 5.0,
        lane: Some([c - 2., c + 2.]),
    };
    let p = w::plan(
        &w::WallInput {
            city: plan,
            gates: &[request],
            ring: false,
            solid_id: &|part| {
                Some(w::SolidId(match part {
                    Part::Flank(River, n) => 0x4000_0000 + u64::from(n),
                    Part::Store(River) => 0x4000_0010,
                    Part::Barrier(River) => 0x4000_0011,
                    _ => return None,
                }))
            },
        },
        |q| field.sample(q),
    )
    .expect("River lane between actual tower and wall solids");
    assert_eq!(p.gates.len(), 1);
    let ends = p.gates[0].approaches().unwrap();
    assert_eq!(ends.outside, [[-366., -96.625], [-366., -92.625]]);
    eprintln!(
        "M2_PORTAL {:?} y={} lane_only=true",
        ends, p.gates[0].seat.world_y
    );
    p
}

pub(crate) fn original_barrier(closed: bool) -> (DynamicBarrier, Transform) {
    let field = Terrain::new(Profile::Flat).unwrap();
    let wall = portal(&plan::load(), &field, &navigation());
    barrier(closed, wall.gates[0].barrier.unwrap())
}

pub(crate) fn original_margin() -> super::CutMarginProfile {
    super::cut_margin_profile(&plan::load())
}

pub(crate) fn navigation() -> NavData {
    terrain_binding::streets()
}

pub(crate) fn build(profile: Profile, nav: &NavData, with_1043: bool) -> Site {
    assemble(profile, nav, with_1043).site
}

pub(super) fn assemble(profile: Profile, nav: &NavData, with_1043: bool) -> Delivery {
    assemble_for(profile, nav, Scope::Control, with_1043)
}
pub(super) fn display(profile: Profile, nav: &NavData) -> Delivery {
    assemble_for(profile, nav, Scope::Display, false)
}
fn assemble_for(profile: Profile, nav: &NavData, scope: Scope, with_1043: bool) -> Delivery {
    let city = plan::load();
    let field = Terrain::new(profile).unwrap();
    let wall = portal(&city, &field, nav);
    let river = &wall.gates[0];
    let gate = river.barrier.unwrap();
    let store = river.store.unwrap();
    assert_eq!(gate.bottom_y, river.seat.world_y as f32);
    assert_eq!(
        gate.bottom_y,
        if profile == Profile::Flat { 0. } else { 0.8 }
    );
    let mut addresses = seats::prepare(&city, nav, profile, &field, with_1043);
    if scope == Scope::Display {
        row::append_neighbours(&city, nav, &field, &mut addresses);
    }
    let (street, top) = patches::assemble(&city, nav, profile, &addresses.plans, scope, river);
    // This first delivery proves the straight approach, not the lateral
    // extent of both moving leaves or the whole city-wall ring.
    let section = river.approaches().unwrap();
    assert_eq!(section.inside, [[-337., -96.625], [-337., -92.625]]);
    for i in 0..=116 {
        for j in 0..=16 {
            let at = [
                section.outside[0][0] + 0.25 * f64::from(i),
                section.outside[0][1] + 0.25 * f64::from(j),
            ];
            let hit = street
                .point_on(STREET, at)
                .unwrap_or_else(|| panic!("River gap {at:?}"));
            assert_eq!(
                hit.world_y,
                f64::from(gate.bottom_y),
                "River grade at {at:?}"
            );
        }
    }
    let balcony = seats::balcony(&city);
    let balcony_lift = addresses
        .plans
        .iter()
        .find(|h| h.building == "omb_f0082")
        .unwrap()
        .datum_y as f32;
    let (mut shells, entrances, neighbours) = seats::fit(
        &city, nav, &field, &street, addresses, balcony, scope, profile,
    );
    assert_eq!(entrances.len(), if with_1043 { 3 } else { 2 });
    for tower in &wall.masonry {
        shells.push(Shell {
            id: u32::try_from(tower.solid.0).unwrap(),
            polygon: tower
                .footprint
                .iter()
                .map(|[x, z]| Vec2::new(*x as f32, *z as f32))
                .collect(),
            lift: gate.bottom_y,
            bottom: gate.bottom_y,
        });
    }
    let ring = river
        .seat
        .ring_xz
        .map(|[x, z]| Vec2::new(x as f32, z as f32));
    let plate = [
        ring.into_iter().fold(Vec2::INFINITY, Vec2::min),
        ring.into_iter().fold(Vec2::NEG_INFINITY, Vec2::max),
    ];
    let site = Site {
        scope,
        street,
        shells,
        gate,
        plate,
        store,
        balcony,
        balcony_lift,
        profile,
        ground_box: [
            Vec3::new(super::GROUND_MIN_X, -1.2, super::GROUND_MIN_Z),
            Vec3::new(super::GROUND_MAX_X, 0., super::GROUND_MAX_Z),
        ],
    };
    Delivery {
        site,
        top,
        entrances,
        neighbours,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GateState {
    pub river: Entity,
    pub stone: Entity,
    pub blocked: bool,
    pub centre: [f32; 3],
    pub bar_y: f32,
    pub sine: [f32; 2],
}

#[derive(Resource, Clone, Copy, Debug)]
pub(crate) struct Settled(pub GateState);

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct SettleGate;

/// The hour now in the sky, for the picture table.
pub(crate) fn clock_of(world: &World) -> f64 {
    world.resource::<WorldClockState>().fraction * 24.
}

pub(crate) fn read_gate(world: &mut World) -> GateState {
    gates::trial::read(world, true)
}

impl View {
    pub(crate) fn install(self, app: &mut App) {
        let now = clock_for(self.closed);
        app.insert_resource(self).insert_resource(now).add_systems(
            PostStartup,
            (
                gates::trial::place,
                gates::animate_gate_mechanisms,
                |world: &mut World| {
                    let gate = gates::trial::read(world, false);
                    eprintln!("M2_INITIAL_GATE {gate:?}");
                    world.insert_resource(Settled(gate));
                },
            )
                .chain()
                .in_set(SettleGate)
                .before(bevy::transform::TransformSystems::Propagate),
        );
    }
}

// Use the same gate entities, clock and state transition as the game. With
// no actors there is no clock drain to initialize them on the first frame.
#[test]
fn the_real_gate_and_bar_have_settled_before_movement_and_survive_update() {
    for profile in [Profile::Flat, Profile::A, Profile::B] {
        for closed in [false, true] {
            let mut app = App::new();
            let view = View::new(profile, closed);
            let lift = if matches!(profile, Profile::Flat) {
                0.0
            } else {
                0.8
            };
            let expected = lift + if closed { 3.25_f32 } else { 7.82_f32 };
            app.add_plugins(bevy::transform::TransformPlugin)
                .init_resource::<Time<Real>>()
                .init_resource::<gates::GateRuntime>()
                .add_message::<SoundscapeCue>()
                .add_systems(Startup, |mut commands: Commands| {
                    gates::spawn_gate_mechanisms(
                        &mut commands,
                        &default(),
                        &default(),
                        &default(),
                        &default(),
                        &default(),
                    );
                })
                .add_systems(Update, gates::animate_gate_mechanisms);
            view.install(&mut app);
            for _ in 0..2 {
                app.update();
                let first = app.world().resource::<Settled>().0;
                let actual = read_gate(app.world_mut());
                assert_eq!(first, actual);
                assert_eq!(actual.blocked, closed);
                assert_eq!(actual.bar_y, expected);
                assert_ne!(actual.river, actual.stone);
            }
        }
    }
}

// The whole of build_city around each profile, with the real houses, props,
// lines, doors and gate. Every seat it cannot find is a panic in there.
fn built(view: View) -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        bevy::transform::TransformPlugin,
    ))
    .init_asset::<Mesh>()
    .init_asset::<Image>()
    .init_asset::<StandardMaterial>()
    .init_asset::<crate::materials::WindowGlassMaterial>()
    .init_resource::<crate::controller::CollisionWorld>()
    .init_resource::<gates::GateRuntime>()
    .add_message::<SoundscapeCue>()
    .add_systems(Startup, super::build_city)
    .add_systems(Update, gates::animate_gate_mechanisms);
    view.install(&mut app);
    app.update();
    app
}

fn whole_city(profile: Profile, closed: bool) {
    let view = View::new(profile, closed);
    let lift = view.site().gate.bottom_y;
    let mut app = built(view);
    let first = app.world().resource::<Settled>().0;
    app.update();
    let now = read_gate(app.world_mut());
    assert_eq!(first, now);
    assert_eq!(now.blocked, closed);
    // The fire stands on the same paving as the gate, and only this one moved.
    let world = app.world_mut();
    let fires = world
        .query::<(&Name, &Transform)>()
        .iter(world)
        .filter(|(name, _)| name.as_str().ends_with("Gate fire"))
        .map(|(name, at)| (name.to_string(), at.translation.y))
        .collect::<std::collections::BTreeMap<_, _>>();
    assert_eq!(fires["River Gate fire"], fires["Stone Gate fire"] + lift);
    eprintln!("M2_CITY {profile:?} closed={closed} gate={now:?} fires={fires:?}");
}

#[test]
fn the_whole_city_builds_on_the_flat_control() {
    whole_city(Profile::Flat, false);
}

#[test]
fn the_whole_city_builds_on_the_main_proposal() {
    whole_city(Profile::A, false);
}

#[test]
fn the_whole_city_builds_on_the_steep_comparison() {
    whole_city(Profile::B, true);
}

/// Everything with a name and a place of its own, in the order it was built.
fn places(profile: Profile) -> std::collections::BTreeMap<String, Vec<Vec3>> {
    let mut app = built(View::town(profile, false));
    let world = app.world_mut();
    let mut places = std::collections::BTreeMap::<_, Vec<_>>::new();
    let mut named = world.query_filtered::<(&Name, &Transform), Without<ChildOf>>();
    for (name, at) in named.iter(world) {
        places
            .entry(name.to_string())
            .or_default()
            .push(at.translation);
    }
    places
}

// The same builders with the whole town on the terrain. One thing is followed
// from each group of them. The picture host lists every mesh that stays behind.
#[test]
fn the_town_stands_on_the_terrain_with_an_unchanged_plan() {
    // A gallery between two heights has other pieces than a level one, and on
    // the level city the wharves bring their own strip of raised land. Both are
    // counted and measured where they are made.
    let shared = |mut places: std::collections::BTreeMap<String, Vec<Vec3>>| {
        places.retain(|name, _| {
            !name.starts_with("Street gallery") && !name.starts_with("Bed of the Serle")
        });
        places
    };
    let flat = shared(places(Profile::Flat));
    for profile in [Profile::A, Profile::B] {
        let raised = shared(places(profile));
        for (name, before) in &flat {
            let after = raised.get(name).unwrap_or_else(|| panic!("no {name}"));
            assert_eq!(before.len(), after.len(), "{name}");
            for (a, b) in before.iter().zip(after) {
                // The ropewalk's lines reach past their end posts along the
                // slope. That moves the middle of the end pieces 0.06 mm in B.
                let moved = a.xz().distance(b.xz());
                assert!(moved < 0.0002, "{name} moved {moved} m from {a} to {b}");
            }
        }
        for name in raised.keys().filter(|name| !flat.contains_key(*name)) {
            assert!(name.starts_with("House footings"), "{name} is new");
        }
        let view = View::town(profile, false);
        let on_ground = |at: Vec3| view.ground(at.xz());
        let on_house = |id: &'static str| {
            let lift = view.town_lift(id);
            move |_: Vec3| lift
        };
        let follow = |name: &str, lift: &dyn Fn(Vec3) -> f32| {
            for (a, b) in flat[name].iter().zip(&raised[name]) {
                let wanted = a.y + lift(*a);
                assert!(wanted > a.y + 0.5, "{name} says nothing here");
                assert!((b.y - wanted).abs() < 0.001, "{name}: {} not {wanted}", b.y);
            }
        };
        follow("Stone Gate fire", &on_ground);
        follow("The Bellstand pillory", &on_ground);
        follow("Mill trestle", &on_ground);
        follow("The Scold headstock", &on_house("named_bellstand_tower"));
        follow("Pawnshop hoist load", &on_house("named_copp_shop"));
        follow("Eel Bridge fishing rod", &on_house("named_eel_bridge"));
        follow(
            "Blocked dry arch of the Old Sluice",
            &on_house("named_old_sluice"),
        );
        follow(
            "Mortared Ilvane Chapel door",
            &on_house("named_ilvane_chapel"),
        );
        eprintln!("M2_TOWN {profile:?} names={}", raised.len());
    }
}

fn clock_for(closed: bool) -> WorldClockState {
    clock_at(closed, None)
}

/// The trial's fixed clock, or another hour of the same day with the gate in
/// the same position. Only the light may differ.
pub(crate) fn clock_at(closed: bool, hour: Option<f64>) -> WorldClockState {
    let initial = if closed {
        Office::Watch
    } else {
        Office::HighWick
    };
    let source = WorldClock::new(3600., initial, 1, 0.05);
    let seconds = hour.map_or(0., |hour| {
        (hour / 24. - initial.start_fraction()) * source.seconds_per_day()
    });
    let now = source.at(seconds);
    assert_eq!(
        closed,
        matches!(
            now.office,
            Office::Snuffing | Office::Watch | Office::Kindling
        ),
        "{hour:?} moves the gate"
    );
    WorldClockState {
        present: true,
        day: now.day,
        fraction: now.fraction,
        brightness: source.brightness(seconds),
        weekday: now.weekday,
        office: now.office,
        ..default()
    }
}
pub(crate) fn barrier(closed: bool, gate: w::Barrier) -> (DynamicBarrier, Transform) {
    let clock = clock_for(closed);
    let mut app = App::new();
    app.insert_resource(clock)
        .init_resource::<Time<Real>>()
        .init_resource::<gates::GateRuntime>()
        .add_message::<SoundscapeCue>()
        .add_systems(
            Startup,
            (
                |mut commands: Commands| {
                    gates::spawn_gate_mechanisms(
                        &mut commands,
                        &default(),
                        &default(),
                        &default(),
                        &default(),
                        &default(),
                    );
                },
                gates::animate_gate_mechanisms,
            )
                .chain(),
        );
    app.update();
    let world = app.world_mut();
    let (b, tx) = world
        .query::<(&DynamicBarrier, &Transform)>()
        .iter(world)
        .find(|(_, t)| t.translation.x == gate.x)
        .unwrap();
    let (barrier, mut pose) = (*b, *tx);
    pose.translation.y += gate.bottom_y;
    assert_eq!(barrier.active, closed);
    assert_eq!(pose.translation.to_array(), gate.center());
    assert_eq!(barrier.half_size.to_array(), gate.half_size());
    let bar = gate.bar.unwrap();
    let bar_y = world
        .query_filtered::<&Transform, With<gates::RiverGateBar>>()
        .single(world)
        .unwrap()
        .translation
        .y
        + gate.bottom_y;
    assert_eq!(bar_y, if closed { bar.locked_y } else { bar.raised_y });
    let leaves = world
        .query_filtered::<&Transform, With<gates::GateLeaf>>()
        .iter(world)
        .filter(|t| t.translation.x == gate.x)
        .map(|t| (t.rotation * Vec3::Z).x.abs())
        .collect::<Vec<_>>();
    assert_eq!(leaves.len(), 2);
    assert!(
        leaves
            .iter()
            .all(|s| if closed { *s == 0. } else { *s > 0.99999 })
    );
    eprintln!(
        "M2_RIVER day={} fraction={} office={:?} closed={closed} xyz={:?} bar={bar_y} leaves={leaves:?}",
        clock.day, clock.fraction, clock.office, pose.translation
    );
    (barrier, pose)
}

#[test]
fn the_render_delivery_retains_the_measured_vertices_and_world_seats() {
    fn key(v: [[f32; 3]; 3]) -> [[u32; 3]; 3] {
        let mut bits = v.map(|point| point.map(f32::to_bits));
        bits.sort_unstable();
        bits
    }
    let nav = navigation();
    for profile in [Profile::Flat, Profile::A, Profile::B] {
        let Delivery {
            site,
            top,
            entrances,
            ..
        } = assemble(profile, &nav, false);
        let mut physical = site
            .street
            .triangles()
            .iter()
            .map(|t| key(t.corners.map(|i| site.street.vertices()[i as usize])))
            .collect::<Vec<_>>();
        let mut drawn = Vec::new();
        for mesh in top.groups.values() {
            assert_eq!(mesh.indices.len() % 3, 0);
            for triangle in mesh.indices.chunks_exact(3) {
                drawn.push(key(std::array::from_fn(|i| {
                    mesh.positions[triangle[i] as usize]
                })));
            }
        }
        physical.sort_unstable();
        drawn.sort_unstable();
        assert_eq!(drawn.len(), physical.len());
        assert!(drawn == physical, "different top vertices in {profile:?}");
        for (node, house) in [(1032, "omb_f0082"), (1046, "omb_f0087")] {
            let item = entrances.iter().find(|e| e.threshold.node == node).unwrap();
            let shell = site.shells.iter().find(|s| s.id == item.solid).unwrap();
            assert_eq!(item.building, house);
            assert_eq!(item.fit.seats[0].solid, shell.id);
            let old = super::home_doors::tests::threshold(node);
            assert_eq!(item.threshold.sill.xz(), old.sill.xz());
            assert_eq!(item.threshold.height, old.height);
            // The plan adds the local stone height before its final f32 rounding.
            assert_eq!(shell.lift, item.datum_y as f32);
            let expected = (item.datum_y + f64::from(old.sill.y)) as f32;
            assert_eq!(item.threshold.sill.y, expected);
            if node == 1032 {
                assert_eq!(shell.lift, site.balcony_lift);
                assert_eq!(
                    item.fit
                        .faces
                        .iter()
                        .map(|f| f.triangles().count())
                        .sum::<usize>(),
                    match profile {
                        Profile::Flat => 0,
                        Profile::A => 90,
                        Profile::B => 88,
                    }
                );
            }
        }
    }
}
