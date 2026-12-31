//! Timber galleries across the narrower streets. Where the two houses stand at
//! different heights the whole gallery climbs in one line from the lower to the
//! higher, over steps from end to end.

use super::{Ground, Lift};
use crate::city::{
    CityMaterials, CityMeshes, FacadeOpening, MeshData, OpeningKind, fronts,
    gator::Look,
    maren,
    plan::{self, Building, CityPlan},
    point_in_polygon, sluice, spawn_batch, spawn_mesh_named, spawn_rotated_box_named, stable_hash,
};
use crate::controller::CollisionWorld;
use bevy::prelude::*;

/// The middle of a gallery floor over the house's own zero.
const FLOOR_Y: f32 = 4.55;
const FLOOR_THICK: f32 = 0.26;
const DEPTH: f32 = 2.5;
const PARAPET_OUT: f32 = 1.13;
const PARAPET_THICK: f32 = 0.24;
/// The parapet and the roof, measured from the middle of the floor.
const PARAPET: [f32; 2] = [0.125, 1.975];
const ROOF_Y: f32 = 2.35;
const ROOF_THICK: f32 = 0.16;
const RIDGE_Y: f32 = 2.49;
const RIDGE_THICK: f32 = 0.14;
/// The size of the hood along the street.
const HOOD_DEPTH: f32 = 3.1;
/// Two houses this close in height share one level floor. Both ends are buried
/// in masonry, so nobody sees the half of it that each house is off by.
const LEVEL: f32 = 0.25;
const RISER: f32 = 0.18;
/// The walls and the hood of a climbing gallery lie this much higher over its
/// line than those of a level one over the floor. Every step then has the
/// headroom of a level floor.
const OVER_STEPS: f32 = 0.10;
/// The floor under the steps, from the line. It hides the lowest corner of
/// each step from the street and stays under the top of it.
const UNDER_STEPS: [f32; 2] = [-0.34, -0.08];
/// Least height from the ground to the underside of a gallery. One with less
/// lies inside the house it hangs on, where a road in the plan runs through
/// the house, and a corner of it could stick out through the wall.
pub(super) const HEADROOM: f32 = 2.1;

/// One gallery the plan calls for. Distances along it run from `shifted` in
/// the direction of `across`.
pub(super) struct GallerySpan<'a> {
    pub shifted: Vec2,
    pub street_dir: Vec2,
    pub across: Vec2,
    pub span: f32,
    pub road_width: f32,
    pub hash: u32,
    road: &'a str,
    /// The houses at the far and the near end.
    pub homes: [&'a str; 2],
}

/// Every gallery in the city. A gallery only spawns where a building of two
/// storeys or more actually stands on each side, so every one is seated in
/// masonry rather than floating.
pub(super) fn plan_galleries(plan: &CityPlan) -> Vec<GallerySpan<'_>> {
    let tall_building_at = |point: Vec2| -> Option<&Building> {
        plan.buildings.iter().find(|building| {
            building.levels >= 2
                && building.use_name != "bridge"
                && point_in_polygon(point, &building.polygon)
        })
    };
    let mut galleries = Vec::new();
    for road in &plan.roads {
        if !(2.0..=5.5).contains(&road.width_m) {
            continue;
        }
        for (segment_index, pair) in road.points.windows(2).enumerate() {
            let a = Vec2::from_array(pair[0]);
            let b = Vec2::from_array(pair[1]);
            let length = a.distance(b);
            if length < 12.0 {
                continue;
            }
            let hash = stable_hash(&format!("gallery-{}-{segment_index}", road.id));
            if hash % 2 != 0 {
                continue;
            }
            let t = 0.3 + (hash % 41) as f32 / 100.0;
            let center = a.lerp(b, t);
            let street_dir = (b - a) / length;
            let across = Vec2::new(-street_dir.y, street_dir.x);
            // Both flanks must carry a tall building right at the street edge;
            // façades sit at varying setbacks, so probe outward until one is
            // found and seat the gallery that deep into it.
            let seat = |side: f32| {
                [0.7_f32, 1.6, 2.6].into_iter().find_map(|extra| {
                    tall_building_at(center + across * side * (road.width_m * 0.5 + extra))
                        .map(|building| (extra, building.id.as_str()))
                })
            };
            let (Some((seat_a, home_a)), Some((seat_b, home_b))) = (seat(1.0), seat(-1.0)) else {
                continue;
            };
            let shift = (seat_a - seat_b) * 0.5;
            galleries.push(GallerySpan {
                shifted: center + across * shift,
                street_dir,
                across,
                span: road.width_m + seat_a + seat_b + 1.6,
                road_width: road.width_m,
                hash,
                road: &road.name,
                homes: [home_a, home_b],
            });
        }
    }
    galleries
}

/// Those that are built. One inside a solid house is never seen, but the Old Sluice is cut back
/// at the front now, and the hood of the one inside it lay across the gate like a bar. Two more
/// would hang in the air over the churchyard of Saint Maren's.
pub(super) fn standing<'a>(plan: &'a CityPlan, ground: Ground, lift: Lift) -> Vec<GallerySpan<'a>> {
    let mut galleries = plan_galleries(plan);
    let open = [sluice::HOUSE, maren::CHURCH].map(|house| [house; 2]);
    galleries.retain(|gallery| {
        gallery.headroom(ground, lift) >= HEADROOM && !open.contains(&gallery.homes)
    });
    galleries
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Part {
    Floor,
    Step,
    Parapet,
    Roof,
    Ridge,
}

/// One box of a gallery. `along` is its two limits along the gallery and `y`
/// those in height where it starts. At its other end it is `climb` higher.
/// `out` is its middle along the street and `depth` its size there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Piece {
    pub part: Part,
    pub along: [f32; 2],
    pub y: [f32; 2],
    pub climb: f32,
    pub out: f32,
    pub depth: f32,
}

/// The middle of the floor of one gallery at its two ends, in the gallery's
/// own direction. The ends are level with each other or with their houses.
#[derive(Clone, Copy, Debug)]
pub(super) struct Deck {
    pub ends: [f32; 2],
    half: f32,
}

impl GallerySpan<'_> {
    /// From the ground under its middle to its underside.
    pub fn headroom(&self, ground: Ground, lift: Lift) -> f32 {
        self.deck(lift).side(0.0)[0] - ground(self.shifted)
    }

    pub fn deck(&self, lift: Lift) -> Deck {
        let [far, near] = self.homes.map(|id| lift(id) + FLOOR_Y);
        let ends = if (far - near).abs() <= LEVEL {
            [(far + near) * 0.5; 2]
        } else {
            [near, far]
        };
        Deck {
            ends,
            half: self.span * 0.5,
        }
    }
}

impl Deck {
    pub fn risers(&self) -> usize {
        ((self.ends[1] - self.ends[0]).abs() / RISER).ceil() as usize
    }

    /// The straight line from the one floor to the other.
    fn line(&self, along: f32) -> f32 {
        let [near, far] = self.ends;
        near + (far - near) * (along + self.half) / (self.half * 2.0)
    }

    /// The floor that the walls and the hood stand over at this distance.
    pub fn floor_at(&self, along: f32) -> f32 {
        let over = if self.risers() > 0 { OVER_STEPS } else { 0.0 };
        self.line(along) + over
    }

    /// The underside of the floor and the top of the walls at this distance.
    fn side(&self, along: f32) -> [f32; 2] {
        let under = match self.risers() {
            0 => -FLOOR_THICK * 0.5,
            _ => UNDER_STEPS[0],
        };
        [self.line(along) + under, self.floor_at(along) + PARAPET[1]]
    }

    pub fn pieces(&self) -> Vec<Piece> {
        let mut pieces = Vec::new();
        let half = self.half;
        let climbs = self.risers() > 0;
        // Everything but the steps follows the line from end to end.
        let mut add = |part, past: f32, base: f32, y: [f32; 2], out: f32, depth: f32| {
            let [from, to] = [-half - past, half + past].map(|along| self.line(along));
            pieces.push(Piece {
                part,
                along: [-half - past, half + past],
                y: y.map(|y| from + base + y),
                climb: to - from,
                out,
                depth,
            });
        };
        let slab = |y: f32, thick: f32| [y - thick * 0.5, y + thick * 0.5];
        let floor = if climbs {
            UNDER_STEPS
        } else {
            slab(0.0, FLOOR_THICK)
        };
        let over = if climbs { OVER_STEPS } else { 0.0 };

        add(Part::Floor, 0.0, 0.0, floor, 0.0, DEPTH);
        // Half-timbered parapet walls. Over steps they go down to the floor
        // that lies under those.
        let foot = if climbs { floor[1] - over } else { PARAPET[0] };
        for side in [-1.0, 1.0] {
            add(
                Part::Parapet,
                0.0,
                over,
                [foot, PARAPET[1]],
                side * PARAPET_OUT,
                PARAPET_THICK,
            );
        }
        // A slate hood.
        let roof = slab(ROOF_Y, ROOF_THICK);
        add(Part::Roof, 0.3, over, roof, 0.0, HOOD_DEPTH);
        let ridge = slab(RIDGE_Y, RIDGE_THICK);
        add(Part::Ridge, 0.3, over, ridge, 0.0, 1.1);

        let risers = self.risers();
        if climbs {
            // The first and the last step are level with the two houses.
            let tread = half * 2.0 / (risers + 1) as f32;
            let rise = (self.ends[1] - self.ends[0]) / risers as f32;
            for step in 0..=risers {
                let start = -half + tread * step as f32;
                pieces.push(Piece {
                    part: Part::Step,
                    along: [start, start + tread],
                    y: slab(self.ends[0] + rise * step as f32, FLOOR_THICK),
                    climb: 0.0,
                    out: 0.0,
                    // Between the parapets, which close off its ends.
                    depth: DEPTH - PARAPET_THICK * 2.0,
                });
            }
        }
        pieces
    }
}

/// The part of a house wall that a gallery runs into: its limits along the wall
/// `edge`, and in height over the house's own zero.
pub(in crate::city) struct Junction<'a> {
    pub house: &'a str,
    edge: usize,
    along: [f32; 2],
    y: [f32; 2],
    /// The top of the hood over the house's own zero, at the higher side.
    hood: f32,
}

/// Where the galleries run into the walls of their houses. Most of those that hang on
/// a single house lie inside it, but some come out through a wall.
pub(in crate::city) fn junctions<'a>(
    plan: &'a CityPlan,
    ground: Ground,
    lift: Lift,
) -> Vec<Junction<'a>> {
    let mut found = Vec::new();
    for gallery in plan_galleries(plan) {
        if gallery.headroom(ground, lift) < HEADROOM {
            continue;
        }
        let deck = gallery.deck(lift);
        // The wall on the street looks back along the gallery. That of a house which
        // holds the middle of it looks out along it.
        let back = if gallery.homes[0] == gallery.homes[1] {
            -1.0
        } else {
            1.0
        };
        for (house, side) in gallery.homes.into_iter().zip([1.0, -1.0]) {
            let mut buildings = plan.buildings.iter();
            let building = buildings
                .find(|b| b.id == house)
                .expect("a house at each end");
            let ring = &building.polygon;
            for edge in 0..ring.len() {
                let [a, b] = [ring[edge], ring[(edge + 1) % ring.len()]].map(Vec2::from_array);
                let way = (b - a).normalize_or_zero();
                let outward = -way.perp() * plan::signed_area(ring).signum();
                if outward.dot(gallery.across) * side * back > -0.5 {
                    continue;
                }
                // How far along the gallery, and along the wall, its two sides meet the wall.
                let meets = [-0.5, 0.5].map(|out| {
                    let from = gallery.shifted + gallery.street_dir * (DEPTH * out);
                    let reach = (a - from).perp_dot(way) / gallery.across.perp_dot(way);
                    (reach, (from + gallery.across * reach - a).dot(way))
                });
                let along = [meets[0].1.min(meets[1].1), meets[0].1.max(meets[1].1)];
                let inside = |(reach, _): (f32, f32)| (0.0..deck.half).contains(&(reach * side));
                if !meets.into_iter().any(inside) || along[1] < 0.0 || along[0] > a.distance(b) {
                    continue;
                }
                let sides = meets.map(|(reach, _)| deck.side(reach).map(|y| y - lift(house)));
                let [one, other] = meets.map(|(reach, _)| deck.floor_at(reach) - lift(house));
                found.push(Junction {
                    house,
                    edge,
                    along,
                    y: [sides[0][0].min(sides[1][0]), sides[0][1].max(sides[1][1])],
                    hood: one.max(other) + RIDGE_Y + RIDGE_THICK * 0.5,
                });
            }
        }
    }
    found
}

impl Junction<'_> {
    /// Wall up a window behind the gallery, and one so close above it that the
    /// hood hides half of it from the street. Take the shutters from one so
    /// close beside it that they would open into its wall.
    pub fn clear(&self, openings: &mut [Vec<FacadeOpening>]) {
        /// Sills and lintels, with a little to spare.
        const FRAME: f32 = 0.12;
        /// Least wall between the hood and a window. A level gallery leaves 0.56 m.
        const OVER_HOOD: f32 = 0.30;
        let meets = |window: &FacadeOpening, half: f32| {
            window.along + half > self.along[0]
                && window.along - half < self.along[1]
                && window.max_y() + FRAME > self.y[0]
                && window.min_y() - FRAME < self.y[1]
        };
        let wider = (HOOD_DEPTH - DEPTH) * 0.5;
        let hidden = |window: &FacadeOpening| {
            let half = window.width * 0.5 + FRAME + wider;
            window.along + half > self.along[0]
                && window.along - half < self.along[1]
                && (self.y[1]..self.hood + OVER_HOOD).contains(&window.min_y())
        };
        let row = &mut openings[self.edge];
        row.retain(|opening| {
            !matches!(opening.kind, OpeningKind::Window { .. })
                || !meets(opening, opening.width * 0.5 + FRAME) && !hidden(opening)
        });
        for window in row {
            if window.kind == (OpeningKind::Window { shutters: true })
                && meets(window, window.width + FRAME)
            {
                window.kind = OpeningKind::Window { shutters: false };
            }
        }
    }
}

/// A piece that climbs, with upright ends. X runs along the gallery from its
/// middle, Y up from the world's zero and Z against `street_dir`.
fn climbing(piece: &Piece) -> MeshData {
    // The metres that one picture covers along the gallery and across it. The
    // planks of the floor, which run up their picture, are laid along it.
    let (scale, planks) = match piece.part {
        Part::Floor | Part::Step => (Vec2::splat(2.5), true),
        Part::Parapet | Part::Roof | Part::Ridge => (Vec2::splat(3.5), false),
    };
    let [near, far] = piece.along;
    let [low, high] = piece.y;
    let [back, front] = [-0.5, 0.5].map(|half| piece.depth * half - piece.out);
    let at = |x: f32, y: f32, z: f32| {
        let climb = if x == far { piece.climb } else { 0.0 };
        Vec3::new(x, y + climb, z)
    };
    let tall = high - low;
    let mut mesh = MeshData::default();
    for (points, across) in [
        (
            [
                at(near, low, front),
                at(far, low, front),
                at(far, high, front),
                at(near, high, front),
            ],
            tall,
        ),
        (
            [
                at(far, low, back),
                at(near, low, back),
                at(near, high, back),
                at(far, high, back),
            ],
            tall,
        ),
        (
            [
                at(near, high, front),
                at(far, high, front),
                at(far, high, back),
                at(near, high, back),
            ],
            piece.depth,
        ),
        (
            [
                at(near, low, back),
                at(far, low, back),
                at(far, low, front),
                at(near, low, front),
            ],
            piece.depth,
        ),
        // The two ends are inside the houses.
        (
            [
                at(far, low, front),
                at(far, low, back),
                at(far, high, back),
                at(far, high, front),
            ],
            tall,
        ),
        (
            [
                at(near, low, back),
                at(near, low, front),
                at(near, high, front),
                at(near, high, back),
            ],
            tall,
        ),
    ] {
        let normal = (points[1] - points[0]).cross(points[3] - points[0]);
        let uv = |i: usize, across: f32| {
            let uv = Vec2::new(points[i].x - near, across) / scale;
            if planks { uv.yx() } else { uv }
        };
        let uvs = [uv(0, 0.0), uv(1, 0.0), uv(2, across), uv(3, across)];
        mesh.quad(points, normal.normalize(), uvs);
    }
    mesh
}

/// The walls of the galleries in one mesh of plaster and one of oak. Each has the colours of the
/// house at its near end.
#[derive(Default)]
pub(super) struct Walls {
    pub plaster: MeshData,
    pub oak: MeshData,
}

impl Walls {
    /// How far the plaster lies behind the faces of its timbers.
    const BEHIND: f32 = 0.045;
    /// The metres that one picture covers.
    const PICTURE: f32 = 3.5;

    /// A wall as it is framed: a sill, a rail and a plate from house to house, posts between them that
    /// go on up to the hood and carry it, and a brace here and there. One sees all of it from either
    /// side.
    pub fn frame(&mut self, gallery: &GallerySpan, wall: &Piece, look: &Look) {
        let [from, to] = wall.along;
        let [foot, head] = wall.y;
        // A place in the wall: along the gallery, how high where that starts, and how far to the street.
        let at = |along: f32, y: f32, out: f32| {
            let plan =
                gallery.shifted + gallery.across * along + gallery.street_dir * (wall.out + out);
            let climb = wall.climb * (along - from) / (to - from);
            Vec3::new(plan.x, y + climb, plan.y)
        };
        let half = wall.depth * 0.5;
        let street = Vec3::new(gallery.street_dir.x, 0.0, gallery.street_dir.y);

        self.plaster.set_brush(look.wash);
        // No two galleries show the same stain.
        let stain = Vec2::new(gallery.hash as f32 % 7.0, gallery.hash as f32 % 11.0) / 11.0;
        for side in [-1.0, 1.0] {
            let out = side * (half - Self::BEHIND);
            let corners = [[from, foot], [to, foot], [to, head], [from, head]];
            self.plaster.facing_quad(
                corners.map(|[along, y]| at(along, y, out)),
                street * side,
                corners.map(|[along, y]| {
                    stain + Vec2::new(along, -at(along, y, out).y) / Self::PICTURE
                }),
            );
        }

        self.oak.set_brush(look.oak);
        // A timber through the wall between two of its ends, each with its two corners.
        let mut timber = |[start, end]: [[[f32; 2]; 2]; 2], into: f32| {
            let origin = at(start[0][0], start[0][1], 0.0);
            let lengthwise = (at(end[0][0], end[0][1], 0.0) - origin).normalize();
            // The grain runs along the timber, whichever way that goes.
            let grain = |place: Vec3, across: Vec3| {
                let from = place - origin;
                Vec2::new(from.dot(across), from.dot(lengthwise)) / Self::PICTURE
            };
            let deep = half - into;
            let corners = [start[0], start[1], end[1], end[0]];
            for side in [-1.0, 1.0] {
                let face = corners.map(|[along, y]| at(along, y, side * deep));
                let across = lengthwise.cross(street);
                self.oak
                    .facing_quad(face, street * side, face.map(|at| grain(at, across)));
            }
            let middle = corners.map(|[along, y]| at(along, y, 0.0));
            let middle = middle.into_iter().sum::<Vec3>() / 4.0;
            for k in 0..2 {
                let [a, b] =
                    [start[k], end[k]].map(|[along, y]| [-deep, deep].map(|out| at(along, y, out)));
                let face = (b[0] - a[0]).cross(a[1] - a[0]).normalize();
                let away = face * (a[0] - middle).dot(face).signum();
                let edge = [a[0], a[1], b[1], b[0]];
                self.oak
                    .facing_quad(edge, away, edge.map(|at| grain(at, street)));
            }
        };
        let rail = foot + (head - foot) * 0.46;
        for [low, high, into] in [
            [foot, foot + 0.24, 0.0],
            [rail, rail + 0.13, 0.012],
            [head - 0.18, head, 0.0],
        ] {
            timber([from, to].map(|along| [[along, low], [along, high]]), into);
        }
        // The posts carry the hood, whose underside is so far over the wall.
        let hood = head + ROOF_Y - ROOF_THICK * 0.5 - PARAPET[1];
        let panels = ((to - from) / 1.15).round().max(3.0) as usize;
        let post = |k: usize| from + (to - from) * k as f32 / panels as f32;
        for k in 0..=panels {
            let sides = [post(k) - 0.075, post(k) + 0.075];
            timber([foot, hood].map(|y| sides.map(|along| [along, y])), 0.006);
        }
        for k in (0..panels).filter(|k| (gallery.hash >> k) % 3 == 0) {
            // From the foot of the one post up to the rail at the other.
            let (mut low, mut high) = (post(k) + 0.075, post(k + 1) - 0.075);
            if (gallery.hash >> (k + 5)) & 1 == 0 {
                std::mem::swap(&mut low, &mut high);
            }
            let wide = 0.14 * (high - low).signum();
            timber(
                [
                    [[low, foot + 0.24], [low + wide, foot + 0.24]],
                    [[high - wide, rail], [high, rail]],
                ],
                0.02,
            );
        }
        for mesh in [&mut self.plaster, &mut self.oak] {
            mesh.reset_brush();
        }
    }
}

/// Timber galleries spanning the narrower streets at first-floor height — the
/// bridges full of onlookers in `the_bellstand_001.png`.
#[allow(clippy::too_many_arguments)]
pub(in crate::city) fn build_street_galleries(
    commands: &mut Commands,
    assets: &mut Assets<Mesh>,
    meshes: &CityMeshes,
    materials: &CityMaterials,
    plan: &CityPlan,
    collision_world: &mut CollisionWorld,
    ground: Ground,
    lift: Lift,
) {
    let galleries = standing(plan, ground, lift);
    let mut walls = Walls::default();
    for gallery in &galleries {
        let near = plan.buildings.iter().find(|b| b.id == gallery.homes[1]);
        let look = Look::of(near.expect("a house at each end"));
        let yaw = (-gallery.across.y).atan2(gallery.across.x);
        let mut pieces = gallery.deck(lift).pieces();
        // Between two fronts the walls are made with those, of the same size.
        if fronts::walls_the_way(gallery.homes) {
            pieces.retain(|piece| piece.part != Part::Parapet);
        }
        for piece in pieces {
            let (material, name) = match piece.part {
                Part::Floor => (
                    &materials.timber,
                    format!("Street gallery over {}", gallery.road),
                ),
                Part::Step => (&materials.timber, "Street gallery step".into()),
                Part::Parapet => {
                    walls.frame(gallery, &piece, &look);
                    continue;
                }
                Part::Roof => (&materials.slate, "Street gallery roof".into()),
                Part::Ridge => (&materials.slate, "Street gallery roof ridge".into()),
            };
            if piece.climb != 0.0 {
                let middle = Vec3::new(gallery.shifted.x, 0.0, gallery.shifted.y);
                spawn_mesh_named(
                    commands,
                    &assets.add(climbing(&piece).into_mesh()),
                    material,
                    Transform::from_translation(middle).with_rotation(Quat::from_rotation_y(yaw)),
                    name,
                );
                continue;
            }
            let [a, b] = piece.along;
            let at =
                gallery.shifted + gallery.across * ((a + b) * 0.5) + gallery.street_dir * piece.out;
            let center = Vec3::new(at.x, (piece.y[0] + piece.y[1]) * 0.5, at.y);
            let size = Vec3::new(b - a, piece.y[1] - piece.y[0], piece.depth);
            spawn_rotated_box_named(commands, meshes, material, center, size, yaw, name);
            if matches!(piece.part, Part::Floor | Part::Step) {
                crate::city::add_rotated_box_collider_at(collision_world, center, size, yaw);
            }
        }
    }
    let Walls { plaster, oak } = walls;
    spawn_batch(
        commands,
        assets,
        &materials.plaster,
        plaster,
        "Street gallery walls",
    );
    spawn_batch(
        commands,
        assets,
        &materials.timber,
        oak,
        "Street gallery timbers",
    );
    info!("spanned {} street galleries", galleries.len());
}
