use super::*;
use crate::city::{
    EAVES_OVERHANG, add_building_roof, add_building_walls, add_chimneys, add_jettied_walls,
    plan::CityPlan, point_in_polygon, roof_kind, wall_kind,
};
use std::collections::BTreeSet;

/// The large houses whose roofs lie side by side. They had one chimney, and the old Gaunt house none.
const GREAT: [&str; 3] = [
    "named_bonded_warehouse",
    "named_toll_house",
    "named_gaunt_house",
];
const GAUNT: &str = GREAT[2];

/// A house with its topmost walls.
struct House<'a> {
    plan: &'a Building,
    ring: Vec<[f32; 2]>,
    base: f32,
    eave: f32,
}

impl<'a> House<'a> {
    fn new(plan: &'a Building) -> Self {
        let (base, eave) = building_verticals(plan);
        let bands = jetty_bands(plan, base, eave);
        let top = bands.as_ref().and_then(|bands| bands.last());
        Self {
            plan,
            ring: top.map_or(&plan.polygon, |band| &band.polygon).clone(),
            base,
            eave,
        }
    }

    fn raise(&self) -> Raised {
        raise(self.plan, &self.ring, self.eave).expect("a house of the table")
    }

    fn roofs(&self) -> Vec<Roof> {
        let roofs = known(self.plan).expect("a house of the table").roofs.iter();
        roofs
            .map(|plan| Roof::new(plan, &self.ring, self.eave))
            .collect()
    }

    /// The plain gable that it had, and how high that is.
    fn plain(&self) -> (MeshData, f32, Option<[Vec3; 2]>) {
        let [mut roof, mut gables] = [(); 2].map(|_| MeshData::default());
        let (rise, ridge) = add_building_roof(&mut roof, &mut gables, &self.ring, self.eave);
        (roof, rise, ridge)
    }

    /// How far out from the nearest of its walls a place is.
    fn out(&self, at: Vec2) -> f32 {
        let walls = Raised::new(&self.ring).walls;
        if self.plan.id == GAUNT {
            // Its walls go round two corners inwards, so the nearest one says it.
            let next = self.ring.iter().cycle().skip(1);
            let far = walls.iter().zip(next).map(|([from, along, _], next)| {
                let long = from.distance(Vec2::from_array(*next));
                let foot = from + along * (at - from).dot(*along).clamp(0.0, long);
                at.distance(foot)
            });
            let far = far.fold(f32::MAX, f32::min);
            return if point_in_polygon(at, &self.ring) {
                -far
            } else {
                far
            };
        }
        let out = walls.iter().map(|[from, _, out]| (at - from).dot(*out));
        out.fold(f32::MIN, f32::max)
    }

    /// Places over it, so far from each other and from its walls.
    fn places(&self, step: f32) -> Vec<Vec2> {
        let corners = || self.ring.iter().map(|corner| Vec2::from_array(*corner));
        let min = corners().reduce(Vec2::min).unwrap();
        let size = corners().reduce(Vec2::max).unwrap() - min;
        let [across, down] = (size / step).ceil().as_uvec2().to_array();
        let places = (0..across).flat_map(|x| (0..down).map(move |z| (x, z)));
        places
            .map(|(x, z)| min + (vec2(x as f32, z as f32) + 0.5) * step)
            .filter(|&at| point_in_polygon(at, &self.ring) && self.out(at) < -0.05)
            .collect()
    }
}

fn houses(plan: &CityPlan) -> Vec<House<'_>> {
    let houses = plan.buildings.iter().filter(|house| known(house).is_some());
    houses.map(House::new).collect()
}

/// The height of the topmost of these faces over a place.
fn top(faces: impl Iterator<Item = [Vec3; 3]>, at: Vec2) -> Option<f32> {
    let over = faces.filter_map(|[a, b, c]| {
        let [ab, ac, ap] = [(b - a).xz(), (c - a).xz(), at - a.xz()];
        let area = ab.perp_dot(ac);
        if area.abs() < 1e-6 {
            return None;
        }
        let [v, w] = [ap.perp_dot(ac) / area, ab.perp_dot(ap) / area];
        let inside = v >= -1e-4 && w >= -1e-4 && v + w <= 1.0 + 1e-4;
        inside.then_some(a.y + (b.y - a.y) * v + (c.y - a.y) * w)
    });
    over.max_by(f32::total_cmp)
}

fn faces(piece: &Piece) -> impl Iterator<Item = [Vec3; 3]> + '_ {
    let corner = |k: usize| piece.corners[k].0;
    (2..piece.count).map(move |k| [corner(0), corner(k - 1), corner(k)])
}

/// The tiles of the roofs.
fn tiles(raised: &Raised) -> Vec<[Vec3; 3]> {
    let pieces = raised.pieces.iter();
    let tiles = pieces.filter(|piece| matches!(piece.skin.of, Of::Tile(_)));
    tiles.flat_map(faces).collect()
}

fn mesh_faces(mesh: &MeshData) -> Vec<[Vec3; 3]> {
    let faces = mesh.indices.chunks_exact(3);
    faces
        .map(|t| [t[0], t[1], t[2]].map(|i| Vec3::from_array(mesh.positions[i as usize])))
        .collect()
}

#[test]
fn the_table_has_the_ordinary_houses_and_one_in_three_has_another_outline() {
    let plan = plan::load();
    let ids: BTreeSet<&str> = plan
        .buildings
        .iter()
        .map(|house| house.id.as_str())
        .collect();
    assert!(KNOWN.keys().all(|id| ids.contains(id)));
    let houses = houses(&plan);
    assert!(houses.len() > 900, "{}", houses.len());
    for id in GREAT {
        assert!(houses.iter().any(|house| house.plan.id == id), "{id}");
    }
    let (mut other, mut half) = (0, 0);
    for house in &houses {
        let roofs = &known(house.plan).unwrap().roofs;
        let great = |thing: &Thing| {
            matches!(
                thing,
                Thing::Gabled {
                    face: Face::Great { .. },
                    ..
                }
            )
        };
        let hipped = roofs[0].ends.iter().all(|end| end.cut > 1.0);
        other += usize::from(roofs.len() > 1 || hipped || roofs[0].things.iter().any(great));
        let hip = |end: &End| (0.3..0.7).contains(&end.cut);
        half += usize::from(roofs.iter().any(|roof| roof.ends.iter().any(hip)));
    }
    let share = other as f32 / houses.len() as f32;
    assert!(
        (0.25..0.45).contains(&share),
        "{other} have another outline"
    );
    assert!(half > 150, "{half} with half hips");
}

/// Nobody has ever wanted higher houses, and nothing may go into the street or a neighbour.
#[test]
fn no_roof_is_higher_or_broader_than_the_plain_gable() {
    let plan = plan::load();
    for house in houses(&plan) {
        let id = house.plan.id.as_str();
        let raised = house.raise();
        let (_, rise, _) = house.plain();
        let (roof, chimney) = if id == GAUNT {
            (0.08, 1.4)
        } else {
            (rise, rise + 1.39)
        };
        let mut beams = Vec::new();
        for piece in &raised.pieces {
            for &(at, _) in piece.corners() {
                let y = at.y - house.eave;
                let by = |flue: &Vec3| flue.xz().distance(at.xz()) < 1.2;
                // The cap of a ridge is 9 cm over it.
                let most = if raised.flues.iter().any(by) {
                    chimney
                } else {
                    roof + 0.095
                };
                assert!(y < most, "{id}: {y} over the eaves, {most} at most");
                let out = house.out(at.xz());
                let oak = piece.skin.of == Of::Oak;
                // A house that is not square reaches a little further at a corner.
                let most = if oak { 1.05 } else { EAVES_OVERHANG + 0.05 };
                assert!(out < most, "{id}: {:?} is {out} out", piece.skin.of);
                if oak && out > EAVES_OVERHANG {
                    beams.push(at.xz());
                }
            }
        }
        let near = |other: &&Building| {
            let [a, b] = [house.plan, other].map(|house| Vec2::from_array(house.polygon[0]));
            other.id != id && a.distance(b) < 90.0
        };
        for other in plan.buildings.iter().filter(near) {
            let within = |at: &Vec2| point_in_polygon(*at, &other.polygon);
            assert!(
                !beams.iter().any(within),
                "a beam of {id} is in {}",
                other.id
            );
        }
    }
}

/// The renderer lights a face from the side that its corners turn to.
#[test]
fn every_face_looks_out_and_none_is_empty() {
    let plan = plan::load();
    for house in houses(&plan) {
        let id = house.plan.id.as_str();
        for piece in &house.raise().pieces {
            assert!((piece.normal.length() - 1.0).abs() < 1e-3, "{id}");
            for [a, b, c] in faces(piece) {
                let turned = (b - a).cross(c - a);
                assert!(turned.length() > 1e-6, "{id}: {:?} is empty", piece.skin.of);
                let facing = turned.normalize().dot(piece.normal);
                assert!(facing > 0.9, "{id}: {:?} looks in", piece.skin.of);
            }
            // Far away nothing is left out but boards and the pots of the chimneys.
            assert!(!piece.skin.small || matches!(piece.skin.of, Of::Oak | Of::Pot));
            if matches!(piece.skin.of, Of::Tile(_)) {
                assert!(piece.normal.y > -1e-3, "{id}: a tile looks down");
            }
        }
    }
}

/// It rains into no house, and the rain ends where the tiles are drawn.
#[test]
fn the_tiles_have_no_holes_and_the_rain_ends_on_them() {
    let plan = plan::load();
    let (mut count, mut off, mut plain) = (0, 0, 0);
    for house in houses(&plan) {
        let id = house.plan.id.as_str();
        let (tiles, roofs) = (tiles(&house.raise()), house.roofs());
        let (_, rise, _) = house.plain();
        for at in house.places(1.3) {
            if id == GAUNT && house.out(at) > -COPING_M - 0.05 {
                continue;
            }
            let drawn = top(tiles.iter().copied(), at);
            let drawn = drawn.unwrap_or_else(|| panic!("{id} is open to the sky at {at}"));
            let rain = roofs.iter().filter_map(|roof| roof.over(at));
            let rain = rain.reduce(f32::max);
            let rain = rain.unwrap_or_else(|| panic!("no rain ends on {id} at {at}"));
            count += 1;
            // The round tiles along a ridge and a hip stand over the others.
            off += usize::from((drawn - rain).abs() > 0.2);
            // Control: the flat lid that the rain ended on before.
            plain += usize::from((drawn - house.eave - rise * 0.5).abs() > 0.2);
        }
    }
    assert!(count > 50_000, "{count}");
    assert!(off * 200 < count, "{off} of {count} places are off");
    assert!(plain * 2 > count, "{plain} of {count}");
}

/// The gable of a front runs into the roof of its house (`scripts/tally`), which is as it was there.
#[test]
fn behind_a_front_the_roof_is_as_it_was() {
    let plan = plan::load();
    let (mut walls, mut other) = (0, 0);
    for house in houses(&plan) {
        let id = house.plan.id.as_str();
        let (plain, ..) = house.plain();
        let (plain, roofs) = (mesh_faces(&plain), house.roofs());
        for (edge, [from, along, out]) in Raised::new(&house.ring).walls.into_iter().enumerate() {
            let next = Vec2::from_array(house.ring[(edge + 1) % house.ring.len()]);
            let long = from.distance(next);
            // From the wall to where the front ends, and what stands on the roof is farther in.
            let mut most = 0.0_f32;
            for i in 1..(long / 0.7) as usize {
                for deep in [0.1, 0.5, 1.0, 1.4] {
                    let at = from + along * (i as f32 * 0.7) - out * deep;
                    let Some(was) = top(plain.iter().copied(), at) else {
                        continue;
                    };
                    let now = roofs.iter().filter_map(|roof| roof.over(at));
                    let now = now.reduce(f32::max).unwrap_or(f32::MIN);
                    // The cap over the ridge is not asked for.
                    let gap = was - now;
                    most = most.max(if gap > 0.0 { gap - 0.14 } else { -gap });
                }
            }
            if fronts::on_street(house.plan, edge) {
                walls += 1;
                assert!(most < 0.01, "{id}, wall {edge}: {most} m off");
            } else {
                other += usize::from(most > 0.3);
            }
        }
    }
    assert!(walls > 150, "{walls}");
    // Control: many of the other walls have a hip, a gable or a dormer there.
    assert!(other > 300, "{other}");
}

/// A street that gets its fronts later than the table was written has them on the roofs that they were
/// made for.
#[test]
fn a_front_that_the_table_does_not_know_keeps_the_plain_gable() {
    let plan = plan::load();
    let house = plan.buildings.iter().find(|house| {
        let edges = 0..house.polygon.len();
        house.polygon.len() == 4
            && edges.filter(|&edge| fronts::on_street(house, edge)).count() == 1
    });
    let house = house.expect("a house with one front");
    let edge = (0..4).find(|&edge| fronts::on_street(house, edge)).unwrap();
    let with = |fronts: Vec<usize>| Known {
        fronts,
        roofs: Vec::new(),
    };
    assert!(fits(&with(vec![edge]), house));
    assert!(fits(&with(vec![0, 1, 2, 3]), house));
    assert!(!fits(&with(Vec::new()), house));
    assert!(!fits(&with(vec![(edge + 1) % 4]), house));
}

/// The same hearths are lit as before, and none of them smokes higher up.
#[test]
fn the_smoke_comes_out_of_the_chimneys() {
    let plan = plan::load();
    for house in houses(&plan) {
        let id = house.plan.id.as_str();
        if GREAT.contains(&id) {
            continue;
        }
        let (_, _, ridge) = house.plain();
        let mut before = Vec::new();
        add_chimneys(
            &mut MeshData::default(),
            house.plan,
            ridge.unwrap(),
            &mut before,
        );
        let raised = house.raise();
        let now = raised.hearths(house.plan);
        let told = |hearths: &[smoke::ChimneyAnchor]| -> Vec<_> {
            let hearths = hearths.iter();
            hearths
                .map(|hearth| (hearth.seed, hearth.early, hearth.cold))
                .collect()
        };
        assert_eq!(told(&now), told(&before), "{id}");
        for (now, before) in now.iter().zip(&before) {
            assert!(now.top.y < before.top.y + 0.001, "{id}");
            assert!(house.out(now.top.xz()) < 0.0, "{id}");
            // It stands on the roof, whose tiles go round it.
            let foot = top(tiles(&raised).into_iter(), now.top.xz());
            let high = now.top.y - foot.expect("a roof under the chimney");
            assert!((1.0..1.8).contains(&high), "{id}: {high} over the tiles");
        }
    }
}

/// A beam that comes up through the tiles is a black line on the roof.
#[test]
fn no_timber_of_the_walls_comes_up_through_the_tiles() {
    let plan = plan::load();
    let mut count = 0;
    for house in houses(&plan) {
        if wall_kind(&house.plan.material) != WallKind::HalfTimber {
            continue;
        }
        count += 1;
        let blind = vec![Vec::new(); house.ring.len()];
        let mut walls = BTreeMap::new();
        let [mut frames, mut timber] = [(); 2].map(|_| MeshData::default());
        match jetty_bands(house.plan, house.base, house.eave) {
            Some(bands) => add_jettied_walls(
                &mut walls,
                &mut frames,
                &mut timber,
                stable_hash(&house.plan.id),
                &bands,
                [1.0; 3],
                house.base,
                &blind,
            ),
            None => add_building_walls(
                &mut walls,
                &mut timber,
                house.plan,
                WallKind::HalfTimber,
                house.base,
                house.eave,
                0.65,
                [1.0; 3],
                &blind,
                &blind,
                &[],
            ),
        }
        let tiles = tiles(&house.raise());
        let high = timber.positions.iter().chain(&frames.positions);
        let high: Vec<Vec3> = high
            .map(|at| Vec3::from_array(*at))
            .filter(|at| at.y > house.eave - 0.6)
            .collect();
        assert!(!high.is_empty());
        for at in high {
            let over = top(tiles.iter().copied(), at.xz()).map(|tiles| at.y - tiles);
            assert!(
                over.is_none_or(|over| over < 0.0),
                "{}: {over:?}",
                house.plan.id
            );
        }
    }
    assert!(count > 400, "{count}");
}

/// New tiles have no moss, and the tiles of a house have the colour that the table gives them.
#[test]
fn a_mended_roof_has_new_tiles_on_an_old_one() {
    let plan = plan::load();
    let (mut mended, mut painted) = (0, 0);
    for house in houses(&plan) {
        let raised = house.raise();
        let kind = roof_kind(house.plan);
        let (mut walls, mut roofs, mut frames) =
            (BTreeMap::new(), BTreeMap::new(), MeshData::default());
        let batches = Batches {
            walls: &mut walls,
            roofs: &mut roofs,
            frames: &mut frames,
        };
        let clean = raised.draw(house.plan, (kind, WallKind::Plaster), [1.0; 3], batches);
        let tiles = roofs.get_mut(&kind).unwrap();
        for colour in &mut tiles.colors {
            colour[3] = 0.8;
        }
        without_moss(tiles, &clean);
        let new = tiles.colors.iter().filter(|colour| colour[3] == NEW);
        assert_eq!(new.count(), clean.iter().map(Range::len).sum::<usize>());
        mended += usize::from(!clean.is_empty());
        let own = known(house.plan).unwrap().roofs[0].tiles[0];
        let Some(own) = own.filter(|_| kind == RoofKind::Terracotta) else {
            continue;
        };
        let look = Look::of(house.plan).roof;
        let first = tiles.colors[0];
        for k in 0..3 {
            assert!(
                (first[k] * look[k] - own[k]).abs() < 1e-3,
                "{}",
                house.plan.id
            );
        }
        painted += 1;
    }
    assert!(
        mended > 300 && painted > 600,
        "{mended} mended, {painted} painted"
    );
}
