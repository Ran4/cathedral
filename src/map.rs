//! The in-game city map: a persistent minimap (bottom-right, ~1/6 screen width)
//! and the map in the player's hands that `M` takes up ([`held`], [`rig`]). The
//! minimap draws the baked `assets/textures/city_map.png` — rendered from the
//! authoritative cadastral SVG by `scripts/render_map_texture.py` — with a "you
//! are here" marker that tracks the player's position and facing. The city that
//! climbs has a picture of its own, the same with its walls and stairs on it. The
//! one in the hands is drawn by `scripts/draw_hand_map.py` and has a crop of its own.
//!
//! In "debug mode" (the `B` area overlay), laying a finger on the map in the hands
//! teleports the player. The target is snapped onto the baked walkable surface, so
//! a click can never drop you inside a wall.
//!
//! ## World <-> map transform (single source of truth)
//!
//! The baked image is the SVG viewBox sub-rectangle `[VX0, VX1] x [VY0, VY1]`
//! under the plan's projection `screen(x, z) = (-z, x)` (east-right, north-DOWN).
//! These four constants **must** match `scripts/render_map_texture.py`. For a
//! normalized point `(u, v)` in `[0, 1]^2` over the image:
//!
//! ```text
//! u = (-z - VX0) / (VX1 - VX0)     v = (x - VY0) / (VY1 - VY0)
//! z = -(VX0 + u * (VX1 - VX0))     x = VY0 + v * (VY1 - VY0)
//! ```
//!
//! North points **down**, deliberately. The world's compass
//! (`assets/world/areas.json`: north=+x, east=-z) is left-handed — East x North
//! points *down* — so no projection can be north-up, east-right and unmirrored
//! at once. The original `(-z, -x)` bought north-up *and* east-right by
//! reflecting the city, which is why turning right swung the marker left. This
//! projection is that plan flipped vertically: the reflection is gone while the
//! familiar left-right layout is preserved, at the cost of north-up.

mod held;
pub(crate) mod rig;

use std::f32::consts::FRAC_PI_2;

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::math::Rot2;
use bevy::prelude::*;

use cathedral_sim::WALK_Y;
use cathedral_sim::city_map::{CityMapView, MeetingView};

use crate::controller::PlayerController;
use crate::ground::City;
use crate::smart_actors::{ChatInputState, ConfigMenuState, InventoryUiState, JournalUiState};

pub use held::PointOnMap;

// --- The baked crop, mirrored from scripts/render_map_texture.py ------------ //
// (The building bounding box; the script prints these when it re-bakes.)
const VX0: f32 = -375.5;
const VX1: f32 = 484.0;
const VY0: f32 = -371.5;
const VY1: f32 = 364.5;

/// Image aspect (width / height), from the crop. The minimap is sized in one
/// viewport axis and derives the other from this, so it never stretches
/// regardless of window shape.
const MAP_ASPECT: f32 = (VX1 - VX0) / (VY1 - VY0);

/// Minimap width as a fraction of the viewport width (~1/6).
const MINIMAP_WIDTH_VW: f32 = 16.6;

/// Snap a click to a named place if it lands within this many metres of one.
const PLACE_SNAP_M: f64 = 20.0;
/// Off walkable ground: accept the nearest graph node only within this distance.
const NODE_SNAP_M: f64 = 8.0;

const MAP_FRAME: Color = Color::srgb(0.14, 0.12, 0.09);
/// The minimap panel behind the (transparent) map, so the floating houses read
/// against a steady dark field rather than the moving world.
const MINIMAP_PANEL: Color = Color::srgba(0.06, 0.07, 0.10, 0.88);
const MARKER_FILL: Color = Color::srgb(0.86, 0.18, 0.16);
const MARKER_OUTLINE: Color = Color::srgb(0.99, 0.96, 0.88);

/// World `(x, z)` -> normalized `(u, v)` over the baked map image.
fn world_to_uv(x: f32, z: f32) -> Vec2 {
    Vec2::new((-z - VX0) / (VX1 - VX0), (x - VY0) / (VY1 - VY0))
}

/// Normalized `(u, v)` over the map image -> world `(x, z)`.
#[cfg(test)]
fn uv_to_world(uv: Vec2) -> (f32, f32) {
    let z = -(VX0 + uv.x * (VX1 - VX0));
    let x = VY0 + uv.y * (VY1 - VY0);
    (x, z)
}

/// Marker rotation (radians, clockwise for [`UiTransform`]) for a player yaw.
///
/// The controller's forward is `from_rotation_y(yaw) * NEG_Z`, i.e. world
/// `(x, z) = (-sin yaw, -cos yaw)`. The plan projects that to screen
/// `(right, down) = (-z, x) = (cos yaw, -sin yaw)`. The arrow rests pointing up
/// (screen `(0, -1)`), and a clockwise turn by `phi` sends it to
/// `(sin phi, -cos phi)`; matching the two gives `phi = 90° - yaw`.
///
/// This follows from the projection — do not adjust it to taste. Increasing yaw
/// turns the player left (see `controller::apply_mouse_look`); because this plan
/// is north-down, a left turn reads counter-clockwise here, which `90° - yaw`
/// already encodes.
fn marker_rotation(yaw: f32) -> Rot2 {
    Rot2::radians(FRAC_PI_2 - yaw)
}

/// Whether the player has the map up before them, in their hands.
#[derive(Resource, Default)]
pub struct MapState {
    pub open: bool,
    /// How far the camera is turned down to look at it, in radians, on top of
    /// where the player looks. Zero or less, and zero when it is put away.
    pub tilt: f32,
}

/// What the engine says there is on the map in the hands.
#[derive(Resource, Default)]
pub struct CityMapState {
    pub view: CityMapView,
    /// Until then a meeting on it is an old one that a save brought back, by the
    /// clock of [`Time`].
    pub quiet_until: f64,
}

impl CityMapState {
    /// Takes in what has changed, and returns what to tell the player of it:
    /// somebody has promised to meet them.
    pub fn take(&mut self, view: CityMapView, now: f64) -> Option<String> {
        let old = std::mem::replace(&mut self.view, view);
        let news = self.view.meetings.iter().find(|new| {
            let promise = |m: &&MeetingView| (m.actor_id.clone(), m.place.clone(), m.due);
            !old.meetings
                .iter()
                .any(|known| promise(&known) == promise(new))
        })?;
        (now >= self.quiet_until).then(|| {
            let (who, place) = (&news.who, &news.place);
            match news.when.as_str() {
                "now" => format!("{who} is going to {place} to meet you"),
                when => format!("{who} will meet you at {place}: {when}"),
            }
        })
    }
}

/// The sim's whole-percent projection. Kept out of WorldMirror/PublicSnapshot.
#[derive(Resource, Default, PartialEq)]
pub struct WardHeatState {
    pub wards: Vec<cathedral_sim::WardHeatRow>,
}

/// The corner minimap root; hidden while the map is up in the hands.
#[derive(Component)]
struct MinimapRoot;

/// The "you are here" marker of the minimap.
#[derive(Component)]
struct PlayerMapMarker;

/// Adds the minimap and the map in the hands.
pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MapState>()
            .init_resource::<CityMapState>()
            .init_resource::<WardHeatState>()
            .add_systems(Startup, setup_map)
            .add_systems(
                Update,
                (toggle_map, show_minimap, update_map_marker).chain(),
            );
        held::install(app);
    }
}

/// Runs the production overlay handlers without loading the map artwork.
#[cfg(test)]
pub(crate) fn add_overlay_input_for_tests(app: &mut App) {
    app.init_resource::<MapState>()
        .add_systems(Update, toggle_map);
}

/// The picture of a city for the minimap.
/// `scripts/terrain/draw_terrace_map.py` draws the one of the city that climbs.
fn picture(city: City) -> &'static str {
    match city {
        City::Level => "textures/city_map.png",
        City::Terraces => "textures/city_map_terraces.png",
    }
}

fn setup_map(mut commands: Commands, asset_server: Res<AssetServer>, city: Option<Res<City>>) {
    let path = picture(city.map_or(City::Level, |city| *city));
    spawn_minimap(&mut commands, asset_server.load(path));
}

/// The always-on minimap, framed in the bottom-right corner.
fn spawn_minimap(commands: &mut Commands, image: Handle<Image>) {
    commands
        .spawn((
            Name::new("Minimap"),
            MinimapRoot,
            Node {
                position_type: PositionType::Absolute,
                right: px(16),
                bottom: px(16),
                width: vw(MINIMAP_WIDTH_VW),
                height: vw(MINIMAP_WIDTH_VW / MAP_ASPECT),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(4)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(MINIMAP_PANEL),
            BorderColor::all(MAP_FRAME),
        ))
        .with_children(|frame| {
            spawn_map_image(frame, image);
        });
}

/// The map image filling its frame, with the player marker on top.
fn spawn_map_image(parent: &mut ChildSpawnerCommands, image: Handle<Image>) {
    parent
        .spawn((
            Name::new("City map"),
            ImageNode::new(image),
            Node {
                width: percent(100),
                height: percent(100),
                ..default()
            },
        ))
        .with_children(spawn_marker);
}

/// The "you are here" marker: a round dot with an arrow "prow" pointing in the
/// player's facing direction. Positioned and rotated each frame the minimap is seen.
fn spawn_marker(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn((
            Name::new("Player map marker"),
            PlayerMapMarker,
            Node {
                position_type: PositionType::Absolute,
                left: percent(50),
                top: percent(50),
                width: px(22),
                height: px(22),
                ..default()
            },
            // Centered on its (left, top) point and rotated to face; both fields
            // are overwritten every frame by `update_map_marker`.
            UiTransform {
                translation: Val2::percent(-50.0, -50.0),
                scale: Vec2::ONE,
                rotation: Rot2::IDENTITY,
            },
        ))
        .with_children(|marker| {
            // The prow: a small arrow tip at the top (screen -y), tapered so the
            // heading reads clearly once the marker rotates.
            marker.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(8),
                    top: px(0),
                    width: px(6),
                    height: px(10),
                    border_radius: BorderRadius {
                        top_left: px(3),
                        top_right: px(3),
                        bottom_left: px(0),
                        bottom_right: px(0),
                    },
                    ..default()
                },
                BackgroundColor(MARKER_FILL),
            ));
            // The body dot.
            marker.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(5),
                    top: px(5),
                    width: px(12),
                    height: px(12),
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::all(px(6)),
                    ..default()
                },
                BackgroundColor(MARKER_FILL),
                BorderColor::all(MARKER_OUTLINE),
            ));
        });
}

/// `M` takes the map up and puts it away (ignored while typing chat or in the
/// settings menu, the inventory or the journal). Escape puts it away too, in
/// place of opening the settings menu (`config_menu::toggle_config_menu`), and a
/// menu that opens all the same has the map put away.
pub(crate) fn toggle_map(
    keyboard: Res<ButtonInput<KeyCode>>,
    menu: Option<Res<ConfigMenuState>>,
    chat: Option<Res<ChatInputState>>,
    inventory: Option<Res<InventoryUiState>>,
    journal: Option<Res<JournalUiState>>,
    mut map_state: ResMut<MapState>,
) {
    let menu_open = menu.map(|m| m.open).unwrap_or(false);
    let chat_open = chat.map(|c| c.open).unwrap_or(false);
    let inventory_open = inventory.map(|i| i.open).unwrap_or(false);
    let journal_open = journal.is_some_and(|journal| journal.open);

    if menu_open && map_state.open {
        map_state.open = false;
        return;
    }
    if keyboard.just_pressed(KeyCode::KeyM)
        && !menu_open
        && !chat_open
        && !inventory_open
        && !journal_open
    {
        map_state.open = !map_state.open;
    }
}

/// The player has one map before them at a time.
fn show_minimap(map_state: Res<MapState>, mut minimap: Query<&mut Visibility, With<MinimapRoot>>) {
    let _span = crate::perf::span(crate::perf::Probe::Map);
    let wanted = if map_state.open {
        Visibility::Hidden
    } else {
        Visibility::Visible
    };
    for mut visibility in &mut minimap {
        visibility.set_if_neq(wanted);
    }
}

/// Positions and rotates the marker of the minimap from the player's pose.
fn update_map_marker(
    map_state: Res<MapState>,
    player: Option<Single<(&PlayerController, &Transform)>>,
    mut markers: Query<(&mut Node, &mut UiTransform), With<PlayerMapMarker>>,
) {
    let Some(player) = player.filter(|_| !map_state.open) else {
        return;
    };
    let (controller, transform) = player.into_inner();
    let uv = world_to_uv(transform.translation.x, transform.translation.z);
    let rotation = marker_rotation(controller.yaw());

    let left = percent(uv.x * 100.0);
    let top = percent(uv.y * 100.0);
    let translation = Val2::percent(-50.0, -50.0);
    for (mut node, mut ui_transform) in &mut markers {
        // A stationary player repeats the same values; writing them anyway
        // would dirty UI layout for the map every frame.
        if node.left != left || node.top != top {
            node.left = left;
            node.top = top;
        }
        if ui_transform.rotation != rotation || ui_transform.translation != translation {
            ui_transform.rotation = rotation;
            ui_transform.translation = translation;
        }
    }
}

/// Resolve a clicked world point to a safe, walkable teleport target:
/// 1. the nearest named place, if within [`PLACE_SNAP_M`];
/// 2. otherwise the exact point, if it is walkable;
/// 3. otherwise the nearest graph node, if within [`NODE_SNAP_M`];
/// 4. otherwise `None` (the click has no reachable ground nearby).
fn resolve_teleport_target(
    nav: &cathedral_sim::NavData,
    x: f64,
    z: f64,
) -> Option<cathedral_sim::Vec3> {
    let mut nearest_place: Option<(f64, usize)> = None;
    for place in nav.places() {
        let [px, pz] = nav.node_xz(place.node);
        let d2 = (px - x) * (px - x) + (pz - z) * (pz - z);
        if nearest_place.is_none_or(|(best, _)| d2 < best) {
            nearest_place = Some((d2, place.node));
        }
    }
    if let Some((d2, node)) = nearest_place {
        if d2 <= PLACE_SNAP_M * PLACE_SNAP_M {
            return Some(nav.node_point(node));
        }
    }

    if nav.is_walkable(x, z) {
        return Some(cathedral_sim::Vec3::new(x, WALK_Y, z));
    }

    let node = nav.nearest_node(x, z)?;
    let [nx, nz] = nav.node_xz(node);
    let d2 = (nx - x) * (nx - x) + (nz - z) * (nz - z);
    if d2 <= NODE_SNAP_M * NODE_SNAP_M {
        Some(nav.node_point(node))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::PI;

    use super::*;

    /// The picture of the city that climbs is drawn from the tables of its walls and
    /// stairs. After a change to them it has to be drawn anew.
    #[test]
    fn the_map_of_the_climbing_city_shows_its_walls_and_which_way_the_stairs_go_up() {
        use bevy::image::{CompressedImageFormats, ImageType};
        use cathedral_sim::terrain::{stairs, walls};

        let [level, climbing] = [City::Level, City::Terraces].map(|city| {
            let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
            Image::from_buffer(
                &std::fs::read(assets.join(picture(city))).unwrap(),
                ImageType::Extension("png"),
                CompressedImageFormats::NONE,
                true,
                default(),
                default(),
            )
            .expect("decode the map (check Git LFS if missing)")
        });
        assert_eq!(level.size(), climbing.size());
        let colour = |map: &Image, [x, z]: [f64; 2]| {
            let at = (world_to_uv(x as f32, z as f32) * map.size_f32()).as_uvec2();
            let bytes = map.pixel_bytes(at.extend(0)).expect("a place on the map");
            [bytes[0], bytes[1], bytes[2]].map(i32::from)
        };

        let gold = |[r, _, b]: [i32; 3]| r - b > 110;
        for stair in stairs() {
            let on = |share: f64| {
                let [left, right] = stair.reach(share);
                stair.place(stair.length() * share, (left + right) / 2.0)
            };
            assert!(
                gold(colour(&climbing, on(0.5))),
                "no stair at {:?}",
                on(0.5)
            );
            assert!(!gold(colour(&level, on(0.5))));
            let [_, low, _] = colour(&climbing, on(0.2));
            let [_, high, _] = colour(&climbing, on(0.8));
            assert!(stair.steps == 0 || high > low, "{:?} goes down", on(0.5));
        }

        let grey =
            |[r, g, b]: [i32; 3]| r.min(g).min(b) > 150 && r.max(g).max(b) - r.min(g).min(b) < 12;
        let long = walls()
            .iter()
            .flat_map(|wall| wall.windows(2))
            .filter(|part| (part[1][0] - part[0][0]).hypot(part[1][1] - part[0][1]) > 12.0);
        let middles = long.map(|part| [0, 1].map(|k| (part[0][k] + part[1][k]) / 2.0));
        let middles: Vec<[f64; 2]> = middles.collect();
        let shown = |map: &Image| middles.iter().filter(|&&at| grey(colour(map, at))).count();
        // One of them is under the edge of a stair.
        assert!(middles.len() > 100 && shown(&climbing) + 2 >= middles.len());
        assert_eq!(shown(&level), 0);
    }

    const NAV_JSON: &str = include_str!("../assets/world/navigation.json");
    const NAV_BIN: &[u8] = include_bytes!("../assets/world/navigation.bin");

    fn nav() -> cathedral_sim::NavData {
        cathedral_sim::NavData::from_parts(NAV_JSON, NAV_BIN).expect("baked nav graph loads")
    }

    fn round_trip(x: f32, z: f32) {
        let uv = world_to_uv(x, z);
        let (rx, rz) = uv_to_world(uv);
        assert!((rx - x).abs() < 1e-3, "x {x} -> {rx}");
        assert!((rz - z).abs() < 1e-3, "z {z} -> {rz}");
    }

    #[test]
    fn transform_round_trips() {
        // Player spawn (controller.rs PLAYER_SPAWN), the cathedral origin, and a
        // point out toward the walls all recover exactly.
        round_trip(0.0, 140.0);
        round_trip(0.0, 0.0);
        round_trip(-300.0, 400.0);
    }

    #[test]
    fn spawn_lands_inside_the_image() {
        // The player spawn must fall within the baked crop, or the marker would
        // sit off the edge of the minimap.
        let uv = world_to_uv(0.0, 140.0);
        assert!((0.0..=1.0).contains(&uv.x), "u = {}", uv.x);
        assert!((0.0..=1.0).contains(&uv.y), "v = {}", uv.y);
    }

    /// Where the player's facing lands on the map, in screen axes (x right, y
    /// down), derived independently of `marker_rotation`.
    ///
    /// The controller's forward is `Quat::from_rotation_y(yaw) * NEG_Z`, i.e.
    /// world `(x, z) = (-sin yaw, -cos yaw)`. The plan projects world to screen
    /// as `(-z, x)`, giving `(cos yaw, -sin yaw)`.
    fn expected_screen_heading(yaw: f32) -> Vec2 {
        Vec2::new(yaw.cos(), -yaw.sin())
    }

    /// The map must be a true overhead view, not a reflection: the projection
    /// `(x, z) -> (-z, x)` has to preserve orientation. Compare its Jacobian
    /// determinant against the natural overhead view `(x, z) -> (x, z)`.
    ///
    /// This is the invariant the old `(-z, -x)` projection violated, which is
    /// what made the whole minimap read mirrored.
    #[test]
    fn projection_is_not_a_reflection() {
        // Columns: how (u, v) move per unit of world x and of world z.
        let du = world_to_uv(1.0, 0.0) - world_to_uv(0.0, 0.0);
        let dv = world_to_uv(0.0, 1.0) - world_to_uv(0.0, 0.0);
        let det = du.x * dv.y - du.y * dv.x;
        assert!(det > 0.0, "map projection is mirrored (det {det})");
    }

    #[test]
    fn marker_arrow_points_where_the_player_faces() {
        // `UiTransform::rotation` is documented as clockwise, and screen y runs
        // down, so applying `Rot2` to screen-space components *is* the clockwise
        // turn the UI performs. The arrow rests pointing up: screen (0, -1).
        for &yaw in &[0.0, FRAC_PI_2, PI, -FRAC_PI_2, 0.7, -2.3] {
            let arrow = marker_rotation(yaw) * Vec2::new(0.0, -1.0);
            let expected = expected_screen_heading(yaw);
            assert!(
                (arrow - expected).length() < 1e-5,
                "yaw {yaw}: arrow {arrow:?} != heading {expected:?}"
            );
        }
    }

    #[test]
    fn turning_right_swings_the_marker_clockwise() {
        // The symptom that started this: turning right must not swing the
        // marker left. Increasing yaw turns *left*, so a right turn is
        // yaw -= 90°. Facing -Z (east) at yaw 0 points the arrow right on this
        // east-right map; after turning right the player faces +X (north),
        // which is *down* here. Right -> down is clockwise, as it should be.
        let rest = marker_rotation(0.0) * Vec2::new(0.0, -1.0);
        assert!(
            (rest - Vec2::new(1.0, 0.0)).length() < 1e-5,
            "yaw 0 => {rest:?}"
        );

        let turned_right = marker_rotation(-FRAC_PI_2) * Vec2::new(0.0, -1.0);
        assert!(
            (turned_right - Vec2::new(0.0, 1.0)).length() < 1e-5,
            "yaw -90 => {turned_right:?}"
        );
    }

    #[test]
    fn walking_forward_moves_the_marker_the_way_it_points() {
        // Ties the position transform to the rotation transform: a step along
        // the player's facing must move the marker along the arrow. If either
        // the projection or the marker were flipped alone, these would diverge.
        for &yaw in &[0.0, 0.9, -2.1, PI] {
            let (x, z) = (10.0_f32, -40.0_f32);
            let forward = Vec2::new(-yaw.sin(), -yaw.cos());
            let before = world_to_uv(x, z);
            let after = world_to_uv(x + forward.x * 5.0, z + forward.y * 5.0);
            // uv is normalized over a non-square image; compare in pixels.
            let aspect = Vec2::new(VX1 - VX0, VY1 - VY0);
            let moved = ((after - before) * aspect).normalize();
            let arrow = (marker_rotation(yaw) * Vec2::new(0.0, -1.0)).normalize();
            assert!(
                (moved - arrow).length() < 1e-4,
                "yaw {yaw}: moved {moved:?} arrow {arrow:?}"
            );
        }
    }

    #[test]
    fn constants_match_the_bake_viewbox() {
        // These four define the crop in scripts/render_map_texture.py; if they
        // drift, the marker and click math silently desync from the image.
        assert_eq!((VX0, VX1, VY0, VY1), (-375.5, 484.0, -371.5, 364.5));
    }

    #[test]
    fn click_on_a_place_snaps_to_it() {
        let nav = nav();
        let place = &nav.places()[0];
        let [x, z] = nav.node_xz(place.node);
        let target = resolve_teleport_target(&nav, x, z).expect("a place resolves");
        let expected = nav.node_point(place.node);
        assert!((target.x - expected.x).abs() < 1e-6);
        assert!((target.z - expected.z).abs() < 1e-6);
    }

    #[test]
    fn resolved_targets_are_always_walkable() {
        // The core safety guarantee: whatever a click resolves to, it is on the
        // baked walkable surface — never inside a wall, never off the graph.
        let nav = nav();
        // World bounds implied by the crop (see world_to_uv): x in [VY0, VY1],
        // z in [-VX1, -VX0]. Sweep a grid across the whole city.
        let (x_lo, x_hi) = (VY0 as f64, VY1 as f64);
        let (z_lo, z_hi) = (-(VX1 as f64), -(VX0 as f64));
        let mut resolved = 0;
        for i in 0..48 {
            for j in 0..48 {
                let x = x_lo + (x_hi - x_lo) * (i as f64 / 47.0);
                let z = z_lo + (z_hi - z_lo) * (j as f64 / 47.0);
                if let Some(target) = resolve_teleport_target(&nav, x, z) {
                    resolved += 1;
                    assert!(
                        nav.is_walkable(target.x, target.z),
                        "target ({}, {}) from click ({x}, {z}) is not walkable",
                        target.x,
                        target.z
                    );
                    assert!((target.y - WALK_Y).abs() < 1e-6);
                }
            }
        }
        assert!(
            resolved > 100,
            "most in-city clicks should resolve, got {resolved}"
        );
    }

    #[test]
    fn click_far_outside_the_city_resolves_to_nothing() {
        let nav = nav();
        assert!(resolve_teleport_target(&nav, 100_000.0, 100_000.0).is_none());
    }
}
