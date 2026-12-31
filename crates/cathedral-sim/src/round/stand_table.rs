//! Where the lines at the stalls run. The street node of a stall is often the board itself, so
//! whoever came to buy stood in whoever was before them. Now each line leads away from the board
//! round what stands there, beside the streets and the tracks of the wagons
//! (`features/implemented/ingen_star_i_nagon.md`). Averil's straight one is in `bread_line.rs`.
use super::*;
use std::sync::LazyLock;

/// From one buyer to the next.
pub(super) const APART_M: f64 = 0.7;

type Bend = (f64, f64);

/// The stall, where its keeper stands, and the line from the place before the board to its end.
/// The two pots have their keepers at the fire, on the street node itself.
#[rustfmt::skip]
const LINES: [(&str, Option<Bend>, &[Bend]); 12] = [
    ("The Wickmarket provisions stall", Some((-20.875, 247.625)),
        &[(-20.875, 246.125), (-21.5, 245.0), (-21.5, 244.0), (-20.0, 242.6), (-20.0, 235.6), (-20.6, 234.9), (-23.0, 234.9), (-23.6, 235.6), (-23.6, 245.0)]),
    ("The Wickmarket chandlery stall", Some((-16.5, 255.625)),
        &[(-16.5, 254.125), (-9.0, 254.125)]),
    ("The Wickmarket wares stall", Some((-23.875, 252.125)),
        &[(-23.875, 253.625), (-21.6, 256.0), (-21.0, 262.0)]),
    ("The Coswald's Yard stall", Some((224.375, 109.0)),
        &[(223.625, 107.875), (223.625, 97.0)]),
    ("The Tallage stall", Some((-214.625, 63.625)),
        &[(-215.125, 64.3), (-215.9, 65.6), (-215.9, 72.6)]),
    ("The Maren's Green herring stall", Some((-210.625, -254.125)),
        &[(-209.125, -254.125), (-208.2, -252.125), (-205.0, -252.125), (-201.0, -254.125)]),
    ("The Maren's Green eel stall", Some((-217.625, -257.0)),
        &[(-216.2, -256.75), (-216.4, -255.5), (-216.4, -249.0)]),
    ("The Maren's Green wares stall", Some((-221.375, -252.375)),
        &[(-221.375, -250.875), (-222.6, -251.3), (-222.6, -257.05)]),
    ("The Maren's Green simples bench", Some((-217.375, -246.375)),
        &[(-217.375, -244.875), (-217.375, -237.5)]),
    ("The Gradine badge stall", Some((3.375, 133.625)),
        &[(2.375, 132.9), (2.375, 126.0)]),
    ("The Bell and Ladle pot", None,
        &[(31.35, -179.4), (31.0, -181.0), (31.6, -186.2), (31.3, -187.0), (30.6, -187.0), (30.2, -186.4), (29.7, -181.0)]),
    ("The Hungry Ox pot", None,
        &[(-231.9, -324.1), (-232.4, -323.4), (-233.2, -322.95), (-239.4, -323.15)]),
];

/// One line at a stall.
#[derive(Debug, PartialEq)]
pub(super) struct Line {
    /// Behind the board.
    pub keeper: Option<Vec3>,
    /// The front first, each [`APART_M`] behind the one before.
    pub places: Vec<Vec3>,
}

fn point((x, z): Bend) -> Vec3 {
    Vec3::new(x, WALK_Y, z)
}

/// The places along the bends, as far from each other as the crow flies.
fn places(bends: &[Bend]) -> Vec<Vec3> {
    const PACE_M: f64 = 0.01;
    let mut places = vec![point(bends[0])];
    let mut last = places[0];
    for pair in bends.windows(2) {
        let [from, to] = [point(pair[0]), point(pair[1])];
        let paces = (from.distance(to) / PACE_M) as usize;
        for pace in 0..=paces {
            let at = from + (to - from) * (pace as f64 / paces as f64);
            if at.distance(last) >= APART_M {
                last = at;
                places.push(at);
            }
        }
    }
    places
}

static LAID: LazyLock<BTreeMap<&str, Line>> = LazyLock::new(|| {
    let laid = LINES.iter().map(|(stall, keeper, bends)| {
        let keeper = keeper.map(point);
        let places = places(bends);
        (*stall, Line { keeper, places })
    });
    laid.collect()
});

/// The line at a stall.
pub(super) fn line(stall: &str) -> Option<&'static Line> {
    LAID.get(stall)
}
