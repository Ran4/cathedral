use std::time::Duration;

use bevy::time::TimeUpdateStrategy;
use cathedral_sim::evening::closing;

use super::*;
use crate::city::{
    MeshData,
    hungry_ox::{self, PASSAGE, loft, own},
    pack,
};

/// The meshes that have light of the candles, as the game draws them.
fn meshes(climbs: bool) -> Vec<(&'static str, MeshData, ByCandles)> {
    let bytes = if climbs {
        hungry_ox::TERRACES
    } else {
        hungry_ox::LEVEL
    };
    let batches = pack::read(bytes, hungry_ox::MAGIC, "hungry_ox_*.bin").batches;
    let drawn = batches.into_iter().filter_map(|batch| {
        let mut mesh = batch.mesh;
        for colour in &mut mesh.colors {
            *colour = hungry_ox::lit(*colour);
        }
        loft::open_the_stair(&mut mesh);
        let candles = ByCandles::new(batch.name, climbs, &mesh.positions, &mesh.colors)?;
        Some((batch.name, mesh, candles))
    });
    drawn.collect()
}

fn lit(out: impl Fn(Candles) -> bool) -> Lit {
    Lit(Candles::ALL.map(|group| if out(group) { 0.0 } else { 1.0 }))
}

/// What is left of the light on everything that `is` says, by how large it is.
fn left(mesh: &MeshData, candles: &ByCandles, lit: &Lit, is: impl Fn(Vec3) -> bool) -> f32 {
    let (mut before, mut after) = (0.0, 0.0);
    for face in mesh.indices.chunks_exact(3) {
        let at = [0, 1, 2].map(|k| Vec3::from(mesh.positions[face[k] as usize]));
        if !is((at[0] + at[1] + at[2]) / 3.0) {
            continue;
        }
        let large = (at[1] - at[0]).cross(at[2] - at[0]).length();
        for corner in face.iter().map(|corner| *corner as usize) {
            let [r, g, b, _] = mesh.colors[corner];
            before += large * (r + g + b);
            after += large * (r + g + b) * candles.left(corner, lit);
        }
    }
    after / before
}

/// Where something is along the front of the house and into it, for a place in the file.
fn plan(at: Vec3) -> Vec2 {
    own(at.xz() + hungry_ox::CORNER)
}

#[test]
fn every_corner_knows_what_the_candles_give_it() {
    for climbs in [false, true] {
        let all = meshes(climbs);
        let names: Vec<&str> = all.iter().map(|(name, ..)| *name).collect();
        assert_eq!(names, ["oak", "stone", "plaster", "plain", "flame"]);
        for (name, mesh, candles) in &all {
            let (burns, dark) = (lit(|_| false), lit(|_| true));
            // With every one of them lit it is as it is in the file, to the last bit.
            assert_eq!(candles.colours(&burns), mesh.colors, "{name}");
            assert!((0..mesh.colors.len()).all(|k| (0.0..=1.0).contains(&candles.left(k, &dark))));
            let From::Flames(turns) = &candles.from else {
                continue;
            };
            // So many candles of each group, and the five of the passage.
            let of = |group: Option<Candles>| {
                let corners = turns
                    .iter()
                    .filter(|turn| turn.map(|(group, _)| group) == group);
                let flames = turns.len() / 36;
                (corners.count() as f32 / flames as f32).round() as usize
            };
            let counted = [
                Candles::Tables,
                Candles::KitchenRing,
                Candles::LongTable,
                Candles::Dance,
            ];
            assert_eq!(counted.map(|group| of(Some(group))), [20, 5, 6, 0]);
            assert_eq!(of(None), 5);
        }
    }
}

/// Each group takes its own light with it: the ring over the long table that over the table, and none
/// of the passage. When they are all out the hearth still shows the way to the door, and it is
/// plainly darker everywhere else.
#[test]
fn the_room_grows_dark_a_group_at_a_time() {
    for climbs in [false, true] {
        let all = meshes(climbs);
        let of = |lit: &Lit, is: &dyn Fn(Vec3) -> bool| {
            let meshes = all
                .iter()
                .filter(|(name, ..)| ["oak", "stone", "plaster"].contains(name));
            let mut parts: Vec<f32> = Vec::new();
            for (_, mesh, candles) in meshes {
                parts.push(left(mesh, candles, lit, is));
            }
            parts
        };
        let in_the_room = |at: Vec3| hungry_ox::ROOM.contains(plan(at));
        let mut last = vec![1.0; 3];
        for (k, group) in Candles::ALL.into_iter().enumerate() {
            let now = of(&lit(|other| (other as usize) <= k), &in_the_room);
            println!("LIGHT: climbs {climbs}, {group:?} out as well: {now:.2?}");
            if group != Candles::Games {
                assert!(
                    now.iter().zip(&last).all(|(now, last)| *now < last - 0.01),
                    "{group:?}"
                );
            }
            last = now;
        }
        assert!(
            last.iter().all(|left| (0.1..0.7).contains(left)),
            "{last:?}"
        );
        // Deep in the passage nothing of it comes.
        let passage = of(&lit(|_| true), &|at| {
            PASSAGE.contains(plan(at)) && plan(at).y < 12.0
        });
        assert!(passage.iter().all(|left| *left > 0.9), "{passage:?}");
        // By the hearth the most of it is left.
        let hearth = of(&lit(|_| true), &|at| {
            at.distance(vec3(18.67, 0.73, 25.28)) < 1.2
        });
        println!(
            "LIGHT: climbs {climbs}, by the hearth {hearth:.2?}, in the passage {passage:.2?}"
        );
        // What comes from every side goes down with the walls.
        let all_round = lit(|_| true).all_round();
        let walls = last.iter().sum::<f32>() / 3.0;
        assert!(
            (all_round - walls).abs() < 0.05,
            "{all_round} on people and {walls} on the walls"
        );
    }
}

fn app(sees: bool) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .init_resource::<Assets<Mesh>>()
        .init_resource::<PlayerEvening>()
        .init_resource::<Lit>()
        .insert_resource(InSight::of_the_taproom(sees))
        .add_systems(Update, (snuff, dim).chain());
    let (_, mesh, candles) = meshes(false)
        .into_iter()
        .find(|(name, ..)| *name == "flame")
        .unwrap();
    let mesh = app
        .world_mut()
        .resource_mut::<Assets<Mesh>>()
        .add(mesh.into_mesh());
    app.world_mut().spawn((Mesh3d(mesh), candles));
    app.world_mut().spawn((
        Ring(Candles::LongTable, 100.0),
        PointLight {
            intensity: 100.0,
            ..default()
        },
    ));
    app
}

/// How many flames are drawn, and how strong the lamp is that stands for the ring over the long table.
fn burning(app: &mut App) -> (usize, f32) {
    let world = app.world_mut();
    let mesh = world
        .query::<(&Mesh3d, &ByCandles)>()
        .single(world)
        .unwrap()
        .0
        .0
        .clone();
    let lamp = world
        .query::<&PointLight>()
        .single(world)
        .unwrap()
        .intensity;
    let mesh = world.resource::<Assets<Mesh>>().get(&mesh).unwrap();
    let Some(bevy::mesh::VertexAttributeValues::Float32x4(colours)) =
        mesh.attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        panic!("no colours");
    };
    // A flame is black at its edges, where nothing of it is laid on what is behind.
    let bright =
        |colours: &[[f32; 4]]| colours.iter().filter(|colour| colour[0] > 0.0).count() as f32;
    let (_, full, _) = meshes(false)
        .into_iter()
        .find(|(name, ..)| *name == "flame")
        .unwrap();
    (
        (bright(colours) * 36.0 / bright(&full.colors)).round() as usize,
        lamp,
    )
}

fn tell(app: &mut App, out: [bool; 5]) {
    app.world_mut().resource_mut::<PlayerEvening>().view.closing = closing::View { out };
}

#[test]
fn the_flames_go_out_one_after_the_other_and_are_lit_again() {
    let mut app = app(true);
    app.update();
    assert_eq!(burning(&mut app), (36, 100.0));
    tell(&mut app, [true, true, false, false, false]);
    let mut seen = Vec::new();
    for _ in 0..200 {
        app.update();
        seen.push(burning(&mut app).0);
    }
    // All of it in ten seconds, and never more than two at once.
    assert!(
        seen.windows(2)
            .all(|two| two[1] <= two[0] && two[0] - two[1] <= 2),
        "{seen:?}"
    );
    assert_eq!((seen[5], seen[199]), (36, 16));
    assert_eq!(burning(&mut app), (16, 100.0));
    tell(&mut app, [true; 5]);
    for _ in 0..120 {
        app.update();
    }
    assert_eq!(burning(&mut app), (5, 0.0));
    tell(&mut app, [false; 5]);
    for _ in 0..200 {
        app.update();
    }
    assert_eq!(burning(&mut app), (36, 100.0));
}

/// Nobody sees them go out then, and whoever comes in has them as they are.
#[test]
fn where_nobody_looks_in_it_is_done_at_once() {
    let mut app = app(false);
    tell(&mut app, [true; 5]);
    app.update();
    assert_eq!(app.world().resource::<Lit>().0, [0.0; 5]);
    assert_eq!(
        burning(&mut app).0,
        36,
        "nothing is made anew that nobody sees"
    );
    app.insert_resource(InSight::of_the_taproom(true));
    app.update();
    app.update();
    assert_eq!(burning(&mut app), (5, 0.0));
}
