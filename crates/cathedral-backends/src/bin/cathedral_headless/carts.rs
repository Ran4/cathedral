//! `--trace-carts`: whom the wagon of a road party goes through.
//!
//! The simulation has only the walk of the merchant at its head. The horse and the wagon are
//! drawn along that same walk (`src/smart_actors/road_carts/team.rs`), and nobody in the
//! city knows of them. Here they have the measures of the game, and everybody who is in one
//! of them is told of once, when it is over.

use std::collections::{BTreeMap, VecDeque};

use cathedral_sim::{ActorId, Control, EconomicClass, Engine, NavData, Vec3, WALK_Y};

/// Farther behind the merchant than this there is nothing of the team.
const LENGTH_M: f64 = 7.5;
const BODY_M: f64 = 0.25;
/// Who has been out of the team for so long has had it go by.
const GONE_SECONDS: f64 = 3.0;
/// Clear of the wheels, this far to the side of the merchant's walk.
const ASIDE_M: f64 = 1.6;

struct Part {
    name: &'static str,
    /// How far its middle is behind the merchant, and from where to where on his walk it
    /// takes its direction.
    behind: f64,
    direction: f64,
    /// Half of its length and of its breadth.
    half: [f64; 2],
}

static TEAM: [Part; 2] = [
    Part {
        name: "horse",
        behind: 2.12,
        direction: 1.2,
        half: [1.2, 0.35],
    },
    Part {
        name: "wagon",
        behind: 5.55,
        direction: 1.0,
        half: [1.6, 1.2],
    },
];

/// The walk of a merchant, the newest point first.
struct Trail(VecDeque<Vec3>);

impl Trail {
    /// The team comes through the gate straight behind him.
    fn new(at: Vec3, yaw: f64) -> Self {
        let back = Vec3::new(yaw.sin(), 0.0, yaw.cos());
        Self([at, at + back * 8.0].into())
    }

    /// Returns how far he has come since the last time.
    fn walk(&mut self, at: Vec3) -> f64 {
        let step = self.0[0].distance(at);
        if step > 0.0 {
            self.0.push_front(at);
            let mut length = 0.0;
            let points = self.0.iter().zip(self.0.iter().skip(1));
            let kept = points.take_while(|(a, b)| {
                length += a.distance(**b);
                length < LENGTH_M
            });
            let kept = kept.count() + 2;
            self.0.truncate(kept);
        }
        step
    }

    fn behind(&self, mut metres: f64) -> Vec3 {
        let points = self.0.iter().zip(self.0.iter().skip(1));
        for (&a, &b) in points {
            let length = a.distance(b);
            if length > 0.0 && metres <= length {
                return a + (b - a) * (metres / length);
            }
            metres -= length;
        }
        self.0[self.0.len() - 1]
    }

    /// The part of the team that has somebody at `p` in it, how deep, and the middle line
    /// there with the way it goes.
    fn holds(&self, p: Vec3) -> Option<(&'static Part, f64, Vec3, Vec3)> {
        TEAM.iter().find_map(|part| {
            let [fore, aft] =
                [-1.0, 1.0].map(|end| self.behind(part.behind + end * part.direction));
            let ahead = (fore - aft).try_normalize()?;
            let from = p - (fore + aft) * 0.5;
            let along = from.dot(ahead);
            let across = (from - ahead * along).length();
            let depth = (part.half[0] - along.abs()).min(part.half[1] - across);
            let line = p - (from - ahead * along);
            (depth > -BODY_M).then_some((part, depth, line, ahead))
        })
    }
}

/// Somebody in the way of a team.
struct Met {
    since: f64,
    last: f64,
    clock: f64,
    at: Vec3,
    parts: Vec<&'static str>,
    depth: f64,
    /// How far the team and the one it met have gone while they were in each other.
    team_m: f64,
    own_m: f64,
    was_at: Vec3,
    why: &'static str,
    cause: String,
    /// How far it is to the nearer side that is open and free, if there is one.
    aside: Option<f64>,
}

#[derive(Default)]
pub struct Carts {
    trails: BTreeMap<ActorId, Trail>,
    met: BTreeMap<(ActorId, ActorId), Met>,
    counts: BTreeMap<&'static str, u32>,
    driven_m: f64,
    driven_seconds: f64,
}

impl Carts {
    /// Look at the city as a poll has left it, `step` seconds after the one before.
    pub fn observe(&mut self, engine: &Engine, second: f64, clock: f64, step: f64) {
        let world = engine.world();
        let carts = engine.round().road_carts(world);
        let leaders: Vec<ActorId> = carts.into_iter().map(|cart| cart.leader_id).collect();
        self.trails.retain(|leader, _| leaders.contains(leader));
        for leader in leaders {
            let merchant = &world.characters[&leader];
            let (at, yaw) = (merchant.position_m(), merchant.facing_yaw());
            let trail = self.trails.entry(leader.clone());
            let trail = trail.or_insert_with(|| Trail::new(at, yaw));
            let went = trail.walk(at);
            self.driven_m += went;
            self.driven_seconds += if went > 0.0 { step } else { 0.0 };
            for (id, actor) in &world.characters {
                let p = actor.position_m();
                if p.distance(at) > LENGTH_M + 1.0
                    || (p.y - WALK_Y).abs() > 1.0
                    || actor.control() == Control::Player
                    || actor.state.economic_class == EconomicClass::RoadParty
                    || !world.is_present(id)
                {
                    continue;
                }
                let Some((part, depth, line, ahead)) = trail.holds(p) else {
                    continue;
                };
                let met = self.met.entry((leader.clone(), id.clone()));
                let met = met.or_insert_with(|| Met {
                    since: second,
                    last: second,
                    clock,
                    at: p,
                    parts: Vec::new(),
                    depth,
                    team_m: 0.0,
                    own_m: 0.0,
                    was_at: p,
                    why: engine.round().stands_for(world, id),
                    cause: format!("{:?}", engine.round().motion_cause(world, id)),
                    aside: engine.config().nav.as_ref().and_then(|nav| {
                        let free = |to| world.characters_within_refs(to, 0.5, Some(id)).is_empty();
                        aside(nav, p, line, ahead, free)
                    }),
                });
                met.last = second;
                met.depth = met.depth.max(depth);
                met.team_m += went;
                met.own_m += met.was_at.distance(p);
                met.was_at = p;
                if !met.parts.contains(&part.name) {
                    met.parts.push(part.name);
                }
            }
        }
        self.tell(|met| second - met.last > GONE_SECONDS);
    }

    fn tell(&mut self, over: impl Fn(&Met) -> bool) {
        for ((leader, who), met) in self.met.extract_if(.., |_, met| over(met)) {
            let stood = met.own_m < 0.3;
            let kind = match (met.team_m < 0.1, stood, met.depth > 0.0) {
                (true, ..) => "walks through a team that stands",
                (_, true, true) => "is driven through where they stand",
                (_, true, false) => "is grazed where they stand",
                (_, false, true) => "walks into a team that drives, or it into them",
                (_, false, false) => "is grazed on their way",
            };
            *self.counts.entry(kind).or_default() += 1;
            let line = serde_json::json!({
                "kind": kind,
                "team": leader.as_str(),
                "who": who.as_str(),
                "second": round2(met.since),
                "clock": round2(met.clock),
                "at": [round2(met.at.x), round2(met.at.z)],
                "seconds": round2(met.last - met.since),
                "parts": met.parts,
                "depth": round2(met.depth),
                "team_m": round2(met.team_m),
                "own_m": round2(met.own_m),
                "why": met.why,
                "cause": met.cause,
                "aside_m": met.aside.map(round2),
            });
            println!("[cart] {line}");
        }
    }

    pub fn finish(&mut self) {
        self.tell(|_| true);
        let line = serde_json::json!({
            "driven_m": round2(self.driven_m),
            "driven_seconds": round2(self.driven_seconds),
            "met": self.counts,
        });
        println!("[carts] {line}");
    }
}

/// The nearer side of the walk of the team that somebody at `p` could step to.
fn aside(
    nav: &NavData,
    p: Vec3,
    line: Vec3,
    ahead: Vec3,
    free: impl Fn(Vec3) -> bool,
) -> Option<f64> {
    let side = ahead.cross(Vec3::Y);
    let sides = [1.0, -1.0].map(|sign| line + side * (sign * ASIDE_M));
    let open = sides
        .into_iter()
        .filter(|&to| nav.segment_walkable_exact(p, to) && free(to));
    open.map(|to| to.distance(p)).min_by(f64::total_cmp)
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_team_is_where_the_game_draws_it() {
        let at = |x: f64, z: f64| Vec3::new(x, WALK_Y, z);
        // North up the z axis for ten metres, and then to the east.
        let mut trail = Trail::new(at(0.0, 10.0), 0.0);
        for step in 1..=100 {
            assert!(trail.walk(at(0.0, 10.0 - f64::from(step) * 0.1)) > 0.0);
        }
        assert_eq!(trail.walk(at(0.0, 0.0)), 0.0);
        let part = |trail: &Trail, p| {
            trail
                .holds(p)
                .map(|(part, depth, ..)| (part.name, depth > 0.0))
        };
        assert_eq!(part(&trail, at(0.0, 0.0)), None);
        assert_eq!(part(&trail, at(0.3, 2.1)), Some(("horse", true)));
        assert_eq!(part(&trail, at(0.5, 2.1)), Some(("horse", false)));
        // Between the two there is only the drawbar.
        assert_eq!(part(&trail, at(0.9, 3.5)), None);
        assert_eq!(part(&trail, at(1.1, 5.5)), Some(("wagon", true)));
        assert_eq!(part(&trail, at(-1.4, 5.5)), Some(("wagon", false)));
        assert_eq!(part(&trail, at(1.5, 5.5)), None);
        assert_eq!(part(&trail, at(0.0, 7.45)), None);

        // The wagon goes round the bend where the merchant did.
        for step in 1..=20 {
            trail.walk(at(f64::from(step) * 0.1, 0.0));
        }
        // The horse is on its way round. It cuts the corner that he walked out to.
        assert_eq!(part(&trail, at(1.0, 0.0)), Some(("horse", true)));
        assert_eq!(part(&trail, at(0.0, 0.0)), None);
        assert_eq!(part(&trail, at(0.0, 3.5)), Some(("wagon", true)));
        let (_, _, line, ahead) = trail.holds(at(1.0, 3.5)).expect("in the wagon");
        assert!(line.distance(at(0.0, 3.5)) < 1e-9 && ahead.distance(Vec3::NEG_Z) < 1e-9);
    }
}
