//! The light for whoever is in the house, and for what they carry and leave there.
//!
//! The walls and the things that belong to a room have their light in their corners (`hungry_ox.rs`). Whatever moves has the
//! lamps of the room, the day in its windows, and what all of it throws back from every side. The last two are here. They
//! follow what burns in each room and what the sky does, as the walls do, or somebody would glow in a dark room, and what they
//! leave on a stool by day would be a heap of coal.
//!
//! `scripts/hungry_ox/loft_bake.py` tells how much light a white leaf has here and there on the loft, beside the light of the
//! walls that it works out. The test holds the two up against each other.

use super::{ALONG, INTO, PASSAGE, ROOM, WHITE, loft, own, rooms};
use bevy::prelude::*;
use std::f32::consts::PI;

/// What the taproom throws back on a white wall from every side, as the camera has it. Worked out from the lights that
/// `scripts/hungry_ox/bake.py` has.
const GLOW: Vec3 = Vec3::new(0.240, 0.175, 0.110);
/// The lumens for each square metre of its floor. Where fewer burn it is so much darker.
const FULL: f32 = 28_000.0;
/// So much of the light outside comes to everything in a room that has a window, by way of its walls.
const THROWN_BACK: f32 = 0.12;
/// What comes straight in at a window of one square metre: how white a white leaf is a metre from it, under the whole sky.
const STRAIGHT_IN: f32 = 2.6;
/// It spreads nearly as from a flat lamp. It stands so far within the face of the wall, which would have light of it otherwise.
const SPREAD: f32 = 1.35;
const BEHIND_THE_FACE: f32 = 0.05;
const REACH_M: f32 = 8.0;

const PARTS: usize = 1 + loft::ZONES + rooms::ROOMS;

/// A part of the house: 0 is the taproom with its passage, and then come the zones of the loft and the rooms round it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Part(usize);

impl Part {
    pub(super) fn loft(zone: usize) -> Self {
        Self(1 + zone)
    }

    pub(super) fn room(room: usize) -> Self {
        Self(1 + loft::ZONES + room)
    }

    /// The chamber that one rents.
    pub(crate) fn chamber() -> Self {
        Self::loft(loft::CHAMBER)
    }

    /// Where somebody is. The height is over the floor there, and on the loft over that of the house.
    pub(crate) fn of(at: Vec3) -> Option<Self> {
        let below = || [ROOM, PASSAGE].iter().any(|part| part.contains(own(at.xz())));
        let loft = loft::zone(at).map(Self::loft);
        loft.or_else(|| rooms::room_at(at).map(Self::room)).or_else(|| below().then_some(Self(0)))
    }
}

/// What gives a part its light, as shares of [`GLOW`] and of the light outside.
#[derive(Clone, Copy, Default)]
struct Given {
    always: f32,
    /// As long as somebody has the candles lit.
    evening: f32,
    day: f32,
}

impl Given {
    fn from(lamps: f32, candles: f32, floor: f32, has_window: bool) -> Self {
        let share = |lumens: f32| lumens / (floor * FULL);
        Self { always: share(lamps), evening: share(candles), day: if has_window { THROWN_BACK } else { 0.0 } }
    }

    fn now(self, burning: f32, outside: Vec3) -> Vec3 {
        GLOW * (self.always + self.evening * burning).min(1.0) + outside * self.day
    }
}

/// What comes from every side on something white in each part of the house, as the camera has it.
#[derive(Resource)]
pub(crate) struct AllRound {
    now: [Vec3; PARTS],
    given: [Given; PARTS],
}

impl Default for AllRound {
    fn default() -> Self {
        let taproom = Given { always: 1.0, ..default() };
        let loft = (0..loft::ZONES).map(|zone| {
            let [lamps, candles] = ["lamp", "candle"].map(|what| loft::lumens(what, zone));
            // The walls up there all have it, as the doors were not shut for the sky (`EVEN` in `loft_bake.py`).
            Given::from(lamps, candles, loft::floor(zone), true)
        });
        let rooms = (0..rooms::ROOMS).map(|room| {
            let [lamps, candles] = ["lamp", "candle"].map(|what| rooms::lumens(what, room));
            Given::from(lamps, candles, rooms::floor(room), rooms::has_window(room))
        });
        let mut given = [taproom; PARTS];
        for (place, one) in given[1..].iter_mut().zip(loft.chain(rooms)) {
            *place = one;
        }
        Self { now: given.map(|one| one.now(0.0, Vec3::ZERO)), given }
    }
}

impl AllRound {
    pub(crate) fn on(&self, part: Part) -> Vec3 {
        self.now[part.0]
    }

    /// As if it were so bright outside, with every candle lit that much.
    #[cfg(test)]
    pub(crate) fn when(burning: f32, outside: Vec3) -> Self {
        let Self { given, .. } = Self::default();
        Self { now: given.map(|one| one.now(burning, outside)), given }
    }
}

/// The light on a white wall just outside, as the walls within have it now.
#[derive(Resource, Default)]
pub(super) struct Outside(pub(super) Vec3);

/// The day in a window, and how strong it is in lumens where a white wall outside is just white.
#[derive(Component)]
pub(super) struct DayIn(f32);

/// A lamp in place of a window, for all that has no light in its corners. In which wall it is and from where to where along that,
/// between which heights in the house, and how much of the sky is over the way.
pub(super) fn day_in(house: Transform, edge: usize, along: [f32; 2], y: [f32; 2], sky: f32) -> impl Bundle {
    let middle = rooms::on_the_edge(edge, (along[0] + along[1]) * 0.5);
    let on_the_map = |plan: Vec2, y: f32| (ALONG * plan.x + INTO * plan.y).extend(y).xzy();
    let at = house.translation + on_the_map(middle, (y[0] + y[1]) * 0.5);
    let inward = on_the_map(rooms::way_in(edge), 0.0);
    let square = (along[1] - along[0]) * (y[1] - y[0]);
    (
        Name::new("The day in a window of the Hungry Ox"),
        DayIn(STRAIGHT_IN * square * sky * 4.0 * PI * PI * WHITE),
        SpotLight {
            intensity: 0.0,
            range: REACH_M,
            radius: 0.3,
            inner_angle: 0.0,
            outer_angle: SPREAD,
            shadow_maps_enabled: false,
            contact_shadows_enabled: false,
            ..default()
        },
        Transform::from_translation(at + inward * BEHIND_THE_FACE).looking_to(inward, Vec3::Y),
        Visibility::Hidden,
    )
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<AllRound>()
        .init_resource::<Outside>()
        .add_systems(Update, (gather, let_the_day_in).after(super::follow_the_sky));
}

fn gather(
    outside: Res<Outside>,
    candles: Res<loft::Candles>,
    evenings: Option<Res<rooms::Evenings>>,
    lit: Res<super::candles::Lit>,
    mut all: ResMut<AllRound>,
) {
    let mut burning = [0.0; PARTS];
    for zone in 0..loft::ZONES {
        burning[Part::loft(zone).0] = candles.burning[zone];
    }
    for (room, lit) in evenings.iter().flat_map(|evenings| evenings.burning.iter().enumerate()) {
        burning[Part::room(room).0] = *lit;
    }
    let mut now = all.now;
    // The public room has its candles at any hour but when somebody has put them out.
    let mut left = [1.0; PARTS];
    left[0] = lit.all_round();
    for (((now, given), burning), left) in now.iter_mut().zip(all.given).zip(burning).zip(left) {
        let new = given.now(burning, outside.0) * left;
        // In steps that nobody sees, for the materials are made anew with each.
        if (new - *now).abs().max_element() > 0.01 * new.max_element() {
            *now = new;
        }
    }
    if now != all.now {
        all.now = now;
    }
}

fn let_the_day_in(outside: Res<Outside>, mut windows: Query<(&DayIn, &mut SpotLight)>) {
    if !outside.is_changed() {
        return;
    }
    let strong = outside.0.max_element();
    for (window, mut lamp) in &mut windows {
        lamp.intensity = window.0 * strong;
        lamp.color = LinearRgba::from_vec3(outside.0 / strong.max(1e-6)).into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::city::hungry_ox::{CORNER, SIZE};

    /// What `loft_bake.py` tells of a white leaf: in which zone it is, where it is in the house and which way it looks, and what it
    /// has from what always burns, from a white sky, and from the candles.
    struct Leaf {
        zone: usize,
        at: Vec3,
        out: Vec3,
        lights: [Vec3; 3],
    }

    fn leaves() -> Vec<Leaf> {
        let three = |row: &[f32]| vec3(row[0], row[1], row[2]);
        loft::told("white")
            .map(|row| Leaf {
                zone: row[0] as usize,
                at: three(&row[1..]),
                out: three(&row[4..]),
                lights: [three(&row[7..]), Vec3::splat(row[10]), three(&row[11..])],
            })
            .collect()
    }

    fn on_the_map(at: Vec3) -> Vec3 {
        let plan = CORNER + ALONG * at.x + INTO * at.z;
        vec3(plan.x, at.y, plan.y)
    }

    /// The lamps of the windows on the loft, as the game has them for a house at the corner of the map.
    fn windows() -> Vec<(DayIn, SpotLight, Transform)> {
        let mut world = World::new();
        for (_, along) in loft::WINDOWS {
            let house = Transform::from_translation(on_the_map(Vec3::ZERO));
            world.spawn(day_in(house, 1, along, [loft::FLOOR + 0.62, loft::FLOOR + 1.97], 0.85));
        }
        let mut lamps = world.query::<(&DayIn, &SpotLight, &Transform)>();
        lamps.iter(&world).map(|(day, lamp, at)| (DayIn(day.0), *lamp, *at)).collect()
    }

    /// What a white leaf has of such a lamp, as the renderer works it out, with the camera's white at 1.
    fn straight((day, lamp, place): &(DayIn, SpotLight, Transform), at: Vec3, out: Vec3) -> f32 {
        let way = place.translation - at;
        let far = way.length_squared();
        let fades = (1.0 - (far / lamp.range.powi(2)).powi(2)).max(0.0).powi(2);
        let edge = lamp.outer_angle.cos();
        let cone = ((place.forward().dot(-way.normalize()) - edge) / (lamp.inner_angle.cos() - edge)).clamp(0.0, 1.0).powi(2);
        day.0 / (4.0 * PI) * way.normalize().dot(out).max(0.0) / far * fades * cone / PI / WHITE
    }

    /// The linen on the stool, whoever sleeps, and whoever stands by the bed have as much of the day as the walls about them.
    #[test]
    fn the_day_falls_on_what_is_loose_as_on_the_walls() {
        let windows = windows();
        let all = AllRound::when(0.0, Vec3::ONE);
        let none = AllRound::when(0.0, Vec3::ZERO);
        let (mut off, mut asked) = (0.0, 0);
        for leaf in leaves() {
            let part = Part::loft(leaf.zone);
            let at = on_the_map(leaf.at);
            let out = on_the_map(leaf.out) - on_the_map(Vec3::ZERO);
            assert_eq!(Part::of(at), Some(part), "{}", leaf.at);
            let round = (all.on(part) - none.on(part)).y;
            let now = round + windows.iter().map(|lamp| straight(lamp, at, out)).sum::<f32>();
            let baked = leaf.lights[1].y;
            // Right before the glass the walls are not as bright as they might be, so that they keep their colours.
            let wide = if SIZE.x - leaf.at.x < 1.5 { 8.0 } else { 2.2 };
            assert!((1.0 / wide..wide).contains(&(now / baked)), "{} to {}: {now} and not {baked}", leaf.at, leaf.out);
            if wide < 8.0 {
                off += (now / baked).ln().powi(2);
                asked += 1;
            }
        }
        assert!(asked >= 60, "{asked}");
        assert!((off / asked as f32).sqrt() < 0.36, "{}", (off / asked as f32).sqrt());
    }

    /// Where nothing burns nobody glows. By a candle one has of it about what comes to those sides of a leaf that do not see it.
    #[test]
    fn nobody_glows_in_a_dark_room() {
        let (dark, lit) = (AllRound::when(0.0, Vec3::ZERO), AllRound::when(1.0, Vec3::ZERO));
        for zone in 1..loft::ZONES {
            let part = Part::loft(zone);
            let of = |which: usize| {
                let mut them: Vec<f32> = leaves().iter().filter(|leaf| leaf.zone == zone).map(|leaf| leaf.lights[which].x).collect();
                them.sort_by(f32::total_cmp);
                them
            };
            if zone == loft::CHAMBER {
                // The embers are there all night.
                let embers = of(0);
                assert!((embers[embers.len() / 5]..embers[embers.len() / 2]).contains(&dark.on(part).x), "{}", dark.on(part));
            } else {
                assert!(of(0).iter().all(|light| *light < 0.002), "{:?}", of(0));
                assert_eq!(dark.on(part), Vec3::ZERO);
            }
            let (candles, by) = (of(2), lit.on(part).x - dark.on(part).x);
            assert!(by > 0.04, "{by}");
            if let (Some(least), Some(most)) = (candles.first(), candles.last()) {
                assert!((*least..most * 0.5).contains(&by), "{by} of {least} to {most}");
            }
        }
        // And where there is a fire all day, as in the taproom, they have all of it.
        assert_eq!(dark.on(Part(0)), GLOW);
        let kitchen = Part::room(0);
        assert_eq!(dark.on(kitchen), GLOW);
    }

    #[test]
    fn every_place_in_the_house_has_its_part() {
        let at = |u: f32, y: f32, v: f32| Part::of(on_the_map(vec3(u, y, v)));
        assert_eq!(at(14.0, 0.9, 22.0), Some(Part(0)), "the taproom");
        assert_eq!(at(10.0, 0.9, 4.0), Some(Part(0)), "the passage");
        assert_eq!(at(17.0, 4.8, 24.0), Some(Part::chamber()));
        assert_eq!(at(17.0, 4.8, 12.0), Some(Part::loft(1)));
        assert_eq!(at(15.0, 0.9, 14.0), Some(Part::room(0)), "the kitchen");
        assert_eq!(at(14.0, 0.9, 40.0), None);
        let given = AllRound::default().given;
        for (part, given) in given.iter().enumerate() {
            let all = given.always + given.evening;
            assert!(all > 0.1, "part {part}: {all}");
        }
    }
}
