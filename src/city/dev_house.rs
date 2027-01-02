//! The dev building (M5): the two-storey block whose stair, gallery and upper
//! rooms are the `dev_` part of `assets/world/rooms.json`. It stands in the
//! open Bell and Sluice yard between the `east_inner_wall` road and the east
//! curtain wall, where no route, place, home, shelter or resident spot depends
//! on the ground. North is +x and west is +z, so the gallery runs along the
//! west face.
//!
//! The ground storey is one solid mass in the walk band, so the nav bake
//! carves it out like any building, and its top is the upper floor. The
//! stair's treads stand on the ground and are carved with it. The gallery, its
//! rail, the upper walls and the roof all start above head height, so the
//! street under the gallery stays walkable. The block's outline, floor, eaves
//! and walls are read off its spaces, and doorways are cut where rooms.json
//! puts their jambs.
//!
//! The doors and furniture here are every building's: each rooms.json doorway
//! hangs a leaf that is never in the collision world (a [`DynamicBarrier`]
//! stops the player while the door is shut), and each piece of its furniture
//! (M6) is drawn and collided as its box, above the band the bake reads. Those of
//! a house that stands askew (`frame`) are drawn and collided by that house:
//! `hungry_ox/loft.rs` paints the leaves of the loft over the Hungry Ox.

use bevy::prelude::*;
use cathedral_sim::{
    custody::CUSTODY_TETHER_M,
    rooms::{DoorState, ROOMS_JSON, Rooms, Threshold},
};

use super::{CityMaterials, CityMeshes, hungry_ox, spawn_box_named, spawn_mesh_named};
use crate::{
    controller::{CollisionWorld, DynamicBarrier, PlayerController},
    ground::Land,
    smart_actors::{actors::ActorView, custody::PlayerCustodyState, model::WorldMirror},
};

const WALL_M: f32 = 0.3;
const DOOR_HEIGHT_M: f32 = 2.2;

/// The stair and the gallery share one band against the west face.
const STAIR_OUTER_Z: f32 = -452.6;
const RISERS: usize = 18;
const RISE_M: f32 = 0.175;
const GOING_M: f32 = 0.28;
const GALLERY_DEPTH_M: f32 = 0.15;
const RAIL_HEIGHT_M: f32 = 1.0;
const RAIL_M: f32 = 0.08;

const LEAF_M: f32 = 0.06;
/// What a leaf leaves of its doorway, all round, so it never touches a jamb.
const LEAF_GAP_M: f32 = 0.03;
/// Those of the new rooms of the Hungry Ox hang at the face of the wall and lie so far over the frame, all round. The room
/// behind is not drawn while they are shut, and one would look past it at the sky.
const LAPS_M: f32 = 0.01;
/// How far past the tether's reach a held player still has a shut door opened
/// for them.
const HELD_SLACK_M: f64 = 0.5;

enum Part {
    Storey,
    Tread,
    Gallery,
    Rail,
    Wall,
    Roof,
    Furniture,
}

/// Every solid of the building and of rooms.json's furniture, as `(min, max)`
/// boxes: exactly what [`build_dev_house`] puts in the collision world, and
/// what the tests walk.
pub(crate) fn dev_house_solids() -> Vec<(Vec3, Vec3)> {
    parts()
        .into_iter()
        .map(|(_, min, max)| (min, max))
        .collect()
}

/// rooms.json with this building's spaces only, for its boxes and jambs: the
/// space indices its doors and furniture carry still count the whole file's.
fn dev_rooms() -> Rooms {
    let mut rooms = Rooms::parse(ROOMS_JSON).expect("the shipped rooms.json parses");
    rooms.spaces.retain(|space| space.id.starts_with("dev_"));
    rooms
}

/// The box round the building's spaces, which is its upper storey: its south
/// face, upper floor and east face at `min`, its north face, eaves and
/// west (gallery) face at `max`.
fn block(rooms: &Rooms) -> (Vec3, Vec3) {
    rooms
        .spaces
        .iter()
        .fold((Vec3::MAX, Vec3::MIN), |(min, max), space| {
            (min.min(space.min.as_vec3()), max.max(space.max.as_vec3()))
        })
}

/// Every line a wall running along `axis` stands on, in order: wherever one of
/// the building's spaces ends across it, so the block's faces and the partition
/// where two spaces meet.
fn wall_lines(rooms: &Rooms, axis: Axis) -> Vec<f32> {
    let mut lines: Vec<f32> = rooms
        .spaces
        .iter()
        .flat_map(|space| {
            [space.min, space.max].map(|corner| match axis {
                Axis::X => corner.z as f32,
                Axis::Z => corner.x as f32,
            })
        })
        .collect();
    lines.sort_by(f32::total_cmp);
    lines.dedup();
    lines
}

fn parts() -> Vec<(Part, Vec3, Vec3)> {
    let rooms = dev_rooms();
    let (lo, hi) = block(&rooms);
    let mut parts = vec![(
        Part::Storey,
        Vec3::new(lo.x, 0.0, lo.z),
        Vec3::new(hi.x, lo.y, hi.z),
    )];

    // Solid treads from the ground, rising north; the last one is level with
    // the gallery.
    for step in 0..RISERS {
        parts.push((
            Part::Tread,
            Vec3::new(lo.x + GOING_M * step as f32, 0.0, hi.z),
            Vec3::new(
                lo.x + GOING_M * (step + 1) as f32,
                RISE_M * (step + 1) as f32,
                STAIR_OUTER_Z,
            ),
        ));
    }
    let landing_x = lo.x + GOING_M * RISERS as f32;
    parts.push((
        Part::Gallery,
        Vec3::new(landing_x, lo.y - GALLERY_DEPTH_M, hi.z),
        Vec3::new(hi.x, lo.y, STAIR_OUTER_Z),
    ));
    parts.push((
        Part::Rail,
        Vec3::new(landing_x, lo.y, STAIR_OUTER_Z - RAIL_M),
        Vec3::new(hi.x, lo.y + RAIL_HEIGHT_M, STAIR_OUTER_Z),
    ));
    parts.push((
        Part::Rail,
        Vec3::new(hi.x - RAIL_M, lo.y, hi.z + WALL_M * 0.5),
        Vec3::new(hi.x, lo.y + RAIL_HEIGHT_M, STAIR_OUTER_Z - RAIL_M),
    ));

    // The end walls run the block's full depth; the long walls and the
    // partition fit between them.
    let half = WALL_M * 0.5;
    let (depth_lo, depth_hi) = (lo.z - half, hi.z + half);
    let (run_lo, run_hi) = (lo.x + half, hi.x - half);
    for x in wall_lines(&rooms, Axis::Z) {
        wall(&mut parts, &rooms, Axis::Z, x, depth_lo, depth_hi);
    }
    for z in wall_lines(&rooms, Axis::X) {
        wall(&mut parts, &rooms, Axis::X, z, run_lo, run_hi);
    }
    parts.push((
        Part::Roof,
        Vec3::new(lo.x - half, hi.y, depth_lo),
        Vec3::new(hi.x + half, hi.y + 0.25, depth_hi),
    ));
    // Every piece of furniture (M6), each the box rooms.json gives it.
    for piece in rooms.furniture.iter().filter(|piece| piece.frame.is_none()) {
        parts.push((Part::Furniture, piece.min.as_vec3(), piece.max.as_vec3()));
    }
    parts
}

/// The direction a wall runs in.
#[derive(Clone, Copy)]
enum Axis {
    X,
    Z,
}

/// An upper wall centred on `line`, running from `lo` to `hi` and from the
/// upper floor to the eaves, with a doorway and its lintel wherever a
/// rooms.json threshold's jambs stand on that line.
fn wall(
    parts: &mut Vec<(Part, Vec3, Vec3)>,
    rooms: &Rooms,
    axis: Axis,
    line: f32,
    lo: f32,
    hi: f32,
) {
    let half = WALL_M * 0.5;
    let (floor_y, eaves_y) = {
        let (min, max) = block(rooms);
        (min.y, max.y)
    };
    let piece = |from: f32, to: f32, bottom: f32| match axis {
        Axis::X => (
            Part::Wall,
            Vec3::new(from, bottom, line - half),
            Vec3::new(to, eaves_y, line + half),
        ),
        Axis::Z => (
            Part::Wall,
            Vec3::new(line - half, bottom, from),
            Vec3::new(line + half, eaves_y, to),
        ),
    };
    let mut doorways: Vec<(f32, f32)> = rooms
        .thresholds
        .iter()
        .filter_map(|threshold| {
            let [a, b] = threshold.jambs.map(|[x, z]| match axis {
                Axis::X => (x as f32, z as f32),
                Axis::Z => (z as f32, x as f32),
            });
            ((a.1 - line).abs() < 0.01 && (b.1 - line).abs() < 0.01)
                .then(|| (a.0.min(b.0), a.0.max(b.0)))
        })
        .collect();
    doorways.sort_by(|a, b| a.0.total_cmp(&b.0));

    let mut from = lo;
    for (jamb_lo, jamb_hi) in doorways {
        parts.push(piece(from, jamb_lo, floor_y));
        parts.push(piece(jamb_lo, jamb_hi, floor_y + DOOR_HEIGHT_M));
        from = jamb_hi;
    }
    parts.push(piece(from, hi, floor_y));
}

/// One door of the rooms layer: where its leaf hangs shut, and where it hangs
/// swung open on its first jamb into the space on its threshold's
/// `between[1]` side, which for every shipped door is the room further in.
#[derive(Component, Debug)]
pub(crate) struct DoorLeaf {
    pub(crate) door: Threshold,
    shut: Transform,
    open: Transform,
}

impl DoorLeaf {
    /// Whether it stands open, hanging so.
    pub(crate) fn is_open(&self, hangs: &Transform) -> bool {
        hangs.rotation == self.open.rotation
    }
}

/// The barrier in a door's doorway, by the door's id. It is not on the leaf's
/// entity, because a barrier stands at its own transform and a leaf swings
/// open over a keyholder going through a locked door while the lock still
/// stops the player.
#[derive(Component, Debug)]
pub(crate) struct DoorBarrier(pub(crate) String);

/// Every rooms.json door that somebody can shut, as a leaf hanging shut, and the barrier in its
/// doorway that stops the player while the door is shut: the doorway's width
/// and height, the wall's depth.
pub(crate) fn door_leaves() -> Vec<(
    (DoorLeaf, Transform),
    (DoorBarrier, DynamicBarrier, Transform),
)> {
    let rooms = Rooms::parse(ROOMS_JSON).expect("the shipped rooms.json parses");
    rooms
        .thresholds
        .into_iter()
        .filter(|door| !door.gap)
        .map(|door| {
            let [hinge, latch] = door
                .jambs
                .map(|[x, z]| Vec3::new(x as f32, door.floor_y as f32, z as f32));
            let width = hinge.distance(latch);
            let hinge_y = door.floor_y as f32;
            let along = (latch - hinge) / width;
            // Those of the new rooms of the Hungry Ox hang at the face of the wall.
            let hung = hungry_ox::rooms::hung(&door.id);
            let high = (hung.as_ref().map(|hung| hung.high))
                .or_else(|| hungry_ox::loft::doorway(&door.id))
                .unwrap_or(DOOR_HEIGHT_M);
            // `between[1]`'s side of the wall, where `Rooms::parse` probes
            // against the jamb line's normal.
            let inward = Vec3::new(along.z, 0.0, -along.x);
            let gap = if hung.is_some() { -LAPS_M } else { LEAF_GAP_M };
            let hang = |hinge: Vec3, direction: Vec3| {
                Transform::from_translation(
                    hinge + direction * width * 0.5 + Vec3::Y * high * 0.5,
                )
                .with_rotation(Quat::from_rotation_y((-direction.z).atan2(direction.x)))
                .with_scale(Vec3::new(
                    width - 2.0 * gap,
                    high - 2.0 * gap,
                    LEAF_M,
                ))
            };
            let (shut, open) = match hung {
                Some(hung) => {
                    let hang = |[hinge, end]: [Vec2; 2]| {
                        let [hinge, end] = [hinge, end].map(|at| at.extend(hinge_y).xzy());
                        hang(hinge, (end - hinge).normalize())
                    };
                    (hang(hung.shut), hang(hung.open))
                }
                None => (hang(hinge, along), hang(hinge, inward)),
            };
            let barrier = DynamicBarrier {
                half_size: Vec3::new(
                    along.x.abs() * width + inward.x.abs() * WALL_M,
                    high,
                    along.z.abs() * width + inward.z.abs() * WALL_M,
                ) * 0.5,
                active: true,
            };
            let doorway = (
                DoorBarrier(door.id.clone()),
                barrier,
                Transform::from_translation(hinge + along * width * 0.5 + Vec3::Y * high * 0.5),
            );
            ((DoorLeaf { door, shut, open }, shut), doorway)
        })
        .collect()
}

/// Run [`sync_door_leaves`] after the frame's teleports and before its fixed
/// steps. A load swaps the mirror's doors and teleports the player in one
/// `PostUpdate`, so the first step of the next frame already meets the loaded
/// doors, not the replaced world's.
pub(crate) fn add_door_sync(app: &mut App) {
    app.add_systems(
        RunFixedMainLoop,
        sync_door_leaves
            .in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop)
            .after(crate::controller::apply_teleports),
    );
}

/// Hang every leaf open or shut, at once, and let the player through the
/// doorways that are open to them. The player passes a door the sim has open,
/// and one shut but not locked while somebody stands in its doorway or while
/// the law has hold of the player close by, so an escort is never stopped by a
/// leaf the officer walked through. A locked door stops the player whoever
/// stands in it; its leaf still swings while somebody does, which is how a
/// keyholder is seen going through (a walker turned back by one waits at the
/// node before it, outside the doorway). Every other leaf is shut, as is a door
/// the sim has published no state for.
pub(crate) fn sync_door_leaves(
    mirror: Option<Res<WorldMirror>>,
    custody: Res<PlayerCustodyState>,
    land: Land,
    player: Query<(&PlayerController, &Transform)>,
    puppets: Query<&Transform, With<ActorView>>,
    mut leaves: Query<(&DoorLeaf, &mut Transform), (Without<ActorView>, Without<PlayerController>)>,
    mut barriers: Query<(&DoorBarrier, &mut DynamicBarrier)>,
) {
    let held_at = player.single().ok().and_then(|(controller, transform)| {
        custody
            .tether(controller.flying)
            .map(|_| land.level(transform.translation).as_dvec3())
    });
    for (leaf, mut transform) in &mut leaves {
        let state = mirror
            .as_ref()
            .map_or(DoorState::Closed, |mirror| mirror.door(&leaf.door.id));
        let in_doorway = puppets.iter().any(|puppet| {
            let at = puppet.translation;
            let [x, z] = leaf.door.midpoint();
            // Most are nowhere near, whatever the height.
            at.xz().distance(vec2(x as f32, z as f32)) < 2.0
                && leaf.door.in_doorway(land.level(at).as_dvec3())
        });
        let passable = state == DoorState::Open
            || (state == DoorState::Closed
                && (in_doorway
                    || held_at.is_some_and(|at| {
                        leaf.door.is_near(at, CUSTODY_TETHER_M + HELD_SLACK_M)
                    })));
        let hang = if passable || in_doorway {
            leaf.open
        } else {
            leaf.shut
        };
        if *transform != hang {
            *transform = hang;
        }
        for (_, mut barrier) in barriers
            .iter_mut()
            .filter(|(doorway, _)| doorway.0 == leaf.door.id)
        {
            if barrier.active == passable {
                barrier.active = !passable;
            }
        }
    }
}

pub(super) fn build_dev_house(
    commands: &mut Commands,
    meshes: &CityMeshes,
    materials: &CityMaterials,
    painted: &hungry_ox::loft::Leaves,
    collision_world: &mut CollisionWorld,
    trial: Option<&super::terrain_trial::View>,
) {
    // This building is not in the plan and takes the ground at its stair foot.
    // The other doors and furniture are the pawnshop's, and the doors of the
    // Hungry Ox.
    let lift = {
        let (lo, hi) = block(&dev_rooms());
        let yard = Rect::from_corners(lo.xz(), hi.xz()).inflate(2.);
        let here = trial.map_or(0., |view| view.ground(Vec2::new(171., -453.3)));
        let shop = super::tallage::trial_lift(trial);
        move |at: Vec3| Vec3::Y * if yard.contains(at.xz()) { here } else { shop }
    };
    let inn = trial.map_or(0., |view| view.town_lift(hungry_ox::HOUSE));
    for (part, min, max) in parts() {
        let min = super::tallage::trial_foot(trial, min);
        let [min, max] = [min, max].map(|p| p + lift(min));
        let (material, name) = match part {
            Part::Storey => (&materials.fieldstone, "Dev house ground storey"),
            Part::Tread => (&materials.limestone, "Dev house stair tread"),
            Part::Gallery => (&materials.timber, "Dev house gallery"),
            Part::Rail => (&materials.dark_wood, "Dev house gallery rail"),
            Part::Wall => (&materials.plaster, "Dev house wall"),
            Part::Roof => (&materials.slate, "Dev house eaves"),
            Part::Furniture => (&materials.timber, "Furniture"),
        };
        spawn_box_named(
            commands,
            meshes,
            material,
            (min + max) * 0.5,
            max - min,
            name,
        );
    }
    for (min, max) in dev_house_solids() {
        let min = super::tallage::trial_foot(trial, min);
        let [min, max] = [min, max].map(|p| p + lift(min));
        collision_world.add_box(min, max);
    }
    for ((leaf, transform), doorway) in door_leaves() {
        // The leaf keeps both its poses, for `sync_door_leaves` to hang it in.
        let ((leaf, transform), doorway) = {
            let up = match painted.of(&leaf.door.id) {
                Some(_) => {
                    let hung = hungry_ox::rooms::hung(&leaf.door.id);
                    let up = hung.filter(|_| trial.is_some()).map_or(0., |hung| hung.up);
                    Vec3::Y * (inn + up)
                }
                None => lift(transform.translation),
            };
            let raise = |pose: Transform| pose.with_translation(pose.translation + up);
            let (barrier, solid, at) = doorway;
            let leaf = DoorLeaf {
                shut: raise(leaf.shut),
                open: raise(leaf.open),
                door: leaf.door,
            };
            ((leaf, raise(transform)), (barrier, solid, raise(at)))
        };
        let plain = || (meshes.cube.clone(), materials.dark_wood.clone());
        let (mesh, paint) = painted.of(&leaf.door.id).unwrap_or_else(plain);
        let id = leaf.door.id.clone();
        let mut hung = commands.spawn((
            Name::new(format!("Door leaf {}", leaf.door.id)),
            Mesh3d(mesh),
            MeshMaterial3d(paint),
            leaf,
            transform,
        ));
        painted.finish(&mut hung, &id);
        commands.spawn((
            Name::new(format!("Doorway barrier {}", doorway.0.0)),
            doorway,
        ));
    }
    // Two slate pitches over the eaves slab, ridge running north-south, the
    // way the Stone House is roofed. Drawn only: nothing walks up here.
    let (lo, hi) = block(&dev_rooms());
    let [lo, hi] = [lo, hi].map(|p| p + lift(lo));
    let half_depth = (hi.z - lo.z + WALL_M) * 0.5 + 0.1;
    let ridge_rise = 1.5_f32;
    let pitch = ridge_rise.atan2(half_depth);
    for side in [-1.0_f32, 1.0] {
        let turn = if side < 0.0 {
            std::f32::consts::PI
        } else {
            0.0
        };
        spawn_mesh_named(
            commands,
            &meshes.cube,
            &materials.slate,
            Transform::from_xyz(
                (lo.x + hi.x) * 0.5,
                hi.y + 0.25 + ridge_rise * 0.5,
                (lo.z + hi.z) * 0.5 + side * half_depth * 0.5,
            )
            .with_rotation(Quat::from_rotation_x(pitch * side) * Quat::from_rotation_y(turn))
            .with_scale(Vec3::new(
                hi.x - lo.x + WALL_M + 0.4,
                0.2,
                half_depth.hypot(ridge_rise),
            )),
            "Dev house roof",
        );
    }
}

#[cfg(test)]
mod tests {
    use cathedral_sim::{NavData, WALK_Y, off_plane};

    use super::*;
    use crate::{
        city::tallage::tallage_solids,
        controller::{WALK_BAND_HI, WALK_BAND_LO},
    };

    /// The bake's agent radius: how far the walkable surface stands off a
    /// solid's footprint.
    const AGENT_RADIUS_M: f32 = 0.35;
    /// A body's feet on the layer stand on solid footing at most this far
    /// below them. Between two nosings the stair's node line runs up to one
    /// rise above the tread under it, and the feet are sampled 5 cm above the
    /// line, so the gap reaches 0.225 m just before each riser.
    const FOOTING_M: f32 = 0.25;

    fn inside(p: Vec3, (min, max): (Vec3, Vec3)) -> bool {
        p.cmpgt(min).all() && p.cmplt(max).all()
    }

    fn overlaps((a_min, a_max): (Vec3, Vec3), (b_min, b_max): (Vec3, Vec3)) -> bool {
        a_min.cmplt(b_max).all() && b_min.cmplt(a_max).all()
    }

    /// The host builds the layer the sim walks: every rooms.json edge has
    /// footing under it and headroom over it, every doorway is open from its
    /// floor to head height, the furniture stands clear of both, and every node
    /// on the walk plane is on ground the bake keeps walkable.
    #[test]
    fn the_built_rooms_agree_with_rooms_json() {
        let mut rooms = Rooms::parse(ROOMS_JSON).expect("rooms.json parses");
        // The loft of the Hungry Ox has walls of its own, and a test of its own
        // (`hungry_ox/loft/tests.rs`).
        let loft = |id: &str| id.starts_with("ox_");
        let nodes = &rooms.nodes;
        rooms.edges.retain(|&(a, _)| !loft(&nodes[a].id));
        rooms.thresholds.retain(|door| !loft(&door.id));
        rooms.furniture.retain(|piece| !loft(&piece.id));
        // The way up on the wall is no house (`wall_walk::tests`), but its stairs begin on ground that the bake knows.
        let of_a_house: Vec<_> = rooms.nodes.iter().map(|node| !node.is_on_the_wall()).collect();
        let on_the_wall = |&(a, b): &(usize, usize)| !(of_a_house[a] && of_a_house[b]);
        rooms.edges.retain(|edge| !on_the_wall(edge));
        let mut solids = dev_house_solids();
        solids.extend(tallage_solids());
        let at = |node: usize| rooms.nodes[node].at.as_vec3();
        let walk_y = WALK_Y as f32;

        for &(a, b) in &rooms.edges {
            let (from, to) = (at(a), at(b));
            let samples = ((from.distance(to) / 0.25).ceil() as usize).max(1);
            for i in 0..=samples {
                let body = from.lerp(to, i as f32 / samples as f32);
                let feet = body - Vec3::Y * (walk_y - 0.05);
                let head = feet + Vec3::Y * 1.8;
                let edge = format!("{} - {}", rooms.nodes[a].id, rooms.nodes[b].id);
                assert!(
                    !solids.iter().any(|&solid| inside(feet, solid)),
                    "{edge}: the feet at {feet} are inside a solid"
                );
                assert!(
                    !solids.iter().any(|&solid| inside(head, solid)),
                    "{edge}: the head at {head} is inside a solid"
                );
                let footed = feet.y <= FOOTING_M
                    || solids.iter().any(|&(min, max)| {
                        (min.x..=max.x).contains(&feet.x)
                            && (min.z..=max.z).contains(&feet.z)
                            && (feet.y - FOOTING_M..=feet.y).contains(&max.y)
                    });
                assert!(footed, "{edge}: nothing to stand on under {feet}");
            }
        }

        for threshold in &rooms.thresholds {
            let [[ax, az], [bx, bz]] = threshold.jambs.map(|jamb| jamb.map(|v| v as f32));
            let floor = threshold.floor_y as f32;
            // Between the jambs, through the wall and half a metre either
            // side of it: where a body stands in the doorway.
            let normal = Vec2::new(-(bz - az), bx - ax).normalize() * 0.5;
            let corners = [
                Vec2::new(ax, az) + normal,
                Vec2::new(ax, az) - normal,
                Vec2::new(bx, bz) + normal,
                Vec2::new(bx, bz) - normal,
            ];
            let low = corners.into_iter().reduce(Vec2::min).unwrap();
            let high = corners.into_iter().reduce(Vec2::max).unwrap();
            let doorway = (
                Vec3::new(low.x, floor, low.y),
                Vec3::new(high.x, floor + 2.0, high.y),
            );
            assert!(
                !solids.iter().any(|&solid| overlaps(doorway, solid)),
                "{}'s doorway is blocked",
                threshold.id
            );
        }

        // The furniture's boxes are among the solids, so no doorway above is
        // blocked by a piece; and every edge on a piece's floor passes it by
        // more than a body's radius.
        for piece in &rooms.furniture {
            let (min, max) = (piece.min.as_vec3(), piece.max.as_vec3());
            for &(a, b) in &rooms.edges {
                let (from, to) = (at(a), at(b));
                let samples = ((from.distance(to) / 0.25).ceil() as usize).max(1);
                for i in 0..=samples {
                    let body = from.lerp(to, i as f32 / samples as f32);
                    let feet = body.y - (walk_y - 0.05);
                    if feet + 1.8 < min.y || feet > max.y {
                        continue;
                    }
                    let off = Vec2::new(
                        (min.x - body.x).max(body.x - max.x).max(0.0),
                        (min.z - body.z).max(body.z - max.z).max(0.0),
                    );
                    assert!(
                        off.length() > AGENT_RADIUS_M,
                        "{} - {} passes {} m from {}",
                        rooms.nodes[a].id,
                        rooms.nodes[b].id,
                        off.length(),
                        piece.name
                    );
                }
            }
        }

        for node in rooms.nodes.iter().filter(|node| !off_plane(node.at)) {
            let foot = node.at.as_vec3();
            for &(min, max) in &solids {
                if max.y < WALK_BAND_LO || min.y > WALK_BAND_HI {
                    continue;
                }
                let outside = Vec2::new(
                    (min.x - foot.x).max(foot.x - max.x).max(0.0),
                    (min.z - foot.z).max(foot.z - max.z).max(0.0),
                );
                assert!(
                    outside.length() > AGENT_RADIUS_M,
                    "{} is {} m from a solid's footprint",
                    node.id,
                    outside.length()
                );
            }
        }

        // …and walkable on the baked surface itself, with every point on the
        // plane of an edge that steps up off it: a body is nowhere else.
        let nav = NavData::from_parts(
            include_str!("../../assets/world/navigation.json"),
            include_bytes!("../../assets/world/navigation.bin"),
        )
        .expect("the committed nav loads");
        for node in rooms.nodes.iter().filter(|node| !off_plane(node.at)) {
            assert!(
                nav.is_walkable(node.at.x, node.at.z),
                "{} is not on walkable ground",
                node.id
            );
        }
        for &(a, b) in &rooms.edges {
            let (from, to) = (rooms.nodes[a].at, rooms.nodes[b].at);
            let samples = ((from.distance(to) / 0.05).ceil() as usize).max(1);
            for i in 0..=samples {
                let at = from + (to - from) * (i as f64 / samples as f64);
                assert!(
                    off_plane(at) || nav.is_walkable(at.x, at.z),
                    "{} - {} leaves the walkable ground at {at:?}",
                    rooms.nodes[a].id,
                    rooms.nodes[b].id
                );
            }
        }
    }

    /// A body's point at a rooms.json node, as a puppet root stands there.
    fn node(id: &str) -> Vec3 {
        let rooms = Rooms::parse(ROOMS_JSON).expect("rooms.json parses");
        let node = rooms.nodes.iter().find(|node| node.id == id);
        node.unwrap_or_else(|| panic!("rooms.json has no node {id}"))
            .at
            .as_vec3()
    }

    /// One frame of [`sync_door_leaves`] over the shipped doors, with the
    /// mirror publishing `states`, puppets standing at `bodies` and the player
    /// at `player`, held by the law or not. Returns the doors whose leaves
    /// hang open, then the doors whose barriers let the player through.
    fn open_leaves(
        states: &[(&str, DoorState)],
        bodies: &[Vec3],
        player: Vec3,
        held: bool,
    ) -> (Vec<String>, Vec<String>) {
        let mut mirror = WorldMirror::default();
        mirror.debug_set_doors(
            states
                .iter()
                .map(|&(id, state)| (id.to_string(), state))
                .collect(),
        );
        let custody = if held {
            PlayerCustodyState::held_at(player, 1, 3.0)
        } else {
            PlayerCustodyState::default()
        };
        let mut app = App::new();
        app.insert_resource(mirror)
            .insert_resource(custody)
            .add_systems(Update, sync_door_leaves);
        app.world_mut().spawn((
            PlayerController::default(),
            Transform::from_translation(player),
        ));
        for &body in bodies {
            app.world_mut()
                .spawn((ActorView, Transform::from_translation(body)));
        }
        for (leaf, doorway) in door_leaves() {
            app.world_mut().spawn(leaf);
            app.world_mut().spawn(doorway);
        }
        app.update();

        let world = app.world_mut();
        let mut leaves = world.query::<(&DoorLeaf, &Transform)>();
        let mut open = Vec::new();
        let mut midpoints = Vec::new();
        for (leaf, transform) in leaves.iter(world) {
            let id = &leaf.door.id;
            assert!(
                *transform == leaf.shut || *transform == leaf.open,
                "{id}: the leaf hangs shut or open"
            );
            if *transform == leaf.open {
                open.push(id.clone());
            }
            let [x, z] = leaf.door.midpoint();
            midpoints.push((id.clone(), Vec2::new(x as f32, z as f32)));
        }
        let mut barriers = world.query::<(&DoorBarrier, &DynamicBarrier, &Transform)>();
        let mut passable = Vec::new();
        for (doorway, barrier, transform) in barriers.iter(world) {
            let id = &doorway.0;
            let (_, midpoint) = midpoints
                .iter()
                .find(|(door, _)| door == id)
                .expect("every barrier has its leaf");
            assert!(
                transform.translation.xz().distance(*midpoint) < 1e-3,
                "{id}: the barrier stands in its doorway, however the leaf hangs"
            );
            if !barrier.active {
                passable.push(id.clone());
            }
        }
        open.sort();
        passable.sort();
        (open, passable)
    }

    /// The leaves the player sees and the doorways the player can pass: open
    /// where the sim has the door open or somebody walks through a shut one,
    /// shut where a walker waits outside a locked door or passes along the
    /// gallery, and opened for the held player at a shut door, but never at a
    /// locked one. A keyholder going through the locked inner door swings its
    /// leaf, and the lock still stops the player beside them.
    #[test]
    fn a_leaf_opens_for_an_open_door_a_body_in_it_or_the_held_player() {
        use DoorState::{Closed, Locked, Open};
        let hung = [
            ("dev_door_a", Closed),
            ("dev_door_b", Closed),
            ("dev_door_c", Locked),
        ];
        let far = node("foot");
        let only = |id: &str| (vec![id.to_string()], vec![id.to_string()]);
        let none = || (Vec::<String>::new(), Vec::<String>::new());

        assert_eq!(
            open_leaves(&[("dev_door_a", Open)], &[], far, false),
            only("dev_door_a"),
            "an open door stands open"
        );
        assert_eq!(open_leaves(&hung, &[], far, false), none());
        assert_eq!(
            open_leaves(&hung, &[node("door_a")], far, false),
            only("dev_door_a"),
            "somebody walking through a shut door is seen to open it"
        );
        let passer_by = node("gallery_a") + Vec3::X * 0.5;
        assert_eq!(
            open_leaves(&hung, &[passer_by], far, false),
            none(),
            "somebody on the gallery, 0.7 m off the door, leaves it shut"
        );
        let locked_a = [("dev_door_a", Locked), ("dev_door_c", Locked)];
        assert_eq!(
            open_leaves(&locked_a, &[node("gallery_a")], far, false),
            none(),
            "a walker turned back waits at the node before a locked door"
        );
        let beside = node("door_c") + Vec3::Z * 0.6;
        assert_eq!(
            open_leaves(&hung, &[node("door_c")], beside, false),
            (vec!["dev_door_c".to_string()], Vec::new()),
            "a keyholder going through the locked inner door is seen to, \
             and the player at their back is still stopped"
        );

        let held_by_a = node("door_a") - Vec3::Z * 1.5;
        assert_eq!(
            open_leaves(&hung, &[], held_by_a, true),
            only("dev_door_a"),
            "a shut door opens for the player held 1.5 m from it"
        );
        assert_eq!(
            open_leaves(&hung, &[], held_by_a, false),
            none(),
            "…and not for the player walking free"
        );
        assert_eq!(
            open_leaves(&locked_a, &[], held_by_a, true),
            none(),
            "…nor at a locked door"
        );
    }
}
