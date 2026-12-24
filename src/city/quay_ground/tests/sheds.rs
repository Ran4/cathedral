use super::coverage::contact;
use super::*;
use crate::soundscape::OUTER_FISH_WHARF;
use bevy::prelude::{Quat, Vec3};
use std::collections::BTreeSet;

fn hull(solid: &Solid) -> Vec<Xz> {
    solid
        .footprint
        .outline()
        .map(|p| p.map(f64::from))
        .collect()
}

#[test]
fn original_boxes_and_local_mooring_posts_stay_with_their_own_deck() {
    for model in MODELS {
        let s = scene(model, true);
        let ids: BTreeSet<_> = s.quay.solids.iter().map(|v| v.id).collect();
        assert_eq!(ids.len(), s.quay.solids.len());
        for n in 1..=11 {
            let z = 66.5 - 38. * f32::from(n - 1);
            let wood = s.landing(n).keys.wood;
            let shed = s.solid(Part::Shed(n));
            assert_eq!(hull(shed), footprints()[usize::from(n - 1)]);
            let seat = (0..3)
                .map(|i| border(Border::Shed(n, i)))
                .flat_map(|id| &s.surface.boundary(LAND, id).unwrap().corners)
                .map(|&i| s.surface.vertices()[i as usize][1])
                .fold(0.355_f32, f32::max);
            assert_eq!(shed.top_y, seat + 8.5);
            assert_eq!(shed.bottom_y, -2.175);
            // Its roof as it is drawn, clear of the eaves of its neighbours.
            let roofs = s.quay.batches.terracotta.positions.iter();
            let roof: Vec<_> = roofs.filter(|p| (p[2] - z).abs() < 17.).collect();
            let ends = |k: usize| {
                let along = roof.iter().map(|p| f64::from(p[k]));
                let low = along.clone().fold(f64::INFINITY, f64::min);
                [low, along.fold(f64::NEG_INFINITY, f64::max)]
            };
            close(ends(0).iter().sum::<f64>() / 2., -397.6);
            let [eaves, top] = ends(1).map(|y| y - f64::from(seat));
            close(eaves, 5.8);
            close(top, 8.8);
            assert!(s.surface.point_on(LAND, [-397.6, f64::from(z)]).is_none());
            if model == Model::Flat {
                assert_eq!(seat, 0.355);
            } else {
                assert!((0.355..0.44).contains(&seat));
            }
            for (end, offset) in [(0, -12.), (1, 12.)] {
                let post = s.solid(Part::Post(n, end));
                let at = [-427.6, z + offset];
                let deck = s.surface.point_on(wood, at.map(f64::from)).unwrap();
                assert_eq!(deck.world_y as f32, 0.355);
                assert_eq!((post.bottom_y, post.top_y), (0., 3.));
                let Footprint::Prism(points) = &post.footprint else {
                    panic!()
                };
                assert_eq!(points.len(), 16);
                for &[x, u] in points {
                    close(f64::from((x - at[0]).hypot(u - at[1])), 0.35);
                }
            }
        }
        let label = city()
            .named_place_index
            .iter()
            .find(|p| p.number == 59)
            .unwrap();
        let old_59 = label.anchor.map(f64::from);
        assert_eq!(old_59, [-399., -115.5]);
        assert_eq!(nav().place(&label.name).unwrap().node, 569);
        assert!(contact(old_59, old_59, 0., &footprints()[5]).is_some());
        assert!(s.surface.point_on(LAND, old_59).is_none());
        assert_eq!(nav().node_xz(569), [-356.375, -87.125]);
        assert!(s.surface.point_on(LAND, nav().node_xz(569)).is_some());
    }
}

#[test]
fn three_cranes_stand_on_their_own_piers_with_the_chain_at_the_end_of_the_boom() {
    let s = scene(Model::City, true);
    let boom_way = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 - 0.2) * Vec3::X;
    for (i, n, z) in [(1, 2, 36.4_f32), (2, 6, -123.2), (3, 10, -282.8)] {
        let plinth = s.solid(Part::CraneBase(i));
        let mast = s.solid(Part::Mast(i));
        let boom = s.solid(Part::Arm(i));
        let chain = s.solid(Part::Chain(i));
        let root = Vec3::new(-430.6, 0.355, z);
        let tip = root + boom_way * 3.7;
        for (solid, at, half) in [
            (plinth, root, 0.52),
            (mast, root, 0.375),
            (chain, tip, 0.04),
        ] {
            for [x, z] in hull(solid) {
                close((x - f64::from(at.x)).abs(), half);
                close((z - f64::from(at.z)).abs(), half);
            }
        }
        assert_eq!((plinth.top_y, mast.bottom_y), (root.y, root.y));
        assert_eq!(mast.top_y, root.y + 9.);
        let foot = [root.x, root.z].map(f64::from);
        assert!(s.surface.point_on(s.landing(n).keys.wood, foot).is_none());
        assert!(s.quay.water.bounds.covers(foot));
        close(f64::from(chain.bottom_y), 4.955);
        close(f64::from(chain.top_y), 8.355);
        assert!(boom.bottom_y < chain.top_y && chain.top_y < boom.top_y);
        for at in [foot, [tip.x, tip.z].map(f64::from)] {
            assert!(contact(at, at, 0., &hull(boom)).is_some());
        }
    }
}

/// Their cries come from a place in the air of its own, in both cities.
#[test]
fn the_gulls_cry_over_the_fish_wharf() {
    for model in MODELS {
        let s = scene(model, true);
        let at = [OUTER_FISH_WHARF.x, OUTER_FISH_WHARF.z].map(f64::from);
        let deck = s.surface.point_on(keys(Reach::NineTen).wood, at).unwrap();
        close(f64::from(OUTER_FISH_WHARF.y) - deck.world_y, 12.645);
    }
}
