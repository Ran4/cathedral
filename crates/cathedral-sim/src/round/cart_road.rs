//! The road parties' way through the city. The ordinary street graph is
//! for a 35 cm walker. In particular it hugs the north wall from the Wool
//! Gate and threads between stalls at the Tallage. A loaded wagon needs the
//! open side of those streets. Keep the existing stops and arrival radii.
use super::*;

#[cfg(test)]
mod tests;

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
// The Stone Gate has two runs. On Lowmarket pass Coswald's Yard by the
// street beside it, for the work fills the yard. Keep off the treadwheel
// of its crane, and cross to the Cut.
// Approach the Tallage stall from the open end. At Lamplight turn out
// beside it instead of walking back through the waiting horse.
const STONE_TALLAGE: &[Bend] = &[
    (275., 97.25),
    (239., 93.75),
    (189., 95.75),
    (174.5, 110.25),
    (171., 111.75),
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

// Walls cross three of these runs in the city that climbs, and a fourth leans to
// the side by a quarter. These keep a wheel's breadth and more from every wall,
// and no axle on them climbs more than one in seven. The Tallage is reached over
// the forecourt of the cathedral, past the foot of the crane.
const TERRACED_STONE_TALLAGE: &[Bend] = &[
    (284.75, 96.5), // clear of the hewn blocks at (284.8, 94.3)
    (279.75, 97.25),
    (264.25, 96.75),
    (243.25, 92.25),
    (230.25, 93.25),
    (220.25, 93.25),
    (206.5, 91.),
    (177.25, 80.5),
    (166., 76.5),
    (124., 71.5),
    (90.75, 67.5),
    (80.25, 69.),
    (79.75, 71.25),
    (80., 80.),
    (74.25, 98.),
    (66.75, 103.5),
    (65., 103.75),
    (50.25, 102.),
    (40., 103.5),
    (-2., 125.),
    (-41., 149.5),
    (-47., 152.25),
    (-49.5, 151.75),
    (-55., 146.),
    (-58., 133.5),
    (-65.5, 127.75),
    (-70.5, 105.),
    (-77.25, 99.5),
    (-87.5, 97.5),
    (-97.75, 101.25),
    (-121.75, 95.5),
    (-139.5, 96.25),
    (-153.5, 98.),
    (-183., 97.),
    (-199., 95.5),
    (-212., 83.),
];
const TERRACED_STONE_LOFTS: &[Bend] = &[
    (332.75, 105.25),
    (332.25, 107.25),
    (330.75, 117.5),
    (303., 160.25),
    (285., 178.75),
    (273.5, 184.),
    (271.75, 185.75),
    (270.25, 193.5),
    (268.5, 221.5),
    (268.5, 230.5),
    (265.375, 234.625),
];
const TERRACED_DRAPERS_WOOL: &[Bend] = &[
    (62., 232.),
    (32.5, 243.25),
    (30.25, 247.),
    (18., 256.75),
    (11.5, 261.75),
    (-12.25, 272.5),
    (-16.5, 277.75),
    (-17.5, 298.75),
    (-24.25, 307.),
    (-24.375, 330.),
];
// The team turns to the north here: a low wall runs where it turns on the plain.
const TERRACED_DRAPERS_STONE: &[Bend] = &[
    (103.5, 213.25),
    (103., 215.),
    (103.75, 217.),
    (105.5, 218.25),
    (107.75, 218.25),
    (109.5, 217.),
    (111., 215.),
    (115., 211.25),
    (141.5, 191.5),
    (179., 166.5),
    (198.25, 154.),
    (210., 149.5),
    (247.75, 120.5),
    (266.5, 100.25),
    (271.25, 97.75),
    (301.75, 95.25),
];

/// The runs of both parties through one of the two cities.
struct Runs {
    wool_lofts: &'static [Bend],
    stone_lofts: &'static [Bend],
    stone_tallage: &'static [Bend],
    tallage_turn: &'static [Bend],
    lofts_drapers: &'static [Bend],
    drapers_wool: &'static [Bend],
    drapers_stone: &'static [Bend],
}

const LEVEL: Runs = Runs {
    wool_lofts: WOOL_LOFTS,
    stone_lofts: STONE_LOFTS,
    stone_tallage: STONE_TALLAGE,
    tallage_turn: TALLAGE_TURN,
    lofts_drapers: LOFTS_DRAPERS,
    drapers_wool: DRAPERS_WOOL,
    drapers_stone: DRAPERS_STONE,
};

const TERRACED: Runs = Runs {
    stone_lofts: TERRACED_STONE_LOFTS,
    stone_tallage: TERRACED_STONE_TALLAGE,
    drapers_wool: TERRACED_DRAPERS_WOOL,
    drapers_stone: TERRACED_DRAPERS_STONE,
    ..LEVEL
};

fn runs(nav: &NavData) -> &'static Runs {
    if nav.is_terraced() { &TERRACED } else { &LEVEL }
}

/// The Tallage node itself abuts a stall. This last point is well
/// within the existing six-metre post, on the near side of the stall.
const TALLAGE_STAND: Vec3 = Vec3::new(-214., WALK_Y, 68.);

/// Half of the wagon and somebody beside it, from the middle of its way.
const ROOM_M: f64 = 1.6;

fn point(&(x, z): &Bend) -> Vec3 {
    Vec3::new(x, WALK_Y, z)
}

/// Every run of both wagons: from where, by which bends, and to where.
fn ways(nav: &NavData) -> Option<[(Vec3, &'static [Bend], Vec3); 7]> {
    let place = |name| nav.place(name).map(|place| nav.node_point(place.node));
    let [wool, stone] = [place("The Wool Gate")?, place("The Stone Gate")?];
    let [lofts, drapers] = [place("Seven Lofts")?, place("The Draper's Reach")?];
    let runs = runs(nav);
    // From the turn at the Tallage the wagon goes back the way it came.
    let back = runs.stone_tallage.last().map_or(TALLAGE_STAND, point);
    Some([
        (wool, runs.wool_lofts, lofts),
        (stone, runs.stone_lofts, lofts),
        (stone, runs.stone_tallage, TALLAGE_STAND),
        (TALLAGE_STAND, runs.tallage_turn, back),
        (lofts, runs.lofts_drapers, drapers),
        (drapers, runs.drapers_wool, wool),
        (drapers, runs.drapers_stone, stone),
    ])
}

/// Whether somebody who stands at `p` is out of the way of both wagons, whatever the day:
/// a place of one's own is the same all week.
pub(super) fn leaves_room(nav: &NavData, p: Vec3) -> bool {
    let p = Vec3 { y: WALK_Y, ..p };
    let mut ways = ways(nav).into_iter().flatten();
    ways.all(|(from, bends, to)| {
        let mut last = from;
        bends.iter().map(point).chain([to]).all(|next| {
            let way = [last, next];
            last = next;
            nearest(&way, p).is_none_or(|(_, at)| at.distance(p) > ROOM_M)
        })
    })
}

/// The merchants' walks through this city on their days, from the gate and home again:
/// Brede's, Lantern Road's, and Lantern Road's on a Lowmarket. The streets here know nothing
/// of what the game has set in them since they were baked, so its tests take these.
pub fn days(nav: &NavData) -> Option<[Vec<Vec3>; 3]> {
    let ways = ways(nav)?;
    let walks: [Vec<Vec3>; 7] = ways.map(|(from, bends, to)| {
        let bends = bends.iter().map(point);
        [from].into_iter().chain(bends).chain([to]).collect()
    });
    let [
        wool_lofts,
        stone_lofts,
        tallage,
        turn,
        lofts_drapers,
        drapers_wool,
        drapers_stone,
    ] = &walks;
    // The turn ends at the last bend.
    let home: Vec<Vec3> = tallage.iter().rev().skip(2).copied().collect();
    let day = |inward: Vec3, legs: [&Vec<Vec3>; 3]| {
        let mut walk: Vec<Vec3> = legs.into_iter().flatten().copied().collect();
        let first = walk[0] + inward;
        walk.insert(1, first);
        walk.dedup();
        walk
    };
    Some([
        day(Vec3::NEG_Z, [wool_lofts, lofts_drapers, drapers_wool]),
        day(Vec3::NEG_X, [stone_lofts, lofts_drapers, drapers_stone]),
        day(Vec3::NEG_X, [tallage, turn, &home]),
    ])
}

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
    let errand = actor.state.intent.is_some();
    let runs = runs(nav);
    let gate = party.gate_point;
    let name = party.id.as_str();
    let run_to = |to| wagon_run(nav, runs, name, gate, actor.id(), to, day);
    if !errand && let Some(path) = run_to(target).and_then(|run| rejoin(nav, run, from)) {
        return Some(path);
    }
    // A personal errand, a traveller returning from one, a different
    // map or an interrupted trip off the road still has the ordinary
    // connector. Never draw a straight chord across untested ground.
    let path = route_path_to_point(nav, actor.id(), from, target)?;
    // The wagon goes wherever its merchant does, and it cannot take steps.
    if !nav.is_terraced() || *actor.id() != party.leader {
        return Some(path);
    }
    let steps = takes_steps(from, &path);
    if errand {
        // One of his own that leads up some lapses where the team stands, and so does one
        // that the wagon could not come home from.
        let near = match actor.state.intent.as_ref().map(|errand| &errand.target) {
            Some(IntentTarget::Person { .. }) => PERSON_ARRIVE_RADIUS_M,
            _ => PLACE_ARRIVE_RADIUS_M,
        };
        let stop = stop_by(from, &path, target, near);
        let back = route_path_to_point(nav, actor.id(), stop, gate);
        let back = back.is_none_or(|back| !takes_steps(stop, &back));
        let home = || back || detour(nav, run_to, gate, actor.id(), stop, gate).is_some();
        return (!steps && home()).then_some(path);
    }
    if !steps {
        return Some(path);
    }
    // To the next stand he goes round by the runs.
    detour(nav, run_to, gate, actor.id(), from, target).or(Some(path))
}

/// Where somebody on a way stops, who is there as soon as they are so near.
fn stop_by(from: Vec3, path: &[Vec3], target: Vec3, near: f64) -> Vec3 {
    let mut last = from;
    let mut dots = path.iter().flat_map(|&next| {
        let (a, way) = (last, next - last);
        last = next;
        let count = (way.length() * 10.0).ceil().max(1.0);
        (1..=count as usize).map(move |dot| a + way * (dot as f64 / count))
    });
    let there = dots.find(|at| at.distance(target) <= near);
    there.unwrap_or(target)
}

/// Does a way through the city that climbs go up or down a flight of steps?
fn takes_steps(from: Vec3, path: &[Vec3]) -> bool {
    let steps = |p: Vec3| {
        let mut stairs = crate::terrain::stairs().iter();
        stairs.any(|stair| stair.steps > 0 && stair.holds([p.x, p.z]))
    };
    let mut last = from;
    path.iter().any(|&next| {
        let (a, way) = (last, next - last);
        last = next;
        // The shortest flight is more than a metre long, and the narrowest a metre wide.
        let dots = (way.length() * 2.0).ceil().max(1.0);
        (0..=dots as usize).any(|dot| steps(a + way * (dot as f64 / dots)))
    })
}

/// The way round by the runs, without steps. From the far side of the city even the run to
/// a stand can begin up a flight, and then the run before it leads there.
fn detour(
    nav: &NavData,
    run_to: impl Fn(Vec3) -> Option<Vec<Vec3>>,
    gate: Vec3,
    leader: &ActorId,
    from: Vec3,
    target: Vec3,
) -> Option<Vec<Vec3>> {
    let run = run_to(target)?;
    round_by(nav, &run, leader, from).or_else(|| {
        // The day begins at the gate.
        if run[0] == gate {
            return None;
        }
        let mut longer = run_to(run[0])?;
        longer.extend(&run[1..]);
        round_by(nav, &longer, leader, from)
    })
}

/// The way to a run and on along it, without steps: to the nearest point of it, or else
/// to its beginning.
fn round_by(nav: &NavData, run: &[Vec3], leader: &ActorId, from: Vec3) -> Option<Vec<Vec3>> {
    let joins = [nearest(run, from)?, (0, run[0])];
    joins.into_iter().find_map(|(i, at)| {
        let mut way = route_path_to_point(nav, leader, from, at)?;
        if !planar_close(*way.last()?, at) {
            return None;
        }
        way.extend(&run[i + 1..]);
        (!takes_steps(from, &way)).then_some(way)
    })
}

/// The point of a run that is nearest, and the bend before it.
fn nearest(run: &[Vec3], from: Vec3) -> Option<(usize, Vec3)> {
    let points = run.windows(2).enumerate().map(|(i, segment)| {
        let delta = segment[1] - segment[0];
        let t = (from - segment[0]).dot(delta) / delta.length_squared();
        (i, segment[0] + delta * t.clamp(0., 1.))
    });
    points.min_by(|a, b| a.1.distance(from).total_cmp(&b.1.distance(from)))
}

/// The whole run to a stand or a gate, as one member of the team walks it.
fn wagon_run(
    nav: &NavData,
    runs: &Runs,
    party: &str,
    gate: Vec3,
    member: &ActorId,
    to: Vec3,
    day: Weekday,
) -> Option<Vec<Vec3>> {
    let place = |name| nav.place(name).map(|p| nav.node_point(p.node));
    let lofts = place("Seven Lofts")?;
    let drapers = place("The Draper's Reach")?;
    let tallage = place("The Tallage")?;
    let stand = TALLAGE_STAND;
    let (start, bends, end) = match party {
        "brede_wool_gate" if to == lofts => (gate, runs.wool_lofts, lofts),
        "lantern_stone_gate" if to == lofts => (gate, runs.stone_lofts, lofts),
        "lantern_stone_gate" if to == tallage => (gate, runs.stone_tallage, stand),
        "brede_wool_gate" | "lantern_stone_gate" if to == drapers => {
            (lofts, runs.lofts_drapers, drapers)
        }
        "brede_wool_gate" if to == gate => (drapers, runs.drapers_wool, gate),
        "lantern_stone_gate" if to == gate && day == Weekday::Lowmarket => {
            (gate, runs.stone_tallage, stand)
        }
        "lantern_stone_gate" if to == gate => (drapers, runs.drapers_stone, gate),
        _ => return None,
    };
    let mut lane = vec![start];
    lane.extend(bends.iter().map(point));
    lane.push(end);
    if end == stand && to == gate {
        lane.reverse();
        lane.splice(1..1, runs.tallage_turn.iter().map(point));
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
    Some(lane)
}

/// Rejoin a leg after a pause at the closest point on the polyline,
/// including pauses midway down a long straight. A prior stop may be
/// anywhere in the old post's arrival circle.
fn rejoin(nav: &NavData, mut lane: Vec<Vec3>, from: Vec3) -> Option<Vec<Vec3>> {
    let (i, point) = nearest(&lane, from)?;
    if point.distance(from) > ROUND_ARRIVE_RADIUS_M + 2.0 {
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
