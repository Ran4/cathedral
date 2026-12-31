use super::*;
use crate::{
    city::{building_verticals, create_materials},
    controller::WALK_BAND_HI,
    materials::rows_over,
};
use bevy::{
    camera::visibility::VisibilityRange, math::vec2, render::render_resource::BindlessResourceType,
};
use cathedral_sim::NavData;

const NETS: [(&str, &str, &[u8]); 2] = [
    (
        "level",
        include_str!("../../../assets/world/navigation.json"),
        include_bytes!("../../../assets/world/navigation.bin"),
    ),
    (
        "terraces",
        include_str!("../../../assets/world/terraces/navigation.json"),
        include_bytes!("../../../assets/world/terraces/navigation.bin"),
    ),
];

fn batches(works: &mut Works) -> Vec<(&'static str, &MeshData)> {
    let names = [
        "ashlar", "rubble", "wood", "lime", "slates", "iron", "room", "soot",
    ];
    let all = works.batches().into_iter().map(|batch| &batch.mesh);
    names.into_iter().zip(all).collect()
}

fn corners(mesh: &MeshData) -> impl Iterator<Item = [Vec3; 3]> + '_ {
    mesh.indices
        .chunks_exact(3)
        .map(|t| [t[0], t[1], t[2]].map(|i| Vec3::from_array(mesh.positions[i as usize])))
}

/// How far along a ray it meets a triangle, on either side of that.
fn meets(from: Vec3, way: Vec3, [a, b, c]: [Vec3; 3]) -> Option<f32> {
    let (ab, ac) = (b - a, c - a);
    let p = way.cross(ac);
    let det = ab.dot(p);
    if det.abs() < 1e-9 {
        return None;
    }
    let t = from - a;
    let u = t.dot(p) / det;
    let q = t.cross(ab);
    let v = way.dot(q) / det;
    let far = ac.dot(q) / det;
    // A ray along a joint meets one side of it at least.
    (u > -1e-4 && v > -1e-4 && u + v < 1.0001 && far > 1e-4).then_some(far)
}

type Piece = (&'static str, [Vec3; 3]);

/// Every triangle with the name of its batch, but for the soot, which is no thicker than
/// paint.
fn pieces(works: &mut Works) -> Vec<Piece> {
    let all = batches(works).into_iter();
    all.filter(|(name, _)| *name != "soot")
        .flat_map(|(name, mesh)| corners(mesh).map(move |piece| (name, piece)))
        .collect()
}

/// The first thing on the way: the name of its batch and how far it is.
fn first(all: &[Piece], from: Vec3, way: Vec3) -> Option<(&'static str, f32)> {
    let hits = all
        .iter()
        .filter_map(|(name, piece)| Some((*name, meets(from, way, *piece)?)));
    hits.min_by(|a, b| a.1.total_cmp(&b.1))
}

#[test]
fn the_walls_look_out_of_their_houses() {
    let plan = plan::load();
    for house in houses(&plan) {
        assert_eq!(house.polygon.len(), 4);
        assert!(plan::signed_area(&house.polygon) > 0., "{}", house.id);
        let middle = house
            .polygon
            .iter()
            .map(|p| Vec2::from_array(*p))
            .sum::<Vec2>()
            / 4.;
        for (i, wall) in walls(house).iter().enumerate() {
            let [a, b] = [i, (i + 1) % 4].map(|k| Vec2::from_array(house.polygon[k]));
            let long = a.distance(b);
            assert!(wall.at(0., 0., 0.).xz().distance(b) < 1e-3);
            assert!(wall.at(long, 0., 0.).xz().distance(a) < 1e-2);
            assert!((wall.at(long / 2., 0., 1.).xz() - middle).dot(wall.out.xz()) > 4.);
        }
    }
    let [chapel, cell] = houses(&plan);
    let long = |house: &Building, i: usize| {
        Vec2::from_array(house.polygon[i]).distance(Vec2::from_array(house.polygon[i + 1]))
    };
    assert!((long(chapel, 0) - chapel::WIDE).abs() < 0.01);
    assert!((long(chapel, 1) - chapel::LONG).abs() < 0.01);
    assert!((long(cell, 1) - cell::SHED[1]).abs() < 0.01);
    // The steps of the solids begin where those of the plan end, or under that.
    assert!(building_verticals(chapel).1 <= 6.76 && building_verticals(cell).1 > 3.);
}

#[test]
fn every_face_is_sound_and_turned_the_way_it_is_lit() {
    let plan = plan::load();
    let mut works = carved(&plan, -0.699);
    let mut all = 0;
    for (name, mesh) in batches(&mut works) {
        assert!(!mesh.is_empty(), "{name}");
        assert_eq!(mesh.positions.len(), mesh.colors.len());
        for value in mesh.positions.iter().chain(&mesh.normals).flatten() {
            assert!(value.is_finite(), "{name}");
        }
        assert!(mesh.uvs.iter().flatten().all(|v| v.is_finite()), "{name}");
        assert!(
            mesh.colors.iter().flatten().all(|v| (0.0..6.).contains(v)),
            "{name}"
        );
        let mut turned = 0;
        for t in mesh.indices.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| i as usize);
            let at = |i: usize| Vec3::from_array(mesh.positions[i]);
            let face = (at(b) - at(a)).cross(at(c) - at(a));
            let lit = [a, b, c].map(|i| Vec3::from_array(mesh.normals[i]));
            if face.length() > 1e-6 && face.dot(lit[0] + lit[1] + lit[2]) <= 0. {
                turned += 1;
            }
        }
        // The mitres in the points of the smallest arches fold over by a hair.
        assert!(turned * 500 <= mesh.indices.len() / 3, "{name}: {turned}");
        all += mesh.indices.len() / 3;
    }
    println!("ILVANE triangles={all}");
    assert!((30_000..90_000).contains(&all), "{all}");
}

/// Nobody can look into the houses, but through the squint into the lit cell.
#[test]
fn the_squint_is_the_only_opening() {
    let plan = plan::load();
    let all = pieces(&mut carved(&plan, 0.));
    let [chapel, cell] = houses(&plan).map(walls);
    let sides = [
        (&chapel[0], [0.6, 33.4]),
        (&chapel[1], [0.6, 16.]),
        (&chapel[1], [36.4, 50.4]),
        (&chapel[2], [0.6, 33.4]),
        (&chapel[3], [0.6, 50.4]),
        (&cell[0], [0.6, 5.4]),
        (&cell[1], [0.3, 18.7]),
        (&cell[2], [2.6, 7.6]),
    ];
    let mut open = Vec::new();
    for (w, u) in sides {
        let parts = ((u[1] - u[0]) / 0.21) as usize;
        let origin = w.at(0., 0., 0.);
        for i in 0..=parts {
            let x = u[0] + (u[1] - u[0]) * i as f32 / parts as f32;
            // Only what the rays of this column can meet.
            let beside = |(_, piece): &Piece| {
                let along = piece.map(|p| (p - origin).dot(w.along));
                let out = piece.map(|p| (p - origin).dot(w.out));
                out.iter().any(|d| *d > -6.)
                    && along.iter().any(|u| *u > x - 0.1)
                    && along.iter().any(|u| *u < x + 0.1)
            };
            let all: Vec<Piece> = all.iter().filter(|piece| beside(piece)).copied().collect();
            for k in 0..24 {
                let y = 0.1 + 0.171 * k as f32;
                // A little askew, or a ray would run along a joint.
                let from = w.at(x + 0.013, y + 0.007, 2.);
                let way = (w.at(x, y, 0.) - from).normalize();
                match first(&all, from, way) {
                    Some((name, far)) if name != "room" && far < 4.2 => {}
                    hit => open.push((w.out, x, y, hit)),
                }
            }
        }
    }
    let [u, y] = cell::SQUINT;
    let squint = |x: f32, high: f32| {
        (u[0] - 0.05..u[1] + 0.05).contains(&x) && (y[0] - 0.05..y[1] + 0.05).contains(&high)
    };
    let (seen, holes): (Vec<_>, Vec<_>) = open
        .into_iter()
        .partition(|(out, x, y, _)| *out == cell[1].out && squint(*x, *y));
    assert!(
        holes.is_empty(),
        "{} holes: {:?}",
        holes.len(),
        &holes[..holes.len().min(8)]
    );
    assert!(!seen.is_empty(), "the squint is shut");
    for (_, x, y, hit) in seen {
        let (name, _) = hit.expect("the room has walls");
        assert!(["room", "wood"].contains(&name), "{name} at {x} {y}");
    }
}

/// The candle lights the room and not the lane, for no wall stops its light.
#[test]
fn the_candle_does_not_reach_the_lane() {
    let [u, y, d] = cell::CANDLE;
    let room = cell::ROOM;
    assert!((room[0][0]..room[0][1]).contains(&u));
    assert!((room[1][0]..room[1][1]).contains(&y));
    assert!((room[2][0]..room[2][1]).contains(&d));
}

/// Dame Aldith stands in the room, and whoever leans to the squint from the left can see
/// her through the grille.
#[test]
fn the_anchoress_stands_in_her_room() {
    let plan = plan::load();
    let north = walls(houses(&plan)[1])[1];
    let from = vec2(142., -64.4) - north.at(0., 0., 0.).xz();
    let place = vec2(from.dot(north.along.xz()), from.dot(north.out.xz()));
    let [u, _, d] = cell::ROOM;
    assert!(u[0] + 0.4 < place.x && place.x < u[1] - 0.4, "{place}");
    assert!(d[0] + 0.4 < place.y && place.y < d[1] - 0.4, "{place}");
    // The line from her face through the middle of the squint comes out over the lane at
    // the side where people are told to stand.
    let mouth = (cell::SQUINT[0][0] + cell::SQUINT[0][1]) / 2.;
    let out = mouth + (mouth - place.x) / -place.y * 1.;
    assert!((out - mouth).abs() < 0.5, "{out}");
}

/// Whatever stands before the walls stands where nobody walks, in either city.
#[test]
fn nothing_before_the_walls_is_in_the_way() {
    let plan = plan::load();
    let [chapel, cell] = houses(&plan).map(walls);
    let blocked = |ring: &[[f32; 2]; 4], p: Vec2| {
        let turn = plan::signed_area(ring).signum();
        (0..4).all(|i| {
            let [a, b] = [ring[i], ring[(i + 1) % 4]].map(Vec2::from_array);
            (b - a).perp_dot(p - a) * turn >= 0.
        })
    };
    let low = low_solids(&plan);
    assert_eq!(low.len(), lane::LOW_SOLIDS.len() + lane::EAST_SOLIDS.len());
    // The net knows nothing of these, so none of the others may reach down to people.
    for (_, y) in high_solids(&plan).iter().flatten() {
        assert!(y[0] > WALK_BAND_HI + 1., "{y:?}");
    }
    for (city, json, bits) in NETS {
        let nav = NavData::from_parts(json, bits).unwrap();
        let grid = nav.grid();
        let mut cells = 0;
        for row in 0..grid.h {
            for col in 0..grid.w {
                let (x, z) = grid.centre(row, col);
                let p = vec2(x as f32, z as f32);
                if !(100.0..152.).contains(&p.x) || !(-95.0..-33.).contains(&p.y) {
                    continue;
                }
                if !nav.is_walkable(x, z) {
                    continue;
                }
                cells += 1;
                for (ring, y) in &low {
                    assert!(!blocked(ring, p), "{city}: {p} in {ring:?} {y:?}");
                }
            }
        }
        assert!(cells > 5_000, "{city}: {cells}");
        // The counter-example: a post half a metre out would stand in the way.
        let post = solid(&cell[1], [[14., 14.4], [0., 2.], [0.3, 1.2]]).0;
        let caught = (0..grid.h).any(|row| {
            (0..grid.w).any(|col| {
                let (x, z) = grid.centre(row, col);
                nav.is_walkable(x, z) && blocked(&post, vec2(x as f32, z as f32))
            })
        });
        assert!(caught, "{city}: the test sees nothing");
    }
    // And what is drawn there has a solid, or is thinner than a hand.
    let outside = |walls: &[Wall], p: Vec3| {
        let far = walls.iter().map(|w| (p - w.at(0., 0., 0.)).dot(w.out));
        far.fold(f32::MIN, f32::max)
    };
    let mut works = carved(&plan, 0.);
    lane::basket(&mut works, &cell[1], &|_| 0.);
    let mut bare = Vec::new();
    for (name, mesh) in batches(&mut works) {
        for p in mesh.positions.iter().map(|p| Vec3::from_array(*p)) {
            let out = outside(&chapel, p).min(outside(&cell, p));
            if !(0.05..2.5).contains(&p.y) || out < 0.09 {
                continue;
            }
            let within = |(ring, y): &Solid| {
                let middle = ring.iter().map(|c| Vec2::from_array(*c)).sum::<Vec2>() / 4.;
                let wide = ring.map(|c| {
                    let c = Vec2::from_array(c);
                    (c + (c - middle).normalize() * 0.12).to_array()
                });
                y[0] <= p.y && p.y <= y[1] + 0.05 && blocked(&wide, p.xz())
            };
            if !low.iter().any(within) {
                bare.push((name, p, out));
            }
        }
    }
    assert!(
        bare.is_empty(),
        "{}: {:?}",
        bare.len(),
        &bare[..bare.len().min(12)]
    );
}

/// The nodes of the door of the cell and of the cell, before its north wall.
const AT_CELL: [Vec2; 2] = [vec2(146.375, -64.125), vec2(145.875, -64.375)];

/// The middle of what is chalked on a wall from a node. It is aimed along one of the axes.
fn chalked(w: &Wall, node: Vec2) -> Vec3 {
    let axis = if w.out.x.abs() > 0.5 {
        Vec3::X
    } else {
        Vec3::Z
    };
    let from = node.extend(1.46).xzy();
    let far = (w.at(0., 0., 0.) - from).dot(w.out) / axis.dot(w.out);
    from + axis * far
}

/// The places where people chalk lie in the plane of the solid, on plain stone.
#[test]
fn chalk_lies_on_stone() {
    let plan = plan::load();
    let all = pieces(&mut carved(&plan, 0.));
    let [chapel, cell] = houses(&plan).map(walls);
    // Those of the cell, then the chapel and its walled door.
    let nodes = [
        (&cell[1], AT_CELL[0]),
        (&cell[1], AT_CELL[1]),
        (&chapel[1], vec2(139.375, -49.125)),
        (&chapel[2], vec2(121.625, -38.125)),
    ];
    for (w, node) in nodes {
        let middle = chalked(w, node);
        for (du, dy) in [
            (0., 0.),
            (-0.17, -0.17),
            (0.17, -0.17),
            (0.17, 0.17),
            (-0.17, 0.17),
        ] {
            let p = middle + w.along * du + Vec3::Y * dy;
            let (name, away) = first(&all, p + w.out, -w.out).expect("a wall");
            let d = 1. - away;
            assert!(["ashlar", "rubble"].contains(&name), "{name} at {p}");
            assert!((-0.02..0.0065).contains(&d), "{name} lies {d} out at {p}");
        }
    }
}

/// The strokes round the squint are drawn on the plain face of the last wall. They leave room for
/// what the player chalks there, lie close by the opening and grow few farther out.
#[test]
fn the_verses_are_cut_in_bare_stone() {
    // Half of what a group takes of its square, along and up.
    const HALF: Vec2 = vec2(0.036, 0.033);
    let plan = plan::load();
    let all = pieces(&mut carved(&plan, 0.));
    let w = &walls(houses(&plan)[1])[1];
    let bare = |at: Vec2| {
        let (name, away) = first(&all, w.at(at.x, at.y, 1.), -w.out).expect("a wall");
        name == "ashlar" && (1. - away).abs() < 0.002
    };
    let foot = w.at(0., 0., 0.);
    let chalk = AT_CELL.map(|node| {
        let middle = chalked(w, node) - foot;
        vec2(middle.dot(w.along), middle.y)
    });
    let free = |at: Vec2, half: Vec2| {
        let mut marks = chalk.iter().map(|mark| (at - mark).abs());
        marks.all(|off| off.x > 0.17 + half.x || off.y > 0.17 + half.y)
    };
    let [u, y] = cell::SQUINT;
    let away = |at: Vec2| {
        let near = at.clamp(vec2(u[0], y[0]), vec2(u[1], y[1]));
        near.distance(at)
    };
    let (mut close, mut far) = (0, 0);
    for ([x, y], size, ..) in verses::VERSES {
        let (at, half) = (vec2(x, y), HALF * size);
        for side in [vec2(-1., -1.), vec2(1., -1.), vec2(1., 1.), vec2(-1., 1.)] {
            assert!(bare(at + half * side), "{at} is on no bare stone");
        }
        assert!(free(at, half), "{at} lies where people chalk");
        match away(at) {
            ..0.35 => close += 1,
            0.7.. => far += 1,
            _ => {}
        }
    }
    assert!(
        close >= 25 && far <= 6,
        "{close} close by and {far} far out"
    );
    // The shelf is no bare stone, nor are those over the opening, and the chalk has its place.
    assert!(!bare(vec2(10.3, 1.36)) && !bare(vec2(10.3, 1.85)));
    assert!(!free(vec2(9.5, 1.46), HALF));
}

#[test]
fn the_flags_lie_on_the_street_and_leave_the_houses() {
    let plan = plan::load();
    let [chapel, cell] = houses(&plan).map(walls);
    let ground = |at: Vec2| 0.01 * at.x - 0.02 * at.y;
    let lane = lane::build(&cell, &chapel, &ground);
    let mesh = &lane.flags.mesh;
    for p in &mesh.positions {
        let over = p[1] - ground(vec2(p[0], p[2]));
        // Under the walls the floor keeps the height of the street outside.
        assert!((-0.06..0.11).contains(&over), "{over} at {p:?}");
    }
    // Every stone is whole. The pass that draws depth does not see the alpha in a corner, and
    // a stone that only the colour leaves out is a hole down to the sky.
    assert!(mesh.colors.iter().all(|c| c[3] == 1.));
    let small = lane.growth.mesh.indices.len() / 3 + mesh.indices.len() / 3;
    assert!(small < 14_000, "{small}");

    // The basket stands on them.
    let mut works = Works::new();
    lane::basket(&mut works, &cell[1], &ground);
    let over = |p: &[f32; 3]| p[1] - ground(vec2(p[0], p[2]));
    let foot = works.wood.mesh.positions.iter().map(over);
    let foot = foot.fold(f32::MAX, f32::min);
    assert!((0.035..0.075).contains(&foot), "{foot}");
}

/// A mesh that fades is measured from its own zero by the shader, not from where it is
/// seen. The cross, the room and the flags were gone from the lane for that reason: their
/// zero is in the middle of the city.
#[test]
fn whoever_stands_in_the_lane_sees_all_of_it() {
    let plan = plan::load();
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>();
    let world = app.world_mut();
    let assets = world.resource::<AssetServer>().clone();
    let city = create_materials(&assets, &mut Assets::default(), &mut Assets::default());
    spawn(
        &mut world.commands(),
        &mut Assets::default(),
        &assets,
        &mut Assets::default(),
        &city,
        &plan,
        &mut CollisionWorld::default(),
        &|_| 0.,
        &|_| 0.,
    );
    world.flush();
    let eye = Vec3::new(149.26, 1.55, -68.8);
    let mut names = Vec::new();
    let mut all = world.query::<(&Name, &Transform, Option<&VisibilityRange>)>();
    for (name, place, fade) in all.iter(world) {
        let far = place.translation.distance(eye);
        assert!(
            fade.is_none_or(|fade| far < fade.end_margin.start),
            "{name} is gone at {far} m"
        );
        names.push(name.as_str().to_owned());
    }
    for part in ["ironwork", "cell", "flags", "leaves", "verses", "candle"] {
        assert!(names.contains(&format!("Ilvane {part}")), "{part}");
    }
}

/// The weather changes the plain stone, and what is drawn over it follows.
#[test]
fn the_flags_mirror_what_the_weather_says() {
    // All that is drawn so lies in one group, with one number of its own.
    assert_eq!(rows_over::<Shaded>(), [BindlessResourceType::DataBuffer]);

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_asset::<Flags>()
        .init_resource::<WeatherReactiveMaterials>()
        .add_systems(Startup, wet)
        .add_systems(Update, mirror);
    let stone = app
        .world_mut()
        .resource_mut::<Assets<StandardMaterial>>()
        .add(StandardMaterial {
            reflectance: 0.15,
            ..default()
        });
    let batch = app
        .world_mut()
        .spawn((Name::new(FLAGS), MeshMaterial3d(stone.clone())))
        .id();
    let drawn = |app: &App| {
        let own = app.world().get::<MeshMaterial3d<Flags>>(batch).unwrap();
        let all = app.world().resource::<Assets<Flags>>();
        all.get(&own.0).unwrap().clone()
    };
    let mirrored = |app: &App| drawn(app).base.reflectance;
    app.update();
    // The shader reads the number of the day first, and then that of the dark.
    let [day, dark] = LIFTED[0].1;
    let lift = drawn(&app).extension.lift.to_array();
    assert_eq!(lift, [day, dark, 0., 0.]);
    let plain = app.world().get::<MeshMaterial3d<StandardMaterial>>(batch);
    assert!(plain.is_none());
    assert_eq!(mirrored(&app), 0.15);

    let mut all = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
    all.get_mut(&stone).unwrap().reflectance = 0.06;
    app.update();
    assert_eq!(mirrored(&app), 0.06);
}

/// The rain ends on the slates that are drawn, and not on the low roofs that the plan has here.
#[test]
fn the_rain_ends_on_the_slates() {
    let plan = plan::load();
    let all = pieces(&mut carved(&plan, 0.));
    let (mut slates, mut worst) = (0, 0.0_f32);
    for i in 0..90 {
        for k in 0..110 {
            let at = vec2(103.25 + 0.5 * i as f32, -91.75 + 0.5 * k as f32);
            let Some((name, down)) = first(&all, at.extend(30.).xzy(), Vec3::NEG_Y) else {
                continue;
            };
            // The stone on the gables, the flue and the boards over the holes stand higher.
            if name != "slates" {
                continue;
            }
            let there = roof(at.x, at.y, false).unwrap_or_else(|| panic!("no roof at {at}"));
            worst = worst.max((there - (30. - down)).abs());
            slates += 1;
        }
    }
    eprintln!("KAJ_ILVANE slates={slates} worst={worst:.2}");
    assert!(slates > 6_000, "{slates}");
    assert!(worst < 0.3, "{worst}");
    // In the city that climbs each house has its own floor, and the chapel stands higher.
    let [chapel, cell] = houses(&plan).map(walls);
    let ridge = chapel[2].at(17., 0., -10.);
    let shed = cell[1].at(15., 0., -2.);
    let lift = |at: Vec3| [true, false].map(|climbs| roof(at.x, at.z, climbs).unwrap());
    let [ridge, shed] = [ridge, shed].map(lift).map(|[high, low]| high - low);
    assert!((ridge - 20.398).abs() < 0.01 && (shed - 19.699).abs() < 0.01);
    // Before the walls it falls on the ground.
    for at in [cell[1].at(9., 0., 1.6), chapel[2].at(17., 0., 1.5)] {
        assert_eq!(roof(at.x, at.z, false), None);
    }
}
