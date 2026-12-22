use super::coverage::contact;
use super::*;
use bevy::prelude::{Quat, Vec3};
use std::collections::BTreeSet;

#[test]
fn original_boxes_and_local_mooring_posts_stay_with_their_own_deck() {
    for model in MODELS {
        let s = scene(model, true);
        let ids: BTreeSet<_> = s.quay.solids.iter().map(|v| v.id).collect();
        assert_eq!(ids.len(), s.quay.solids.len());
        let names: BTreeSet<_> = s.quay.fixtures.iter().map(|f| f.anchor).collect();
        assert_eq!(names.len(), 51);
        assert!(s.quay.fixtures.iter().all(|f| ids.contains(&f.owner)));
        for n in 1..=11 {
            let z = 66.5 - 38. * f32::from(n - 1);
            let wood = s.landing(n).keys.wood;
            let shed = s.solid(Part::Shed(n));
            let base = s.fixture(Anchor::Shed(n));
            let roof = s.fixture(Anchor::Roof(n));
            assert_eq!(base.owner, shed.id);
            assert_eq!(roof.owner, shed.id);
            assert!(base.support.is_none());
            let hull: Vec<_> = shed.footprint.outline().map(|p| p.map(f64::from)).collect();
            assert_eq!(hull, footprints()[usize::from(n - 1)]);
            let seat = (0..3)
                .map(|i| border(Border::Shed(n, i)))
                .flat_map(|id| &s.surface.boundary(LAND, id).unwrap().corners)
                .map(|&i| s.surface.vertices()[i as usize][1])
                .fold(0.355_f32, f32::max);
            assert_eq!(base.at, [-397.6, seat, z]);
            assert_eq!(base.datum_y, seat);
            assert_eq!(roof.datum_y, seat);
            assert_eq!(roof.direction(), Some([1., 0., 0.]));
            assert_eq!(roof.at, [-397.6, seat + 7.3, z]);
            assert_eq!(shed.top_y, seat + 8.5);
            assert_eq!(shed.bottom_y, -2.175);
            assert!(s.surface.point_on(LAND, [-397.6, f64::from(z)]).is_none());
            if model == Model::Flat {
                assert_eq!(seat, 0.355);
            } else {
                assert!((0.355..0.44).contains(&seat));
            }
            for (end, offset) in [(0, -12.), (1, 12.)] {
                let post = s.solid(Part::Post(n, end));
                let at = s.fixture(Anchor::Post(n, end));
                assert_eq!(at.at, [-427.6, 1.5, z + offset]);
                assert_eq!(at.owner, post.id);
                assert_eq!(at.datum_y, 0.355);
                assert_eq!(at.direction(), Some([0., 1., 0.]));
                assert_eq!(at.support, Some(wood));
                assert_eq!((post.bottom_y, post.top_y), (0., 3.));
                let Footprint::Prism(points) = &post.footprint else {
                    panic!()
                };
                assert_eq!(points.len(), 16);
                for &[x, u] in points {
                    close(f64::from((x - at.at[0]).hypot(u - at.at[2])), 0.35);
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
fn three_cranes_have_independent_support_and_the_gulls_keep_their_offset() {
    let s = scene(Model::City, true);
    let angle = std::f32::consts::FRAC_PI_2 - 0.2;
    for (i, n, z) in [(1, 2, 36.4_f32), (2, 6, -123.2), (3, 10, -282.8)] {
        let foot = s.fixture(Anchor::Crane(i));
        let end = s.fixture(Anchor::ChainEnd(i));
        let plinth = s.solid(Part::CraneBase(i));
        let mast = s.solid(Part::Mast(i));
        let boom = s.solid(Part::Arm(i));
        let chain = s.solid(Part::Chain(i));
        let root = Vec3::new(-430.6, 0.355, z);
        assert_eq!(foot.at, root.to_array());
        assert_eq!((foot.datum_y, end.datum_y), (root.y, root.y));
        assert_eq!(end.direction(), Some([0., -1., 0.]));
        assert_eq!(
            foot.direction(),
            Some((Quat::from_rotation_y(angle) * Vec3::X).to_array())
        );
        assert_eq!((foot.owner, end.owner), (mast.id, chain.id));
        assert_eq!(foot.support, None);
        assert_eq!(plinth.top_y, mast.bottom_y);
        assert_eq!(mast.top_y, root.y + 9.);
        let p = [f64::from(root.x), f64::from(z)];
        assert!(s.surface.point_on(s.landing(n).keys.wood, p).is_none());
        assert_eq!(s.quay.water.at(p), Some(0.025));
        let target = root + Quat::from_rotation_y(angle) * Vec3::X * 3.7 + Vec3::Y * 4.6;
        assert!(Vec3::from_array(end.at).distance(target) < 0.00005);
        assert_eq!(end.at[1], chain.bottom_y);
        close(f64::from(chain.top_y), 8.355);
        assert!(boom.bottom_y < chain.top_y && chain.top_y < boom.top_y);
        let hull: Vec<_> = boom.footprint.outline().map(|p| p.map(f64::from)).collect();
        let tip = [end.at[0], end.at[2]].map(f64::from);
        assert!(contact(tip, tip, 0., &hull).is_some());
        assert!(contact(p, p, 0., &hull).is_some());
    }
    let gulls = s.fixture(Anchor::Gulls);
    assert_eq!(gulls.at, [-415.8, 13., -282.8]);
    assert_eq!(gulls.datum_y, 0.355);
    assert_eq!(gulls.direction(), None);
    assert_eq!(gulls.support, Some(keys(Reach::NineTen).wood));
    let mount = s.quay.solids.iter().find(|p| p.id == gulls.owner).unwrap();
    assert!(matches!(mount.part, Part::Slab(Platform::Deck(10), _)));
    close(f64::from(gulls.at[1] - mount.top_y), 12.645);
}
