use super::{
    games::{GAMES, LINES, Point},
    *,
};
use crate::city::{self, CUT_FURNITURE, CUT_KERB_WIDTH_M, CutProp, plan};
use cathedral_sim::WorldClock;

// Independently keep the identity at each intersection. The renderer keeps
// the intersection of each man, so swapping two men also fails this replay.
type Board = [Option<usize>; 24];

fn mill(board: &Board, point: Point) -> bool {
    let colour = board[point as usize].unwrap() % 2;
    LINES.iter().any(|line| {
        line.contains(&point)
            && line
                .iter()
                .all(|&p| board[p as usize].is_some_and(|id| id % 2 == colour))
    })
}

#[test]
fn all_three_scores_are_legal_from_the_first_pebble_to_the_last_slide() {
    let mut pictures = Vec::new();
    for (game, score) in GAMES.iter().enumerate() {
        let mut board: Board = [None; 24];
        for (i, turn) in score.iter().enumerate() {
            let to = turn.to;
            assert!(board[to as usize].is_none(), "{game} {i} {turn:?}");
            assert_eq!(turn.from.is_some(), i >= 18);
            let man = if let Some(from) = turn.from {
                assert!(
                    LINES.iter().any(|line| line
                        .windows(2)
                        .any(|pair| { pair == [from, to] || pair == [to, from] })),
                    "{game} {i} {turn:?}"
                );
                board[from as usize].take().unwrap()
            } else {
                i
            };
            assert_eq!(man % 2, i % 2, "wrong side on {game} {i}");
            board[to as usize] = Some(man);
            assert_eq!(mill(&board, to), turn.take.is_some(), "{game} {i} {turn:?}");
            if let Some(p) = turn.take {
                let victim = board[p as usize].unwrap();
                assert_ne!(victim % 2, i % 2);
                if mill(&board, p) {
                    assert!(
                        LINES.iter().flatten().all(|&q| {
                            board[q as usize].is_none_or(|id| id % 2 == i % 2 || mill(&board, q))
                        }),
                        "protected man taken on {game} {i}"
                    );
                }
                board[p as usize] = None;
            }

            if i < 14 || (i + 1) % 3 != 0 {
                continue;
            }
            let stage = (i - 14) / 3;
            let shown = games::position(game, stage);
            assert_eq!(
                shown.iter().flatten().count(),
                board.iter().flatten().count()
            );
            for (id, point) in shown.iter().enumerate() {
                if let Some(p) = point {
                    assert_eq!(board[*p as usize], Some(id));
                }
            }
            let colours = board.map(|man| man.map(|id| id % 2));
            assert!(
                !pictures.contains(&colours),
                "repeated position {game} {stage}"
            );
            pictures.push(colours);
            if stage == 2 {
                let morning = games::position(game, 1);
                assert_eq!(
                    morning.iter().zip(&shown).filter(|(a, b)| a != b).count(),
                    3
                );
            }
            if stage == 4 {
                let count = |side| colours.iter().filter(|&&c| c == Some(side)).count();
                assert!(count(0) + 2 <= count(1), "white must be behind at dusk");
            }
            if stage == 5 {
                // White can still play a legal reply on the abandoned board.
                assert!(LINES.iter().any(|line| line.windows(2).any(|pair| {
                    let ends = [colours[pair[0] as usize], colours[pair[1] as usize]];
                    ends.contains(&None) && ends.contains(&Some(0))
                })));
            }
        }
    }
    assert_eq!(pictures.len(), 18);
}

fn clock(seconds: f64) -> WorldClockState {
    let sim = WorldClock::new(3600.0, Office::Dayspring, 2, 0.05);
    let t = sim.at(seconds);
    WorldClockState {
        present: true,
        day: t.day,
        fraction: t.fraction,
        office: t.office,
        weekday: t.weekday,
        brightness: sim.brightness(seconds),
        seconds_per_day: sim.seconds_per_day(),
        scale: sim.scale(),
    }
}

#[test]
fn six_positions_per_day_and_the_same_last_game_through_midnight_and_watch() {
    for (days, game) in [(-3, 0), (-2, 1), (-1, 2), (0, 0), (1, 1), (2, 2), (3, 0)] {
        for (seconds, stage) in [
            (-300.0, 0),
            (-0.01, 0),
            (0.0, 1),
            (749.99, 1),
            (750.0, 2),
            (1200.0, 3),
            (1650.0, 4),
            (2100.0, 5),
            (2549.99, 5),
            (2550.0, 5),
            (2850.0, 5),
            (3299.99, 5),
        ] {
            let time = clock(3600.0 * days as f64 + seconds);
            assert_eq!(
                Picture::due(Some(&time)),
                Some(Picture { game, stage }),
                "{time:?}"
            );
        }
    }
}

#[test]
fn men_hold_at_fifteen_metres_and_catch_up_only_on_departure_or_a_load() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin))
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<WorldClockState>();
    install(&mut app);
    let player = app
        .world_mut()
        .spawn((PlayerController::default(), Transform::default()))
        .id();
    app.update();
    let mut men = app
        .world_mut()
        .query::<(&Man, &GlobalTransform, &Visibility)>();
    assert_eq!(men.iter(app.world()).count(), 18);
    assert!(
        men.iter(app.world())
            .all(|(_, _, v)| *v == Visibility::Hidden)
    );

    let near = Vec3::new(0.26, 0.88, 0.24);
    let far = Vec3::new(0.0, 0.88, -15.001);
    for (now, offset, game, stage) in [
        (0.0, near, 0, 1), // first sample even at the board
        (750.0, near, 0, 1),
        (750.1, Vec3::new(0.0, 0.88, -14.999), 0, 1),
        (750.2, Vec3::new(-9.0, 0.88, -12.0), 0, 1),
        (750.3, Vec3::new(0.0, 0.88, -15.0), 0, 1),
        (750.4, far, 0, 2),
        (750.5, near, 0, 2),
        (1650.0, near, 0, 2), // missed two bells
        (1650.1, far, 0, 4),
        (1650.2, near, 0, 4),
        (3600.0, near, 0, 4), // held even across the morning reset
        (3600.1, far, 1, 1),
        (3600.2, near, 1, 1),
        (1200.0, near, 0, 3),
    ] {
        if now == 1200.0 {
            app.world_mut().write_message(WorldLoaded);
        }
        app.world_mut()
            .entity_mut(player)
            .insert(Transform::from_translation(centre() + offset));
        app.insert_resource(clock(now)).update();
        let expected = games::position(game, stage);
        for (man, pose, visibility) in men.iter(app.world()) {
            let seen = (*visibility != Visibility::Hidden).then(|| pose.translation());
            assert_eq!(
                seen,
                expected[man.0].map(|p| centre() + p.offset()),
                "at {now}"
            );
        }
    }
}

fn vertices(mesh: &Mesh) -> impl Iterator<Item = Vec3> + '_ {
    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        .unwrap()
        .as_float3()
        .unwrap()
        .iter()
        .copied()
        .map(Vec3::from_array)
}

#[test]
fn the_sixteen_cuts_and_both_kinds_of_man_fit_one_existing_flag() {
    assert!(CUT_FURNITURE.contains(&(CutProp::Bollard, CutBank::East, 22.4)));
    let plan = plan::load();
    let strips = city::cut_margin_strips(&plan);
    let mut seen = [0; 24];
    for [a, b, c] in LINES {
        for p in [a, b, c] {
            seen[p as usize] += 1;
        }
        assert!(a.offset().midpoint(c.offset()).distance(b.offset()) < 1e-6);
    }
    assert_eq!(seen, [2; 24]);
    let cuts = model::scratches();
    let extent = |p: Vec3| p.xz().abs().max_element();
    assert!(vertices(&cuts).all(|p| p.y > 0.0 && (0.06..0.22).contains(&extent(p))));
    for p in LINES.iter().flatten() {
        assert!(vertices(&cuts).any(|v| v.xz().distance(p.offset().xz()) < 1e-5));
    }
    for mesh in [model::pebble(), model::tile()] {
        let radius = vertices(&mesh).map(|p| p.xz().length()).fold(0.0, f32::max);
        assert!((0.020..0.027).contains(&radius));
        assert!(vertices(&mesh).any(|p| p.y > 0.01));
    }
    // Include a 30 mm allowance for even the largest rotated corner piece.
    let [x, y, z] = centre().to_array();
    assert!((z - 22.4).abs() < 0.5);
    assert!(x - 0.24 > CutBank::East.kerb_x() + CUT_KERB_WIDTH_M / 2.0);
    let &strip = strips
        .iter()
        .find(|&&[x0, z0, x1, z1]| x0 < x - 0.24 && x + 0.24 < x1 && z0 < z - 0.24 && z + 0.24 < z1)
        .unwrap();
    let mut slab = city::MeshData::default();
    city::add_margin_slab(&mut slab, strip);
    assert!(slab.positions[..4].iter().all(|p| p[1] == y));
    // At this flag the usable strip of the 1024 px repeat ends before
    // the joint on the right, and clear of the end of the stone at z 23.3.
    let pixel = |m: f32| (m / city::FLOOR_TEXTURE_SPAN_METERS).rem_euclid(1.0) * 1024.0;
    assert!(pixel(x - 0.24) > 282.0 && pixel(x + 0.24) < 374.0);
    assert!(pixel(z - 0.24) > 732.0 && pixel(z + 0.24) < 904.0);
}
