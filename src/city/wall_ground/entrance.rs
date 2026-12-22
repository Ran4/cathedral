use super::passage::Bar;
use super::ring::Layout;
use super::{
    Barrier, CityPlan, Form, GateFit, Masonry, Opening, Pad, Part, Rect, SolidFit, SolidId,
    SupportId, WallFault, Xz,
};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Gate {
    Wool,
    Stone,
    Harne,
    River,
    Reed,
}

impl Gate {
    pub const ALL: [Self; 5] = [
        Self::Wool,
        Self::Stone,
        Self::Harne,
        Self::River,
        Self::Reed,
    ];

    pub fn center(self) -> Xz {
        super::super::WALL_OPENINGS[self as usize]
            .0
            .as_dvec2()
            .to_array()
    }

    pub fn depth_axis(self) -> usize {
        usize::from(matches!(self, Self::Wool | Self::Harne))
    }

    pub(super) fn tower_ids(self) -> &'static [&'static str] {
        match self {
            Self::Wool => &["gate_wool_1", "gate_wool_2"],
            Self::Stone => &["gate_stone_1", "gate_stone_2"],
            Self::Harne => &["gate_harne_1", "gate_harne_2"],
            Self::River => &["gate_river_1", "gate_river_2"],
            Self::Reed => &["gate_reed_1"],
        }
    }

    fn store(self) -> Option<Rect> {
        let span = match self {
            Self::Wool | Self::Harne => 58.0,
            Self::Stone => 68.0,
            Self::River => 82.0,
            Self::Reed => return None,
        };
        let [x, z] = self.center();
        let mut half = [span * 0.5; 2];
        half[self.depth_axis()] = 3.5;
        Some(Rect {
            min: [x - half[0], z - half[1]],
            max: [x + half[0], z + half[1]],
        })
    }
}

/// The requested through lane is a transverse interval in world coordinates.
/// M2 chooses the reservation before triangulation. Reed has no through lane.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GateRequest {
    pub gate: Gate,
    pub support: SupportId,
    pub pad_id: u32,
    pub blend_m: f64,
    pub lane: Option<[f64; 2]>,
}

#[derive(Clone, Debug)]
pub(crate) struct Seat {
    pub id: u32,
    pub support: SupportId,
    pub ring_xz: [Xz; 4],
    pub world_y: f64,
    pub blend_m: f64,
}

impl Seat {
    pub fn pad(&self) -> Pad<'_> {
        Pad {
            id: self.id,
            support: self.support,
            xz: &self.ring_xz,
            world_y: self.world_y,
            blend_m: self.blend_m,
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct GatePlan {
    pub gate: Gate,
    pub seat: Seat,
    pub lane: Option<Rect>,
    pub opening: Option<Opening>,
    pub blocked_by: Option<Part>,
    /// Projected overhead solid, never a request for a wall at street level.
    pub store: Option<SolidFit>,
    pub barrier: Option<Barrier>,
    /// Foot of the fully swung planks beyond the inner ends of the flanks.
    /// Between the towers their thickness is partly let into the masonry.
    pub tip_floor: Option<Rect>,
}

/// Transverse sections of the requested lane, in increasing X or Z.
/// Both live on the seat's street support. Between neighbouring patches
/// they can be supplied as shared seams, never as new route nodes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Approaches {
    pub outside: [Xz; 2],
    pub inside: [Xz; 2],
}

impl GatePlan {
    pub fn approaches(&self) -> Option<Approaches> {
        let lane = self.lane?;
        let depth = self.gate.depth_axis();
        let mut a = lane.max;
        a[depth] = lane.min[depth];
        let mut b = lane.min;
        b[depth] = lane.max[depth];
        let low = [lane.min, a];
        let high = [b, lane.max];
        let (outside, inside) = match self.gate {
            Gate::River | Gate::Harne => (low, high),
            Gate::Stone | Gate::Wool => (high, low),
            Gate::Reed => return None,
        };
        Some(Approaches { outside, inside })
    }

    pub(super) fn place(&self) -> GateFit {
        GateFit {
            gate: self.gate,
            support: self.seat.support,
            datum_y: self.seat.world_y as f32,
            store: self.store,
            barrier: self.barrier,
            opening: self.opening,
            blocked_by: self.blocked_by,
        }
    }

    pub fn leaf_floor(&self) -> Option<Rect> {
        self.barrier.map(Barrier::floor)
    }
}

/// The wall opening in the cadastral drawing, the gap between tower faces,
/// and the common strip beside *all* the built wall boxes are distinct.
pub(super) fn prepare(
    city: &CityPlan,
    request: GateRequest,
    layout: &Layout,
    bind: &mut impl FnMut(Part) -> Result<SolidId, WallFault>,
    height: &mut impl FnMut(Part, Xz) -> Result<f64, WallFault>,
    masonry: &mut Vec<Masonry>,
) -> Result<GatePlan, WallFault> {
    let gate = request.gate;
    let invalid = WallFault::InvalidGate(gate);
    if !request.blend_m.is_finite() || request.blend_m < 0.0 {
        return Err(invalid);
    }
    let center = gate.center();
    let y = height(Part::Flank(gate, 1), center)?;
    let datum_y = y as f32;
    let mut bounds = Rect {
        min: center,
        max: center,
    };
    let depth = gate.depth_axis();
    let across = 1 - depth;
    let mut sides = [Part::Flank(gate, 1); 2];
    let mut throat = [f64::NEG_INFINITY, f64::INFINITY];
    let mut inner_face = center[0];
    for (i, &id) in gate.tower_ids().iter().enumerate() {
        let tower = city.buildings.iter().find(|b| b.id == id).ok_or(invalid)?;
        let polygon: &[[f32; 2]; 4] = tower.polygon.as_slice().try_into().map_err(|_| invalid)?;
        let outline = polygon.map(|p| p.map(f64::from));
        let r = Rect::bounds(&outline);
        if !r.valid() || !outline.iter().flatten().all(|v| v.is_finite()) {
            return Err(invalid);
        }
        let part = Part::Flank(gate, i as u8 + 1);
        match gate {
            Gate::River => inner_face = inner_face.max(r.max[0]),
            Gate::Stone => inner_face = inner_face.min(r.min[0]),
            _ => {}
        }
        for k in 0..2 {
            bounds.min[k] = bounds.min[k].min(r.min[k].floor());
            bounds.max[k] = bounds.max[k].max(r.max[k].ceil());
        }
        if gate != Gate::Reed {
            let side = usize::from(r.min[across] > center[across]);
            if throat[side].is_finite()
                || !outline
                    .iter()
                    .all(|p| (0..2).all(|k| p[k] == r.min[k] || p[k] == r.max[k]))
            {
                return Err(invalid);
            }
            throat[side] = if side == 0 {
                r.max[across]
            } else {
                r.min[across]
            };
            sides[side] = part;
        }
        // Keep classification in local space. The building renderer still
        // owns the original facade, thresholds, roof and chimney anchors.
        let (base, eave) = super::super::building_verticals(tower);
        if base != 0.0 {
            return Err(invalid);
        }
        masonry.push(Masonry {
            part,
            solid: bind(part)?,
            outline,
            footprint: outline,
            datum: [y; 4],
            form: Form::Flank {
                eave,
                ridge: eave + 4.2,
            },
        });
    }

    let mut store = None;
    let mut barrier = None;
    let mut tip_floor = None;
    let mut opening = None;
    let mut lane = None;
    let mut blocked_by = None;
    if let Some(lintel) = gate.store() {
        if !(throat[0] < center[across] && center[across] < throat[1])
            || !throat.into_iter().all(f64::is_finite)
        {
            return Err(invalid);
        }
        let part = Part::Store(gate);
        store = Some(SolidFit {
            part,
            solid: bind(part)?,
            footprint: lintel.corners(),
            bottom_y: datum_y + 8.5,
            top_y: datum_y + 19.0,
            eave_y: Some(datum_y + 15.5),
            datum_y,
        });
        if gate == Gate::Wool {
            // The curtain here is 17.5 m citywards of the vault.
            bounds.min[1] = 337.0;
        }
        if matches!(gate, Gate::River | Gate::Stone) {
            let gear = Barrier {
                solid: bind(Part::Barrier(gate))?,
                x: center[0] as f32,
                z: throat.map(|v| v as f32),
                inward: if gate == Gate::River { 1.0 } else { -1.0 },
                bottom_y: datum_y,
                bar: (gate == Gate::River).then_some(Bar {
                    x: -352.92,
                    locked_y: datum_y + 3.25,
                    raised_y: datum_y + 7.82,
                }),
            };
            // River's open planks reach well past the end of the towers.
            // A pad ending at the facade lets the rising street cut the wood.
            let swing = gear.floor();
            let tip = if gear.inward > 0. {
                swing.max[0]
            } else {
                swing.min[0]
            };
            if (tip - inner_face) * gear.inward as f64 > 0. {
                tip_floor = Some(Rect {
                    min: [inner_face.min(tip), swing.min[1] - 0.23],
                    max: [inner_face.max(tip), swing.max[1] + 0.23],
                });
            }
            bounds.min[0] = bounds.min[0].min(swing.min[0].floor());
            bounds.max[0] = bounds.max[0].max(swing.max[0].ceil());
            barrier = Some(gear);
        }
        for (part, r) in layout.obstacles() {
            if !bounds.touches(r) {
                continue;
            }
            if r.max[across] <= center[across] {
                if r.max[across] > throat[0] {
                    throat[0] = r.max[across];
                    sides[0] = part;
                }
            } else if r.min[across] >= center[across] {
                if r.min[across] < throat[1] {
                    throat[1] = r.min[across];
                    sides[1] = part;
                }
            } else {
                return Err(WallFault::Obstruction { gate, part });
            }
        }
        let [lo, hi] = request.lane.ok_or(invalid)?;
        let mut strip = bounds;
        strip.min[across] = throat[0];
        strip.max[across] = throat[1];
        let mut route = strip;
        route.min[across] = lo;
        route.max[across] = hi;
        if !route.valid() {
            return Err(invalid);
        }
        if lo <= throat[0] || hi >= throat[1] {
            let part = sides[usize::from(lo > throat[0])];
            return Err(WallFault::Obstruction { gate, part });
        }
        lane = Some(route);
        opening = Some(Opening {
            strip,
            sides,
            width_m: throat[1] - throat[0],
            headroom_m: 8.5,
        });
    } else {
        // The six-metre cut in the curtain ends inside a solid, rotated
        // cadastral tower. Keep the obstruction visible even on flat ground.
        let part = Part::Flank(gate, 1);
        if request.lane.is_some() {
            return Err(WallFault::Obstruction { gate, part });
        }
        blocked_by = Some(part);
    }

    Ok(GatePlan {
        gate,
        seat: Seat {
            id: request.pad_id,
            support: request.support,
            ring_xz: bounds.corners(),
            world_y: y,
            blend_m: request.blend_m,
        },
        lane,
        opening,
        blocked_by,
        store,
        barrier,
        tip_floor,
    })
}
