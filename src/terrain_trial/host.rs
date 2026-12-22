//! The private picture host. It starts the whole ordinary game, with its own
//! city, gate, player and camera, from the test binary and in a window that is
//! never mapped. None of it is compiled into the game a player starts, and it
//! refuses to run beside anybody's saves or logs.
//!
//! Time only moves in whole fixed steps that the host has asked for. It stands
//! still while a picture is prepared, taken and written, so a slow machine does
//! not change the pictures.

use super::{
    census,
    input::{self, data},
    output, xyz,
};
use crate::{
    city::terrain_trial::{self as city, View},
    controller::{EYE_OFFSET, PlayerCamera, TeleportPlayer},
    materials::WindowGlassMaterial,
};
use bevy::{
    asset::LoadState,
    camera::Exposure,
    ecs::system::RunSystemOnce,
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        render_resource::PipelineCache,
        view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
    },
    time::TimeUpdateStrategy,
    ui::UiSystems,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};
use cathedral_sim::terrain::Profile;
use std::{
    collections::VecDeque,
    fs::File,
    io::{BufWriter, Read, Write},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

/// Fixed steps per drawn frame: 30 frames for each second of game time.
const STRIDE: usize = 4;
/// Game time before the first picture. The sky probe and the fog's warm-up
/// both belong to the opening seconds.
const OPENING_SECONDS: f32 = 8.;
/// Unchanged frames before a picture, with every pipeline built.
const QUIET: usize = 12;
/// The same when a pipeline never gets built. The table says how many.
const STUCK: usize = 600;
const PATIENCE: Duration = Duration::from_secs(1_200);

static FINISHED: AtomicBool = AtomicBool::new(false);

/// Pipelines the renderer still waits for, counted at the end of its frame.
#[derive(Resource, Clone)]
struct Waiting(Arc<AtomicUsize>);

fn count_pipelines(cache: Option<Res<PipelineCache>>, waiting: Res<Waiting>) {
    let count = cache.map_or(usize::MAX, |cache| cache.waiting_pipelines().count());
    waiting.0.store(count, Ordering::Release);
}

struct Still {
    id: String,
    eye: Vec3,
    yaw: f32,
    pitch: f32,
    hour: Option<f64>,
    /// The camera's own exposure for this picture, where the game's leaves a
    /// shaded wall unreadable. The picture table says which one was used.
    ev100: Option<f32>,
    /// How far this picture sees through the haze. The game's 340 m hide the
    /// far side of the city from any place that shows all of it.
    sight_m: Option<f32>,
    /// How many degrees the picture is high. In the game's own 70 a city seen
    /// from across the river is only a strip.
    lens: Option<f32>,
}

impl Still {
    fn facing(&self) -> Vec3 {
        Quat::from_rotation_y(self.yaw.to_radians())
            * Quat::from_rotation_x(self.pitch.to_radians())
            * Vec3::NEG_Z
    }
}

/// The camera table is input, so a camera can move without a new build. A
/// height is over the ground under the camera (`mark`) or in the world (`fast`).
/// Today's city has no view, and its ground is at zero.
fn stills(town: Option<&View>, closed: bool) -> VecDeque<Still> {
    let text = data("kameror-stad.tsv");
    let mut lines = text.lines();
    let head = lines.next().unwrap();
    // A table may leave out the columns for the camera's own light, haze and lens.
    let own = match head
        .strip_prefix("id\tport\thojd\tx\ty\tz\tyaw_deg\tpitch_deg\ttimme\t")
        .and_then(|rest| rest.strip_suffix("motiv"))
    {
        Some("") => 0,
        Some("ev100\t") => 1,
        Some("ev100\tsikt_m\t") => 2,
        Some("ev100\tsikt_m\tbildvinkel\t") => 3,
        _ => panic!("{head}"),
    };
    let mut stills = VecDeque::new();
    for line in lines {
        let row = line.split('\t').collect::<Vec<_>>();
        assert_eq!(row.len(), 10 + own, "{line}");
        let wanted = match row[1] {
            "open" => !closed,
            "closed" => closed,
            "both" => true,
            other => panic!("{other}: {line}"),
        };
        if !wanted {
            continue;
        }
        let number = |i: usize| {
            let value = row[i].parse::<f64>().unwrap();
            assert!(value.is_finite(), "{line}");
            value
        };
        let floor = match row[2] {
            "mark" => {
                let at = Vec2::new(number(3) as f32, number(5) as f32);
                let under = town.map(|town| f64::from(town.ground(at)));
                eprintln!("M2_CAMERA {} street={under:?}", row[0]);
                under.unwrap_or(0.)
            }
            "fast" => 0.,
            other => panic!("{other}: {line}"),
        };
        stills.push_back(Still {
            id: row[0].to_owned(),
            eye: Vec3::new(
                number(3) as f32,
                (floor + number(4)) as f32,
                number(5) as f32,
            ),
            yaw: number(6) as f32,
            pitch: number(7) as f32,
            hour: (row[8] != "-").then(|| number(8)),
            ev100: (own > 0 && row[9] != "-").then(|| number(9) as f32),
            sight_m: (own > 1 && row[10] != "-").then(|| number(10) as f32),
            lens: (own > 2 && row[11] != "-").then(|| {
                let degrees = number(11) as f32;
                assert!((5. ..=90.).contains(&degrees), "{line}");
                degrees
            }),
        });
    }
    stills
}

struct Photo {
    name: String,
    eye: Vec3,
    facing: Vec3,
    frames: usize,
    same: usize,
    waiting: usize,
    saved: Option<Arc<AtomicBool>>,
}

impl Photo {
    fn new(name: String, eye: Vec3, facing: Vec3) -> Self {
        Self {
            name,
            eye,
            facing,
            frames: 0,
            same: 0,
            waiting: usize::MAX,
            saved: None,
        }
    }

    /// True once the file is written. The observer that sets the flag runs in
    /// the same trigger as the one that saves.
    fn finished(&mut self, world: &mut World, path: &Path, known: &mut usize) -> bool {
        self.frames += 1;
        if let Some(saved) = &self.saved {
            return saved.load(Ordering::Acquire);
        }
        let waiting = world.resource::<Waiting>().0.load(Ordering::Acquire);
        self.same = if waiting == self.waiting {
            self.same + 1
        } else {
            0
        };
        self.waiting = waiting;
        let settled = waiting == 0 || waiting == *known;
        if self.same < if settled { QUIET } else { STUCK } {
            return false;
        }
        *known = waiting;
        let camera = *world
            .query_filtered::<&GlobalTransform, With<PlayerCamera>>()
            .single(world)
            .unwrap();
        let (eye, facing) = (camera.translation(), camera.forward().as_vec3());
        assert!(
            eye.distance(self.eye) < 0.001 && facing.distance(self.facing) < 0.001,
            "{}: camera {eye:?} {facing:?}, wanted {:?} {:?}",
            self.name,
            self.eye,
            self.facing
        );
        let saved = Arc::new(AtomicBool::new(false));
        let flag = saved.clone();
        world
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path.to_owned()))
            .observe(move |_: On<ScreenshotCaptured>| flag.store(true, Ordering::Release));
        self.saved = Some(saved);
        false
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    Opening,
    Stills,
    Done,
}

#[derive(Resource)]
struct Host {
    label: String,
    folder: PathBuf,
    closed: bool,
    stills: VecDeque<Still>,
    stage: Stage,
    photo: Option<Photo>,
    /// The game's own exposure, read before the first picture.
    ev100: Option<f32>,
    /// The haze asked for by the picture on hand.
    sight_m: Option<f32>,
    /// The game's own lens, in radians.
    lens: Option<f32>,
    /// Pipelines already waited out in full, so that one which never gets
    /// built costs the long wait once and not for every picture.
    known: usize,
    pictures: BufWriter<File>,
    began: Instant,
    moved: Instant,
}

impl Host {
    fn next(&mut self, world: &mut World) {
        assert!(
            self.moved.elapsed() < PATIENCE,
            "{:?} has not moved with {} stills left",
            self.stage,
            self.stills.len()
        );
        if let Some(photo) = &mut self.photo {
            let path = self.folder.join(format!("{}.png", photo.name));
            if !photo.finished(world, &path, &mut self.known) {
                pace(world, 0);
                return;
            }
            let photo = self.photo.take().unwrap();
            self.keep(world, &photo, &path);
        }
        let steps = match self.stage {
            Stage::Opening => self.open(world),
            Stage::Stills => self.still(world),
            Stage::Done => 0,
        };
        pace(world, steps);
    }

    fn open(&mut self, world: &mut World) -> usize {
        if world.resource::<Time>().elapsed_secs() >= OPENING_SECONDS && textures(world) {
            eprintln!(
                "M2_HOST {} opened after {:?}",
                self.label,
                self.began.elapsed()
            );
            self.moved = Instant::now();
            self.stage = Stage::Stills;
            return self.still(world);
        }
        if let Some(first) = self.stills.front() {
            pose(world, first);
        }
        STRIDE
    }

    fn still(&mut self, world: &mut World) -> usize {
        if let Some(still) = self.stills.pop_front() {
            world.insert_resource(city::clock_at(self.closed, still.hour));
            pose(world, &still);
            let own = *self.ev100.get_or_insert(exposure(world).ev100);
            exposure(world).ev100 = still.ev100.unwrap_or(own);
            self.sight_m = still.sight_m;
            let own = *self.lens.get_or_insert(lens(world).fov);
            lens(world).fov = still.lens.map_or(own, f32::to_radians);
            self.photo = Some(Photo::new(
                format!("{}-{}", self.label, still.id),
                still.eye,
                still.facing(),
            ));
            return 0;
        }
        world.insert_resource(city::clock_at(self.closed, None));
        if let Some(own) = self.ev100 {
            exposure(world).ev100 = own;
        }
        self.sight_m = None;
        census::write(world, &self.label);
        self.finish(world)
    }

    fn keep(&mut self, world: &mut World, photo: &Photo, path: &Path) {
        // Width and height straight from the PNG on disk.
        let mut head = [0u8; 24];
        File::open(path)
            .and_then(|mut file| file.read_exact(&mut head))
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert_eq!(&head[..8], b"\x89PNG\r\n\x1a\n");
        let size = |i: usize| u32::from_be_bytes(head[i..i + 4].try_into().unwrap());
        let clock = city::clock_of(world);
        let gate = if world.contains_resource::<View>() {
            let gate = city::read_gate(world);
            assert_eq!(gate.blocked, self.closed);
            format!("{}\t{}\t{}", gate.blocked, gate.centre[1], gate.bar_y)
        } else {
            "-\t-\t-".into()
        };
        let ev100 = exposure(world).ev100;
        writeln!(
            self.pictures,
            "{}\t0\t{clock}\t{}\t{}\t{gate}\t{}\t{}\t{}\t{}\t{ev100}",
            photo.name,
            xyz(photo.eye),
            xyz(photo.facing),
            photo.waiting,
            photo.frames,
            size(16),
            size(20)
        )
        .unwrap();
        self.pictures.flush().unwrap();
        self.moved = Instant::now();
        eprintln!(
            "M2_PICTURE {} waiting={} frames={} after {:?}",
            photo.name,
            photo.waiting,
            photo.frames,
            self.began.elapsed()
        );
    }

    /// Everything asked for is on disk before the game is told to stop.
    fn finish(&mut self, world: &mut World) -> usize {
        self.pictures.flush().unwrap();
        self.stage = Stage::Done;
        eprintln!(
            "M2_HOST {} finished after {:?}",
            self.label,
            self.began.elapsed()
        );
        FINISHED.store(true, Ordering::Release);
        world.write_message(AppExit::Success);
        0
    }
}

fn pace(world: &mut World, steps: usize) {
    world.insert_resource(TimeUpdateStrategy::FixedTimesteps(
        u32::try_from(steps).unwrap(),
    ));
}

fn exposure(world: &mut World) -> Mut<'_, Exposure> {
    world
        .query_filtered::<&mut Exposure, With<PlayerCamera>>()
        .single_mut(world)
        .unwrap()
}

fn lens(world: &mut World) -> Mut<'_, PerspectiveProjection> {
    let projection = world
        .query_filtered::<&mut Projection, With<PlayerCamera>>()
        .single_mut(world)
        .unwrap();
    projection.map_unchanged(|projection| match projection {
        Projection::Perspective(lens) => lens,
        _ => panic!("the player's camera has another projection"),
    })
}

/// The weather sets the haze again every frame, so this runs after it.
fn see_far(world: &mut World, metres: f32) {
    world
        .query_filtered::<&mut DistanceFog, With<PlayerCamera>>()
        .single_mut(world)
        .unwrap()
        .falloff = FogFalloff::from_visibility_squared(metres);
}

fn pose(world: &mut World, still: &Still) {
    world.write_message(TeleportPlayer {
        position: still.eye - Vec3::Y * EYE_OFFSET,
        yaw_degrees: still.yaw,
        pitch_degrees: still.pitch,
        fly: true,
    });
}

fn textures(world: &World) -> bool {
    let server = world.resource::<AssetServer>();
    let plain = world.resource::<Assets<StandardMaterial>>().iter();
    let glass = world.resource::<Assets<WindowGlassMaterial>>().iter();
    plain
        .map(|(_, material)| material)
        .chain(glass.map(|(_, material)| &material.base))
        .all(|material| {
            [
                &material.base_color_texture,
                &material.normal_map_texture,
                &material.metallic_roughness_texture,
                &material.emissive_texture,
                &material.occlusion_texture,
            ]
            .into_iter()
            .flatten()
            .all(|image| match server.get_load_state(image.id()) {
                // Pictures made in memory have no load to wait for.
                None | Some(LoadState::Loaded) => true,
                Some(LoadState::Failed(error)) => panic!("{:?}: {error}", image.path()),
                Some(_) => false,
            })
        })
}

/// Never shown, never focused, and never holding anybody's pointer.
fn let_go(window: Single<(&Window, &mut CursorOptions), With<PrimaryWindow>>) {
    let (window, mut cursor) = window.into_inner();
    assert!(!window.visible, "the picture host must stay unmapped");
    cursor.grab_mode = CursorGrabMode::None;
    cursor.visible = true;
}

/// The HUD is left out of the frame. The picture itself is never touched.
fn clear_interface(mut roots: Query<&mut Node, Without<ChildOf>>) {
    for mut root in &mut roots {
        if root.display != Display::None {
            root.display = Display::None;
        }
    }
}

#[test]
#[ignore = "private picture host: one process, by full name, from the hidden service job"]
fn private_street_host() {
    let text = |key: &str| std::env::var(key).unwrap_or_else(|_| panic!("{key} is required"));
    for key in [
        "CATHEDRAL_HEADLESS",
        "CATHEDRAL_FAKE_BACKEND",
        "CATHEDRAL_NO_ACTORS",
        "CATHEDRAL_NO_WEATHER",
    ] {
        text(key);
    }
    for key in [
        "CATHEDRAL_DRIVE",
        "CATHEDRAL_LOAD",
        "CATHEDRAL_HEADLESS_AUDIO",
    ] {
        assert!(std::env::var_os(key).is_none(), "{key} has no place here");
    }
    for folder in ["saves", "logs"] {
        let empty = std::fs::read_dir(folder).map_or(true, |mut files| files.next().is_none());
        assert!(
            empty,
            "{folder} here is somebody's, not a private empty one"
        );
    }
    let wanted = text("CATHEDRAL_TERRAIN_HOST");
    let profile = match wanted.as_str() {
        "N0" => None,
        "N-stad" => Some(Profile::Flat),
        "A-stad" => Some(Profile::A),
        "B-stad" => Some(Profile::B),
        "C-stad" => Some(Profile::City),
        _ => panic!("no city {wanted}"),
    };
    let gate = text("CATHEDRAL_TERRAIN_GATE");
    let closed = match gate.as_str() {
        "open" => false,
        "closed" => true,
        other => panic!("no gate position {other}"),
    };
    // Older jobs still say that nobody walks.
    assert!(
        std::env::var_os("CATHEDRAL_TERRAIN_WALK").is_none_or(|walk| walk == "no"),
        "the measured walk is gone, this host only takes stills"
    );
    let steps = input::steps();
    assert!(
        steps.is_none() || matches!(profile, Some(Profile::A | Profile::B)),
        "the steps belong to a town with a hill"
    );
    let lit = input::lit();
    assert!(
        lit.is_none() || profile.is_some(),
        "today's city keeps its own light"
    );
    assert!(
        lit != Some(input::Lit::Grounded) || profile == Some(Profile::Flat),
        "on a hill the houses have stone of their own below the walls"
    );
    let lanterns = input::lanterns();
    assert!(
        lanterns.is_none() || profile == Some(Profile::Flat),
        "the lanterns hang over the flat town"
    );
    eprintln!("M2_HOST {wanted} steps={steps:?} lit={lit:?}");
    let label = format!("{wanted}-{gate}");
    let folder = super::directory("CATHEDRAL_TERRAIN_TRACE");

    let mut app = crate::game();
    app.world_mut().run_system_once(let_go).unwrap();
    // The terraced city comes out of the game, as a player gets it. The others
    // take the place of the level one.
    assert_eq!(
        app.world().contains_resource::<View>(),
        profile == Some(Profile::City),
        "CATHEDRAL_CITY=terraces belongs to C-stad and to no other"
    );
    match profile {
        None => _ = app.insert_resource(city::clock_at(closed, None)),
        Some(Profile::City) => city::settle(&mut app, closed),
        Some(profile) => View::town(profile, closed).install(&mut app),
    }
    let stills = stills(app.world().get_resource::<View>(), closed);
    if let Some(grips) = lanterns {
        eprintln!("M2_LANTERNS {} carried, one at the Ox", grips.len());
        crate::smart_actors::hang_for_pictures(&mut app, grips);
    }
    let waiting = Waiting(Arc::new(AtomicUsize::new(usize::MAX)));
    app.sub_app_mut(RenderApp)
        .insert_resource(waiting.clone())
        .add_systems(Render, count_pipelines.in_set(RenderSystems::Cleanup));
    let host = Host {
        folder,
        closed,
        stills,
        stage: Stage::Opening,
        photo: None,
        known: 0,
        ev100: None,
        sight_m: None,
        lens: None,
        pictures: output(
            &format!("{label}-bilder"),
            "bild tick timme eye_x eye_y eye_z gaze_x gaze_y gaze_z stangd sparr_y bom_y vantande bildrutor bredd hojd ev100",
        ),
        label,
        began: Instant::now(),
        moved: Instant::now(),
    };
    app.insert_resource(waiting)
        .insert_resource(host)
        .insert_resource(TimeUpdateStrategy::FixedTimesteps(STRIDE as u32))
        .add_systems(PostStartup, let_go)
        .add_systems(PostUpdate, clear_interface.before(UiSystems::Prepare))
        .add_systems(Last, |world: &mut World| {
            world.resource_scope(|world, mut host: Mut<Host>| {
                host.next(world);
                if let Some(metres) = host.sight_m {
                    see_far(world, metres);
                }
            });
        });
    let exit = app.run();
    assert!(exit.is_success(), "{exit:?}");
    assert!(
        FINISHED.load(Ordering::Acquire),
        "the game stopped before the last picture"
    );
}
