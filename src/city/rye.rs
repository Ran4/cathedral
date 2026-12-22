//! The three land roads. Distances run out from the arch, with positive
//! offsets on the traveller's right. Only the crop changes with the day.

mod crop;
mod land;
#[cfg(test)]
mod tests;

use super::{MeshData, WALL_OPENINGS};
use crate::smart_actors::WorldClockState;
use bevy::{camera::visibility::VisibilitySystems, prelude::*};

pub(super) use land::extend_ground;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Road {
    Lantern,
    Brede,
    Harne,
}

impl Road {
    const ALL: [Self; 3] = [Self::Lantern, Self::Brede, Self::Harne];

    fn arch(self) -> (Vec2, Vec2) {
        match self {
            Self::Lantern => (WALL_OPENINGS[1].0, Vec2::X),
            Self::Brede => (WALL_OPENINGS[0].0, Vec2::Y),
            Self::Harne => (WALL_OPENINGS[2].0, Vec2::NEG_Y),
        }
    }

    fn at(self, out: f32, right: f32) -> Vec3 {
        let (gate, forward) = self.arch();
        // Keep the throat straight. The Brede road then bears left of the
        // future mill at (-33, 432) in the West Approach sightline.
        let t = (out - 12.).max(0.) * 0.041;
        let bend = match self {
            Self::Lantern => 4.8 * t.sin() + 1.4 * (t * 0.61).sin(),
            Self::Brede => -5.3 * (t * 0.58).sin() + 1.4 * (t * 1.6).sin(),
            Self::Harne => -6.1 * (t * 1.2).sin() + 2. * (t * 0.75).sin(),
        };
        let u = t.min(1.);
        let entry = u * u * (3. - 2. * u);
        let p = gate + forward * out + forward.perp() * (right + bend * entry);
        Vec3::new(p.x, 0., p.y)
    }

    fn hedge(self) -> f32 {
        match self {
            Self::Lantern => 47.,
            Self::Brede => 60.,
            Self::Harne => 55.,
        }
    }
}

// Each pair gives the left and right ranks from the road outwards.
// On Highmarket the first uncut strip faces the stooks across the road.
const CUT_ORDER: [[[i64; 3]; 2]; 3] = [
    [[3, 2, 9], [1, 5, 7]],
    [[4, 10, 14], [6, 11, 15]],
    [[8, 12, 16], [13, 17, 18]],
];
const STRIPS: i64 = (CUT_ORDER.len() * 2 * 3) as i64;
const STOOK_DAYS: i64 = 12;

#[derive(Clone, Copy, Debug)]
struct Strip {
    road: Road,
    rank: i64,
    start: f32,
    end: f32,
    inner: f32,
    outer: f32,
}

impl Strip {
    fn along(road: Road) -> impl Iterator<Item = Self> {
        let hedge = road.hedge();
        let ranges = [
            (16., hedge - 2.5),
            (hedge + if road == Road::Brede { 27. } else { 14. }, 130.),
            (135., 215.),
        ];
        let edges = [4.25, 11., 20., 33.];
        CUT_ORDER
            .into_iter()
            .zip(ranges)
            .flat_map(move |(bank, (start, end))| {
                bank.into_iter()
                    .zip([-1., 1.])
                    .flat_map(move |(ranks, side)| {
                        ranks.into_iter().enumerate().map(move |(i, rank)| Self {
                            road,
                            rank,
                            start: start + (rank % 4) as f32 * 0.72,
                            end: end - (rank % 3) as f32 * 0.54,
                            inner: side * edges[i],
                            outer: side * (edges[i + 1] - 0.48),
                        })
                    })
            })
    }

    fn at(self, out: f32, across: f32) -> Vec3 {
        let offset = self.inner + (self.outer - self.inner) * across;
        self.road
            .at(out, offset + 0.19 * (out * 0.39 + offset * 0.1).sin())
    }
}

/// Every vertex keeps its own height over the terrain under it.
#[cfg(test)]
fn follow(view: &super::terrain_trial::View, mesh: &mut MeshData) {
    for p in &mut mesh.positions {
        p[1] += view.ground(Vec2::new(p[0], p[2]));
    }
}

#[derive(Component)]
struct Crop {
    rank: i64,
    cut: bool,
}

impl Crop {
    fn visibility(&self, workdays: i64) -> Visibility {
        // The first two weeks accumulate stooks. Thereafter one old
        // strip returns to rye per cut, never a whole-field weekly reset.
        let age = workdays - self.rank;
        let down = age >= 0 && age % STRIPS < STOOK_DAYS;
        if down == self.cut {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    }
}

pub(super) fn install(app: &mut App) {
    app.add_systems(PostStartup, crop::plant).add_systems(
        PostUpdate,
        harvest.before(VisibilitySystems::VisibilityPropagate),
    );
}

fn harvest(
    clock: Option<Res<WorldClockState>>,
    mut crops: Query<(&Crop, &mut Visibility)>,
    mut last: Local<Option<i64>>,
) {
    // Keep the last complete view while a load replaces the clock.
    // The meshes start on the usual opening Highmarket without a sim.
    let Some(c) = clock.filter(|c| c.present) else {
        return;
    };
    let workdays = c.day - c.day.div_euclid(7);
    if *last != Some(workdays) {
        *last = Some(workdays);
        for (crop, mut visibility) in &mut crops {
            visibility.set_if_neq(crop.visibility(workdays));
        }
    }
}
