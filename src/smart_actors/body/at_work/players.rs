//! Those who play, with their instruments in their hands and every stroke on its note
//! (`features/implemented/spelman.md`, `crate::smart_actors::music`).
//!
//! All is laid out for a chest that stands straight up, and then goes with it: what they play on
//! rests against them.

use super::*;
use crate::smart_actors::music::Score;

/// Where the drum hangs from the pipe, and which way its upper skin looks, as the pipe has it
/// (`hands/models/instruments.rs`).
pub(in crate::smart_actors) const TABOR: Vec3 = Vec3::new(-0.119, 0.428, -0.222);
pub(in crate::smart_actors) const TABOR_LOOKS: Vec3 = Vec3::new(0.830, -0.530, 0.157);
/// From the middle of the drum to what the stick lands on.
const SKIN_M: f32 = 0.063;
/// From the knob of the crank of a hurdy-gurdy to its axle.
pub(in crate::smart_actors) const WHEEL_REACH_M: f32 = 0.055;

/// With soft knees and the feet a little apart, one of them ahead.
pub(super) const STANCE: Way = Way {
    hips: Vec3::new(0.0, -0.022, 0.006),
    tips: 0.0,
    leans: 0.0,
    feet: [Vec3::new(0.095, 0.050, 0.20), Vec3::new(0.105, -0.045, 0.45)],
};

/// The tune, and how far into it they are.
type Played<'a> = Option<(&'a Score, f32)>;

pub(super) fn tools(craft: Craft) -> [Option<&'static str>; 2] {
    match craft {
        Craft::Fiddle => [Some("play_fiddle"), Some("play_bow")],
        Craft::PipeAndTabor => [Some("play_pipe"), Some("play_stick")],
        Craft::Gittern => [Some("play_gittern"), Some("play_quill")],
        Craft::Timbrel => [Some("play_timbrel"), None],
        Craft::HurdyGurdy => [Some("play_wheel"), Some("play_crank")],
        _ => [None; 2],
    }
}

/// With a tune under their hands. Without one they stand as at the beginning of it.
pub(super) fn playing(craft: Craft, played: Played) -> Moment {
    let sway = played.map_or(0.0, |(score, t)| score.sway(t));
    match craft {
        Craft::Fiddle => fiddle(played, sway),
        Craft::PipeAndTabor => pipe(played, sway),
        Craft::Gittern => gittern(played, sway),
        Craft::Timbrel => timbrel(played, sway),
        _ => hurdy_gurdy(played, sway),
    }
}

/// Between two tunes, and while they talk. `t` is no part of any tune.
pub(super) fn lowered(craft: Craft, played: Played, t: f32) -> Moment {
    let sway = 0.35 * (t * 0.55).sin();
    match craft {
        Craft::Fiddle => {
            // By the neck before them, and the bow hangs from the other hand.
            let neck = vec3(-0.15, 0.95, -0.22);
            let hand = vec3(0.235, 0.060, -0.200);
            let down = vec3(0.12, -0.86, -0.46).normalize();
            let fiddle = along(vec3(-0.115, 0.010, -0.235), neck, vec3(0.25, 0.20, -1.0));
            let bow = along(hand + down * 0.600, -down, vec3(0.0, 0.5, -1.0));
            Moment {
                tools: [fiddle, bow],
                ..fiddle_held(sway)
            }
        }
        Craft::PipeAndTabor => {
            let pipe = along(
                vec3(-0.035, 0.400, -0.235),
                vec3(-0.22, -0.72, -0.66),
                vec3(0.0, 0.66, -0.72),
            );
            let hand = vec3(0.215, 0.070, -0.205);
            let down = vec3(-0.20, -0.62, -0.76).normalize();
            let stick = along(hand + down * 0.240, -down, Vec3::NEG_X);
            Moment {
                tools: [pipe, stick],
                head: 0.0,
                ..pipe_held(sway)
            }
        }
        Craft::Gittern => {
            let mut held = gittern(None, sway);
            for tool in &mut held.tools {
                tool.translation += vec3(0.0, -0.030, 0.0);
            }
            Moment { head: 0.0, look: 0.0, ..held }
        }
        Craft::Timbrel => {
            let ring = ring(vec3(-0.135, 0.150, -0.270), vec3(0.62, 0.78, 0.0));
            Moment {
                tools: [ring, NOTHING],
                hands: [RIM, on_the_skin(ring, 0.0)],
                head: 0.0,
                ..timbrel(None, sway)
            }
        }
        // It hangs from its strap, and the hands stay on it. The crank stands where it stopped.
        _ => Moment {
            head: 0.05,
            look: 0.0,
            ..hurdy_gurdy(played, sway)
        },
    }
}

/// From its end here along this way, with its strings towards `side`.
fn along(end: Vec3, way: Vec3, side: Vec3) -> Transform {
    facing(end, -way, side)
}

/// Turns what is laid out for a straight back with the chest, as it turns.
fn with_the_chest(mut held: Moment) -> Moment {
    let chest = Transform::from_translation(held.stands.hips)
        .with_rotation(Quat::from_rotation_y(held.twist) * Quat::from_rotation_x(-held.lean));
    held.tools = held.tools.map(|tool| chest * tool);
    for hand in &mut held.hands {
        if let Hold::Flat { at, up, fingers } = hand {
            *at = chest.transform_point(*at);
            *up = chest.rotation * *up;
            *fingers = chest.rotation * *fingers;
        }
    }
    held
}

/// From one foot to the other and back.
fn swaying(sway: f32, far: f32) -> Way {
    moved(STANCE, [far * sway, -0.006 * (1.0 - sway * sway), 0.0])
}

// ------------------------------------------------------------------ the fiddle

/// Where the bow lies on it, from its end, and over its back.
const BOWED: Vec3 = Vec3::new(0.0, 0.158, 0.0455);

/// How the hands have it, whether it is under the chin or not.
fn fiddle_held(sway: f32) -> Moment {
    Moment {
        tools: [NOTHING; 2],
        hands: [
            Hold::Tool {
                which: 0,
                along: 0.420,
                thumb: -1.0,
            },
            Hold::Tool {
                which: 1,
                along: 0.600,
                thumb: 1.0,
            },
        ],
        elbows: [vec3(0.35, -1.0, -0.10), vec3(0.9, -0.55, 0.35)],
        stands: swaying(sway, 0.016),
        lean: 0.02,
        twist: 0.0,
        head: 0.0,
        look: 0.0,
    }
}

fn fiddle(played: Played, sway: f32) -> Moment {
    let (place, note, rests) = played.map_or((0.5, 69.0, 1.0), |(score, t)| {
        (score.bow(t), score.fingered(t), score.bow_rests(t))
    });
    let end = vec3(-0.070, 0.497, -0.105);
    let way = vec3(-0.64, -0.10, -0.76).normalize();
    let fiddle = along(end, way, vec3(0.26, 1.0, -0.06));
    let face = fiddle.rotation * Vec3::Z;
    // The low strings lie on the side of the thumb, and the hand comes up for them.
    let low = ((70.0 - note) * 0.022).clamp(-0.16, 0.20);
    let hand = (way.cross(face) + face * low).normalize();
    let lifted = 0.012 * rests;
    let on = fiddle.transform_point(BOWED + Vec3::Z * lifted);
    // So far from the strings to the hand.
    let out = 0.285 - 0.215 * place;
    let bow = along(on - hand * (0.600 - out), hand, face - hand * low);
    let mut held = fiddle_held(sway);
    held.tools = [fiddle, bow];
    // Up the neck for the high ones.
    if let Hold::Tool { along, .. } = &mut held.hands[0] {
        *along -= ((note - 72.0) * 0.004).clamp(-0.01, 0.03);
    }
    with_the_chest(Moment {
        lean: 0.05 + 0.012 * sway,
        twist: 0.05 * sway,
        head: 0.13,
        look: 0.34,
        ..held
    })
}

// ------------------------------------------------------------------ the pipe and the drum

fn pipe_held(sway: f32) -> Moment {
    Moment {
        tools: [NOTHING; 2],
        hands: [
            Hold::Tool {
                which: 0,
                along: 0.235,
                thumb: 1.0,
            },
            Hold::Tool {
                which: 1,
                along: 0.240,
                thumb: 1.0,
            },
        ],
        elbows: [vec3(0.9, -0.8, 0.0), vec3(0.8, -0.8, 0.3)],
        stands: swaying(sway, 0.014),
        lean: 0.0,
        twist: 0.0,
        head: 0.0,
        look: 0.0,
    }
}

fn pipe(played: Played, sway: f32) -> Moment {
    let (raised, rests) = played.map_or((0.0, 1.0), |(score, t)| {
        (score.stick(t), score.drum_rests(t))
    });
    let pipe = along(
        vec3(0.010, 0.578, -0.096),
        vec3(-0.10, -0.50, -0.86),
        vec3(0.0, 0.86, -0.50),
    );
    let looks = pipe.rotation * TABOR_LOOKS.normalize();
    let skin = pipe.transform_point(TABOR) + looks * (SKIN_M + 0.012);
    let raised = raised.max(0.25 * rests);
    let knob = skin + vec3(0.012, 0.0, 0.010) + looks * 0.105 * raised + Vec3::Y * 0.030 * raised;
    // Most of it comes from the wrist.
    let hand = skin + vec3(0.222, 0.090, 0.015) + vec3(0.016, 0.034, 0.0) * raised;
    with_the_chest(Moment {
        tools: [pipe, along(knob, hand - knob, looks)],
        lean: 0.01,
        twist: 0.035 * sway,
        ..pipe_held(sway)
    })
}

// ------------------------------------------------------------------ the gittern

/// Where the quill goes over the strings.
const PLUCKED: Vec3 = Vec3::new(0.0, 0.135, 0.0125);

fn gittern(played: Played, sway: f32) -> Moment {
    let ([over, rests], chord) = played.map_or(([1.0, 1.0], 57.0), |(score, t)| {
        (score.quill(t), score.chord(t))
    });
    let way = vec3(-0.900, 0.370, -0.230);
    let gittern = along(vec3(0.195, 0.165, -0.215), way, vec3(0.0, 0.22, -1.0));
    // Over the strings it is off them, and between two strokes it swings out and comes back.
    let off = 0.004 + 0.010 * over.abs() + 0.012 * rests;
    let across = gittern.rotation * Vec3::X;
    let up = if across.y < 0.0 { -across } else { across };
    let tip = gittern.transform_point(PLUCKED + Vec3::Z * off) - up * 0.026 * over;
    let quill = along(tip, vec3(0.62, 0.10, -0.55), vec3(0.0, 1.0, 0.0));
    with_the_chest(Moment {
        tools: [gittern, quill],
        hands: [
            Hold::Tool {
                which: 0,
                along: 0.470 - ((chord - 57.0) * 0.004).clamp(-0.020, 0.030),
                thumb: -1.0,
            },
            Hold::Pen {
                which: 1,
                along: 0.045,
            },
        ],
        elbows: [vec3(0.55, -1.0, 0.0), vec3(1.0, -0.35, 0.25)],
        stands: swaying(sway, 0.018),
        lean: 0.03,
        twist: -0.05 + 0.03 * sway,
        head: 0.16 + 0.03 * sway,
        look: 0.22,
    })
}

// ------------------------------------------------------------------ the timbrel

/// The left hand round the rim of it.
const RIM: Hold = Hold::Tool {
    which: 0,
    along: 0.0,
    thumb: -1.0,
};

/// Held by the lower rim here, with its middle that way from there. The skin looks to the right, where the
/// other hand comes from.
fn ring(rim: Vec3, middle: Vec3) -> Transform {
    let x = middle.normalize();
    let z = vec3(0.85, -0.3, 0.45).reject_from_normalized(x).normalize();
    let turned = Mat3::from_cols(x, z.cross(x), z);
    Transform::from_translation(rim).with_rotation(Quat::from_mat3(&turned))
}

/// The fingertips on the skin, or so far over it.
fn on_the_skin(ring: Transform, over: f32) -> Hold {
    let up = ring.rotation * Vec3::Z;
    Hold::Flat {
        at: ring.transform_point(vec3(0.125, 0.0, 0.024)) + up * over,
        up,
        fingers: vec3(-0.45, 0.35, -0.8),
    }
}

fn timbrel(played: Played, sway: f32) -> Moment {
    let (tap, shake, sings) = played.map_or((0.0, 0.0, 0.0), |(score, t)| {
        (score.tap(t), score.shake(t), score.sings(t))
    });
    let mut ring = ring(vec3(-0.17, 0.235, -0.27), vec3(0.10, 0.60, -0.79));
    let forth = ring.rotation * Vec3::Z;
    ring.translation += forth * 0.016 * shake;
    ring.rotation = Quat::from_axis_angle(ring.rotation * Vec3::Y, 0.16 * shake) * ring.rotation;
    with_the_chest(Moment {
        tools: [ring, NOTHING],
        hands: [RIM, on_the_skin(ring, 0.085 * tap)],
        elbows: [vec3(0.7, -1.0, 0.1), vec3(0.4, -1.0, 0.6)],
        stands: swaying(sway, 0.022),
        lean: 0.01 - 0.02 * sings,
        twist: 0.05 * sway,
        // Whoever sings looks over the heads of those who sit before her.
        head: 0.02 - 0.09 * sings,
        look: 0.10 * sway,
    })
}

// ------------------------------------------------------------------ the hurdy-gurdy

fn hurdy_gurdy(played: Played, sway: f32) -> Moment {
    let (round, note, rests) = played.map_or((0.0, 69.0, 1.0), |(score, t)| {
        (score.crank(t), score.fingered(t), score.bow_rests(t))
    });
    let end = vec3(0.229, 0.095, -0.248);
    let wheel = along(end, vec3(-1.000, 0.305, 0.320), vec3(0.0, 0.66, -0.75));
    // The crank goes on from the end of it, to the right.
    let turned = wheel.rotation * Quat::from_rotation_y(round);
    let axle = wheel.transform_point(vec3(0.0, 0.002, -0.036));
    let crank = Transform::from_translation(axle - turned * vec3(WHEEL_REACH_M, 0.125, 0.0))
        .with_rotation(turned);
    // The fingers come from below. For a higher note they press a key further to the right.
    let key = (0.335 - (note - 62.0) * 0.0062).clamp(0.225, 0.370);
    let keys = vec3(0.049, key, 0.030);
    with_the_chest(Moment {
        tools: [wheel, crank],
        hands: [
            Hold::Flat {
                at: wheel.transform_point(keys + Vec3::X * 0.012 * rests),
                up: wheel.rotation * vec3(0.914, 0.000, 0.406),
                fingers: wheel.rotation * vec3(0.099, -0.970, -0.223),
            },
            Hold::Tool {
                which: 1,
                along: 0.030,
                thumb: -1.0,
            },
        ],
        elbows: [vec3(0.653, -0.538, -0.779), vec3(0.8, -0.9, 0.5)],
        stands: swaying(sway, 0.012),
        lean: 0.03,
        twist: 0.025 * sway,
        head: 0.20 + 0.04 * sway,
        look: 0.10,
    })
}
