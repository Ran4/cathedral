//! The river bed and the open shore on either side of the quay. A free body
//! falls off the wharf, wades and comes ashore under the ordinary controller.
//! The table holds only wishes. No step is corrected, and the ground under
//! the body is measured without the solver.
use super::coverage::cover;
use super::image::dry_mesh;
use super::walk::Rig;
use super::*;
use crate::city::terrain_trial::barrier;
use crate::controller::CollisionWorld;
use crate::controller::terrain_trial::{Walker, quay::Place};
use bevy::math::Vec2;
use cathedral_sim::street_surface::BoundaryChain;

const LINK: u32 = BED_KEYS.link;
const PATCH: u32 = BED_KEYS.patch;

fn shore(model: Model) -> &'static Scene {
    static DATA: [OnceLock<Scene>; 3] = [const { OnceLock::new() }; 3];
    let i = MODELS.iter().position(|&m| m == model).unwrap();
    DATA[i].get_or_init(|| Scene::build(model, &Reach::ALL, &[], Some(Bed::new(BED_KEYS))))
}

fn flat(p: [f32; 3]) -> Xz {
    [f64::from(p[0]), f64::from(p[2])]
}

#[test]
fn the_bed_fills_the_old_floor_and_meets_the_land_at_its_own_height() {
    for model in MODELS {
        let s = shore(model);
        let at = |i: u32| s.surface.vertices()[i as usize];
        let mut area = 0.;
        let mut steepest = [0_f64; 2];
        let mut count = 0;
        for (id, t) in (0..).zip(s.surface.triangles()) {
            if t.support != BED {
                continue;
            }
            count += 1;
            for p in t.corners.map(at) {
                let want = bed::height(flat(p))[0];
                assert!((f64::from(p[1]) - want).abs() < 1e-5, "{p:?} {want}");
            }
            let [a, b, c] = t.corners.map(|i| flat(at(i)));
            area += 0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs();
            let middle = [0, 1].map(|k| (a[k] + b[k] + c[k]) / 3.);
            let [dx, dz] = s.surface.hit_on(id, middle).unwrap().gradient;
            // Beside the quay the bank also sinks along the shore.
            let k = usize::from([PATCH + 2, PATCH + 4].contains(&t.patch));
            steepest[k] = steepest[k].max(dx.hypot(dz));
        }
        eprintln!("T7A_BED {model:?} triangles={count} area={area:.4} grade={steepest:?}");
        // Only the slit at the foot of the quay is left out.
        assert!((bed::FIELD.area() - area - 6.4453).abs() < 0.01, "{area}");
        assert!(steepest[0] < 0.16 && steepest[1] < 0.222, "{steepest:?}");

        let mut length = [0.; 2];
        let mut links = 0;
        for link in s.surface.links() {
            if link.from != BED && link.to != BED {
                continue;
            }
            links += 1;
            let line = |c: &BoundaryChain| c.corners.iter().map(|&i| at(i)).collect::<Vec<_>>();
            let from = s.surface.boundary(link.from, link.from_edge.id).unwrap();
            let to = s.surface.boundary(link.to, link.to_edge.id).unwrap();
            let points = line(from);
            assert_eq!(points, line(to));
            for p in &points {
                assert_eq!([p[0], p[1]], [-402.5, 0.355]);
            }
            for part in &from.parts {
                let slot = part.forward.or(part.reverse).unwrap();
                assert_eq!(s.surface.edge(slot).unwrap().link, Some(link.id));
            }
            if link.from == BED {
                let [a, b] = [points[0], points[points.len() - 1]];
                length[usize::from(a[2] > 0.)] += f64::from(b[2] - a[2]);
            }
        }
        assert_eq!((links, length), (32, [167.5, 304.5]));
    }
}

/// The middle of an exposed edge, and a point 5 cm beyond it.
fn beyond(s: &Scene, slot: EdgeSlot) -> [Xz; 2] {
    let t = &s.surface.triangles()[slot.triangle as usize];
    let [a, b, c] = [0, 1, 2].map(|k| {
        let i = t.corners[(usize::from(slot.edge) + k) % 3];
        flat(s.surface.vertices()[i as usize])
    });
    let [dx, dz] = [b[0] - a[0], b[1] - a[1]];
    let mid = [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.];
    let side = (dx * (c[1] - a[1]) - dz * (c[0] - a[0])).signum();
    let d = 0.05 * side / dx.hypot(dz);
    [mid, [mid[0] + dz * d, mid[1] - dx * d]]
}

/// Nowhere does the ground just end: below the timber and the bank lies the
/// bed, and the bed itself ends at masonry or at the edge of the old floor.
#[test]
fn every_open_edge_lies_over_the_bed_or_against_a_wall() {
    for model in MODELS {
        let s = shore(model);
        let mut counts = [0; 3];
        for chain in s.surface.boundaries() {
            for part in &chain.parts {
                let slot = part.forward.or(part.reverse).unwrap();
                let points = beyond(s, slot);
                let [mid, out] = points;
                match (chain.support, chain.kind) {
                    (BED, EdgeKind::Wall) => {
                        let wall = s.quay.solids.iter().find(|v| {
                            let Footprint::Box(r) = &v.footprint else {
                                return false;
                            };
                            v.bottom_y < -2. && v.top_y > 0. && points.iter().any(|&p| r.covers(p))
                        });
                        assert!(wall.is_some(), "{mid:?}");
                        counts[1] += 1;
                    }
                    (BED, EdgeKind::Limit) => {
                        let ([x0, z0], [x1, z1]) = (bed::FIELD.min, bed::FIELD.max);
                        let [lo, hi] = bed::SHORE_Z;
                        let past = mid[0] == x1 && (mid[1] < lo || mid[1] > hi);
                        assert!(
                            mid[0] == x0 || mid[1] == z0 || mid[1] == z1 || past,
                            "{mid:?}"
                        );
                        counts[2] += 1;
                    }
                    (_, EdgeKind::Water) => {
                        let hit = s.surface.point_on(BED, out);
                        assert!(hit.is_some_and(|h| h.world_y < 0.355), "{mid:?} {hit:?}");
                        counts[0] += 1;
                    }
                    _ => {}
                }
            }
        }
        eprintln!("T7A_BED {model:?} over the bed, at a wall, at the limit: {counts:?}");
        assert!(counts.iter().all(|&n| n > 0));
    }
}

struct Trip<'a> {
    s: &'a Scene,
    body: Walker,
    now: Place,
}

impl<'a> Trip<'a> {
    fn new(s: &'a Scene, rig: &Rig, support: SupportId, start: Xz) -> Self {
        let xz = Vec2::from_array(start.map(|v| v as f32));
        let mut body = Walker::free(&rig.ground, support, xz, barrier(false, rig.gate));
        let now = body.roam(0, 0., false);
        let trip = Self { s, body, now };
        assert_eq!(trip.on(), Some(support));
        trip
    }

    fn on(&self) -> Option<SupportId> {
        self.now.on.map(|(support, _)| support)
    }

    fn feet(&self) -> f64 {
        f64::from(self.now.at.y) - HEIGHT / 2.
    }

    /// Forward for one step. The yaw is 0 towards lower Z, 90 out over the
    /// river. On the ground the body rests on the highest point below it.
    fn step(&mut self, yaw: f32, jump: bool) {
        let old = self.on();
        self.now = self.body.roam(1, yaw.to_radians(), jump);
        let Some((support, via)) = self.now.on else {
            return;
        };
        let at = [self.now.at.x, self.now.at.z].map(f64::from);
        let woods = self.s.plan.landings().iter().map(|l| l.keys.wood);
        let supports: Vec<_> = woods.chain([LAND, BED]).collect();
        let foot = cover(&self.s.surface, &supports, at, at, R);
        assert!(
            foot.area > 0. && (foot.hi - self.feet()).abs() < 5e-5,
            "{foot:?} under {:?}",
            self.now
        );
        // Between the bed and the land only over one of their own links.
        if old.is_some_and(|old| old != support) {
            let own = LINK..LINK + 32;
            assert!(via.is_none_or(|l| own.contains(&l.0)), "{:?}", self.now);
        }
    }

    /// Forward until the body is where the caller wants it. Returns what
    /// carried it on the way, None in the air.
    fn go(
        &mut self,
        yaw: f32,
        limit: usize,
        done: impl Fn(&Self) -> bool,
    ) -> Vec<Option<SupportId>> {
        let mut carried = vec![self.on()];
        for _ in 0..limit {
            self.step(yaw, false);
            if carried.last() != Some(&self.on()) {
                carried.push(self.on());
            }
            if done(self) {
                return carried;
            }
        }
        panic!("not there after {limit} steps: {:?} {carried:?}", self.now);
    }

    /// One ordinary jump with the forward key down, until it lands.
    fn leap(&mut self, yaw: f32) -> SupportId {
        self.step(yaw, true);
        assert_eq!(self.on(), None);
        for _ in 0..200 {
            self.step(yaw, false);
            if let Some(support) = self.on() {
                return support;
            }
        }
        panic!("still in the air: {:?}", self.now);
    }
}

#[test]
fn a_fall_from_either_end_of_the_quay_leads_ashore_over_the_slope() {
    for model in [Model::A, Model::Flat] {
        let s = shore(model);
        let rig = Rig::new(s, model, &s.surface);
        for (n, along, goal) in [(1, 180., 92.), (11, 0., -342.)] {
            let wood = s.landing(n).keys.wood;
            let start = deck_z(n);
            let mut trip = Trip::new(s, &rig, wood, [DECK_X, start]);
            let fall = trip.go(90., 400, |t| t.on() == Some(BED));
            assert_eq!(fall, [Some(wood), None, Some(BED)]);
            assert!((trip.feet() - bed::BED_Y).abs() < 1e-5, "{:?}", trip.now);
            let wade = trip.go(along, 800, |t| {
                (f64::from(t.now.at.z) - goal) * (goal - start) >= 0.
            });
            assert_eq!(wade, [Some(BED)]);
            // Out of the water, and then down into it again.
            let up = trip.go(-90., 900, |t| t.now.at.x >= -401.5);
            assert_eq!(up, [Some(BED), Some(LAND)]);
            assert!(trip.feet() > 0.3, "{:?}", trip.now);
            let down = trip.go(90., 900, |t| t.now.at.x <= -415.);
            assert_eq!(down, [Some(LAND), Some(BED)]);
        }
    }
}

/// The sheds, the arms and the decks leave short pieces of open bank with no
/// way along the water. Each of them can be climbed from the bench.
#[test]
fn an_ordinary_jump_leads_from_the_bench_to_every_open_bank() {
    let s = shore(Model::A);
    let rig = Rig::new(s, Model::A, &s.surface);
    let mut banks = 0;
    for solid in &s.quay.solids {
        let (Part::Bank(..), Footprint::Box(r)) = (solid.part, &solid.footprint) else {
            continue;
        };
        let z = (r.min[1] + r.max[1]) / 2.;
        let mut trip = Trip::new(s, &rig, BED, [-402.95, z]);
        assert!(trip.feet() < 0., "{:?}", trip.now);
        assert_eq!(trip.leap(-90.), LAND, "{:?}", solid.part);
        assert!((trip.feet() - 0.355).abs() < 5e-5, "{:?}", trip.now);
        banks += 1;
    }
    assert_eq!(banks, 23);
    // The bench is needed. In the deep water beside a deck the same jump
    // meets the edge of the slab and ends where it began.
    let mut trip = Trip::new(s, &rig, BED, [-428., deck_z(3)]);
    assert_eq!(trip.leap(-90.), BED);
    assert!(trip.now.at.x < -427.95, "{:?}", trip.now);
}

/// The pier of a crane stands alone in the river, with a narrow rim around
/// the mast. A jump from the deck can end there.
#[test]
fn the_pier_of_a_crane_carries_a_body_beside_its_mast() {
    let s = shore(Model::A);
    let rig = Rig::new(s, Model::A, &s.surface);
    let wood = s.landing(2).keys.wood;
    let mut trip = Trip::new(s, &rig, wood, [DECK_X, 36.4]);
    trip.go(90., 300, |t| t.now.at.x <= -426.5);
    trip.now = trip.body.roam(1, 90_f32.to_radians(), true);
    assert_eq!(trip.on(), None);
    for _ in 0..200 {
        trip.now = trip.body.roam(1, 90_f32.to_radians(), false);
        if trip.on().is_some() {
            break;
        }
    }
    let x = trip.now.at.x;
    assert_eq!(trip.on(), Some(wood), "{:?}", trip.now);
    assert!(
        (trip.feet() - 0.355).abs() < 5e-5 && x < -429.7 && x > -429.9,
        "{x}"
    );
    // Along the mast and off the rim, down into the water.
    for _ in 0..200 {
        trip.now = trip.body.roam(1, 180_f32.to_radians(), false);
    }
    assert_eq!(trip.on(), Some(BED));
}

/// Without the bed nothing stops the same fall. Without the links to the land
/// the slope ends at a closed edge.
#[test]
fn the_bed_and_its_links_are_what_leads_ashore() {
    let old = scene(Model::A, true);
    let rig = Rig::new(old, Model::A, &old.surface);
    let mut trip = Trip::new(old, &rig, old.landing(1).keys.wood, [DECK_X, deck_z(1)]);
    trip.go(90., 600, |t| t.feet() < -20.);
    assert_eq!(trip.on(), None);

    let s = shore(Model::A);
    let gate = river_plan(Model::A);
    let bare = ground(&s.plan, &gate, s.bed.as_ref(), Model::A, Edit::NoSlope).unwrap();
    let rig = Rig::new(s, Model::A, Box::leak(Box::new(bare)));
    let mut trip = Trip::new(s, &rig, BED, [-406., 95.]);
    for _ in 0..240 {
        trip.step(-90., false);
    }
    assert_eq!(trip.on(), Some(BED));
    let x = f64::from(trip.now.at.x);
    assert!((x - (BANK_X - R)).abs() < 1e-4, "{x}");
}

#[test]
fn the_slope_is_drawn_as_stone_and_the_bed_as_earth() {
    for model in [Model::A, Model::Flat] {
        let s = shore(model);
        let mesh = dry_mesh(s);
        let mut stone = Vec::new();
        for t in s.surface.triangles() {
            if t.support == BED && t.patch <= PATCH + 6 {
                stone.extend(t.corners.map(|i| s.surface.vertices()[i as usize]));
            }
        }
        let drawn = &mesh.groups[&dry::FinishMaterial::Fieldstone];
        let corners: Vec<_> = drawn
            .indices
            .iter()
            .map(|&i| drawn.positions[i as usize])
            .collect();
        assert_eq!(corners, stone);
        assert_eq!(mesh.groups.len(), 2);
    }
}

/// Ground that is fitted can miss the height of the decks by a hair. The host has
/// a bank all the same: the decks meet it at their own height, and nobody draws
/// the land a second time. With a dent in the bank, or without one, it is drawn.
#[test]
fn a_bank_close_to_the_decks_is_the_hosts_own() {
    let field = Terrain::new(Model::A).unwrap();
    let hill = |p: Vec2| field.sample([p.x, p.y].map(f64::from)).unwrap()[0] as f32;
    let near = |p: Vec2| hill(p) - 0.0001;
    let dented = |p: Vec2| hill(p) - if p.y < -484. { 0.3 } else { 0. };
    let bare = |p: Vec2| hill(p) - 0.355;
    let banks: [(&dyn Fn(Vec2) -> f32, bool); 3] = [(&near, false), (&dented, true), (&bare, true)];
    for (ground, drawn) in banks {
        let river = Serle::new(ground);
        let earth = &river.tops.groups[&dry::FinishMaterial::Ground].positions;
        assert_eq!(earth.iter().any(|p| p[0] > -402.), drawn);
        let mut met = 0;
        let faces = river.surface.triangles().iter();
        for face in faces.filter(|t| t.support == LAND) {
            for p in face.corners.map(|i| river.surface.vertices()[i as usize]) {
                if p[0] == -402.5 {
                    met += 1;
                    assert_eq!(p[1], 0.355, "{p:?}");
                }
            }
        }
        assert!(met > 50, "{met}");
        let solids = river.quay.solids.iter();
        let sheds = solids.filter(|s| matches!(s.part, Part::Shed(_)));
        assert_eq!(sheds.count(), 11);
    }
}

/// The terraced city has its bank at the height of the decks to the last bit, all the way
/// along the river. So the quays lie on its own land, and no strip is drawn over it.
#[test]
fn the_terraced_city_has_a_bank_of_its_own() {
    let field = Terrain::new(Model::City).unwrap();
    let ground = |p: Vec2| field.sample([p.x, p.y].map(f64::from)).unwrap()[0] as f32;
    for step in 0..=1780 {
        let z = -500. + 0.5 * step as f32;
        for x in [-402.5, -400.] {
            assert_eq!(ground(Vec2::new(x, z)), 0.355, "{x} {z}");
        }
    }
    let river = Serle::new(&ground);
    let earth = &river.tops.groups[&dry::FinishMaterial::Ground].positions;
    assert!(earth.iter().all(|p| p[0] <= -402.));
    let solids = river.quay.solids.iter();
    let sheds = solids.filter(|s| matches!(s.part, Part::Shed(_)));
    assert_eq!(sheds.count(), 11);
}

/// The whole river on its own, as the city draws it, has the very parts of
/// the wharves that share their surface with the street.
#[test]
fn the_river_alone_is_the_same_as_the_river_beside_the_street() {
    for model in MODELS {
        let terrain = Terrain::new(model).unwrap();
        let ground = |p: Vec2| terrain.sample([p.x, p.y].map(f64::from)).unwrap()[0] as f32;
        let alone = Serle::new(&ground);
        let s = shore(model);
        assert_eq!(alone.quay.solids.len(), s.quay.solids.len());
        for (a, b) in alone.quay.solids.iter().zip(&s.quay.solids) {
            assert_eq!((a.part, a.id, a.lid), (b.part, b.id, b.lid));
            assert_eq!((&a.footprint, a.bottom_y), (&b.footprint, b.bottom_y));
            // The question is asked in f32, one bit from the street's own.
            assert!((a.top_y - b.top_y).abs() < 1e-5, "{a:?} {b:?}");
        }
        let [a, b] = [&alone.quay.batches, &s.quay.batches];
        for (a, b) in [
            (&a.timber, &b.timber),
            (&a.dark_wood, &b.dark_wood),
            (&a.fieldstone, &b.fieldstone),
            (&a.terracotta, &b.terracotta),
            (&a.iron, &b.iron),
        ] {
            assert!(!a.is_empty());
            assert_eq!(a.indices, b.indices);
            assert_eq!(a.positions.len(), b.positions.len());
            for (p, q) in a.positions.iter().zip(&b.positions) {
                assert!((0..3).all(|k| (p[k] - q[k]).abs() < 1e-5), "{p:?} {q:?}");
            }
        }
        let bed = |t: &StreetSurface| {
            let own = t.triangles().iter().filter(|t| t.support == BED);
            own.map(|f| f.corners.map(|i| t.vertices()[i as usize]))
                .collect::<Vec<_>>()
        };
        assert_eq!(bed(&alone.surface), bed(&s.surface));

        // The host draws the land, unless the bank had to be raised above it.
        let earth = &alone.tops.groups[&dry::FinishMaterial::Ground].positions;
        let inland = earth.iter().any(|p| p[0] > -402.);
        assert_eq!(inland, model == Model::Flat);

        let mut world = CollisionWorld::default();
        alone.add_solids(&mut world);
        let count = world.solid_footprints_in_band(-10., 20.).len();
        assert_eq!(count, alone.quay.solids.len());
    }
}
