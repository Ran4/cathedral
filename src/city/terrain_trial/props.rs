//! Real prop origins, independent of the dwelling's rigid storey lift.
use super::{STREET, View};
use crate::city::{MeshData, fixture_support as f};
use bevy::prelude::*;
use cathedral_sim::street_surface::SupportId;
use std::collections::BTreeMap;

impl f::Surface<SupportId> for View {
    fn point_on(&self, support: SupportId, xz: f::Xz) -> Option<f::Hit<SupportId>> {
        let p = self.site().street.point_on(support, xz)?;
        Some(f::Hit {
            support: p.support,
            triangle: p.triangle,
            at: f::WorldPoint {
                xz,
                world_y: p.world_y,
            },
            normal: p.normal(),
        })
    }
    fn visit_bounds(
        &self,
        support: SupportId,
        lo: f::Xz,
        hi: f::Xz,
        visit: &mut dyn FnMut(f::Triangle<SupportId>),
    ) {
        let s = &self.site().street;
        s.visit_bounds(support, lo, hi, |id| {
            let tri = &s.triangles()[id as usize];
            visit(f::Triangle {
                support: tri.support,
                id,
                vertices: tri.corners.map(|i| s.vertices()[i as usize]),
            });
        });
    }
}

#[derive(Default)]
pub(in crate::city) struct Props {
    anchors: BTreeMap<(usize, usize, u32), f32>,
}
impl Props {
    pub(in crate::city) fn resolve(
        &mut self,
        view: &View,
        id: &str,
        edge: usize,
        hash: u32,
        at: Vec2,
        local: f32,
    ) -> f32 {
        if view.is_town() {
            return view.ground(at) + view.bank(at);
        }
        let xz = at.to_array().map(f64::from);
        let (node, mount) = if view.house(id).is_some() {
            let address = view.nav.door(id).unwrap();
            assert_eq!(edge, address.edge);
            (
                address.node,
                f::Mount::On {
                    support: STREET,
                    xz,
                    local_ref_y: 0.,
                },
            )
        } else if id == "gate_river_2" && edge == 0 {
            // The outside of the north tower is beyond the walking patch.
            // These are drawn gate fixtures only, not a lane or extra solid.
            assert!(view.site().street.point_on(STREET, xz).is_none());
            (
                636,
                f::Mount::Host {
                    source: f::FixtureKey {
                        owner: 636,
                        part: 0,
                    },
                    local_ref_y: 0.,
                    world_ref_y: view.site().gate.bottom_y as f64,
                },
            )
        } else {
            return local;
        };
        let key = f::FixtureKey {
            owner: node as u32,
            part: hash,
        };
        let permitted = [f::FixtureKey {
            owner: 636,
            part: 0,
        }];
        let input = f::FixtureInput {
            key,
            mount,
            allowed_hosts: if node == 636 { &permitted } else { &[] },
            checks: &[],
            outlets: &[],
        };
        let fit = f::fit(&input, view).unwrap_or_else(|e| panic!("fixture {id} {hash:#x} {e:?}"));
        let y = fit
            .frame
            .place(f::LocalPoint {
                xz,
                local_y: local as f64,
            })
            .unwrap()
            .world_y as f32;
        assert!(self.anchors.insert((node, edge, hash), y).is_none());
        eprintln!(
            "M2_PROP {id} {node} edge={edge} key={hash:#010x} xz={xz:?} local={local} y={y} {:?}",
            fit.reference
        );
        y
    }
    pub(in crate::city) fn check(&self, view: &View) {
        if view.is_town() {
            return;
        }
        let keys = [
            (1032, 2, 0xd181c057),
            (1042, 2, 0xd46d42d7),
            (1044, 2, 0xd734c357),
            (1044, 2, 0xed69dce3),
            (1046, 2, 0xd7530317),
            (1047, 0, 0xd32441d7),
            (1047, 0, 0xe5289ce1),
            (1057, 3, 0xa0f80154),
            (1059, 3, 0xa13680d4),
            (3745, 1, 0x74e833aa),
            (636, 0, 0x30efdd2a),
            (636, 0, 0x00e6e210),
        ];
        assert_eq!(self.anchors.len(), keys.len());
        assert!(keys.iter().all(|k| self.anchors.contains_key(k)));
        if view.site().profile != cathedral_sim::terrain::Profile::Flat {
            assert_ne!(
                self.anchors[&keys[2]], self.anchors[&keys[3]],
                "two independent firewood groups at 1044"
            );
        }
    }
}

pub(in crate::city) fn move_sign(
    view: &View,
    id: &str,
    edge: usize,
    start: [usize; 4],
    batches: [&mut MeshData; 4],
) {
    let Some(y) = view.lift(id) else { return };
    let mut count = 0;
    for (batch, first) in batches.into_iter().zip(start) {
        count += batch.positions.len() - first;
        super::parcels::shift(batch, first, y);
    }
    if count > 0 {
        eprintln!("M2_SIGN id={id} edge={edge} vertices={count} y={y}");
    }
}
