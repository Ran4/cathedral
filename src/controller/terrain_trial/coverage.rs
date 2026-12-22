//! Coverage uses the delivered open edges. A missing triangle is a measurement
//! failure, not a reason to clip a wish or to put the player back on the road.
use super::*;
use bevy::math::DVec2;

pub(super) fn bounds(at: Vec2) -> [Vec2; 2] {
    // The controller rounds the two corners in f32, including the skin.
    let half = PLAYER_HALF_SIZE.xz() + Vec2::splat(COLLISION_SKIN);
    [at - half, at + half]
}

fn xy(p: [f32; 3]) -> DVec2 {
    Vec3::from_array(p).xz().as_dvec2()
}

// The swept footprint is the convex hull of two rounded rectangles. Its
// separating axes are X, Z and the normals of lines joining matching corners.
// Add the segment's normal. Exact tangency does not enter the open interior.
fn cuts_body(rects: [[DVec2; 2]; 2], p: DVec2, q: DVec2) -> bool {
    let corners = rects.map(|[lo, hi]| [lo, DVec2::new(hi.x, lo.y), hi, DVec2::new(lo.x, hi.y)]);
    let mut axes = [
        DVec2::X,
        DVec2::Y,
        (q - p).perp(),
        DVec2::ZERO,
        DVec2::ZERO,
        DVec2::ZERO,
        DVec2::ZERO,
    ];
    for i in 0..4 {
        axes[3 + i] = (corners[1][i] - corners[0][i]).perp();
    }
    for axis in axes {
        if axis == DVec2::ZERO {
            continue;
        }
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for x in corners.iter().flatten() {
            let v = (*x - p).dot(axis);
            lo = lo.min(v);
            hi = hi.max(v);
        }
        let end = (q - p).dot(axis);
        if hi <= end.min(0.) || lo >= end.max(0.) {
            return false;
        }
    }
    true
}

#[derive(Debug, Copy, Clone)]
pub(super) enum Gap {
    Centre(Vec2),
    Boundary {
        triangle: u32,
        edge: usize,
        ends: [DVec2; 2],
    },
}

pub(super) fn coverage(street: &StreetSurface, from: Vec2, to: Vec2) -> Result<(), Gap> {
    survey(street, from, to, bounds)
}

// For the independent cadastral check, round the decimal reservation outwards.
// Keep this distinct from the authoritative controller's f32 contact rule.
pub(super) fn reserve(at: Vec2) -> [Vec2; 2] {
    let edge = |x: f32, sign: f64| {
        let v = f64::from(x) + sign * 0.352;
        let q = v as f32;
        if sign * (f64::from(q) - v) >= 0. {
            q
        } else if sign < 0. {
            q.next_down()
        } else {
            q.next_up()
        }
    };
    [-1., 1.].map(|sign| Vec2::new(edge(at.x, sign), edge(at.y, sign)))
}

pub(super) fn survey(
    street: &StreetSurface,
    from: Vec2,
    to: Vec2,
    rectangle: fn(Vec2) -> [Vec2; 2],
) -> Result<(), Gap> {
    let rects = [from, to].map(|xz| rectangle(xz).map(|p| p.as_dvec2()));
    for center in [from, to] {
        if street
            .point_on(STREET, center.as_dvec2().to_array())
            .is_none()
        {
            return Err(Gap::Centre(center));
        }
    }
    let lo = rects[0][0].min(rects[1][0]);
    let hi = rects[0][1].max(rects[1][1]);
    let mut result = Ok(());
    street.visit_bounds(STREET, lo.to_array(), hi.to_array(), |id| {
        let t = &street.triangles()[id as usize];
        assert_eq!(t.support, STREET);
        for (i, e) in t.edges.iter().enumerate() {
            if e.other.is_some() || result.is_err() {
                continue;
            }
            let [p, q] = [i, (i + 1) % 3].map(|k| xy(street.vertices()[t.corners[k] as usize]));
            if cuts_body(rects, p, q) {
                result = Err(Gap::Boundary {
                    triangle: id,
                    edge: i,
                    ends: [p, q],
                });
            }
        }
    });
    result
}

pub(super) fn require(street: &StreetSurface, from: Vec2, to: Vec2, tick: usize) {
    match coverage(street, from, to) {
        Ok(()) => {}
        Err(Gap::Centre(c)) => panic!("tick {tick}: missing centre {c:?}, {from:?} -> {to:?}"),
        Err(Gap::Boundary {
            triangle,
            edge,
            ends,
        }) => panic!(
            "tick {tick}: body outside delivery {from:?} -> {to:?} at triangle={triangle} edge={edge} ends={ends:?}"
        ),
    }
}

#[test]
fn skin_corners_tangent_intrusion_and_diagonal_sweep() {
    let at = Vec2::new(-213.375, -63.125);
    let at_box = bounds(at).map(|p| p.as_dvec2());
    let [lo, hi] = at_box;
    assert!(!cuts_body([at_box; 2], lo, DVec2::new(hi.x, lo.y)));
    let inside = f64::from((lo.y as f32).next_up());
    assert!(cuts_body(
        [at_box; 2],
        DVec2::new(lo.x, inside),
        DVec2::new(hi.x, inside)
    ));
    let rects = [at_box, bounds(at + Vec2::splat(2.)).map(|p| p.as_dvec2())];
    let mid = at.as_dvec2() + DVec2::ONE;
    assert!(cuts_body(rects, mid - DVec2::X * 0.1, mid + DVec2::X * 0.1));
    assert!(!cuts_body(rects, mid + DVec2::X, mid - DVec2::Y));
}
