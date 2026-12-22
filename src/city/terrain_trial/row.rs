//! Display-only façades. A plot is identified by the real building, nav door
//! and wall. The two surveyed landings are still planned by seats::prepare.
//! Remaining houses receive a wall ring without a pad or any new walk right.
use super::super::{building_verticals, home_doors};
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Plot {
    pub building: &'static str,
    pub node: usize,
    edge: usize,
    pub patch: u32,
    pub solid: u32,
    survey_mm: [[u16; 4]; 2],
}
impl Plot {
    const fn new(
        building: &'static str,
        node: usize,
        edge: usize,
        patch: u32,
        solid: u32,
        survey_mm: [[u16; 4]; 2],
    ) -> Self {
        Self {
            building,
            node,
            edge,
            patch,
            solid,
            survey_mm,
        }
    }
    fn contact(self, profile: Profile) -> [u16; 4] {
        match profile {
            Profile::Flat => [0; 4],
            Profile::A => self.survey_mm[0],
            Profile::B => self.survey_mm[1],
        }
    }
}

// Measured upper contacts from the short T2B survey, rounded up to mm.
// These are local display limits only. They never set any vertex height.
pub(super) const BLOCK: [Plot; 14] = [
    Plot::new(
        "omb_f0082",
        1032,
        2,
        82,
        0x2000_0052,
        [[226, 297, 297, 0], [459, 560, 560, 0]],
    ),
    Plot::new(
        "omb_f0083",
        1033,
        0,
        82,
        0x2000_0053,
        [[250, 387, 387, 0], [406, 606, 606, 0]],
    ),
    Plot::new(
        "omb_f0084",
        1042,
        2,
        84,
        0x2000_0054,
        [[327, 327, 242, 0], [517, 517, 396, 0]],
    ),
    Plot::new(
        "omb_f0085",
        1043,
        2,
        84,
        0x2000_0055,
        [[371, 371, 260, 0], [579, 579, 423, 0]],
    ),
    Plot::new(
        "omb_f0086",
        1044,
        2,
        84,
        0x2000_0056,
        [[337, 337, 227, 0], [513, 513, 362, 0]],
    ),
    Plot::new(
        "omb_f0087",
        1046,
        2,
        82,
        0x2000_0057,
        [[19, 19, 2, 1], [45, 45, 3, 1]],
    ),
    Plot::new(
        "omb_f0088",
        1047,
        0,
        82,
        0x2000_0058,
        [[204, 204, 136, 0], [344, 344, 182, 0]],
    ),
    Plot::new(
        "omb_f0089",
        1055,
        0,
        82,
        0x2000_0059,
        [[245, 245, 215, 0], [401, 401, 256, 0]],
    ),
    Plot::new(
        "omb_f0090",
        1057,
        3,
        84,
        0x2000_005a,
        [[1, 57, 57, 1], [0, 117, 117, 19]],
    ),
    Plot::new(
        "omb_f0091",
        1058,
        0,
        84,
        0x2000_005b,
        [[167, 270, 270, 0], [271, 450, 450, 0]],
    ),
    Plot::new(
        "omb_f0092",
        1059,
        3,
        84,
        0x2000_005c,
        [[792, 888, 888, 106], [1287, 1433, 1433, 179]],
    ),
    Plot::new(
        "omb_i0177",
        3091,
        0,
        82,
        0x2100_00b1,
        [[44, 101, 101, 84], [71, 138, 138, 111]],
    ),
    Plot::new(
        "omb_i0466",
        3745,
        1,
        84,
        0x2100_01d2,
        [[0, 164, 217, 217], [164, 242, 424, 424]],
    ),
    Plot::new(
        "omb_i0550",
        3937,
        3,
        82,
        0x2100_0226,
        [[230, 230, 113, 17], [467, 467, 140, 99]],
    ),
];

pub(super) fn plot(key: &str) -> Plot {
    *BLOCK
        .iter()
        .find(|r| r.building == key)
        .expect("unbound plot")
}

pub(super) fn append_neighbours(
    city: &CityPlan,
    nav: &NavData,
    field: &Terrain,
    selected: &mut seats::Addresses,
) {
    assert_eq!(selected.plans.len(), 2);
    for plot in BLOCK {
        let Plot {
            building,
            node,
            edge,
            solid,
            ..
        } = plot;
        let door = nav.door(building).expect("missing home stop");
        assert_eq!((door.node, door.edge), (node, edge));
        if matches!(node, 1032 | 1046) {
            assert!(
                selected
                    .plans
                    .iter()
                    .any(|plan| plan.building == building && plan.pads.len() == 1)
            );
            continue;
        }
        let house = city.buildings.iter().find(|b| b.id == building).unwrap();
        let (base, eave) = building_verticals(house);
        assert_eq!(base, 0.);
        assert_eq!(house.polygon.len(), 4);
        let walls: [_; 4] = std::array::from_fn(|i| f::Wall::Ground {
            boundary: f::BoundaryKey {
                support: STREET,
                id: 10000 + (node as u32) * 10 + i as u32,
            },
            solid,
            max_local_y: 0.30,
        });
        let input = f::HouseInput {
            building,
            polygon: &house.polygon,
            shell: [base, eave],
            datum: f::Datum::At(nav.node_xz(node)),
            walls: &walls,
            accesses: &[],
            limits: f::TrialLimits::default(),
            retaining: &[],
            spans: &[],
        };
        let plan = f::plan(&input, |point| field.sample(point))
            .unwrap_or_else(|e| panic!("wall plan {building}: {e:?}"));
        assert!(plan.pads.is_empty());
        assert_eq!(plan.boundaries.len(), 4);
        let mut threshold = home_doors::tests::threshold(node);
        assert_eq!(threshold.node, node);
        threshold.sill.y = (plan.datum_y + f64::from(threshold.sill.y)) as f32;
        assert!(selected.doors.insert(solid, threshold).is_none());
        selected.plans.push(plan);
    }
    assert_eq!(selected.plans.len(), BLOCK.len());
}

pub(super) fn fit_display(
    p: &f::FoundationPlan,
    view: &f::SurfaceView<'_>,
    profile: Profile,
) -> (f::FoundationFit, bool) {
    // Recheck the 300 mm survey against the actual, final boundary.
    // 1032 B already had a local exception in the walking control.
    let plot = plot(&p.building);
    let measured = plot.contact(profile);
    let mut trial = p.clone();
    let datum = trial.datum_y;
    let set_heights = |trial: &mut f::FoundationPlan, limits: [u16; 4]| {
        for b in &mut trial.boundaries {
            let i = b.edge.unwrap();
            let f::Role::Wall {
                ref mut highest, ..
            } = b.role
            else {
                panic!("not a wall")
            };
            *highest = datum + f64::from(limits[i]) / 1000.;
        }
    };
    set_heights(&mut trial, [300; 4]);
    let (fit, refused) = match f::fit(&trial, view) {
        Ok(fit) => (fit, false),
        Err(e) if e.fault == f::Fault::GroundTooHigh => {
            let edge = e.edge.unwrap();
            assert!(measured[edge] > 300, "unexpected high contact {e:?}");
            eprintln!("M2_DISPLAY_REFUSAL {profile:?} {} 300mm {e:?}", p.building);
            // Change the rejection limit only where a measured excess exists.
            // No second ground solve or extra lift.
            set_heights(&mut trial, measured.map(|v| v.max(300)));
            let fit = f::fit(&trial, view)
                .unwrap_or_else(|e| panic!("local extent {}: {e:?}", p.building));
            (fit, true)
        }
        Err(e) => panic!("display {}: {e:?}", p.building),
    };
    assert_eq!(refused, measured.iter().any(|&v| v > 300));
    if !p.pads.is_empty() {
        assert_eq!(f::fit(p, view).unwrap(), fit, "landing changed by survey");
    }
    let mut contacts = [0_f64; 4];
    for face in &fit.faces {
        let line = p.boundaries.iter().find(|b| b.key == face.key).unwrap();
        let edge = line.edge.unwrap();
        for v in face.foot {
            contacts[edge] = contacts[edge].max(f64::from(v[1]) - datum);
        }
    }
    eprintln!(
        "M2_DISPLAY_SEAT {profile:?} {} node={} datum={datum:.9} highest={contacts:?} low={:.9} refused={refused}",
        p.building, plot.node, fit.seats[0].lowest_y
    );
    (fit, refused)
}

// Independent survey of the 14 doors in the short extent. No measured
// height, face index or threshold from the table enters the builder.
#[test]
fn fourteen_original_shells_have_one_wall_owner_and_only_two_landings() {
    #[rustfmt::skip]
 let survey: [(usize,usize,[(u32,u32,u32,usize);2]);14]=[
(1032,84,[(0x3fd1eb85,0x3fa05098,0x3fde147b,90),(0x40052391,0x3fc4b772,0x400b380c,88)]),
(1033,78,[(0x4009f594,0x3ff1a953,0x40100a0f,72),(0x404165b8,0x40252931,0x40477a33,74)]),
(1042,66,[(0x3fa519e7,0x3f8d14b1,0x3fb142dd,60),(0x3fcd3a9b,0x3fa5aa20,0x3fd96390,60)]),
(1043,66,[(0x3fe640f9,0x3fc85d4d,0x3ff269ef,64),(0x401c32bd,0x400382cc,0x40224737,64)]),
(1044,82,[(0x40148dd0,0x4005c103,0x401aa24b,66),(0x405374c1,0x403b0a27,0x4059893b,68)]),
(1046,114,[(0x40333333,0x40326a23,0x403947ae,44),(0x4081999a,0x408153d8,0x4084a3d7,22)]),
(1047,104,[(0x403dafbd,0x40336877,0x4043c438,132),(0x408b9743,0x4081c594,0x408ea180,134)]),
(1055,86,[(0x405e3c99,0x404928b1,0x40645114,90),(0x40a82beb,0x4093bc38,0x40ab3629,92)]),
(1057,82,[(0x403331fd,0x4032e42d,0x40394678,44),(0x40819af4,0x4081999a,0x4084a532,78)]),
(1058,68,[(0x4036a025,0x40333cec,0x403cb4a0,60),(0x408461fd,0x4081a184,0x40876c3b,60)]),
(1059,70,[(0x4043c16e,0x4043c16e,0x4049d5e9,0),(0x408f191e,0x408f191e,0x4092235c,0)]),
(3091,56,[(0x402cc8d6,0x402a2b70,0x4032dd51,26),(0x407a6638,0x4075c071,0x40803d5a,30)]),
(3745,126,[(0x40253654,0x40170c8c,0x402b4acf,110),(0x406f5c0b,0x405aea32,0x40757085,96)]),
(3937,118,[(0x40345d81,0x4033f96d,0x403a71fc,28),(0x40855bb9,0x40833d3c,0x408865f7,94)]),
 ];
    let nav = navigation();
    for profile in [Profile::Flat, Profile::A, Profile::B] {
        let v = super::display(profile, &nav);
        assert_eq!(v.site.shells.len(), 16);
        assert_eq!(
            v.entrances
                .iter()
                .map(|e| e.threshold.node)
                .collect::<Vec<_>>(),
            [1032, 1046]
        );
        assert_eq!(v.neighbours.len(), 12);
        let mut slots = std::collections::BTreeSet::new();
        for (node, count, ab) in survey {
            let row = v.houses().find(|f| f.threshold.node == node).unwrap();
            let body = v.site.shells.iter().find(|s| s.id == row.solid).unwrap();
            let local = home_doors::tests::threshold(node);
            assert_eq!(row.threshold.sill.xz(), local.sill.xz());
            assert_eq!(row.threshold.height, local.height);
            let faces = &row.fit.faces;
            assert_eq!(faces.len(), count);
            let tri = faces.iter().flat_map(|f| f.triangles()).count();
            let expected = match profile {
                Profile::Flat => (0, 0, local.sill.y.to_bits(), 0),
                Profile::A => ab[0],
                Profile::B => ab[1],
            };
            assert_eq!(
                (
                    body.lift.to_bits(),
                    body.bottom.to_bits(),
                    row.threshold.sill.y.to_bits(),
                    tri
                ),
                expected,
                "{profile:?} door {node}"
            );
            for face in faces {
                assert_eq!(face.solid, body.id);
                assert!(slots.insert((face.slot.triangle, face.slot.edge)));
                let t = &v.site.street.triangles()[face.slot.triangle as usize];
                assert_eq!(t.patch, plot(&row.building).patch);
                let k = face.slot.edge as usize;
                let edge =
                    [k, (k + 1) % 3].map(|i| v.site.street.vertices()[t.corners[i] as usize]);
                assert!(face.foot == edge || face.foot == [edge[1], edge[0]]);
                for (p, q) in face.foot.into_iter().zip(face.join) {
                    assert_eq!([p[0], p[2]], [q[0], q[2]]);
                    assert_eq!(q[1], body.lift.max(p[1]));
                    assert!(p[1] >= body.bottom);
                }
            }
        }
        assert_eq!(slots.len(), 1200);
    }
}
