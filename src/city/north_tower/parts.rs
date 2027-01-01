//! What the tower and its scaffold are built of: one mesh when it stands in the city, and every
//! stone, pole and board by itself for the dream in which its crown comes down.

use super::{
    super::{MeshData, add_dressed_stone, add_oriented_box},
    CENTRE, GREY, LIFTS, ROPE, crown, foot, frame, weather,
};
use bevy::{math::vec3, prelude::*};

/// One of them. Its corners are written down around its own middle.
pub(crate) struct Part {
    pub mesh: Mesh,
    /// Its middle, over the floor of the level church, and the box that it fills.
    pub at: Vec3,
    pub turn: Quat,
    pub half: Vec3,
    pub wood: bool,
}

/// How far up and along one stone goes when they are laid one by one.
const STONE_M: f32 = 1.45;
/// A pole or a board is not longer than this, if they are laid one by one.
const WOOD_M: f32 = 6.4;

#[derive(Default)]
pub(super) struct Parts {
    data: Vec<(MeshData, Quat)>,
    apart: bool,
    /// What is drawn next belongs to what was drawn last.
    joined: bool,
    brush: [f32; 3],
}

impl Parts {
    pub fn whole() -> Self {
        Self {
            data: vec![default()],
            brush: [1.0; 3],
            ..default()
        }
    }

    pub fn apart() -> Self {
        Self {
            apart: true,
            brush: [1.0; 3],
            ..default()
        }
    }

    pub fn is_apart(&self) -> bool {
        self.apart
    }

    pub fn set_brush(&mut self, brush: [f32; 3]) {
        self.brush = brush;
    }

    /// The mesh that the next thing goes into. `turn` says how its box lies, if not upright.
    pub fn next(&mut self, turn: Quat) -> &mut MeshData {
        if self.apart && !self.joined {
            self.data.push((default(), turn));
        }
        let (mesh, _) = self.data.last_mut().expect("a mesh to draw in");
        mesh.set_brush(self.brush);
        mesh
    }

    /// Everything that `draw` draws is one thing.
    pub fn join(&mut self, draw: impl FnOnce(&mut Self)) {
        if self.apart {
            self.data.push((default(), Quat::IDENTITY));
            self.joined = true;
        }
        draw(self);
        self.joined = false;
    }

    fn cuts(&self, length: f32) -> u32 {
        if self.apart && !self.joined {
            (length / WOOD_M).ceil().max(1.0) as u32
        } else {
            1
        }
    }

    pub fn pole(&mut self, a: Vec3, b: Vec3, radius: f32) {
        let lies = Quat::from_rotation_arc(Vec3::Y, (b - a).normalize());
        let cuts = self.cuts(a.distance(b));
        for i in 0..cuts {
            let [from, to] = [i, i + 1].map(|i| a.lerp(b, i as f32 / cuts as f32));
            super::pole(self.next(lies), from, to, radius);
        }
    }

    /// `half` is as long as it is along `along`, its height, and across.
    pub fn board(&mut self, middle: Vec3, half: Vec3, along: Vec2) {
        let cuts = self.cuts(half.x * 2.0);
        let own = half.x / cuts as f32;
        for i in 0..cuts {
            let on = along.normalize() * (own * (2 * i + 1) as f32 - half.x);
            let middle = middle + vec3(on.x, 0.0, on.y);
            add_oriented_box(self.next(Quat::IDENTITY), middle, half.with_x(own), along);
        }
    }

    /// A block of dressed stone, laid in courses if they are laid one by one.
    pub fn stone(&mut self, middle: Vec3, half: Vec3) {
        let count = if self.apart {
            (half * 2.0 / STONE_M).round().max(Vec3::ONE).as_uvec3()
        } else {
            UVec3::ONE
        };
        let own = half / count.as_vec3();
        for y in 0..count.y {
            for x in 0..count.x {
                for z in 0..count.z {
                    let at = uvec3(x, y, z).as_vec3() * 2.0 + 1.0;
                    let at = middle - half + own * at;
                    add_dressed_stone(self.next(Quat::IDENTITY), at, own);
                }
            }
        }
    }

    /// The one mesh that they are in the city.
    pub fn into_one(mut self) -> MeshData {
        assert!(!self.apart);
        let (mut mesh, _) = self.data.pop().expect("the mesh");
        mesh.reset_brush();
        mesh
    }

    pub fn into_parts(self, wood: bool) -> Vec<Part> {
        let own = |(mut mesh, turn): (MeshData, Quat)| {
            if !wood {
                weather(&mut mesh);
            }
            let back = turn.inverse();
            let (mut low, mut high) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
            for &corner in &mesh.positions {
                let corner = back * Vec3::from_array(corner);
                low = low.min(corner);
                high = high.max(corner);
            }
            let at = turn * low.midpoint(high);
            for corner in &mut mesh.positions {
                *corner = (Vec3::from_array(*corner) - at).to_array();
            }
            mesh.reset_brush();
            Part {
                mesh: mesh.into_mesh(),
                at,
                turn,
                half: (high - low) / 2.0,
                wood,
            }
        };
        let drawn = self.data.into_iter().filter(|(mesh, _)| !mesh.is_empty());
        drawn.map(own).collect()
    }
}

/// What holds up the cracked crown in the dream: from the end of a beam over the square a long
/// pole leans on a plank along the west wall. A wedge behind its foot keeps it there, and a rope.
pub(crate) struct Shore {
    /// The pole, the rope about its foot, and the wedge.
    pub pole: Part,
    pub rope: Part,
    pub wedge: Part,
    /// The middle of the beam's upper side, out at its end, where a bird can stand.
    pub perch: Vec3,
}

/// The tower as it is in the dream, over the floor of the level church.
pub(crate) struct Apart {
    /// What nothing can bring down, in the same places as in the city.
    pub foot: Mesh,
    pub parts: Vec<Part>,
    pub shores: Vec<Shore>,
}

/// Where the shores stand along the wall, clear of the poles and the braces of the scaffold.
const SHORES: [f32; 5] = [-4.9, -2.5, 0.0, 2.9, 6.4];
/// How high they lean on it, just under the heads of the windows.
const HOLDS_Y: f32 = 40.2;
/// The beams lie on the boards of the scaffold, and go out over the square.
const BEAM_Y: f32 = LIFTS[2] + 0.15;
const BEAM_END: f32 = 86.1;
const FOOT_Z: f32 = 84.5;

pub(crate) fn apart() -> Apart {
    let mut below = Parts::whole();
    foot(&mut below);
    let mut below = below.into_one();
    weather(&mut below);

    let mut stone = Parts::apart();
    crown(&mut stone);
    let mut wood = Parts::apart();
    frame(&mut wood);
    // The plank along the wall, and the beams with a brace under each.
    wood.set_brush(GREY);
    let along = CENTRE.with_y(HOLDS_Y).with_z(79.45);
    wood.board(along + Vec3::X * 0.5, vec3(6.5, 0.16, 0.12), Vec2::X);
    let shores = SHORES.map(|x| {
        let at = |y: f32, z: f32| vec3(CENTRE.x + x, y, z);
        wood.set_brush(GREY.map(|c| c * 1.15));
        wood.join(|wood| {
            let middle = at(BEAM_Y, (79.25 + BEAM_END) / 2.0);
            wood.board(middle, vec3((BEAM_END - 79.25) / 2.0, 0.15, 0.15), Vec2::Y);
            wood.pole(at(BEAM_Y - 0.1, 84.4), at(26.2, 81.1), 0.12);
            // What the wedge is driven against.
            wood.board(at(BEAM_Y + 0.215, 85.12), vec3(0.09, 0.065, 0.14), Vec2::Y);
        });
        let one = |draw: &dyn Fn(&mut Parts)| {
            let mut own = Parts::apart();
            draw(&mut own);
            own.into_parts(true).pop().expect("a part of a shore")
        };
        Shore {
            pole: one(&|wood| {
                wood.set_brush(GREY);
                wood.joined = true;
                let lies = at(HOLDS_Y, 79.62) - at(BEAM_Y + 0.17, FOOT_Z);
                wood.data.push((
                    default(),
                    Quat::from_rotation_arc(Vec3::Y, lies.normalize()),
                ));
                wood.pole(at(BEAM_Y + 0.17, FOOT_Z), at(HOLDS_Y, 79.62), 0.14);
            }),
            rope: one(&|wood| {
                wood.set_brush(ROPE);
                wood.join(|wood| {
                    // Four turns about the foot and the beam, and the knot on top.
                    for turn in 0..4 {
                        let z = FOOT_Z + 0.02 - 0.065 * turn as f32;
                        let y = BEAM_Y + 0.34 + (FOOT_Z - z) * 1.9;
                        for side in [-1.0, 1.0] {
                            let low = at(BEAM_Y - 0.18, z) + Vec3::X * 0.19 * side;
                            let high = at(y, z + 0.05) + Vec3::X * 0.16 * side;
                            wood.pole(low, high, 0.028);
                        }
                        let over = at(y, z + 0.05);
                        wood.pole(over - Vec3::X * 0.17, over + Vec3::X * 0.17, 0.028);
                        let under = at(BEAM_Y - 0.18, z);
                        wood.pole(under - Vec3::X * 0.2, under + Vec3::X * 0.2, 0.028);
                    }
                    let knot = at(BEAM_Y + 0.44, FOOT_Z + 0.16);
                    for way in [vec3(0.11, 0.04, 0.05), vec3(-0.1, 0.06, 0.06)] {
                        wood.pole(knot - way, knot + way, 0.045);
                    }
                    wood.pole(knot, knot + vec3(0.05, -0.34, 0.17), 0.024);
                });
            }),
            wedge: one(&|wood| {
                // Newly cut, and higher than the block, so that it is seen from the perch.
                wood.set_brush([15.5, 14.0, 8.6]);
                let middle = at(BEAM_Y + 0.27, FOOT_Z + 0.31) + Vec3::X * 0.08;
                wood.board(middle, vec3(0.4, 0.115, 0.12), Vec2::X);
            }),
            perch: at(BEAM_Y + 0.15, BEAM_END - 0.42),
        }
    });
    let mut parts = stone.into_parts(false);
    parts.extend(wood.into_parts(true));
    Apart {
        foot: below.into_mesh(),
        parts,
        shores: shores.into(),
    }
}
