//! The wharf walk. The same player, clock and sweep as the street trial, on
//! the two supports the quay owner delivers and the links between them. The
//! owner keeps the parts, the steering and every expected value.
use super::*;
use cathedral_sim::street_surface::{SurfaceHit, Xz};

/// Reported for a closed edge between the supports, which is no collider.
pub(crate) const SHUT: u32 = u32::MAX;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Keys {
    pub wood: SupportId,
    pub land: SupportId,
    pub ashore: LinkId,
    pub aboard: LinkId,
}

impl Keys {
    pub(super) fn permit(self, foot: g::Footing, tick: usize) {
        let link = if foot.support == self.land {
            self.ashore
        } else {
            assert_eq!(foot.support, self.wood, "tick {tick}");
            self.aboard
        };
        assert!(
            foot.via.is_none_or(|via| via == link),
            "tick {tick}: {foot:?}"
        );
    }

    /// The foot can still rest on one support with its centre over the other.
    pub(super) fn middle(
        self,
        street: &StreetSurface,
        support: SupportId,
        at: Xz,
    ) -> Option<SurfaceHit> {
        [support, self.wood, self.land]
            .into_iter()
            .find_map(|id| street.point_on(id, at))
    }
}

/// A finished solid. The lid names the support whose surface closes it.
pub(crate) struct Body {
    pub id: u32,
    pub outline: Vec<[f32; 2]>,
    /// An axis-aligned box keeps its exact limits.
    pub square: bool,
    pub y: [f32; 2],
    pub lid: Option<SupportId>,
}

pub(crate) struct Ground {
    pub street: &'static StreetSurface,
    pub keys: Keys,
    pub bodies: Vec<Body>,
    /// The key of the River barrier while it is shut.
    pub gate: u32,
    /// Colliders of the old city that these bodies replace, one of each.
    pub old_boxes: Vec<[Vec3; 2]>,
    pub old_prisms: Vec<Vec<[f32; 2]>>,
}

fn prepare(ground: &Ground) -> (CollisionWorld, g::Bindings) {
    let mut world = solids::original();
    for old in &ground.old_boxes {
        let count = world.boxes.len();
        world.boxes.retain(|b| [b.min, b.max] != *old);
        assert_eq!(world.boxes.len() + 1, count, "old box {old:?}");
    }
    for old in &ground.old_prisms {
        let count = world.convex_prisms.len();
        world.convex_prisms.retain(|p| {
            p.footprint.len() != old.len()
                || !p.footprint.iter().all(|v| old.contains(&v.to_array()))
        });
        assert_eq!(world.convex_prisms.len() + 1, count, "old prism {old:?}");
    }
    let mut owners = Vec::new();
    for body in &ground.bodies {
        let [bottom, top] = body.y;
        let (boxes, prisms) = (world.boxes.len(), world.convex_prisms.len());
        let key = if body.square {
            let points = || body.outline.iter().copied().map(Vec2::from_array);
            let lo = points().reduce(Vec2::min).unwrap();
            let hi = points().reduce(Vec2::max).unwrap();
            world.add_box(Vec3::new(lo.x, bottom, lo.y), Vec3::new(hi.x, top, hi.y));
            assert_eq!(world.boxes.len(), boxes + 1, "box {:x}", body.id);
            g::Collider::Box(boxes)
        } else {
            world.add_convex_prism(&body.outline, bottom, top);
            assert_eq!(world.convex_prisms.len(), prisms + 1, "prism {:x}", body.id);
            g::Collider::Prism(prisms)
        };
        let owner = g::Owner {
            id: g::SolidId(body.id),
            support: body.lid,
        };
        owners.push((key, owner));
    }
    let mut bindings = g::Bindings::new(ground.street, &world, |_| false).unwrap();
    // Open water and a real slab lie below the planks, solid earth elsewhere.
    bindings.classify(|id| {
        if ground.street.triangles()[id as usize].support == ground.keys.wood {
            g::Below::Open
        } else {
            g::Below::Solid
        }
    });
    let gate = g::Owner {
        id: g::SolidId(ground.gate),
        support: None,
    };
    owners.push((g::Collider::Active(0), gate));
    for (key, owner) in owners {
        bindings.bind(key, owner).unwrap();
    }
    (world, bindings)
}

impl Walker {
    /// One placement at rest on a named support, then only wishes.
    pub(crate) fn on_quay(ground: &Ground, support: SupportId, xz: Vec2, gate: Gate) -> Self {
        let active = active_box(&gate);
        let (world, bindings) = prepare(ground);
        let mut proof = g::Scratch::default();
        let scene = g::Scene {
            street: ground.street,
            world: &world,
            active: active.as_slice(),
            bindings: &bindings,
        };
        let column = g::column(&scene, xz, support, &mut proof)
            .unwrap_or_else(|e| panic!("start column {xz:?}: {e:?}"));
        let at = Vec3::new(xz.x, column.standing.body_y, xz.y);
        g::clearance(&scene, at, &mut proof)
            .unwrap_or_else(|e| panic!("start volume {at:?}: {e:?}"));
        let foot = contact_on(&scene, at, support, &mut proof).footing;
        assert_eq!(foot.support, support);
        let mut app = fixed_app();
        app.insert_resource(Trial {
            street: ground.street,
            reach: reach(ground.street),
            bindings,
            scratch: g::Scratch::default(),
            proof,
            active,
            foot,
            quay: Some(ground.keys),
            tick: 0,
            last: None,
        });
        Self::start(app, gate, world, at)
    }
}
