use super::passage::Bar;
use super::ring::Layout;
use super::{
    Barrier, CityPlan, Form, GateFit, Masonry, Opening, Part, Rect, SolidFit, SolidId, WallFault,
    Xz,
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

/// The lane that has to be free all the way through, across the gate in world
/// coordinates. Reed has none: nobody drives through its passage, that is cut in its tower (`gates/postern.rs`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct GateRequest {
    pub gate: Gate,
    pub lane: Option<[f64; 2]>,
}

/// The level ground below the towers and the leaves of a gate.
#[derive(Clone, Debug)]
pub(crate) struct Seat {
    pub ring_xz: [Xz; 4],
    pub world_y: f64,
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
}

impl GatePlan {
    pub(super) fn place(&self) -> GateFit {
        GateFit {
            gate: self.gate,
            datum_y: self.seat.world_y as f32,
            store: self.store,
            barrier: self.barrier,
            opening: self.opening,
            blocked_by: self.blocked_by,
        }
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
    for (i, &id) in gate.tower_ids().iter().enumerate() {
        let tower = city.buildings.iter().find(|b| b.id == id).ok_or(invalid)?;
        let polygon: &[[f32; 2]; 4] = tower.polygon.as_slice().try_into().map_err(|_| invalid)?;
        let outline = polygon.map(|p| p.map(f64::from));
        let r = Rect::bounds(&outline);
        if !r.valid() || !outline.iter().flatten().all(|v| v.is_finite()) {
            return Err(invalid);
        }
        let part = Part::Flank(gate, i as u8 + 1);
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
        });
        if gate == Gate::Wool {
            // The curtain here is 17.5 m citywards of the vault.
            bounds.min[1] = 337.0;
        }
        if matches!(gate, Gate::River | Gate::Stone) {
            bind(Part::Barrier(gate))?;
            let gear = Barrier {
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
            // River's open planks reach well past the end of the towers. Level
            // ground that ended at the facade would let the street cut the wood.
            let swing = gear.floor();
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
            ring_xz: bounds.corners(),
            world_y: y,
        },
        lane,
        opening,
        blocked_by,
        store,
        barrier,
    })
}
