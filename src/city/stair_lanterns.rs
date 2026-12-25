//! Lanterns on the stone posts at both ends of the great stairs. In the dusk, and on a night
//! without a moon, the light comes from everywhere, and a tread looks like the riser under
//! it. A flame at one side tells them apart, and shows from afar where the stair goes.
//!
//! No lamplighter comes round to them, as to the lamps of the squares. They burn by the
//! daylight that is left.

use std::ops::RangeInclusive;

use bevy::prelude::*;
use cathedral_sim::terrain::{self, Stair};

use super::{
    CityMaterials,
    street_lantern::{self, GLOW, Ring},
};
use crate::smart_actors::WorldClockState;

/// A flight that climbs so far has lanterns, and so has a lower one that goes on from it.
const GREAT_M: f64 = 4.0;
const GOES_ON_M: f64 = 2.0;
/// The landing between two such flights is no longer than this.
const LANDING_M: f64 = 8.0;
/// One so wide has them on both sides.
const WIDE_M: f64 = 6.0;
/// From a corner of the stair to a post that can have its lantern.
const NEAR_M: f64 = 6.0;
/// The head of such a post over the tread beside it. One that ends higher stands on a wall
/// above the stair, and one that ends lower at a street below it.
const OVER_M: RangeInclusive<f64> = 0.8..=3.6;

/// The street under it gets as much light as under the lamps of the squares
/// (`smart_actors/lamps.rs`), which hang a little higher.
const LUMENS: f32 = 1_500_000.0;
const RANGE_M: f32 = 10.0;
/// From the head of the post to the middle of the glass. Any nearer, and the stone under it
/// would be white.
const FLAME_M: f32 = 1.2;
/// The iron from there up to the lantern.
const POST: [Ring; 7] = [
    [0.075, -0.02],
    [0.075, 0.04],
    [0.045, 0.09],
    [0.032, 0.18],
    [0.03, 0.88],
    [0.046, 0.92],
    [0.045, 0.965],
];

#[derive(Component)]
struct Lantern;

#[derive(Resource)]
struct Glass(Handle<StandardMaterial>);

pub(super) fn install(app: &mut App) {
    app.add_systems(Update, burn);
}

/// How far a flight climbs along its middle.
fn climb(stair: &Stair) -> f64 {
    let [foot, head] = stair.heights.map(|[left, right]| (left + right) * 0.5);
    head - foot
}

/// Does a flight lead on from another, or up to it?
fn goes_on(stair: &Stair, other: &Stair) -> bool {
    let landing = |head: [f64; 2], foot: [f64; 2]| (foot[0] - head[0]).hypot(foot[1] - head[1]);
    landing(stair.head, other.foot).min(landing(other.head, stair.foot)) < LANDING_M
}

/// The heads of the posts that get a lantern.
pub(super) fn places(posts: &[Vec3], stairs: &[Stair]) -> Vec<Vec3> {
    let great = |stair: &Stair| climb(stair) >= GREAT_M;
    let mut places: Vec<Vec3> = Vec::new();
    for stair in stairs {
        let mut others = stairs.iter().filter(|other| great(other));
        let part = climb(stair) >= GOES_ON_M && others.any(|other| goes_on(stair, other));
        if !great(stair) && !part {
            continue;
        }
        for (sides, along) in stair.sides.into_iter().zip([0.0, stair.length()]) {
            let post = |side: f64| {
                let corner = stair.place(along, side);
                let away = |post: &Vec3| {
                    let [x, z] = [post.x, post.z].map(f64::from);
                    (x - corner[0]).hypot(z - corner[1])
                };
                let over = |post: &Vec3| {
                    let [up, _] = stair.local([post.x, post.z].map(f64::from));
                    let share = (up / stair.length()).clamp(0.0, 1.0);
                    f64::from(post.y) - stair.at(share, side)
                };
                let near = posts
                    .iter()
                    .filter(|post| away(post) < NEAR_M && OVER_M.contains(&over(post)));
                near.map(|post| (away(post), *post))
                    .min_by(|a, b| a.0.total_cmp(&b.0))
            };
            let mut found: Vec<(f64, Vec3)> = sides.into_iter().filter_map(post).collect();
            if sides[1] - sides[0] < WIDE_M {
                found.sort_by(|a, b| a.0.total_cmp(&b.0));
                found.truncate(1);
            }
            for (_, post) in found {
                if !places.contains(&post) {
                    places.push(post);
                }
            }
        }
    }
    places
}

/// `posts` are the heads of all those on the walls between the terraces.
pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    palette: &mut Assets<StandardMaterial>,
    pictures: &AssetServer,
    materials: &CityMaterials,
    posts: &[Vec3],
) {
    let glass = palette.add(StandardMaterial {
        // Panes of horn, dull by day.
        base_color_texture: Some(pictures.add(street_lantern::horn())),
        emissive_texture: Some(pictures.add(street_lantern::flame())),
        perceptual_roughness: 0.4,
        ..default()
    });
    let iron = meshes.add(street_lantern::iron(&POST, FLAME_M));
    let panes = meshes.add(street_lantern::panes());
    let places = places(posts, terrain::stairs());
    debug!("STAIR_LANTERNS {places:.1?}");
    for place in places {
        commands.spawn((
            Name::new("Terrace stair lantern iron"),
            Mesh3d(iron.clone()),
            MeshMaterial3d(materials.iron.clone()),
            Transform::from_translation(place),
        ));
        commands.spawn((
            Name::new("Terrace stair lantern"),
            Lantern,
            Mesh3d(panes.clone()),
            MeshMaterial3d(glass.clone()),
            PointLight {
                color: Color::srgb(1.0, 0.62, 0.28),
                intensity: 0.0,
                range: RANGE_M,
                radius: 0.15,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(place + Vec3::Y * FLAME_M),
        ));
    }
    commands.insert_resource(Glass(glass));
}

/// How high the flames are. They are lit as the sun leaves the streets, and go out when it
/// is back.
fn flame(clock: Option<&WorldClockState>) -> f32 {
    let Some(clock) = clock.filter(|clock| clock.present) else {
        return 0.0;
    };
    let t = ((0.75 - clock.brightness as f32) / 0.35).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn burn(
    clock: Option<Res<WorldClockState>>,
    glass: Option<Res<Glass>>,
    palette: Option<ResMut<Assets<StandardMaterial>>>,
    mut lanterns: Query<&mut PointLight, With<Lantern>>,
    mut last: Local<Option<f32>>,
) {
    let (Some(glass), Some(mut palette)) = (glass, palette) else {
        return;
    };
    let flame = flame(clock.as_deref());
    if last.replace(flame) == Some(flame) {
        return;
    }
    for mut light in &mut lanterns {
        light.intensity = LUMENS * flame;
    }
    if let Some(mut glass) = palette.get_mut(&glass.0) {
        glass.emissive = GLOW * flame;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cathedral_sim::{Office, WorldClock};

    #[test]
    fn the_flames_have_the_dusk_and_the_whole_night() {
        let clock = WorldClock::new(86_400.0, Office::HighWick, 2, 0.05);
        let at = |hour: f64| {
            let now = (hour - 12.0) * 3_600.0;
            flame(Some(&WorldClockState {
                present: true,
                fraction: clock.at(now).fraction,
                brightness: clock.brightness(now),
                ..default()
            }))
        };
        for hour in [12.0, 17.0, 17.9, 30.25] {
            assert_eq!(at(hour), 0.0, "{hour}");
        }
        for hour in [19.6, 20.0, 21.0, 24.0, 28.9, 29.4] {
            assert_eq!(at(hour), 1.0, "{hour}");
        }
        assert!((0.5..1.0).contains(&at(19.0)));
        assert_eq!(flame(None), 0.0);
    }

    /// A stair up along +X with a post at each corner, one on a roof beside the head and one
    /// in a street far away.
    #[test]
    fn a_wide_stair_has_four_lanterns_and_a_narrow_one_two() {
        let stair = |half: f64, climb: f64| Stair {
            foot: [0.0, 0.0],
            head: [20.0, 0.0],
            steps: 40,
            sides: [[-half, half]; 2],
            heights: [[0.0; 2], [climb; 2]],
        };
        let posts = |half: f32| {
            [
                Vec3::new(0.5, 1.7, -half),
                Vec3::new(1.0, 1.8, half),
                Vec3::new(20.0, 9.5, -half),
                Vec3::new(21.0, 9.5, half),
                Vec3::new(19.9, 14.0, half),
                Vec3::new(0.0, 1.5, 30.0),
            ]
        };
        let wide = posts(4.3);
        assert_eq!(places(&wide, &[stair(4.0, 8.0)]), wide[..4]);
        let narrow = posts(2.3);
        assert_eq!(
            places(&narrow, &[stair(2.0, 8.0)]),
            [narrow[0], narrow[2]],
            "the nearer of the two"
        );
        assert!(places(&wide, &[stair(4.0, 3.0)]).is_empty());
    }

    /// One that climbs three metres has a lantern only when a great one leads up to it.
    #[test]
    fn a_low_flight_has_lanterns_where_it_goes_on_from_a_great_one() {
        let flight = |from: f64, to: f64, low: f64, high: f64| Stair {
            foot: [from, 0.0],
            head: [to, 0.0],
            steps: 20,
            sides: [[-2.0, 2.0]; 2],
            heights: [[low; 2], [high; 2]],
        };
        let post = |x: f32, y: f32| Vec3::new(x, y + 1.6, -2.3);
        let posts = [
            post(0.0, 0.0),
            post(15.0, 6.0),
            post(22.0, 6.0),
            post(29.0, 9.0),
        ];
        let [great, low] = [flight(0.0, 15.0, 0.0, 6.0), flight(22.0, 29.0, 6.0, 9.0)];
        assert_eq!(places(&posts, &[low, great]).len(), 4);
        assert!(places(&posts, &[low]).is_empty());
        let far = flight(32.0, 39.0, 6.0, 9.0);
        assert_eq!(places(&posts, &[far, great]), posts[..2]);
    }
}
