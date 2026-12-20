//! Transfer existing claims together. A visitor under the roof still closes
//! a vacancy to a newcomer, but can't evict a holder by walking through it.
use super::*;

pub(super) struct Change {
    pub id: ActorId,
    pub old: WeatherShelterIntent,
    pub owns_walk: bool,
    pub settled: bool,
}

fn far_enough(p: Vec3, others: &[Vec3]) -> bool {
    others
        .iter()
        .all(|q| p.distance_squared(*q) >= AVOID_PERSONAL_RADIUS_M.powi(2))
}

fn vacancies(
    round: &Round,
    world: &World,
    nav: &NavData,
    index: usize,
    kept: &[Vec3],
) -> Vec<Vec3> {
    let roof = &world.shelters.shelters()[index];
    let ground = world.shelters.waiting_ground(index).expect("refined floor");
    let bystanders: Vec<_> = world
        .characters
        .iter()
        .filter_map(|(id, c)| {
            let at = c.position_m();
            ((at.y - WALK_Y).abs() <= 1.0
                && roof.contains(at)
                && world.is_present(id)
                && round
                    .weather_shelter_intents
                    .get(id)
                    .is_none_or(|r| r.shelter != index))
            .then_some(Vec3::new(at.x, WALK_Y, at.z))
        })
        .collect();
    let mut free = Vec::new();
    let baked = nav
        .resident_places()
        .shelter_spots
        .iter()
        .filter(|s| s.shelter == roof.id)
        .filter(|s| round.residents.reservations.owner(&s.spot.id).is_none())
        .map(|s| s.spot.position());
    for p in baked.chain(ground.alternate_xz.iter().copied().map(point)) {
        if roof.contains(p)
            && far_enough(p, kept)
            && far_enough(p, &free)
            && bystanders
                .iter()
                .all(|q| q.distance(p) >= 2. * nav.grid().agent_radius_m)
            && usable(ground, nav, p)
        {
            free.push(p);
        }
    }
    free
}

// A wall separates the two entrances. Prefer the same side, then avoid
// long moves through the group, especially for people already at rest.
// Measure a walk around the wall via the mouths, never through it.
fn cost(ground: &WaitingGround, nav: &NavData, p: Vec3, q: Vec3, settled: bool) -> f64 {
    let a = (ground.entrance)(p);
    let b = (ground.entrance)(q);
    let across = a != b;
    let d = if across {
        let (u, v) = (nav.node_point(a), nav.node_point(b));
        p.distance(u) + u.distance(v) + v.distance(q)
    } else {
        p.distance(q)
    };
    // Quadratic distance keeps the last reassignment from paying for a
    // series of small gains. A wall detour is more expensive than a walk
    // down a full row, even when the two places are close in plan.
    let walk = d * (d + 1.5) + if across { 10. } else { 0. };
    let weight = if settled { 3. } else { 1. };
    weight * walk + if across { 500. } else { 0. }
}

// At most one small group per affected shelter. Start with the people who
// already stopped, then trade choices (including unused places) while the
// total cost falls. No paths or searches are run in the improvement loop.
fn allocate(costs: &[Vec<f64>], free: Vec<Vec3>) -> Vec<Vec3> {
    let n = free.len().min(costs.len());
    let mut order: Vec<_> = (0..free.len()).collect();
    for (i, row) in costs.iter().take(n).enumerate() {
        let j = (i..free.len())
            .min_by(|&a, &b| row[order[a]].total_cmp(&row[order[b]]))
            .unwrap();
        order.swap(i, j);
    }
    let price = |i: usize, j: usize| costs.get(i).map_or(0., |row| row[j]);
    for _ in 0..n {
        let mut improved = false;
        for i in 0..n {
            for j in i + 1..order.len() {
                let (a, b) = (order[i], order[j]);
                if price(i, b) + price(j, a) + 1e-6 < price(i, a) + price(j, b) {
                    order.swap(i, j);
                    improved = true;
                }
            }
        }
        if !improved {
            break;
        }
    }
    order.into_iter().take(n).map(|j| free[j]).collect()
}

pub(super) fn relocate(
    round: &mut Round,
    world: &mut World,
    nav: &NavData,
    now: f64,
    kept: &[Vec3],
    changes: Vec<Change>,
) {
    if changes.is_empty() {
        return;
    }
    let mut groups = BTreeMap::<usize, Vec<Change>>::new();
    for change in changes {
        groups.entry(change.old.shelter).or_default().push(change);
    }
    for (index, group) in groups {
        let ground = world.shelters.waiting_ground(index).expect("refined floor");
        let choices = vacancies(round, world, nav, index, kept);
        let prices: Vec<_> = group
            .iter()
            .map(|c| {
                let p = if c.settled {
                    world.characters[&c.id].position_m()
                } else {
                    c.old.target
                };
                choices
                    .iter()
                    .map(|&q| cost(ground, nav, p, q, c.settled))
                    .collect()
            })
            .collect();
        let mut assigned = allocate(&prices, choices).into_iter();
        for Change {
            id, old, owns_walk, ..
        } in group
        {
            let person = round.people.get_mut(&id).unwrap();
            if owns_walk {
                world.characters.get_mut(&id).unwrap().state.movement = None;
                person.phase = Phase::Idle;
                person.travel_target = None;
            }
            // No vacancy yet: keep ownership and the ordinary release timer.
            // A new walk may only be issued to an accepted destination.
            if let Some(target) = assigned.next() {
                round
                    .weather_shelter_intents
                    .insert(id, WeatherShelterIntent { target, ..old });
                person.next_decision = person.next_decision.min(now);
            }
        }
    }
}
