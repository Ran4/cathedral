use std::collections::BTreeSet;

use super::{geometry::*, *};

const STEP: f32 = 0.095;
const STONE_AHEAD: f64 = 0.38;
const RECESS_DEPTH: f64 = 1.80;

/// The f32 probe matches the facade builder. The cut and pad edges are then
/// located on the original straight segment, in f64, for the street builder.
struct Frame {
    a: Xz,
    b: Xz,
    along: f64,
    out: Xz,
    probe: Xz,
    center: Xz,
    solid: SolidId,
    support: SupportId,
}

impl Frame {
    fn new(
        input: &HouseInput<'_>,
        sign: f64,
        door: StreetDoor,
        id: AccessId,
    ) -> Result<Self, FoundationError> {
        let invalid = || FoundationError {
            access: Some(id),
            edge: Some(door.edge),
            ..FoundationError::new(input.building, Fault::InvalidOpening)
        };
        let Some(&Wall::Ground {
            solid, boundary, ..
        }) = input.walls.get(door.edge)
        else {
            return Err(invalid());
        };
        let a = input.polygon[door.edge];
        let b = input.polygon[(door.edge + 1) % input.polygon.len()];
        let delta = [b[0] - a[0], b[1] - a[1]];
        let length = (delta[0] * delta[0] + delta[1] * delta[1]).sqrt();
        // Keep these decisions in the local frame even at a very high address.
        if input.shell[0] > 0.1
            || door.bottom > 0.1
            || ![
                door.width,
                door.height,
                door.along,
                door.bottom,
                door.local_rise,
                length,
            ]
            .into_iter()
            .all(f32::is_finite)
            || door.width <= 0.
            || length <= 0.
            || door.local_rise < -DOOR_DROP
            || door.height <= door.local_rise + STEP
            || !door.minimum.into_iter().all(|v| finite(v) && v >= 0.)
            || door.bottom + door.height > input.shell[1]
            || (door.home && (door.width != 1.35 || door.height != 2.5))
        {
            return Err(invalid());
        }
        let dir = delta.map(|x| x * length.recip());
        let normal = [dir[1] * sign as f32, -dir[0] * sign as f32];
        let center = [a[0] + dir[0] * door.along, a[1] + dir[1] * door.along];
        let probe = [center[0] + normal[0] * 0.3, center[1] + normal[1] * 0.3];
        let (a, b) = (a.map(f64::from), b.map(f64::from));
        let out = outward(a, b, sign);
        let along = door.along as f64;
        if along < 0. || along > len(sub(b, a)) {
            return Err(invalid());
        }
        Ok(Self {
            a,
            b,
            along,
            out,
            center: center.map(f64::from),
            probe: probe.map(f64::from),
            solid,
            support: boundary.support,
        })
    }

    fn point(&self, across: f64, depth: f64) -> Xz {
        let t = (self.along + across) / len(sub(self.b, self.a));
        offset(lerp(self.a, self.b, t), self.out, depth)
    }

    fn rectangle(&self, half: f64, near: f64, far: f64) -> Vec<Xz> {
        vec![
            self.point(-half, near),
            self.point(half, near),
            self.point(half, far),
            self.point(-half, far),
        ]
    }

    fn landing(
        &self,
        house: &mut FoundationPlan,
        access: &Access<'_>,
        door: StreetDoor,
        stations: &mut Vec<Xz>,
    ) -> Result<(Vec<Xz>, f64, DoorSeat), FoundationError> {
        let invalid = || FoundationError {
            edge: Some(door.edge),
            access: Some(access.id),
            support: Some(access.support),
            solid: Some(self.solid),
            xz: Some(self.center),
            ..FoundationError::new(&house.building, Fault::InvalidOpening)
        };
        if self.support != access.support {
            return Err(invalid());
        }
        let jamb = door.width as f64 * 0.5;
        let stone = f64::from(door.width * 0.5 + 0.05);
        let mut half = stone.max(door.minimum[0] * 0.5);
        let mut depth = STONE_AHEAD.max(door.minimum[1]);
        if let Some(stop) = access.stop {
            let from_wall = sub(stop.xz, self.point(0., 0.));
            let out = dot(self.out, from_wall);
            let across = cross(self.out, from_wall).abs();
            if door.home && (!(0.45..=1.1).contains(&out) || across > 0.45) {
                return Err(invalid().at(stop.xz));
            }
            // The body is a world-axis square, not a circle aligned to the
            // door. Reserve its farthest projected corner on both axes.
            let origin = self.point(0., 0.);
            let mut required = [0_f64; 2];
            for corner in body(stop.xz) {
                let delta = sub(corner, origin);
                let d = dot(self.out, delta);
                if d < 0. {
                    return Err(invalid().at(corner));
                }
                required[0] = required[0].max(cross(self.out, delta).abs());
                required[1] = required[1].max(d);
            }
            // Cover the rounded footprint also after rounding the outer
            // corners of the pad. Never move the inner edge off the wall.
            let padding = corner_roundoff(&[self.a, self.b, stop.xz]);
            half = half.max(required[0] + padding);
            depth = depth.max(required[1] + padding);
        } else if door.home {
            return Err(invalid());
        }
        if self.along - half < 0. || self.along + half > len(sub(self.b, self.a)) {
            return Err(invalid());
        }
        for width in [jamb, stone, half] {
            stations.extend([self.point(-width, 0.), self.point(width, 0.)]);
        }
        let foot = door.bottom + door.local_rise;
        let world_y = house.datum_y + f64::from(foot);
        let seat = DoorSeat {
            opening: door,
            center: self.center,
            out: self.out,
            probe: self.probe,
            sill_y: house.datum_y + f64::from(foot + STEP),
            lintel_y: house.datum_y + f64::from(door.bottom + door.height),
            clear_height: f64::from((door.height - STEP) - door.local_rise),
        };
        if door.home {
            // Reserve the entire inward reveal. It includes the 89-degree leaf
            // and its hardware, but does not punch through the house collider.
            house.reserved.push(Reservation {
                kind: SpaceKind::Recess,
                access: Some(access.id),
                support: access.support,
                outline: self.rectangle(jamb, -RECESS_DEPTH, 0.),
                world_y: [seat.sill_y, seat.lintel_y],
                solid: Some(self.solid),
            });
        }
        Ok((self.rectangle(half, 0., depth), world_y, seat))
    }
}

/// Produce the constraints for one building. The sample is regional terrain
/// (including any agreed street-profile revision) before local steps and pads.
/// Only an explicit site binding may choose a different reference.
pub fn plan(
    input: &HouseInput<'_>,
    mut sample: impl FnMut(Xz) -> Option<[f64; 3]>,
) -> Result<FoundationPlan, FoundationError> {
    let polygon: Vec<_> = input.polygon.iter().map(|p| p.map(f64::from)).collect();
    let fail = |fault| FoundationError::new(input.building, fault);
    if input.building.is_empty()
        || input.walls.len() != polygon.len()
        || !valid(&polygon, false)
        || !input.shell.into_iter().all(f32::is_finite)
        || input.shell[0] >= input.shell[1]
    {
        return Err(fail(Fault::InvalidHouse));
    }
    let sign = area(&polygon).signum();
    let mut samples = 0;
    let mut ground = |p: Xz| -> Result<f64, FoundationError> {
        if p.into_iter().all(finite) {
            samples += 1;
            if let Some([h, gx, gz]) = sample(p)
                && finite(h)
                && gx.is_finite()
                && gz.is_finite()
            {
                return Ok(h);
            }
        }
        Err(fail(Fault::UnknownHeight).at(p))
    };
    let datum_y = match input.datum {
        Datum::Fixed(y) => y,
        Datum::At(p) => ground(p)?,
        Datum::Door(id) => {
            let Some(Access {
                landing: Landing::Street(door),
                ..
            }) = input.accesses.iter().find(|a| a.id == id)
            else {
                return Err(FoundationError {
                    access: Some(id),
                    ..fail(Fault::InvalidAccess)
                });
            };
            let frame = Frame::new(input, sign, *door, id)?;
            ground(frame.probe).map_err(|e| FoundationError {
                access: Some(id),
                edge: Some(door.edge),
                ..e
            })?
        }
    };
    let shell_world = input.shell.map(|h| datum_y + h as f64);
    if !finite(datum_y)
        || !shell_world.into_iter().all(finite)
        || (shell_world[0] as f32) >= (shell_world[1] as f32)
    {
        return Err(fail(Fault::InvalidHouse));
    }
    let mut house = FoundationPlan {
        building: input.building.to_owned(),
        datum_y,
        range: None,
        shell_world,
        pads: Vec::new(),
        boundaries: Vec::new(),
        reserved: Vec::new(),
        samples: 0,
    };
    let mut stations: Vec<_> = edges(&polygon).map(|(a, b)| vec![a, b]).collect();
    let mut ids = BTreeSet::new();
    for access in input.accesses {
        let invalid = |fault| FoundationError {
            access: Some(access.id),
            support: Some(access.support),
            ..fail(fault)
        };
        let mut links = BTreeSet::new();
        if !ids.insert(access.id)
            || !finite(access.blend_m)
            || access.blend_m < 0.
            || access.stop.is_some_and(|p| !p.xz.into_iter().all(finite))
            || access.crossings.iter().any(|c| {
                !links.insert(c.id)
                    || c.from.support == c.to.support
                    || (access.support != c.from.support && access.support != c.to.support)
            })
        {
            return Err(invalid(Fault::InvalidAccess));
        }
        let (outline, world_y, door) = match access.landing {
            Landing::Street(d) => {
                let frame = Frame::new(input, sign, d, access.id)?;
                let (ring, y, seat) =
                    frame.landing(&mut house, access, d, &mut stations[d.edge])?;
                (ring, y, Some(seat))
            }
            Landing::Site { outline, level } => {
                let y = match level {
                    Level::Local(y) => datum_y + y,
                    Level::GroundAt(p) => ground(p).map_err(|e| FoundationError {
                        access: Some(access.id),
                        ..e
                    })?,
                };
                (outline.to_vec(), y, None)
            }
        };
        if !finite(world_y) || !valid(&outline, true) {
            return Err(invalid(Fault::InvalidAccess));
        }
        for prior in &house.pads {
            if let (Some(a), Some(b)) = (prior.door, door) {
                let (a, b) = (a.opening, b.opening);
                if a.edge == b.edge && (a.along - b.along).abs() < (a.width + b.width) * 0.5 {
                    return Err(FoundationError {
                        edge: Some(b.edge),
                        ..invalid(Fault::InvalidOpening).at(outline[0])
                    });
                }
            }
            if prior.support == access.support
                && prior.world_y != world_y
                && touches(&prior.outline, &outline)
            {
                return Err(invalid(Fault::ConflictingLevel)
                    .at(outline[0])
                    .values(prior.world_y, world_y));
            }
        }
        if let Some(stop) = access.stop {
            let square = body(stop.xz);
            for p in square {
                if len(sub(p, nearest(&outline, p))) > 1e-9 {
                    return Err(invalid(Fault::InvalidAccess).at(p));
                }
            }
            house.reserved.push(Reservation {
                kind: SpaceKind::Standing,
                access: Some(access.id),
                support: access.support,
                outline: square.to_vec(),
                world_y: [world_y, world_y + STANDING],
                solid: None,
            });
        }
        for sweep in access.sweeps {
            let band = sweep.local_y.map(|y| world_y + y);
            if !valid(sweep.outline, true)
                || !band.into_iter().all(finite)
                || band[0] as f32 >= band[1] as f32
            {
                return Err(invalid(Fault::InvalidAccess));
            }
            house.reserved.push(Reservation {
                kind: SpaceKind::Sweep,
                access: Some(access.id),
                support: access.support,
                outline: sweep.outline.to_vec(),
                world_y: band,
                solid: None,
            });
        }
        let mut approaches = Vec::new();
        for approach in access.approaches {
            let target = approach.target;
            let target_y = ground(target.xz).map_err(|e| FoundationError {
                access: Some(access.id),
                ..e
            })? + approach.local_rise;
            if !finite(target_y) {
                return Err(invalid(Fault::InvalidAccess).at(target.xz));
            }
            let nearest = nearest(&outline, target.xz);
            let run = len(sub(target.xz, nearest));
            let rise = target_y - world_y;
            let flag = match approach.way {
                Way::Street => 0.12,
                Way::Ramp => 0.16,
            };
            approaches.push(Transition {
                target,
                way: approach.way,
                nearest,
                target_y,
                run,
                rise,
                review: rise.abs() > flag * run,
            });
        }
        house.pads.push(Pad {
            id: access.id,
            support: access.support,
            outline,
            world_y,
            blend_m: access.blend_m,
            stop: access.stop,
            door,
            approaches,
            crossings: access.crossings.to_vec(),
        });
    }

    let mut keys = BTreeSet::new();
    for (edge, (wall, mut points)) in input.walls.iter().zip(stations).enumerate() {
        let Wall::Ground {
            boundary,
            solid,
            max_local_y,
        } = *wall
        else {
            continue;
        };
        let here = |fault| FoundationError {
            boundary: Some(boundary),
            support: Some(boundary.support),
            edge: Some(edge),
            solid: Some(solid),
            ..fail(fault)
        };
        let highest = datum_y + max_local_y;
        if !keys.insert(boundary.id) || !finite(highest) || highest >= shell_world[1] {
            return Err(here(Fault::InvalidBoundary));
        }
        let (a, b) = (points[0], points[1]);
        let dir = sub(b, a);
        let station = |p: Xz| dot(sub(p, a), dir) / len(dir);
        points.sort_by(|&p, &q| station(p).total_cmp(&station(q)));
        points.dedup();
        let mut raw = Vec::with_capacity(points.len());
        for (i, &p) in points.iter().enumerate() {
            if i > 0 && delivered(points[i - 1]) == delivered(p) {
                return Err(here(Fault::InvalidBoundary).at(p));
            }
            raw.push(ground(p).map_err(|e| FoundationError {
                station: Some(station(p)),
                ..here(e.fault).at(p)
            })?);
        }
        house.boundaries.push(BoundaryPlan {
            key: boundary,
            solid,
            edge: Some(edge),
            xz: points,
            raw_y: Some(raw),
            role: Role::Wall {
                highest,
                outward: outward(a, b, sign),
            },
            low: Vec::new(),
        });
    }
    for &Retaining {
        solid,
        toe,
        crest,
        line,
    } in input.retaining
    {
        if toe.support == crest.support
            || line.len() < 2
            || !line.iter().flatten().copied().all(finite)
            || line.windows(2).any(|p| delivered(p[0]) == delivered(p[1]))
        {
            return Err(FoundationError {
                solid: Some(solid),
                boundary: Some(toe),
                ..fail(Fault::InvalidBoundary)
            });
        }
        for (key, role) in [(toe, Role::Toe { crest }), (crest, Role::Crest { toe })] {
            if !keys.insert(key.id) {
                return Err(FoundationError {
                    solid: Some(solid),
                    boundary: Some(key),
                    ..fail(Fault::InvalidBoundary)
                });
            }
            house.boundaries.push(BoundaryPlan {
                key,
                solid,
                edge: None,
                xz: line.to_vec(),
                raw_y: None,
                role,
                low: Vec::new(),
            });
        }
    }
    for span in input.spans {
        let invalid = || FoundationError {
            solid: Some(span.solid),
            support: Some(span.support),
            ..fail(Fault::InvalidAccess)
        };
        let access = match span.underside {
            LevelRef::House(_) => None,
            LevelRef::Pad(id, _) => Some(id),
        };
        let underside = house
            .anchor(span.underside)
            .ok_or_else(|| FoundationError {
                access,
                ..invalid()
            })?;
        if !valid(span.outline, true)
            || !finite(span.required)
            || span.required <= 0.
            || !finite(underside - span.required)
            || (underside - span.required) as f32 >= underside as f32
        {
            return Err(invalid());
        }
        house.reserved.push(Reservation {
            kind: SpaceKind::Overhead,
            access,
            support: span.support,
            outline: span.outline.to_vec(),
            world_y: [underside - span.required, underside],
            solid: Some(span.solid),
        });
    }
    house.range = limits::check(input, &house, &mut ground)?;
    house.samples = samples;
    Ok(house)
}
