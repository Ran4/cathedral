//! The grid gives the same answers as the whole list, to the bit.

use super::super::*;
use super::*;
use std::f32::consts::TAU;
use std::hint::black_box;
use std::time::Instant;

/// Numbers that come out the same every time.
struct Dice(u64);

impl Dice {
    /// From 0 up to 1.
    fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let x = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((x ^ (x >> 31)) >> 40) as f32 / (1_u64 << 24) as f32
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[(self.roll() as f64 * from.len() as f64) as usize]
    }

    /// As far beside a face as a body touches it, or close to that.
    fn aside(&mut self) -> f32 {
        let body = PLAYER_HALF_SIZE.x + COLLISION_SKIN;
        self.pick(&[0.0, 0.0, body, -body, 1.0, -1.0]) + self.pick(&[0.0, 1e-5, -1e-5, 0.01, -0.01])
    }

    /// A place at a side of a solid, and as often at a side of a cell too.
    fn place(&mut self, world: &CollisionWorld, solids: &[(Vec<Vec2>, f32, f32)]) -> Vec3 {
        let number = self.roll() as f64 * solids.len() as f64;
        let (outline, bottom, top) = &solids[number as usize];
        let [a, b] = [0; 2].map(|_| self.pick(outline));
        let share = self.roll();
        let mut at =
            a.lerp(b, self.pick(&[0.0, 0.5, share])) + Vec2::new(self.aside(), self.aside());
        let grid = self.pick(&[world.boxes.grid.get(), world.convex_prisms.grid.get()]);
        if let Some(grid) = grid {
            for axis in 0..2 {
                if self.roll() < 0.4 {
                    let cells = ((at[axis] - grid.corner[axis]) / grid.cell_m).round();
                    at[axis] = grid.corner[axis] + cells * grid.cell_m + self.aside();
                }
            }
        }
        let body = PLAYER_HALF_SIZE.y + COLLISION_SKIN;
        let inside = bottom + (top - bottom) * self.roll();
        let y = self.pick(&[top + body, top + body, top + 0.7, bottom - body, inside]);
        at.extend(y + self.pick(&[0.0, 1e-5, 0.01, 0.3])).xzy()
    }

    /// From no way at all to one across the town.
    fn way(&mut self) -> Vec3 {
        let turn = self.roll() * TAU;
        let turn = self.pick(&[turn, turn, 0.0, 0.25 * TAU, 0.5 * TAU, 0.75 * TAU]);
        let rise = self.pick(&[0.0, 0.0, 0.1, -0.1, -1.0, -20.0]);
        let long = self.pick(&[0.0, 1e-6, 1e-3, 0.07, 0.1, 0.5, 3.0, 9.0, 40.0, 300.0]);
        Vec3::new(turn.cos(), rise, turn.sin()) * long
    }
}

const TICK: f32 = 1.0 / FIXED_HZ as f32;

/// What `fixed_player_movement` does with a body on the ground.
fn tick(
    at: Vec3,
    delta: Vec3,
    boxes: &(impl Near<SolidBox> + ?Sized),
    prisms: &(impl Near<SolidConvexPrism> + ?Sized),
) -> MovementResult {
    let plain = move_aabb(at, PLAYER_HALF_SIZE, delta, boxes, &[], prisms);
    if plain.contacts.blocked_x || plain.contacts.blocked_z {
        step_up(at, delta, &plain, boxes, &[], prisms).unwrap_or(plain)
    } else {
        plain
    }
}

/// How many answers are others than those of the whole list. Every body first goes a way
/// of any length from a place at some solid, and then runs on for eleven ticks.
fn differences(
    world: &CollisionWorld,
    boxes: &impl Near<SolidBox>,
    prisms: &impl Near<SolidConvexPrism>,
    bodies: usize,
) -> usize {
    let all = (&world.boxes[..], &world.convex_prisms[..]);
    let solids = world.solids();
    let mut dice = Dice(7);
    let mut others = 0;
    for _ in 0..bodies {
        let mut at = dice.place(world, &solids);
        let mut delta = dice.way();
        let [whole, near] = [
            ray_time(at, delta, all.0, all.1),
            ray_time(at, delta, boxes, prisms),
        ];
        others += usize::from(whole.map(f32::to_bits) != near.map(f32::to_bits));

        let turn = Vec2::from_angle(dice.roll() * TAU) * dice.pick(&[WALK_SPEED, RUN_SPEED]);
        let mut fall = 0.0;
        for _ in 0..12 {
            let whole = tick(at, delta, all.0, all.1);
            let near = tick(at, delta, boxes, prisms);
            // This writes every number out in full, and the sign of a zero.
            others += usize::from(format!("{whole:?}") != format!("{near:?}"));
            at = whole.position;
            fall = if whole.contacts.ground { 0.0 } else { fall } - GRAVITY * TICK;
            delta = Vec3::new(turn.x, fall, turn.y) * TICK;
        }
    }
    others
}

/// Microseconds for the median frame of some runs beside the solids, and for the slowest
/// of a hundred: two ticks, and the two rays of what the player looks at. Every other run
/// is on the level street of today, the rest as high up as their solid.
fn frame_times(
    world: &CollisionWorld,
    boxes: &(impl Near<SolidBox> + ?Sized),
    prisms: &(impl Near<SolidConvexPrism> + ?Sized),
) -> [f64; 2] {
    let solids = world.solids();
    let mut dice = Dice(11);
    let mut times = Vec::new();
    for run in 0..40 {
        let mut at = dice.place(world, &solids);
        if run % 2 == 0 {
            at.y = PLAYER_HALF_SIZE.y + 0.01;
        }
        let ahead = Vec2::from_angle(dice.roll() * TAU).extend(0.0).xzy();
        let delta = (ahead * RUN_SPEED - Vec3::Y * GRAVITY * TICK) * TICK;
        for _ in 0..40 {
            let start = Instant::now();
            for _ in 0..2 {
                at = tick(at, delta, boxes, prisms).position;
            }
            for far in [20.0, 4.0] {
                black_box(ray_time(
                    at + Vec3::Y * EYE_OFFSET,
                    ahead * far,
                    boxes,
                    prisms,
                ));
            }
            times.push(start.elapsed().as_secs_f64() * 1e6);
        }
    }
    times.sort_by(f64::total_cmp);
    [times.len() / 2, times.len() * 99 / 100].map(|i| times[i])
}

/// The grid of a town against its whole list, first their answers and then their times.
pub(crate) fn compare_and_time(name: &str, world: &CollisionWorld, bodies: usize) {
    let (boxes, prisms) = (&world.boxes, &world.convex_prisms);
    // The first search makes the grids, and only then is it known where the cells are.
    let start = Instant::now();
    world.nearest_ray_hit(Vec3::ZERO, Vec3::X, 1.0);
    let made = start.elapsed().as_secs_f64() * 1e6;
    assert_eq!(differences(world, boxes, prisms, bodies), 0, "{name}");

    let solids = world.solids();
    let mut dice = Dice(3);
    let mut found = 0;
    for _ in 0..1000 {
        let at = dice.place(world, &solids);
        found += boxes.near(at, Vec3::ZERO, PLAYER_HALF_SIZE).count()
            + prisms.near(at, Vec3::ZERO, PLAYER_HALF_SIZE).count();
        let inside = world.contains_point(at);
        assert_eq!(
            inside,
            world.blocks_walk_band(at.x, at.z, at.y, at.y),
            "{name} {at}"
        );
    }
    let whole = frame_times(world, &boxes[..], &prisms[..]);
    let near = frame_times(world, boxes, prisms);
    eprintln!(
        "COLLISION_GRID {name}: solids={} found={:.1} grid_us={made:.0} \
         frame_us whole={:.1}/{:.1} grid={:.1}/{:.1}",
        world.len(),
        found as f32 / 1000.0,
        whole[0],
        whole[1],
        near[0],
        near[1],
    );
    assert!(
        found / 1000 < 100,
        "{name} finds {found} solids in 1000 places"
    );
}

/// Solids on whole metres, so that many have a side right at the side of a cell, on a
/// floor whose corner is that of the grid. Some are there twice.
fn yard() -> CollisionWorld {
    let mut world = CollisionWorld::default();
    let floor = 6.0 * CELL_M;
    world.add_box(
        Vec3::new(-floor, -1.0, -floor),
        Vec3::new(floor, 0.0, floor),
    );
    let mut dice = Dice(5);
    for _ in 0..300 {
        let [x, z] = [0; 2].map(|_| (dice.roll() * 24.0).floor() * 4.0 - floor);
        let [long, wide] = [0; 2].map(|_| dice.pick(&[0.5, 1.0, 4.0, 8.0]));
        let [low, high] = dice.pick(&[[0.0, 0.2], [0.0, 1.3], [0.0, 6.0], [2.0, 3.0]]);
        if dice.roll() < 0.5 {
            for _ in 0..dice.pick(&[1, 2]) {
                world.add_box(Vec3::new(x, low, z), Vec3::new(x + long, high, z + wide));
            }
        } else {
            let outline = [[x - long, z], [x, z - wide], [x + long, z], [x, z + wide]];
            world.add_convex_prism(&outline, low, high);
        }
    }
    world
}

/// What a search finds when it forgets that a body is wide.
struct Thin<'a, T>(&'a SolidList<T>);

impl<T: Footprint> Near<T> for Thin<'_, T> {
    fn near<'a>(&'a self, from: Vec3, delta: Vec3, _: Vec3) -> impl Iterator<Item = &'a T>
    where
        T: 'a,
    {
        self.0.near(from, delta, Vec3::ZERO)
    }
}

/// What a search finds, the last one first.
struct Backwards<'a, T>(&'a SolidList<T>);

impl<T: Footprint> Near<T> for Backwards<'_, T> {
    fn near<'a>(&'a self, from: Vec3, delta: Vec3, reach: Vec3) -> impl Iterator<Item = &'a T>
    where
        T: 'a,
    {
        let found: Vec<&T> = self.0.near(from, delta, reach).collect();
        found.into_iter().rev()
    }
}

#[test]
fn the_grid_answers_as_the_whole_list() {
    let world = yard();
    let (boxes, prisms) = (&world.boxes, &world.convex_prisms);
    world.nearest_ray_hit(Vec3::ZERO, Vec3::X, 1.0);
    let grid = boxes.grid.get().unwrap();
    assert_eq!((grid.corner, grid.cell_m), (Vec2::splat(-48.0), CELL_M));
    assert_eq!(differences(&world, boxes, prisms, 4000), 0);
    // The same bodies do find it out when solids are missing or in another order.
    assert_ne!(differences(&world, &Thin(boxes), &Thin(prisms), 400), 0);
    assert_ne!(
        differences(&world, &Backwards(boxes), &Backwards(prisms), 400),
        0
    );
}

fn todays_city_answers_as_its_whole_list(bodies: usize) {
    compare_and_time("today", &crate::city::built_collision_world(), bodies);
}

#[test]
fn todays_city_answers_the_same() {
    todays_city_answers_as_its_whole_list(500);
}

#[test]
fn a_way_without_an_end_takes_the_whole_list() {
    let world = yard();
    let all = world.boxes.len();
    let found = |from, delta| world.boxes.near(from, delta, Vec3::ZERO).count();
    assert!(found(Vec3::ZERO, Vec3::X) < all / 10);
    assert_eq!(found(Vec3::ZERO, Vec3::X * 1e6), all);
    assert_eq!(found(Vec3::ZERO, Vec3::X * f32::INFINITY), all);
    assert_eq!(found(Vec3::X * f32::NAN, Vec3::ZERO), all);
    assert_eq!(found(Vec3::ZERO, Vec3::new(1.0, f32::INFINITY, 0.0)), all);
    assert_eq!(
        SolidList::<SolidBox>::default()
            .near(Vec3::ZERO, Vec3::X, Vec3::ONE)
            .count(),
        0
    );
}

#[test]
fn a_changed_list_gets_a_new_grid() {
    let mut world = yard();
    let far = Vec3::new(200.0, 1.0, 0.0);
    assert!(!world.contains_point(far));
    world.add_box(far - Vec3::ONE, far + Vec3::ONE);
    assert!(world.contains_point(far));
    world.boxes.pop();
    assert!(!world.contains_point(far));
    let square = [[199.0, -1.0], [201.0, -1.0], [201.0, 1.0], [199.0, 1.0]];
    world.add_convex_prism(&square, 0.0, 2.0);
    assert!(world.contains_point(far));
}

mod slow {
    #[test]
    #[ignore = "slow: the acceptance gate runs it with -- --ignored slow::"]
    fn todays_city_answers_the_same() {
        super::todays_city_answers_as_its_whole_list(5000);
    }
}
