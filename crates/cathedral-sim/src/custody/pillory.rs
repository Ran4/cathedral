//! A second place of confinement for one of the Stone House's inmates.
//! Anyone watching either end of the journey can follow him all the way.
use super::*;
use crate::{Movement, NavData, WALK_Y, WorldTime, nav::LocalPathBudget};

pub const AUBIN: &str = "p00b0";
const SQUARE: &str = "The Bellstand";
const PILLORY: &str = "the pillory at the Bellstand";
/// North end of the crier's platform. The prisoner faces north (+X).
pub const FEET: Vec3 = Vec3::new(24.125, WALK_Y, -171.125);
pub const FACING: f64 = -std::f64::consts::FRAC_PI_2;
pub const ATTENDANT: Vec3 = Vec3::new(25.375, WALK_Y, -172.5);
/// The last step of a walk can receive a 4.5 cm separation nudge.
pub const AT_POST: f64 = 0.05;
/// Beyond the far edge of the puppet fade (150 m), with room for
/// limbs, the camera offset and a frame of motion in either direction.
const UNSEEN_M: f64 = 165.0;

pub fn scheduled(time: WorldTime) -> bool {
    time.office == Office::HighWick && time.weekday.is_market_day()
}

fn original(record: &CustodyRecord) -> bool {
    record.authored
        && record.state == Confinement::Committed
        && record.officer.is_none()
        && record.notice_id.is_none()
        && record.sentence_due_game_days.is_none()
        && record.sentence_office.is_none()
}

/// A saved or interrupted journey, an empty frame and a fresh arrest
/// are all distinct from a prisoner actually in the boards.
pub fn occupied(world: &World) -> bool {
    if !world.current_time.is_some_and(scheduled) || world.custody.pillory_trip.is_some() {
        return false;
    }
    let Some((id, record)) = world.custody.held.get_key_value(AUBIN) else {
        return false;
    };
    original(record)
        && !record.is_held()
        && record.station.name == PILLORY
        && record.station.point == FEET
        && world.is_present(id)
        && !world.characters[id].is_walking()
        && world.characters[id].position_m().distance(FEET) <= AT_POST
}

// Use the same rings and clearance as an arrival under escort. A new
// commitment may have taken Aubin's old standing while he was away.
fn free_standing(world: &World, gaol: &Station) -> Option<Vec3> {
    let others: Vec<_> = world
        .custody
        .iter()
        .filter(|(id, r)| {
            id.as_str() != AUBIN
                && r.state == Confinement::Committed
                && r.station.place_id == gaol.place_id
        })
        .filter_map(|(id, _)| world.characters.get(id).map(|a| a.position_m()))
        .collect();
    cell_standings(world, gaol.point, others.len() + 1)
        .into_iter()
        .find(|at| {
            others
                .iter()
                .all(|other| other.distance(*at) > INMATE_SPACING_M / 2.0)
        })
}

// Pass south of the watch tower. Approach the back of the boards
// between the splayed feet and the corner of the crier's platform.
fn walk(nav: &NavData, from: Vec3, to: Vec3) -> Option<Movement> {
    let budget = LocalPathBudget::VISIT;
    let bend = Vec3::new(26.125, WALK_Y, -195.125);
    let behind = Vec3::new(23.625, WALK_Y, -171.875);
    // A transfer can be interrupted at any point, even by the next
    // bell. Never send him back round the tower for the last few steps.
    let (a, b) = if to == FEET {
        (from, behind)
    } else if from.distance(FEET) <= AT_POST {
        (behind, to)
    } else {
        (from, to)
    };
    let mut walk = if let Some(route) = nav.local_route(a, b, budget) {
        route.into_movement(0.0)
    } else {
        let mut walk = nav.local_route(a, bend, budget)?.into_movement(0.0);
        walk.path
            .extend(nav.local_route(bend, b, budget)?.points.into_iter().skip(1));
        walk
    };
    if from != a {
        if !nav.segment_walkable_exact(from, a) {
            return None;
        }
        walk.path.insert(0, a);
    }
    if to != b {
        if !nav.segment_walkable_exact(b, to) {
            return None;
        }
        walk.path.push(to);
    }
    Some(walk)
}

fn unseen(viewer: Vec3, from: Vec3, to: Vec3) -> bool {
    [from, to]
        .into_iter()
        .all(|p| f64::hypot(viewer.x - p.x, viewer.z - p.z) > UNSEEN_M)
}

/// Run immediately after the fixed mover and before the committed roam
/// check. Return true only while the normal mover has a custody walk.
pub(super) fn transfer(
    world: &mut World,
    player: Option<&ActorId>,
    moved: &mut Vec<ActorId>,
) -> bool {
    let outward = world.current_time.is_some_and(scheduled);
    let trip = world.custody.pillory_trip;
    let Some(actor) = world.characters.get(AUBIN) else {
        return false;
    };
    let id = actor.id();
    let record = world.custody.get(id).filter(|r| {
        original(r)
            && (r.station.name == PILLORY
                || (r.station.stone_house && r.station.name == STONE_HOUSE_PLACE_NAME))
    });
    let Some(record) = record.filter(|_| world.is_present(id) && actor.control().is_llm()) else {
        // Release or replacement ends the transfer, even halfway through.
        // Leave any subsequent ordinary walk alone.
        world.custody.pillory_trip = None;
        if let Some(to) = trip
            && actor
                .state
                .movement
                .as_ref()
                .is_some_and(|m| m.exact_local && m.path.last() == Some(&to))
        {
            world.characters.get_mut(AUBIN).unwrap().state.movement = None;
            moved.push(ActorId::from_raw(AUBIN));
        }
        return false;
    };
    let at = actor.position_m();
    let here = record.station.name == PILLORY;
    // An officer can stop the journey. Keep its destination and let the
    // committed sweep halt the walk until the last hand comes off.
    if record.is_held()
        || (trip.is_none() && here == outward)
        || at.distance(record.station.point) > COMMITTED_ROAM_M
    {
        return false;
    }
    if let Some(to) = trip
        && (to == FEET) == outward
        && actor
            .state
            .movement
            .as_ref()
            .is_some_and(|m| m.exact_local && m.path.last() == Some(&to))
    {
        world.custody.held.get_mut(AUBIN).unwrap().station.point = at;
        return true;
    }

    let Some(nav) = world.nav.as_deref() else {
        return false;
    };
    let Some(gaol) = stone_house(&world.places) else {
        return false;
    };
    let Some(square) = world.places.named(SQUARE) else {
        return false;
    };
    let Some(to) = (if outward {
        Some(FEET)
    } else {
        free_standing(world, &gaol)
    }) else {
        return false;
    };
    if !nav.segment_walkable_exact(to, to) {
        return false;
    }
    let arrived = at.distance(to) <= AT_POST;
    let hidden = trip.is_none()
        && player
            .and_then(|id| world.characters.get(id))
            .is_some_and(|viewer| unseen(viewer.position_m(), at, to));
    let frame = Station {
        place_id: square.id.clone(),
        name: PILLORY.into(),
        point: FEET,
        stone_house: false,
    };
    if !arrived && !hidden {
        let Some(route) = walk(nav, at, to) else {
            return false;
        };
        world.characters.get_mut(AUBIN).unwrap().state.movement = Some(route);
        world.custody.held.get_mut(AUBIN).unwrap().station = Station { point: at, ..frame };
        world.custody.pillory_trip = Some(to);
        return true;
    }

    let actor = world.characters.get_mut(AUBIN).unwrap();
    // A real walker keeps the last separation adjustment. A distant
    // change belongs on the snapshot, never a 45 m interpolation sample.
    if hidden {
        actor.state.position_m = to;
    }
    actor.state.facing_yaw = if outward {
        FACING
    } else {
        (to.x - gaol.point.x).atan2(to.z - gaol.point.z)
    };
    actor.state.movement = None;
    world.custody.pillory_trip = None;
    world.custody.held.get_mut(AUBIN).unwrap().station = if outward { frame } else { gaol };
    if hidden {
        moved.retain(|id| id.as_str() != AUBIN);
        world.touch_public_state();
    } else {
        moved.push(ActorId::from_raw(AUBIN));
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pillory_never_changes_station_in_range_of_either_end() {
        let cell = Vec3::new(47.525, WALK_Y, -207.375);
        let along = (FEET - cell).normalize();
        for observer in [
            FEET + along * 150.0,
            cell - along * 150.0,
            FEET + Vec3::Y * 300.0,
        ] {
            assert!(!unseen(observer, cell, FEET));
            assert!(!unseen(observer, FEET, cell));
        }
        assert!(unseen(FEET + along * (UNSEEN_M + 1.0), cell, FEET));
    }
}
