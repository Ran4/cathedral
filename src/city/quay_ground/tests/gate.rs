//! River Gate as the game asks for it, and its leaves as the game hangs and turns them.

use super::*;
use crate::{
    city::{
        building_verticals,
        gates::{self, GateLeaf, GateRuntime, RiverGateBar},
    },
    controller::DynamicBarrier,
    smart_actors::WorldClockState,
    soundscape::SoundscapeCue,
};
use bevy::prelude::{
    App, Children, Commands, Handle, Name, Real, Startup, Time, Transform, Update, Vec3, With,
};
use cathedral_sim::Office;

/// A fixed stone beside the passage or over it.
pub(super) struct Stone {
    pub name: &'static str,
    pub outline: [Xz; 4],
    pub y: [f32; 2],
}

pub(super) struct Gate {
    pub river: wall::stand::River,
    pub towers: [[Xz; 4]; 2],
}

impl Gate {
    pub fn new(model: Model) -> Self {
        let field = Terrain::new(model).unwrap();
        Self {
            river: wall::stand::river(city(), &field),
            towers: TOWERS.map(|id| {
                let tower = city().buildings.iter().find(|b| b.id == id).unwrap();
                let corners: [[f32; 2]; 4] = tower.polygon.as_slice().try_into().unwrap();
                corners.map(|p| p.map(f64::from))
            }),
        }
    }

    /// The level ground below the towers and the leaves.
    pub fn plate(&self) -> Rect {
        let [min, max] = self.river.plate.map(|p| p.to_array().map(f64::from));
        Rect { min, max }
    }

    /// The store over the passage, and both towers from the lowest street at their feet to the
    /// ridge, as the game has them.
    pub fn stones(&self, surface: &StreetSurface) -> Vec<Stone> {
        let level = self.river.gate.bottom_y;
        let store = Rect {
            min: [-357., -135.5],
            max: [-350., -53.5],
        };
        let mut stones = vec![Stone {
            name: STORE,
            outline: store.corners(),
            y: [level + 8.5, level + 19.],
        }];
        for (i, id) in TOWERS.into_iter().enumerate() {
            let street = surface.boundary(LAND, TOWER_EDGES[i]).unwrap();
            let foot = street
                .corners
                .iter()
                .fold(level, |low, &c| low.min(surface.vertices()[c as usize][1]));
            let tower = city().buildings.iter().find(|b| b.id == id).unwrap();
            stones.push(Stone {
                name: id,
                outline: self.towers[i],
                y: [foot, level + (building_verticals(tower).1 + 4.2)],
            });
        }
        stones
    }
}

/// Everything that hangs in the gate, as boxes along the axes, and whether the barrier that
/// stops the player is there.
pub(super) struct Leaves {
    pub boxes: Vec<[Vec3; 2]>,
    pub barred: bool,
}

impl Leaves {
    /// The game opens and shuts the gate by the office. It hangs from its own level.
    pub fn at(gate: wall::Barrier, office: Office) -> Self {
        let mut app = App::new();
        app.init_resource::<Time<Real>>()
            .init_resource::<GateRuntime>()
            .add_message::<SoundscapeCue>()
            .insert_resource(WorldClockState {
                present: true,
                fraction: office.start_fraction(),
                office,
                ..Default::default()
            })
            .add_systems(Startup, |mut commands: Commands| {
                let (mesh, finish) = (Handle::default(), Handle::default());
                gates::spawn_gate_mechanisms(
                    &mut commands,
                    &mesh,
                    &mesh,
                    &finish,
                    &finish,
                    &finish,
                );
            })
            .add_systems(Update, gates::animate_gate_mechanisms);
        app.update();
        let world = app.world_mut();

        let mut hinges = world.query_filtered::<(&Transform, &Children), With<GateLeaf>>();
        let mut boxes = Vec::new();
        for (hinge, wood) in hinges.iter(world) {
            if hinge.translation.x != gate.x {
                continue;
            }
            for &piece in &wood[..] {
                let own = world.get::<Transform>(piece).unwrap();
                // Two pins are cylinders of radius 1. All the rest are cubes of side 1.
                let pin = world.get::<Name>(piece).unwrap().contains("pin");
                let half = if pin {
                    Vec3::new(1., 0.5, 1.)
                } else {
                    Vec3::splat(0.5)
                };
                boxes.push(extent(hinge.mul_transform(*own), half));
            }
        }
        let mut bars = world.query_filtered::<&Transform, With<RiverGateBar>>();
        boxes.push(extent(*bars.single(world).unwrap(), Vec3::splat(0.5)));
        for corner in boxes.iter_mut().flatten() {
            corner.y += gate.bottom_y;
        }

        let mut barriers = world.query::<(&Transform, &DynamicBarrier)>();
        let mut barriers = barriers.iter(world);
        let (at, barrier) = barriers.find(|(at, _)| at.translation.x == gate.x).unwrap();
        let raised = at.translation + Vec3::Y * gate.bottom_y;
        assert_eq!(raised.to_array(), gate.center());
        assert_eq!(barrier.half_size.to_array(), gate.half_size());
        Self {
            boxes,
            barred: barrier.active,
        }
    }

    /// Whether any of it is in the way of a body with this plan and these heights.
    pub fn meets(&self, area: Rect, [low, high]: [f64; 2]) -> bool {
        self.boxes.iter().any(|&[min, max]| {
            let own = flat([min, max]);
            f64::from(min.y) < high
                && low < f64::from(max.y)
                && (0..2).all(|k| own.min[k] < area.max[k] && area.min[k] < own.max[k])
        })
    }
}

pub(super) fn flat(corners: [Vec3; 2]) -> Rect {
    let [min, max] = corners.map(|p| [p.x, p.z].map(f64::from));
    Rect { min, max }
}

fn extent(at: Transform, half: Vec3) -> [Vec3; 2] {
    let sign = |i: u32, bit: u32| if i & bit == 0 { -1. } else { 1. };
    (0..8)
        .map(|i| at.transform_point(half * Vec3::new(sign(i, 1), sign(i, 2), sign(i, 4))))
        .fold([Vec3::INFINITY, Vec3::NEG_INFINITY], |[min, max], p| {
            [min.min(p), max.max(p)]
        })
}
