//! The road parties' way through the city. The ordinary street graph is
//! for a 35 cm walker. In particular it hugs the north wall from the Wool
//! Gate and threads between stalls at the Tallage. A loaded wagon needs the
//! open side of those streets. Keep the existing stops and arrival radii.
use super::*;

// Bends on the baked walk surface in metres, in travel order. The Wool
// Gate turn opens onto the wall road. Keep north of the houses at x=72,
// then come into the loft yard round the end of bay four. The foot
// lanes converge diagonally on Seven Lofts. Stand across the open
// apron on market days, clear of those approaches from either gate.
type Bend = (f64, f64);
const WOOL_LOFTS: &[Bend] = &[
    (-24.375, 323.5),
    (-22., 318.),
    (-16., 315.5),
    (40., 316.),
    (64., 325.),
    (87., 324.),
    (109., 302.),
    (144., 293.),
    (175., 277.),
    (218., 248.25),
    (235., 247.25),
    (237.25, 244.),
    (237.25, 237.125),
    (238.625, 234.625),
];
// The Stone Gate has two runs. On Lowmarket cross to the Cut and
// approach the Tallage stall from the open end. At Lamplight turn out
// beside it instead of walking back through the waiting horse.
const STONE_TALLAGE: &[Bend] = &[
    (232., 99.5),
    (215., 113.),
    (103., 111.),
    (74., 99.5),
    (66., 105.),
    (-183., 98.5),
    (-199., 95.5),
    (-212., 83.),
];
const STONE_LOFTS: &[Bend] = &[
    (331.75, 105.5),
    (330.75, 120.5),
    (270.5, 188.),
    (269.5, 221.5),
    (268.5, 230.5),
    (265.375, 234.625),
];
const LOFTS_DRAPERS: &[Bend] = &[
    (249.5, 231.),
    (248.5, 228.),
    (246., 226.5),
    (242.5, 225.5),
    (240., 217.),
    (234., 166.),
    (238., 158.),
    (238.5, 146.5),
    (221.5, 142.5),
    (191., 156.5),
    (172., 171.5),
    (130.5, 198.),
];
const DRAPERS_WOOL: &[Bend] = &[
    (25., 249.5),
    (2., 282.5),
    (-1., 290.),
    (-9.5, 293.5),
    (-23.5, 324.),
];
// Lantern Road must turn back east from either stand. Sweep across the
// open apron on a roughly 3.5 m radius. A walker can reverse more tightly,
// but that folds the shafts back against the front axle as it comes round.
const DRAPERS_STONE: &[Bend] = &[
    (103.25, 211.5),
    (101.975, 210.25),
    (101.5, 208.5),
    (101.975, 206.75),
    (103.25, 205.47),
    (105., 205.),
    (109., 204.5),
    (138.5, 194.25), // keep the near wheels south of the corner at (138, 192)
    (151., 186.5),
    (181., 164.5),
    (200.5, 153.5),
    (210.5, 146.),
    (268., 104.5),
    (300., 98.),
];
const TALLAGE_TURN: &[Bend] = &[
    (-212.625, 68.25),
    (-211., 67.5),
    (-209.25, 67.75),
    (-207.75, 69.),
    (-207.375, 70.75),
    (-207.75, 72.5),
    (-209., 74.625),
];

/// Colin and Clement walk to the right of the head, Douce on the far
/// side. Their paths are offset from the same bends, so no change of
/// formation needs to move a body by fiat or override a conversation.
fn side(id: &ActorId) -> f64 {
    match id.as_str() {
        "cbred" | "clant" => 0.96,
        "dbred" => -1.14,
        _ => 0.0,
    }
}

/// Offset lanes differ in length at every bend. Match the pace of the
/// three walkers to the horse's cheek, also when setting out again from
/// separate positions at a stand. Sample before anyone takes this step.
pub(crate) fn crew_pace(world: &World) -> impl Fn(&ActorId) -> Option<f64> + use<> {
    let walking = |id: &str| {
        let actor = world.characters.get(id)?;
        let route = actor.state.movement.as_ref()?;
        (actor.state.economic_class == EconomicClass::RoadParty
            && world.is_present(actor.id())
            && actor.state.intent.is_none()
            && !world.custody.holds(actor.id())
            && !route.exact_local
            && route.patrol.is_none())
        .then_some((actor, &route.path))
    };
    let pace = |merchant: &str, member: &str| -> Option<f64> {
        let (lead, route) = walking(merchant)?;
        let (walker, lane) = walking(member)?;
        // Only a matched pair of cart lanes has these displaced endpoints.
        let spacing = route.last()?.distance(*lane.last()?);
        if (spacing - side(walker.id()).abs()).abs() > 0.01 {
            return None;
        }
        let forward = (*route.first()? - lead.position_m()).try_normalize()?;
        let behind = (lead.position_m() - walker.position_m()).dot(forward);
        // Settle just over a metre behind the leader. A short inside lane
        // calls for a slower walk and the outside of a bend for a brisk one.
        Some(WALK_SPEED_MPS + ((behind - 1.15) * 1.5).clamp(-1.5, 1.0))
    };
    let colin = pace("rbrde", "cbred");
    let douce = pace("rbrde", "dbred");
    let clement = pace("rlant", "clant");
    move |id| match id.as_str() {
        "cbred" => colin,
        "dbred" => douce,
        "clant" => clement,
        _ => None,
    }
}

pub(super) fn inward(party: &RoadParty) -> Option<Vec3> {
    match party.id.as_str() {
        "brede_wool_gate" => Some(Vec3::NEG_Z),
        "lantern_stone_gate" => Some(Vec3::NEG_X),
        _ => None,
    }
}

pub(super) fn entry(party: &RoadParty, member: &ActorId, index: usize) -> Vec3 {
    let Some(inward) = inward(party) else {
        return party.gate_point + Vec3::X * (index as f64 * 0.8);
    };
    let lead = if inward == Vec3::NEG_Z { 1.65 } else { 2.5 };
    let advance = if member == &party.leader {
        lead
    } else {
        lead - 1.45
    };
    party.gate_point + inward * advance + inward.cross(Vec3::Y) * side(member)
}

pub(super) fn path(
    nav: &NavData,
    party: &RoadParty,
    actor: &Character,
    target: Vec3,
    day: Weekday,
) -> Option<Vec<Vec3>> {
    let from = actor.position_m();
    if actor.state.intent.is_none()
        && let Some(path) = wagon_lane(nav, party, actor.id(), from, target, day)
    {
        return Some(path);
    }
    // A personal errand, a traveller returning from one, a different
    // map or an interrupted trip off the road still has the ordinary
    // connector. Never draw a straight chord across untested ground.
    route_path_to_point(nav, actor.id(), from, target)
}

fn wagon_lane(
    nav: &NavData,
    party: &RoadParty,
    member: &ActorId,
    from: Vec3,
    to: Vec3,
    day: Weekday,
) -> Option<Vec<Vec3>> {
    let place = |name| nav.place(name).map(|p| nav.node_point(p.node));
    let lofts = place("Seven Lofts")?;
    let drapers = place("The Draper's Reach")?;
    let tallage = place("The Tallage")?;
    let gate = party.gate_point;
    // The Tallage node itself abuts a stall. This last point is well
    // within the existing six-metre post, on the near side of the stall.
    let stand = Vec3::new(-214., WALK_Y, 68.);
    let (start, bends, end) = match party.id.as_str() {
        "brede_wool_gate" if to == lofts => (gate, WOOL_LOFTS, lofts),
        "lantern_stone_gate" if to == lofts => (gate, STONE_LOFTS, lofts),
        "lantern_stone_gate" if to == tallage => (gate, STONE_TALLAGE, stand),
        "brede_wool_gate" | "lantern_stone_gate" if to == drapers => {
            (lofts, LOFTS_DRAPERS, drapers)
        }
        "brede_wool_gate" if to == gate => (drapers, DRAPERS_WOOL, gate),
        "lantern_stone_gate" if to == gate && day == Weekday::Lowmarket => {
            (gate, STONE_TALLAGE, stand)
        }
        "lantern_stone_gate" if to == gate => (drapers, DRAPERS_STONE, gate),
        _ => return None,
    };
    let points = |bends: &'static [Bend]| bends.iter().map(|&(x, z)| Vec3::new(x, WALK_Y, z));
    let mut lane = vec![start];
    lane.extend(points(bends));
    lane.push(end);
    if end == stand && to == gate {
        lane.reverse();
        lane.splice(1..1, points(TALLAGE_TURN));
    }

    let offset = side(member);
    if offset != 0.0 {
        let mut previous = lane[0];
        for i in 0..lane.len() {
            let at = lane[i];
            let next = lane[(i + 1).min(lane.len() - 1)];
            let tangent = (at - previous).normalize_or_zero() + (next - at).normalize_or_zero();
            lane[i] += tangent.normalize_or_zero().cross(Vec3::Y) * offset;
            previous = at;
        }
    }

    // Rejoin a leg after a pause at the closest point on the polyline,
    // including pauses midway down a long straight. A prior stop may be
    // anywhere in the old post's arrival circle.
    let (i, gap) = lane
        .windows(2)
        .enumerate()
        .map(|(i, segment)| {
            let delta = segment[1] - segment[0];
            let t = (from - segment[0]).dot(delta) / delta.length_squared();
            (i, (segment[0] + delta * t.clamp(0., 1.)).distance(from))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))?;
    if gap > ROUND_ARRIVE_RADIUS_M + 2.0 {
        return None;
    }
    lane.drain(..=i);
    let mut origin = from;
    for &point in &lane {
        if !nav.segment_walkable_exact(origin, point) {
            return None;
        }
        origin = point;
    }
    Some(lane)
}
