//! What the tests ask about one place. The answers come from the same spans as
//! those of a step.
use super::*;

/// Contact at the height that is given, on one support.
pub(in crate::controller::ground_support) fn probe(
    scene: &Scene<'_>,
    at: Vec3,
    support: SupportId,
    scratch: &mut Scratch,
) -> Result<Option<Standing>, Fault> {
    scene.validate(at, Vec3::ZERO)?;
    scratch.prepare(scene, at, Vec3::ZERO);
    standing(scratch, at.y, support, None)
}

/// Explicit placement on one support. On a staircase its highest overlapping
/// tread bears.
pub(in crate::controller::ground_support) fn bearing(
    scene: &Scene<'_>,
    xz: Vec2,
    support: SupportId,
    scratch: &mut Scratch,
) -> Result<Option<Standing>, Fault> {
    let at = Vec3::new(xz.x, 0., xz.y);
    scene.validate(at, Vec3::ZERO)?;
    scratch.prepare(scene, at, Vec3::ZERO);
    let own = |s: &&Span| s.foot.is_some_and(|f| f.support == support);
    let tops = scratch.stationary.iter().filter(own).map(|s| s.hi);
    let Some(top) = tops.max_by(f32::total_cmp) else {
        return Ok(None);
    };
    standing(scratch, top, support, None)
}

/// How high the centre of a body can go from here until something stops its head.
pub(in crate::controller::ground_support) fn headroom(scene: &Scene<'_>, at: Vec3) -> Option<f32> {
    let mut scratch = Scratch::default();
    scratch.prepare(scene, at, Vec3::ZERO);
    let above = scratch.stationary.iter().map(|s| s.lo);
    above.filter(|lo| *lo >= at.y).min_by(f32::total_cmp)
}
