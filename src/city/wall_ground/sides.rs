//! What a stone of the ring is from its foot to its crown.

use super::super::WALL_HEIGHT;
use super::{Form, Masonry, Part, SolidId, WallFit, Xz};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct Face {
    pub part: Part,
    pub edge: u8,
}

/// One solid per original box or prism. The stone walk keeps its old 0.26 m
/// difference to the collision cap.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SolidFit {
    pub part: Part,
    pub solid: SolidId,
    pub footprint: [Xz; 4],
    pub bottom_y: f32,
    pub top_y: f32,
    /// Top of the rigid stonework below the original roof. A curtain has a
    /// sloping WalkCap instead.
    pub eave_y: Option<f32>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct WalkCap {
    pub part: Part,
    pub solid: SolidId,
    pub ends: [bool; 2],
    pub bottom: [[f32; 3]; 4],
    pub top: [[f32; 3]; 4],
}

impl Masonry {
    /// The scalar shift is always local. Gatehouse facades already have
    /// their own wall above the seat, whereas the curtain and freestanding
    /// towers receive the complete vertical surface here.
    pub(super) fn local_top(&self) -> f32 {
        match self.form {
            Form::Flank { .. } => 0.0,
            Form::Tower { shaft } => shaft,
            Form::Curtain { .. } => WALL_HEIGHT,
        }
    }

    pub(super) fn finish(&self, bottom_y: f32, fit: &mut WallFit) {
        let datum_y = self.datum[0] as f32;
        let top_y = match self.form {
            Form::Tower { shaft } => datum_y + (shaft + 5.7),
            Form::Flank { ridge, .. } => datum_y + ridge,
            Form::Curtain { walk, ends } => {
                let layer = |offset: f32| {
                    std::array::from_fn(|i| {
                        let [x, z] = walk[i];
                        [
                            x as f32,
                            self.datum[i] as f32 + WALL_HEIGHT + offset,
                            z as f32,
                        ]
                    })
                };
                fit.caps.push(WalkCap {
                    part: self.part,
                    solid: self.solid,
                    ends,
                    bottom: layer(0.0),
                    top: layer(0.24),
                });
                // The old AABB cannot have a tilted lid. Use the higher end.
                datum_y.max(self.datum[1] as f32) + WALL_HEIGHT + 0.5
            }
        };
        fit.solids.push(SolidFit {
            part: self.part,
            solid: self.solid,
            footprint: self.footprint,
            bottom_y,
            top_y,
            eave_y: match self.form {
                Form::Tower { shaft } => Some(datum_y + shaft),
                Form::Flank { eave, .. } => Some(datum_y + eave),
                Form::Curtain { .. } => None,
            },
        });
    }
}
