use super::*;

/// A physical player sample, never the interpolated camera.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player<S> {
    pub key: SampleKey,
    pub body: Located<S>,
    pub grounded: bool,
    pub flying: bool,
    pub velocity: Xz,
}

impl<S: Copy> Player<S> {
    pub fn on_foot(&self) -> Result<bool, Problem> {
        self.body.check()?;
        Ok(self.grounded && !self.flying && self.body.between(0.8, 1.1))
    }

    /// Only call if the existing offer and pocket checks permit it.
    pub fn offered_loaf(&self) -> Result<Option<Located<S>>, Problem> {
        if !self.on_foot()? {
            return Ok(None);
        }
        let mut loaf = self.body;
        loaf.at.world_y += 0.35;
        Ok(Some(loaf))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Approach {
    pub from: Xz,
    pub step_aside: bool,
    pub flush: bool,
}

/// Check the continuous approach on a related layer. Pass the previous
/// physical sample and its passage to the current one only if available.
/// A world load or teleport breaks the sweep, even with matching XZ.
pub fn pigeon<S: Copy + Eq>(
    bird: Hit<S>,
    bold: bool,
    player: Player<S>,
    passage: Passage<S>,
    previous: Option<(Player<S>, Passage<S>)>,
) -> Result<Option<Approach>, Problem> {
    if !player.on_foot()? {
        return Ok(None);
    }
    let feet = Located {
        at: bird.at,
        floor: bird,
    };
    if !relation(feet, player.body, passage)?.connected {
        return Ok(None);
    }
    let velocity = player.velocity;
    if !valid(velocity) {
        return Err(Problem::InvalidValue);
    }
    let here = player.body.at.xz;
    let mut from = here;
    if let Some((old, path)) = previous
        && old.key.model == player.key.model
        && old.key.load == player.key.load
        && old.key.animal == player.key.animal
        && old.key.sequence <= player.key.sequence
        && old.on_foot()?
        && plan2(old.body.at.xz, here) <= 1.4 * 1.4
        && relation(old.body, player.body, path)?.connected
    {
        from = old.body.at.xz;
    }
    let step = sub(here, from);
    let offset = sub(bird.at.xz, from);
    let t = (dot(offset, step) / dot(step, step).max(1e-6)).clamp(0., 1.);
    let d2 = plan2(bird.at.xz, add(from, step, t));
    Ok(Some(Approach {
        from,
        step_aside: d2 <= 1.2 * 1.2,
        flush: !bold
            && d2 <= 1.7 * 1.7
            && dot(velocity, velocity) > 9. * 9.
            && dot(velocity, offset) >= 0.,
    }))
}

/// In existing order, visible grips followed by the eligible player's
/// offer. Preserve the earlier candidate on a tie. Return the input index.
pub fn nearest_loaf<S: Copy + Eq>(
    bird: Hit<S>,
    centre: Xz,
    candidates: &[(Located<S>, Passage<S>)],
) -> Result<Option<usize>, Problem> {
    if !valid(centre) {
        return Err(Problem::InvalidValue);
    }
    let head = Located {
        at: WorldPoint::new(bird.at.xz, bird.at.world_y + 0.24),
        floor: bird,
    };
    head.check()?;
    let mut best = None;
    let mut distance = f64::INFINITY;
    for (i, &(grip, path)) in candidates.iter().enumerate() {
        let rel = relation(head, grip, path)?;
        let level = grip.floor.at.world_y;
        if !rel.connected
            || !(level + 0.05..=level + 2.2).contains(&grip.at.world_y)
            || plan2(grip.at.xz, centre) > 5.2 * 5.2
        {
            continue;
        }
        let d2 = spatial2(head.at, grip.at);
        if d2 < distance {
            best = Some(i);
            distance = d2;
        }
    }
    Ok(best)
}

/// Local low-flight head gates. The caller retains weather, low weight
/// (>0.9), lane selection and visibility. The actor head is already solved.
pub fn swallow_eye<S>(eye: Located<S>) -> Result<Option<WorldPoint>, Problem> {
    eye.check()?;
    Ok((eye.at.world_y < eye.floor.at.world_y + 3.)
        .then_some(WorldPoint::new(eye.at.xz, eye.at.world_y + 0.22)))
}

pub fn swallow_actor<S>(
    body: Located<S>,
    head: WorldPoint,
    lane: Xz,
) -> Result<Option<WorldPoint>, Problem> {
    body.check()?;
    if !valid(lane) || !head.valid() {
        return Err(Problem::InvalidValue);
    }
    Ok(
        (body.at.world_y < body.floor.at.world_y + 2. && plan2(body.at.xz, lane) < 13. * 13.)
            .then_some(head),
    )
}

/// The wing sound follows one bird, including its pitch. The ear and
/// bill direction are world values from the same displayed sample.
pub fn by_ear<S>(bird: Located<S>, forward: Xyz, ear: WorldPoint) -> Result<bool, Problem> {
    bird.check()?;
    let len2 = forward.iter().map(|x| x * x).sum::<f64>();
    if !ear.valid() || !valid(forward) || (len2 - 1.).abs() > 8. * f64::from(f32::EPSILON) {
        return Err(Problem::InvalidValue);
    }
    let (a, b) = (ear.xyz(), bird.at.xyz());
    let ahead = (0..3).map(|i| (a[i] - b[i]) * forward[i]).sum::<f64>();
    Ok(bird.at.world_y < bird.floor.at.world_y + 2.7
        && spatial2(bird.at, ear) < 2.45 * 2.45
        && (0.55..1.85).contains(&ahead))
}
