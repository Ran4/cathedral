//! The real fixed step in the whole terraced city, and in the level one as it was.

use super::*;
use crate::ground::City;
use crate::smart_actors::custody::PlayerCustodyState;

/// Numbers that come out the same every time, from 0 up to 1.
struct Dice(u64);

impl Dice {
    fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let x = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((x ^ (x >> 31)) >> 40) as f32 / (1_u64 << 24) as f32
    }
}

/// A city that somebody plays in, one fixed step at a time.
struct Game(App);

impl Game {
    fn start(mut app: App) -> Self {
        app.insert_resource(Time::<Fixed>::from_hz(FIXED_HZ))
            .init_resource::<PlayerCustodyState>()
            .init_resource::<ControllerInput>()
            .add_systems(Startup, spawn_player)
            .add_systems(PostStartup, lay_streets);
        app.update();
        app.add_systems(FixedUpdate, fixed_player_movement);
        Self(app)
    }

    /// The terraced city with the floor of its church and the walls beside the west door.
    fn terraces() -> Self {
        let mut app = crate::city::built_terraces();
        app.insert_resource(Ground::of(City::Terraces));
        app.add_systems(
            Startup,
            |view: Res<View>, mut solids: ResMut<CollisionWorld>| {
                let floor = Vec3::Y * view.church();
                for [lo, hi] in [
                    [Vec3::new(-45.0, -1.0, -105.0), Vec3::new(45.0, 0.0, 80.0)],
                    [Vec3::new(-68.0, -1.0, -39.0), Vec3::new(68.0, 0.0, -7.0)],
                    [Vec3::new(-45.0, 0.0, 79.0), Vec3::new(-5.5, 30.0, 81.0)],
                    [Vec3::new(5.5, 0.0, 79.0), Vec3::new(45.0, 30.0, 81.0)],
                ] {
                    solids.add_box(floor + lo, floor + hi);
                }
            },
        );
        Self::start(app)
    }

    fn body(&mut self) -> (PlayerController, Vec3) {
        let world = self.0.world_mut();
        let mut body = world.query::<(&PlayerController, &PhysicalPosition)>();
        let (controller, physical) = body.single(world).unwrap();
        let controller = PlayerController {
            flying: controller.flying,
            velocity: controller.velocity,
            yaw: controller.yaw,
            pitch: controller.pitch,
            grounded: controller.grounded,
            coyote_remaining: controller.coyote_remaining,
            jump_buffer_remaining: controller.jump_buffer_remaining,
        };
        (controller, physical.current)
    }

    fn at(&mut self) -> Vec3 {
        self.body().1
    }

    /// As a jump on the map does it.
    fn put(&mut self, at: Vec3) {
        let world = self.0.world_mut();
        let mut body = world.query::<(&mut PlayerController, &mut PhysicalPosition)>();
        let (mut controller, mut physical) = body.single_mut(world).unwrap();
        controller.velocity = Vec3::ZERO;
        controller.flying = false;
        (physical.previous, physical.current) = (at, at);
    }

    /// Off the ground, and looking so far up.
    fn take_off(&mut self, pitch: f32) {
        let world = self.0.world_mut();
        let mut body = world.query::<&mut PlayerController>();
        let mut controller = body.single_mut(world).unwrap();
        controller.flying = true;
        controller.pitch = pitch;
    }

    fn step(&mut self, ahead: f32, yaw: f32, running: bool, jump: bool) -> Vec3 {
        let world = self.0.world_mut();
        let mut input = world.resource_mut::<ControllerInput>();
        input.movement = Vec2::new(0.0, ahead);
        input.running = running;
        let mut body = world.query::<&mut PlayerController>();
        let mut controller = body.single_mut(world).unwrap();
        controller.yaw = yaw;
        if jump {
            controller.jump_buffer_remaining = JUMP_BUFFER_SECONDS;
        }
        let mut time = world.resource_mut::<Time<Fixed>>();
        let step = time.timestep();
        time.advance_by(step);
        world.run_schedule(FixedUpdate);
        self.at()
    }

    /// Straight to a place, and what is seen on the way. The way has to be free.
    fn go(&mut self, to: Vec2, running: bool, see: impl FnMut(Vec3, bool)) {
        if !self.gets_to(to, running, 3_000, see) {
            panic!("stopped at {} on the way to {to}", self.at());
        }
    }

    /// The same in no more steps than that. Tells whether the body got there.
    fn gets_to(
        &mut self,
        to: Vec2,
        running: bool,
        most: usize,
        mut see: impl FnMut(Vec3, bool),
    ) -> bool {
        for _ in 0..most {
            let way = to - self.at().xz();
            if way.length() < 0.3 {
                return true;
            }
            let at = self.step(1.0, (-way.x).atan2(-way.y), running, false);
            let grounded = self.body().0.grounded;
            see(at, grounded);
        }
        false
    }

    fn rest(&mut self) -> (Vec3, bool) {
        for _ in 0..180 {
            self.step(0.0, 0.0, false, false);
        }
        (self.at(), self.body().0.grounded)
    }

    fn streets(&self) -> &Streets {
        self.0.world().resource::<Streets>()
    }

    /// How high the feet are over the street or the land.
    fn over(&self, at: Vec3) -> f32 {
        at.y - standing() - self.streets().land.y(at.xz())
    }
}

#[test]
fn the_player_starts_on_the_street_and_walks_through_the_church_door() {
    let mut game = Game::terraces();
    let start = game.at();
    assert_eq!(start.xz(), PLAYER_SPAWN.xz());
    assert!((start.y - PLAYER_SPAWN.y - 30.0).abs() < 0.1, "{start}");
    let (at, stands) = game.rest();
    assert!(stands && game.over(at).abs() < 0.05, "{at}");
    // Without its sill the door is a hole down to the old floor of the level city.
    for running in [false, true] {
        for to in [60.0, 95.0] {
            game.go(Vec2::new(0.0, to), running, |at, _| {
                let feet = at.y - standing();
                assert!((feet - 30.0).abs() < 0.1, "{feet} at {at}");
            });
        }
    }
    assert_eq!(game.streets().refused, [0; 2]);
}

/// Out on the road from Stone Gate, past the end of the streets, and back.
#[test]
fn the_land_goes_on_beyond_the_streets() {
    let mut game = Game::terraces();
    let road = |x: f32| Vec2::new(x, 94.6);
    let from = road(375.0);
    let y = game.streets().land.y(from);
    game.put(Vec3::new(from.x, y + 1.0, from.y));
    game.rest();
    let mut seen = Vec::new();
    for to in [road(400.0), from] {
        game.go(to, true, |at, stands| seen.push((at, stands)));
    }
    let worst = seen
        .iter()
        .map(|&(at, _)| game.over(at).abs())
        .fold(0.0, f32::max);
    let flights = seen.iter().filter(|(_, stands)| !stands).count();
    eprintln!(
        "WALK_LAND steps={} worst={worst:.3} in_the_air={flights}",
        seen.len()
    );
    assert!(worst < 0.12, "{worst}");
    assert!(flights < 20, "{flights} of {}", seen.len());
    assert_eq!(game.streets().refused, [0; 2]);
}

/// Where the two surfaces lie over one another the change is not felt. Beyond the bank
/// the river has a bed.
#[test]
fn the_wharves_and_the_river_bear_the_player() {
    let mut game = Game::terraces();
    assert_eq!(game.streets().floors.len(), 2);
    // Between two sheds.
    let lane = |x: f32| Vec2::new(x, 47.5);
    let y = game.streets().land.y(lane(-383.0));
    game.put(Vec3::new(-383.0, y + 1.0, 47.5));
    game.rest();
    for to in [lane(-400.0), lane(-383.0)] {
        let mut last = game.at().y;
        game.go(to, false, |at, _| {
            assert!((at.y - last).abs() < 0.03, "from {last} at {at}");
            last = at.y;
        });
    }
    game.put(Vec3::new(-460.0, 4.0, 0.0));
    let (at, stands) = game.rest();
    eprintln!("WALK_RIVER bed={:.3}", at.y - standing());
    assert!(stands && at.y < 0.9 && at.y > -3.0, "{at}");
    assert_eq!(game.streets().refused, [0; 2]);
}

/// Up each of the stairs that climb along a wall, leaning on the rail and jumping at it,
/// round the landing, and out on the terrace through the opening in the wall.
#[test]
fn nobody_falls_from_a_stair_along_a_wall() {
    let mut game = Game::terraces();
    let stairs = cathedral_sim::terrain::stairs();
    let mut climbed = 0;
    for (i, landing) in stairs.iter().enumerate() {
        if landing.steps > 0 {
            continue;
        }
        climbed += 1;
        let flight = &stairs[i - 1];
        // The landing reaches into the wall, and the other side is open.
        let [middle, aside] = flight.local(landing.place(landing.length() * 0.5, 0.0));
        let open = -aside.signum();
        let place = |along: f64, out: f64| {
            let [x, z] = flight.place(along, out * open).map(|v| v as f32);
            Vec2::new(x, z)
        };
        let up = (place(1.0, 0.0) - place(0.0, 0.0)).normalize();
        let out = (place(0.0, 1.0) - place(0.0, 0.0)).normalize();
        let foot = place(-0.8, 0.0);
        for jumps in [false, true] {
            let y = game.streets().land.y(foot);
            game.put(Vec3::new(foot.x, y + 1.0, foot.y));
            game.rest();
            // Past the post, which stands on the first treads at the open side.
            game.go(place(0.3, -0.25), false, |_, _| {});
            // First up the flight, then into the corner of the landing and along its end.
            let end = flight.heights[1][0] as f32;
            for (way, steps) in [
                (up + out, 240),
                (out, 80),
                (up + out * 0.2, 80),
                (up - out, 10),
            ] {
                for step in 0..steps {
                    let yaw = (-way.x).atan2(-way.y);
                    let at = game.step(1.0, yaw, false, jumps && step % 60 == 20);
                    let feet = at.y - standing();
                    let plan = at.xz().as_dvec2().to_array();
                    let tread = flight.tread(plan) as f32;
                    assert!(feet > tread - 0.25, "{feet} by {tread} at {at}");
                }
            }
            let (at, stands) = game.rest();
            assert!(
                stands && (at.y - standing() - end).abs() < 0.05,
                "{at} by {end}"
            );
            game.go(place(middle, 0.0), false, |_, _| {});
            game.go(place(middle, aside * open - 2.6), false, |_, _| {});
            let (at, stands) = game.rest();
            assert!(stands && game.over(at).abs() < 0.1, "{at}");
        }
    }
    assert_eq!(climbed, 4);
    assert_eq!(game.streets().refused, [0; 2]);
}

/// Up and down every stair, in lanes over its whole width. A body that is held up at a
/// step is not refused, so the crowd does not tell. It goes from metre to metre, for on
/// the way to a place far off it could slip along the step to where it gets up.
#[test]
fn every_stair_lets_the_player_up_and_down() {
    // What a body needs that is turned to the stair, and what the stones beside a stair
    // take of its treads.
    const SIDE_M: f64 = 0.6;
    const LANE_M: f64 = 0.4;
    // The post at the foot of a stair along a wall.
    const POST_M: f64 = 0.55;
    // Four times what a metre and a half takes.
    const MOST: usize = 90;
    let mut game = Game::terraces();
    let stairs = cathedral_sim::terrain::stairs();
    let (mut flights, mut lanes, mut held) = (0, 0, Vec::new());
    for (i, stair) in stairs.iter().enumerate() {
        if stair.steps == 0 {
            continue;
        }
        flights += 1;
        let mut free = [SIDE_M; 2];
        if let Some(landing) = stairs.get(i + 1).filter(|next| next.steps == 0) {
            // It reaches into the wall, and the post is on the other side.
            let [_, aside] = stair.local(landing.place(landing.length() * 0.5, 0.0));
            free[usize::from(aside < 0.0)] += POST_M;
        }
        let long = stair.length();
        let ends = [0.0, 1.0].map(|share| {
            let [left, right] = stair.reach(share);
            [left + free[0], right - free[1]]
        });
        let wide = ends.map(|[left, right]| right - left);
        let count = (wide[0].min(wide[1]) / LANE_M).ceil().max(0.0) as usize;
        for lane in 0..=count {
            lanes += 1;
            let part = if count == 0 {
                0.5
            } else {
                lane as f64 / count as f64
            };
            let place = |along: f64| {
                let [foot, head] = ends.map(|[left, right]| left + (right - left) * part);
                let side = foot + (head - foot) * along / long;
                let [x, z] = stair.place(along, side).map(|v| v as f32);
                Vec2::new(x, z)
            };
            // From before the first step to the last half tread, which is level with the
            // street above.
            let (from, to) = (-0.4, long + 0.1);
            let legs = long.ceil() as usize;
            let places: Vec<Vec2> = (0..=legs)
                .map(|leg| place(from + (to - from) * leg as f64 / legs as f64))
                .collect();
            let y = game.streets().land.y(places[0]);
            game.put(Vec3::new(places[0].x, y + 1.0, places[0].y));
            for _ in 0..20 {
                game.step(0.0, 0.0, false, false);
            }
            let up = places.iter().skip(1).map(|to| ("up", *to));
            let down = places.iter().rev().skip(1).map(|to| ("down", *to));
            for (way, to) in up.chain(down) {
                if !game.gets_to(to, false, MOST, |_, _| {}) {
                    let at = game.at();
                    held.push(format!(
                        "{way} row {i} from {:?}, lane {lane} of {count}: {at:.2}",
                        stair.foot
                    ));
                    break;
                }
            }
        }
    }
    let refused = game.streets().refused;
    eprintln!(
        "WALK_STAIRS stairs={flights} lanes={lanes} held={} refused={}",
        held.len(),
        refused[1]
    );
    assert!(held.is_empty(), "{held:#?}");
    assert_eq!(flights, 76);
    assert_eq!(refused, [0; 2]);
}

/// A place from the level city lies in the rock, and others in a house or a wall.
#[test]
fn whoever_is_put_where_nobody_can_be_ends_up_on_the_street() {
    let mut game = Game::terraces();
    let houses = [Vec2::new(-247.5, -271.5), Vec2::new(-275.5, -255.0)];
    let level = [
        PLAYER_SPAWN.xz(),
        Vec2::new(-91.7, 122.0),
        Vec2::new(60.0, 200.0),
    ];
    for plan in houses.into_iter().chain(level) {
        for y in [0.91, game.streets().land.y(plan) + 0.91] {
            game.put(Vec3::new(plan.x, y, plan.y));
            let (at, stands) = game.rest();
            let over = game.over(at);
            eprintln!("WALK_PUT {plan} y={y:.2} -> {at} over={over:.3}");
            // On the street, and not on a stall or a wall beside the house.
            assert!(stands && (-0.1..0.3).contains(&over), "{plan} at {y}: {at}");
            // A body that is refused every step hangs there too.
            assert_eq!(game.streets().refused[0], 0, "{plan} at {y}: {at}");
            let solids = game.0.world().resource::<CollisionWorld>();
            assert!(!solids.contains_point(at), "{plan} at {y}: {at}");
        }
    }
}

/// A place up in a house is as good as one on the street, and the flags of the Stone
/// House bear although they are only drawn.
#[test]
fn the_floors_of_the_houses_bear_the_player() {
    let mut game = Game::terraces();
    for (plan, over_street) in [
        // The loft of the pawnshop, and its shop floor behind the counter.
        ([-189.95, 33.2], 3.325),
        ([-193.5, 44.3], 0.175),
        ([44.5, -207.2], 0.0),
        ([41.5, -206.8], 0.0),
    ] {
        let plan = Vec2::from_array(plan);
        // The floor of the pawnshop is level with the street by its door.
        let door = Vec2::new(-198.2, 35.0);
        let street = if plan.x < 0.0 { door } else { plan };
        let street = game.streets().land.y(street);
        let wanted = street + over_street;
        game.put(Vec3::new(plan.x, wanted + 0.95, plan.y));
        let (at, stands) = game.rest();
        let feet = at.y - standing();
        assert!(stands, "in the air at {at}");
        assert!(
            (feet - wanted).abs() < 0.05,
            "{feet}, not {wanted}, at {at}"
        );
        assert!(at.xz().distance(plan) < 0.1, "{at}, not {plan}");
    }
    assert_eq!(game.streets().refused, [0; 2]);
}

/// Whoever hangs in the air keeps the place to the bit, for a picture, even one in the
/// ground. In motion nobody gets into it.
#[test]
fn a_flight_hangs_still_and_stays_over_the_ground() {
    let mut game = Game::terraces();
    for y in [29.0, 30.4, 47.123] {
        let place = Vec3::new(0.0, y, 100.0);
        game.put(place);
        game.take_off(-1.0);
        for _ in 0..10 {
            assert_eq!(game.step(0.0, 0.0, false, false), place);
        }
    }
    let mut lowest = f32::MAX;
    for _ in 0..600 {
        let at = game.step(1.0, 0.0, false, false);
        lowest = lowest.min(game.over(at));
    }
    assert!((-0.05..0.1).contains(&lowest), "{lowest}");
}

/// People who walk, run and jump about from everywhere on the plan. None of them gets
/// where the solver has no answer, and none below the street.
fn a_crowd_walks_about(bodies: usize) {
    let mut game = Game::terraces();
    let nav = crate::city::terrain_trial::navigation();
    let mut dice = Dice(19);
    // On a stair the sim has a slope from the street below to the one above, and the treads
    // can lie a little under it.
    let deepest = -STEP_UP_M - 0.03;
    let (mut steps, mut lowest, mut lost) = (0, (0.0_f32, Vec3::ZERO), Vec::new());
    for _ in 0..bodies {
        let node = (dice.roll() * nav.node_count() as f32) as usize;
        let plan = nav.node_point(node).as_vec3().xz();
        let y = game.streets().land.y(plan);
        game.put(Vec3::new(plan.x, y + 1.2, plan.y));
        let mut yaw = dice.roll() * 2.0 * PI;
        for step in 0..480 {
            if step % 60 == 0 {
                yaw += (dice.roll() - 0.5) * PI;
            }
            let at = game.step(1.0, yaw, step % 240 > 120, dice.roll() < 0.01);
            steps += 1;
            let over = game.over(at);
            if over < lowest.0 {
                lowest = (over, at);
            }
            if over < deepest {
                lost.push(at);
            }
        }
    }
    let [_, refused] = game.streets().refused;
    eprintln!(
        "WALK_CITY bodies={bodies} steps={steps} refused={refused} lowest={:.3} at {:.2} lost={}",
        lowest.0,
        lowest.1,
        lost.len()
    );
    assert!(lost.is_empty(), "{lost:?}");
    assert_eq!(refused, 0);
}

#[test]
fn a_few_people_walk_about_in_the_whole_city() {
    a_crowd_walks_about(100);
}

/// The step of the level city as it was before there was another one, word for word.
fn as_it_was(
    collision_world: &CollisionWorld,
    dynamic_boxes: &[SolidBox],
    current: Vec3,
    delta: Vec3,
    controller: &PlayerController,
) -> MovementResult {
    let mut movement = move_aabb(
        current,
        PLAYER_HALF_SIZE,
        delta,
        &collision_world.boxes,
        dynamic_boxes,
        &collision_world.convex_prisms,
    );
    if !controller.flying
        && controller.grounded
        && (movement.contacts.blocked_x || movement.contacts.blocked_z)
        && let Some(stepped) = step_up(
            current,
            delta,
            &movement,
            &collision_world.boxes,
            dynamic_boxes,
            &collision_world.convex_prisms,
        )
    {
        movement = stepped;
    }
    movement
}

/// In the level city the streets are not there, and every step is what it was, to the
/// bit: on foot, at a run, in the air and in flight, against walls and shut doors.
#[test]
fn the_level_city_walks_as_it_did() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Ground::of(City::Level))
        .insert_resource(crate::city::built_collision_world());
    let mut game = Game::start(app);
    assert!(game.0.world().get_resource::<Streets>().is_none());
    assert_eq!(game.at(), PLAYER_SPAWN);
    let shut = SolidBox {
        min: Vec3::new(-6.0, 0.0, 99.0),
        max: Vec3::new(6.0, 2.5, 99.5),
    };
    game.0.world_mut().spawn((
        DynamicBarrier {
            half_size: (shut.max - shut.min) * 0.5,
            active: true,
        },
        Transform::from_translation((shut.max + shut.min) * 0.5),
    ));
    let nav = crate::city::terrain_trial::navigation();
    let mut dice = Dice(23);
    let (mut blocked, mut air) = (0, 0);
    for body in 0..60 {
        if body > 0 {
            let node = (dice.roll() * nav.node_count() as f32) as usize;
            let plan = nav.node_point(node).as_vec3().xz();
            game.put(Vec3::new(plan.x, 0.91 + dice.roll(), plan.y));
        }
        // Every third one flies, and most of those come down on something.
        let flies = body % 3 == 2;
        if flies {
            game.take_off(dice.roll() - 0.8);
        }
        let mut yaw = if body == 0 {
            PI
        } else {
            dice.roll() * 2.0 * PI
        };
        for step in 0..240 {
            if step % 60 == 59 {
                yaw += (dice.roll() - 0.5) * PI;
            }
            // What the system hands on is what it made of the same body itself.
            let (mut before, current) = game.body();
            before.yaw = yaw;
            let jump = dice.roll() < 0.02;
            if jump {
                before.jump_buffer_remaining = JUMP_BUFFER_SECONDS;
            }
            let running = step > 120;
            let input = ControllerInput {
                movement: Vec2::new(0.0, 1.0),
                running,
                ..default()
            };
            let dt = Duration::from_nanos(8_333_333).as_secs_f32();
            if flies {
                before.grounded = false;
                apply_friction(&mut before.velocity, FLY_FRICTION, dt);
                let wish = flight_wish(input.movement, 0.0, yaw, before.pitch);
                accelerate(
                    &mut before.velocity,
                    wish.normalize_or_zero(),
                    FLY_SPEED * wish.length().min(1.0),
                    FLY_ACCELERATION,
                    dt,
                );
                before.velocity = before.velocity.clamp_length_max(MAX_FLY_SPEED);
            } else {
                update_walking_velocity(&mut before, &input, dt);
            }
            let world = game.0.world().resource::<CollisionWorld>();
            let delta = before.velocity * dt;
            let wanted = as_it_was(world, &[shut], current, delta, &before);
            wanted.contacts.clip_velocity(&mut before.velocity);
            blocked += usize::from(wanted.contacts.blocked_x || wanted.contacts.blocked_z);
            air += usize::from(!wanted.contacts.ground);

            let at = game.step(1.0, yaw, running, jump);
            let after = game.body().0;
            let bits = |v: Vec3| v.to_array().map(f32::to_bits);
            assert_eq!(
                bits(at),
                bits(wanted.position),
                "{at} at step {step} of {body}"
            );
            assert_eq!(bits(after.velocity), bits(before.velocity), "{at}");
            assert_eq!(after.grounded, wanted.contacts.ground && !flies, "{at}");
        }
    }
    eprintln!("WALK_LEVEL blocked={blocked} in_the_air={air}");
    assert!(blocked > 500 && air > 500, "{blocked} {air}");
}

mod slow {
    #[test]
    #[ignore = "slow: the acceptance gate runs it with -- --ignored slow::"]
    fn many_people_walk_about_in_the_whole_city() {
        super::a_crowd_walks_about(1_500);
    }
}
