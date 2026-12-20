//! Cross the actual breaks in the Cut without granting passage anywhere
//! else on the kerb. Each fixture covers one opening and its landing only.

use super::super::{
    CUT_KERB_WIDTH_M, CUT_MARGIN_LANE_M, CUT_STEP_M, CutBank, CutMarginProfile, cut_margin_profile,
};
use super::*;
use cathedral_sim::street_surface::{EdgeRef, EdgeSlot, Link, LinkId, Patch, Profile as Finish};

const RAMP: SupportId = SupportId(2);
const BANK: SupportId = SupportId(3);
const RISE: f64 = CUT_STEP_M as f64;
pub(super) const BEND: [Xz; 2] = [[-220.575, 153.975], [-220.575, 154.8125]];

// Preserve the strip starts (in f32) from the plan. Adding a nominal
// width to the previous X instead can leave a one-ULP crack at the seam.
fn strips(bank: CutBank) -> [f64; 9] {
    let a = bank.kerb_x();
    let b = bank.facade_x();
    let (lo, hi) = (a.min(b), a.max(b));
    let count = ((hi - lo) / CUT_MARGIN_LANE_M).ceil() as usize;
    assert_eq!(count, 8);
    let dx = (hi - lo) / count as f32;
    std::array::from_fn(|i| f64::from(if i == count { hi } else { lo + dx * i as f32 }))
}

#[derive(Clone, Copy)]
struct Opening {
    foot: [Xz; 2],
    head: [Xz; 2],
    upper_edge: f64,
    back: f64,
    sign: f64,
}

impl Opening {
    fn new(bank: CutBank, z0: f32, z1: f32, lanes: usize) -> Self {
        let sign = bank.outward();
        let k = bank.kerb_x();
        let foot_x = f64::from(k - sign * CUT_KERB_WIDTH_M * 0.5);
        let x = strips(bank);
        let along = |n: usize| x[if sign > 0. { n } else { 8 - n }];
        let line = |x| [z0, z1].map(|z| [x, f64::from(z)]);
        Self {
            foot: line(foot_x),
            head: line(along(lanes)),
            upper_edge: f64::from(k + sign * CUT_KERB_WIDTH_M * 0.5),
            back: along(lanes + 2),
            sign: f64::from(sign),
        }
    }

    fn mesh(self, profile: Profile) -> StreetSurface {
        let Self {
            foot,
            head,
            upper_edge,
            back,
            sign,
        } = self;
        let [[x, z0], [_, z1]] = foot;
        let inside = x - sign * 1.25;
        let lane = [foot[1], [inside, z1], [inside, z0], foot[0]];
        let far_side = [foot[1], head[1]];
        let near_side = [head[0], foot[0]];
        let margin = [
            head[1],
            [upper_edge, z1],
            [upper_edge, z1 + 2.25],
            [back, z1 + 2.25],
            [back, z0],
            head[0],
        ];
        use EdgeKind::{Drop, Limit, Ramp};
        let edges = [
            boundary(1, &foot, Ramp),
            boundary(2, &lane, Limit),
            boundary(3, &foot, Ramp),
            boundary(4, &far_side, Drop),
            boundary(5, &head, Ramp),
            boundary(6, &near_side, Drop),
            boundary(7, &head, Ramp),
            boundary(8, &margin, Limit),
        ];
        let floor = [1, 2].map(EdgeRef::forward);
        let climb = [
            EdgeRef::forward(3),
            EdgeRef::forward(4),
            EdgeRef::reversed(5),
            EdgeRef::forward(6),
        ];
        let top = [7, 8].map(EdgeRef::forward);
        let patches = [
            Patch {
                id: 1,
                support: STREET,
                outer: &floor,
                holes: &[],
                profile: Finish::Ground,
                spacing_m: 0.5,
            },
            Patch {
                id: 2,
                support: RAMP,
                outer: &climb,
                holes: &[],
                profile: Finish::Ramp {
                    from: foot[0],
                    to: head[0],
                    from_m: 0.,
                    to_m: RISE,
                },
                spacing_m: 0.25,
            },
            Patch {
                id: 3,
                support: BANK,
                outer: &top,
                holes: &[],
                profile: Finish::Offset { rise_m: RISE },
                spacing_m: 0.4,
            },
        ];
        let links = [
            (1, STREET, 1, RAMP, 3),
            (2, RAMP, 3, STREET, 1),
            (3, RAMP, 5, BANK, 7),
            (4, BANK, 7, RAMP, 5),
        ]
        .map(|(i, from, a, to, b)| Link {
            id: LinkId(i),
            from,
            from_edge: EdgeRef::forward(a),
            to,
            to_edge: EdgeRef::forward(b),
        });
        let label = format!("cut {:?} to {:?}", foot[0], head[0]);
        surface(
            &label,
            profile,
            &StreetInput {
                patches: &patches,
                edges: &edges,
                pads: &[],
                links: &links,
            },
        )
    }
}

fn endpoints(mesh: &StreetSurface, slot: EdgeSlot) -> [[f32; 3]; 2] {
    let t = &mesh.triangles()[slot.triangle as usize];
    [0, 1].map(|i| mesh.vertices()[t.corners[(slot.edge as usize + i) % 3] as usize])
}

fn check_links(mesh: &StreetSurface) {
    assert_eq!(mesh.links().len(), 4);
    for link in mesh.links() {
        let a = mesh.boundary(link.from, link.from_edge.id).unwrap();
        let b = mesh.boundary(link.to, link.to_edge.id).unwrap();
        assert_eq!(a.corners.len(), b.corners.len());
        assert_eq!(a.kind, EdgeKind::Ramp);
        for p in &a.parts {
            let slot = p.forward.or(p.reverse).unwrap();
            let e = mesh.edge(slot).unwrap();
            assert_eq!(e.link, Some(link.id));
            let other = e.other.unwrap();
            let mate = mesh.edge(other).unwrap();
            assert_eq!(mate.other, Some(slot));
            assert_eq!(mate.boundary, Some(b.id));
            let back = mesh.link(mate.link.unwrap()).unwrap();
            assert_eq!((back.from, back.to), (link.to, link.from));
            let [u, v] = endpoints(mesh, slot);
            assert_eq!(endpoints(mesh, other), [v, u]);
        }
    }
    for id in [4, 6] {
        let side = mesh.boundary(RAMP, id).unwrap();
        for p in &side.parts {
            let e = mesh.edge(p.forward.or(p.reverse).unwrap()).unwrap();
            assert_eq!((e.kind, e.link, e.other), (EdgeKind::Drop, None, None));
        }
    }
}

fn east_or_west(
    nav: &NavData,
    old: &CutMarginProfile,
    bank: CutBank,
    z0: f32,
    z1: f32,
    lanes: usize,
    profile: Profile,
) -> f64 {
    let entry = Opening::new(bank, z0, z1, lanes);
    let mesh = entry.mesh(profile);
    check_links(&mesh);
    let z = (f64::from(z0) + f64::from(z1)) * 0.5;
    let [foot, head] = [entry.foot[0][0], entry.head[0][0]];
    let ramp = |x| [x, z];
    let h = terrain(profile);
    for (x, id) in [(foot, STREET), (head, BANK)] {
        assert!((at(&mesh, RAMP, ramp(x)) - at(&mesh, id, ramp(x))).abs() < 1e-6);
    }
    // The nearest representable X on each side must belong solely to
    // the intended surface. A shared point belongs to both by design.
    for (x, lo, hi) in [(foot, STREET, RAMP), (head, RAMP, BANK)] {
        let f = x as f32;
        let mut sides = [f.next_down(), f.next_up()];
        if entry.sign < 0. {
            sides.reverse();
        }
        for (u, present, absent) in [(sides[0], lo, hi), (sides[1], hi, lo)] {
            let at_x = ramp(f64::from(u));
            at(&mesh, present, at_x);
            assert!(mesh.point_on(absent, at_x).is_none());
        }
    }
    let centre = |x| cathedral_sim::Vec3::new(x, cathedral_sim::WALK_Y, z);
    assert!(nav.segment_walkable_exact(centre(foot), centre(head)));
    assert!(nav.segment_walkable_exact(centre(head), centre(foot)));
    visit_segment(ramp(foot), ramp(head), 0.05, |p| {
        let t = (p[0] - foot) / (head - foot);
        let height = at(&mesh, RAMP, p);
        let raw = h.sample(p).unwrap()[0];
        assert!(
            (height - raw - RISE * t).abs() < 0.001,
            "{p:?} double rise or gap"
        );
        // Compare with the old clamp strictly inside the run: the final
        // rounded endpoint can already be on the adjacent strip.
        if lanes == 2 && profile == Profile::Flat && t > 0. && t < 1. {
            let old_y = old.ground_lift(p[0] as f32, z as f32);
            assert!((height - f64::from(old_y)).abs() < 5e-6);
        }
    });
    let mut norm = 0.0_f64;
    let mut axis = 0.0_f64;
    for (i, t) in mesh
        .triangles()
        .iter()
        .enumerate()
        .filter(|(_, t)| t.support == RAMP)
    {
        let p = t.corners.map(|c| mesh.vertices()[c as usize]);
        let centroid = |k: usize| p.iter().map(|q| f64::from(q[k])).sum::<f64>() / 3.;
        let [gx, gz] = mesh
            .hit_on(i as u32, [centroid(0), centroid(2)])
            .unwrap()
            .gradient;
        norm = norm.max(gx.hypot(gz));
        axis = axis.max(gx.abs());
    }
    eprintln!(
        "M2_RAMP {profile:?} {bank:?} z={z:.4} lanes={lanes} head={head} grade={axis:.7} norm={norm:.7}"
    );
    if profile == Profile::Flat {
        assert!((norm - RISE / (head - foot).abs()).abs() < 2e-6);
    }
    if bank == CutBank::West && (z - 152.9).abs() < 0.001 {
        check_old_exit(nav, &mesh, entry);
    }
    norm
}

fn check_old_exit(nav: &NavData, mesh: &StreetSurface, entry: Opening) {
    let a = nav.node_xz(462);
    let b = nav.node_xz(463);
    assert_eq!(a, [-218.875, 153.875]);
    assert_eq!(b, [-219.625, 155.875]);
    at(mesh, RAMP, nav.node_xz(461));
    at(mesh, RAMP, a);
    at(mesh, BANK, b);
    // Edge 4538 is not node 4538. The direct line intersects an unlinked
    // side below the lip, even though its endpoints and old cells are valid.
    route(nav, &[462, 463], 1, 2.136000936329);
    let z = entry.foot[1][1];
    let x = a[0] + (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1]);
    assert!(entry.head[1][0] < x && x < entry.foot[1][0]);
    assert!(mesh.point_on(RAMP, [x, z + 0.001]).is_none());
    let lip = entry.head[1][0];
    let join = [
        lip,
        a[1] + (BEND[0][1] - a[1]) * (lip - a[0]) / (BEND[0][0] - a[0]),
    ];
    assert!(join[1] + 0.352 < z);
    assert!(join[0] - BEND[0][0] > 0.352);
    let height = at(mesh, RAMP, join);
    assert!((height - at(mesh, BANK, join)).abs() < 1e-6);
    visit_segment(a, join, 0.05, |p| {
        at(mesh, RAMP, p);
    });
    for w in [join, BEND[0], BEND[1], b].windows(2) {
        visit_segment(w[0], w[1], 0.05, |p| {
            at(mesh, BANK, p);
        });
    }
}

#[test]
fn seven_baked_breaks_and_separate_east_extension() {
    let nav = streets();
    let old = cut_margin_profile(&plan::load());
    assert_eq!(old.ramps.len(), 7);
    let mut variants = 0;
    for &(k, out, z0, z1) in &old.ramps {
        let bank = if out > 0. {
            CutBank::East
        } else {
            CutBank::West
        };
        assert_eq!((k, out), (bank.kerb_x(), bank.outward()));
        for profile in PROFILES {
            let short = east_or_west(&nav, &old, bank, z0, z1, 2, profile);
            let z = (z0 + z1) * 0.5;
            if bank == CutBank::East && ((z + 198.3).abs() < 0.001 || (z - 215.1).abs() < 0.001) {
                variants += 1;
                let longer = east_or_west(&nav, &old, bank, z0, z1, 3, profile);
                assert!(longer < short);
            }
        }
    }
    assert_eq!(variants, 2 * PROFILES.len());
}
