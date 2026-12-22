//! Integration fixtures on the actual cadastral plan and baked routes.
//!
//! The selected regional field is an explicit test argument. No world is
//! replaced, no baked data is rewritten and the player's floor is unchanged.

use super::plan::{self, CityPlan};
use cathedral_sim::{
    AreaMap, NavData, Route, geometry_fingerprint,
    rooms::ROOMS_JSON,
    street_surface::{Boundary, EdgeKind, StreetInput, StreetSurface, SupportId, Xz},
    terrain::{Profile, Terrain},
    weather::ShelterMap,
};
use std::time::Instant;

mod cartway;
mod cut;
mod legacy;

const PROFILES: [Profile; 3] = [Profile::Flat, Profile::A, Profile::B];
// Pilot keys, independent of graph node and triangle numbering.
pub(super) const STREET: SupportId = SupportId(1);

fn boundary(id: u32, xz: &[Xz], kind: EdgeKind) -> Boundary<'_> {
    Boundary { id, xz, kind }
}

pub(super) fn streets() -> NavData {
    NavData::from_parts(
        include_str!("../../assets/world/navigation.json"),
        include_bytes!("../../assets/world/navigation.bin"),
    )
    .expect("committed city navigation")
}

fn terrain(profile: Profile) -> Terrain {
    Terrain::new(profile).expect("control net must cover the domain")
}

pub(super) fn surface(label: &str, profile: Profile, input: &StreetInput<'_>) -> StreetSurface {
    sample_surface(label, profile, input, |_| {})
}

fn sample_surface(
    label: &str,
    profile: Profile,
    input: &StreetInput<'_>,
    observe: impl Fn(Xz),
) -> StreetSurface {
    let terrain = terrain(profile);
    let start = Instant::now();
    let result = StreetSurface::build(input, |xz| {
        observe(xz);
        terrain.sample(xz)
    });
    let elapsed = start.elapsed();
    let mesh = result.unwrap_or_else(|e| panic!("{label} {profile:?} {e:?}"));
    let stats = mesh.stats();
    eprintln!(
        "M2_BUILD {label} {profile:?} us={} {stats:?}",
        elapsed.as_micros()
    );
    assert_eq!(stats.patches, input.patches.len());
    assert_eq!(stats.triangles, mesh.triangles().len());
    assert_eq!(stats.vertices, mesh.vertices().len());
    assert!(stats.height_samples > 0 && stats.max_cell_triangles > 0);
    mesh
}

fn at(mesh: &StreetSurface, support: SupportId, xz: Xz) -> f64 {
    let hit = mesh
        .point_on(support, xz)
        .unwrap_or_else(|| panic!("no support {support:?} at {xz:?}"));
    assert_eq!(hit.support, support);
    assert!(hit.world_y.is_finite() && hit.normal()[1] > 0.);
    hit.world_y
}

fn visit_segment(a: Xz, b: Xz, step: f64, mut visit: impl FnMut(Xz)) {
    let n = ((b[0] - a[0]).hypot(b[1] - a[1]) / step).ceil() as usize;
    visit(a);
    for i in 1..n {
        visit(std::array::from_fn(|k| {
            a[k] + (b[k] - a[k]) * (i as f64 / n as f64)
        }));
    }
    visit(b);
}

fn route(nav: &NavData, via: &[usize], edges: usize, metres: f64) -> Route {
    let a = via[0];
    let b = *via.last().unwrap();
    let r = nav.route_nodes(a, b).expect("old street route");
    assert_eq!(r.nodes.len(), edges + 1);
    assert!(
        (r.length_m - metres).abs() < 1e-6,
        "{a} to {b}: {}",
        r.length_m
    );
    let mut ids = r.nodes.iter();
    for &node in via {
        assert!(ids.any(|&i| i == node), "missing or out of order: {node}");
    }
    assert!(
        r.nodes
            .iter()
            .rev()
            .eq(nav.route_nodes(b, a).unwrap().nodes.iter())
    );
    for segment in r.points.windows(2) {
        let (u, v) = (segment[0], segment[1]);
        assert!(
            nav.segment_walkable_exact(u, v) && nav.segment_walkable_exact(v, u),
            "old grid fails {u:?} to {v:?}"
        );
    }
    r
}

#[test]
fn legacy_world_keys_and_the_eight_street_attachments() {
    // Characterize three old maps independently. No inference about
    // eligibility for migration follows from a matching v8 hash alone.
    let areas = AreaMap::from_json_str(include_str!("../../assets/world/areas.json")).unwrap();
    let mut shelters =
        ShelterMap::from_json_str(include_str!("../../assets/world/shelters.json")).unwrap();
    super::configure_waiting_ground(&mut shelters).unwrap();
    let streets = streets();
    assert_eq!(
        geometry_fingerprint(None, &areas, &shelters),
        0xe866_b974_6530_70a6
    );
    assert_eq!(
        geometry_fingerprint(Some(&streets), &areas, &shelters),
        0x4b5b_9a49_92ba_d7bd
    );
    let nav = streets.with_rooms(ROOMS_JSON).unwrap();
    assert_eq!(
        geometry_fingerprint(Some(&nav), &areas, &shelters),
        0x1af1_b262_2a2d_f7d7
    );
    let n = nav.baked_node_count();
    assert_eq!((n, nav.node_count() - n), (10_169, 46));
    let mut feet = Vec::new();
    for (i, room) in nav.rooms().nodes.iter().enumerate() {
        for edge in nav.adjacency()[n + i].iter().filter(|e| e.to < n) {
            assert!(nav.adjacency()[edge.to].iter().any(|e| e.to == n + i));
            assert!(nav.segment_walkable_exact(room.at, nav.node_point(edge.to)));
            feet.push(room.id.as_str());
            eprintln!(
                "M2_ROOM {:?} street={} metres={:.6}",
                room.id, edge.to, edge.cost
            );
        }
    }
    assert_eq!(
        feet,
        [
            "foot",
            "shop_foot",
            "court_foot",
            "the hoist yard",
            "the lower beam",
            "the writer's station",
            "the loading stone",
            "treadwheel_foot"
        ]
    );
}
