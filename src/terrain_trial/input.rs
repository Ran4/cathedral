//! Locked steering rows are wishes, the remaining tables are observations.
//! Files are mounted read-only in the private job by the service runner.
use super::*;
use crate::city::Stairs;
use std::collections::BTreeMap;

pub(crate) fn data(name: &str) -> String {
    let parent = directory("CATHEDRAL_TERRAIN_INPUT");
    let path = parent.join(name);
    assert_eq!(path.canonicalize().unwrap(), path);
    let s = std::fs::read_to_string(path).unwrap();
    assert!(s.ends_with('\n') && !s.contains('\r'));
    s
}

/// The street that has trial steps, if the town has any: "yes" for the one up
/// from the Wickmarket and "cut" for the one up from the Cut to the Bell. Its
/// ground is divided only once, so a process has them in every view or in none.
pub(crate) fn steps() -> Option<Stairs> {
    let wanted = std::env::var_os("CATHEDRAL_TERRAIN_STAIR")?;
    Some(match wanted.to_str() {
        Some("yes") => Stairs::WestApproach,
        Some("cut") => Stairs::EastCut,
        _ => panic!("no steps {wanted:?}, leave it out for a town without them"),
    })
}

/// The same for the houses, until they ask for [`steps`] too. They then stand
/// on the ground of the wrong street, so the others are refused.
#[allow(dead_code)]
pub(crate) fn stair() -> bool {
    steps().is_some_and(|which| {
        assert_eq!(which, Stairs::WestApproach, "the houses know no others");
        true
    })
}

/// How far a steeper hill for pictures rises above proposal A, if it is asked
/// for by the height of the church in metres. A process has one hill or none.
pub(crate) fn hill() -> Option<String> {
    let wanted = std::env::var_os("CATHEDRAL_TERRAIN_HILL")?;
    let church = wanted.to_str().unwrap();
    assert!(["25", "30"].contains(&church), "no hill of {church} m");
    Some(data(&format!("kulle-{church}.tsv")))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Lit {
    /// The house walls and their stone feet alone.
    Walls,
    /// The walls and the roofs. The windows, which go dark when they are wound
    /// right, stay as they are, and so do the doors and all that stands about.
    Houses,
    /// The same houses, with walls that go down into the soil. This is all that
    /// the game would get if the proposal is taken, and nothing else.
    Grounded,
    /// Every batch of the city: roofs, doors and windows too.
    All,
}

/// What is wound to face the day, to show what the light would do to it. The
/// game has much of its houses the other way round.
pub(crate) fn lit() -> Option<Lit> {
    let wanted = std::env::var_os("CATHEDRAL_TERRAIN_LIGHT")?;
    Some(match wanted.to_str() {
        Some("walls") => Lit::Walls,
        Some("houses") => Lit::Houses,
        Some("grounded") => Lit::Grounded,
        Some("all") => Lit::All,
        _ => panic!("no light {wanted:?}"),
    })
}

/// Where lanterns hang in the hands of people who are not there, if a picture
/// of the night asks for them. The town is flat, so the heights are the world's.
pub(super) fn lanterns() -> Option<Vec<Vec3>> {
    let wanted = std::env::var_os("CATHEDRAL_TERRAIN_LANTERNS")?;
    assert_eq!(wanted, "yes", "leave it out for a night without lanterns");
    let text = data("lyktor.tsv");
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("x\ty\tz\tmotiv"));
    let grips = lines.map(|line| {
        let r: Vec<_> = line.split('\t').collect();
        assert_eq!(r.len(), 4, "{line}");
        Vec3::new(
            number(r[0]) as f32,
            number(r[1]) as f32,
            number(r[2]) as f32,
        )
    });
    Some(grips.collect())
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Wish {
    pub w: i8,
    pub yaw: f32,
    pub pitch: f32,
}

impl Wish {
    pub fn new(w: i8, yaw: f64, pitch: f64) -> Self {
        assert!(yaw.is_finite() && pitch.abs() <= 90.);
        let yaw = yaw.to_radians() as f32;
        assert!(yaw.is_finite());
        Self {
            w,
            yaw,
            pitch: pitch.to_radians() as f32,
        }
    }
}

pub(super) struct Leg {
    pub n: usize,
    pub end: usize,
    pub first_w: usize,
    pub last_w: usize,
    pub nodes: Vec<usize>,
}

pub(super) struct Route {
    pub start: usize,
    pub name: &'static str,
    pub rows: Vec<Wish>,
    pub ids: BTreeMap<usize, String>,
    pub legs: Vec<Leg>,
}

fn index(s: &str) -> usize {
    s.parse().unwrap()
}
fn number(s: &str) -> f64 {
    let v: f64 = s.parse().unwrap();
    assert!(v.is_finite());
    v
}

pub(super) fn route(nav: &NavData, closed: bool) -> Route {
    let (name, office, port, start, count) = if closed {
        ("stangd", "watch", "closed", 4523, 853)
    } else {
        ("hel", "highwick", "open", 28, 11539)
    };
    let start_text = data("start.tsv");
    let matches: Vec<_> = start_text
        .lines()
        .skip(1)
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|r| r[0] == name)
        .collect();
    assert_eq!(matches.len(), 1);
    let info = &matches[0];
    assert_eq!(
        (
            info[1],
            info[2],
            index(info[3]),
            index(info[8]),
            index(info[9])
        ),
        (office, port, start, 120, count)
    );
    assert_eq!([number(info[4]), number(info[5])], nav.node_xz(start));
    let (mut yaw, mut pitch) = (number(info[6]), number(info[7]));
    let text = data(&format!("{name}.tsv"));
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("tick\tw\tyaw_deg\tpitch_deg"));
    let mut rows = Vec::with_capacity(count);
    for line in lines {
        let r: Vec<_> = line.split('\t').collect();
        assert_eq!(r.len(), 4);
        assert_eq!(index(r[0]), rows.len() + 1);
        let w = match r[1] {
            "1" => 1,
            "0" => 0,
            _ => panic!("only W and release: {line}"),
        };
        let (y, p) = (number(r[2]), number(r[3]));
        assert!(
            (y - yaw).abs() <= 1.2000001 && (p - pitch).abs() <= 1.2000001,
            "{line}"
        );
        rows.push(Wish::new(w, y, p));
        (yaw, pitch) = (y, p);
    }
    assert_eq!(rows.len(), count);
    let mut ids = BTreeMap::new();
    for line in data("bilder.tsv").lines().skip(1) {
        let r: Vec<_> = line.split('\t').collect();
        if r[0] == name {
            let k = index(r[2]);
            assert!((1..=count).contains(&k));
            assert!(ids.insert(k, r[1].to_owned()).is_none());
        }
    }
    assert_eq!(ids.len(), if closed { 3 } else { 33 });
    let mut legs = Vec::new();
    if closed {
        for (i, u) in rows.iter().enumerate() {
            assert_eq!(
                u.w,
                ((181..=235).contains(&(i + 1)) || (641..=673).contains(&(i + 1))) as i8
            );
        }
    } else {
        let mut ordered = vec![start];
        let mut last = 0;
        for line in data("ben.tsv").lines().skip(1) {
            let v: Vec<_> = line.split('\t').collect();
            let from = index(v[2]);
            let to = index(v[3]);
            let n = index(v[0]);
            assert_eq!(n, legs.len() + 1);
            assert_eq!(ordered.last(), Some(&from));
            let nodes = nav.route_nodes(from, to).unwrap().nodes;
            assert_eq!(nodes.len(), index(v[4]) + 1);
            assert_eq!((nodes[0], nodes[nodes.len() - 1]), (from, to));
            ordered.extend_from_slice(&nodes[1..]);
            let (first_w, last_w, end) = (index(v[10]), index(v[11]), index(v[13]));
            assert!(last < first_w && first_w <= last_w && last_w < end);
            assert_eq!(last_w - first_w + 1, index(v[12]));
            for i in last + 1..=end {
                assert_eq!(rows[i - 1].w, (first_w..=last_w).contains(&i) as i8);
            }
            legs.push(Leg {
                n,
                end,
                first_w,
                last_w,
                nodes,
            });
            last = end;
        }
        assert_eq!((legs.len(), last, ordered.len()), (16, count, 125));
        assert_eq!(rows.iter().filter(|v| v.w == 1).count(), 6702);
        let stations = data("snitt.tsv");
        assert_eq!(stations.lines().count(), 126);
        let mut length = 0.;
        for (i, line) in stations.lines().skip(1).enumerate() {
            let v: Vec<_> = line.split('\t').collect();
            assert_eq!((index(v[0]), index(v[1])), (i, ordered[i]));
            assert_eq!(ordered[i], ordered[124 - i]);
            let q = point(nav, ordered[i]);
            assert!(q.distance(DVec2::new(number(v[6]), number(v[7]))) < 0.000001);
            if i > 0 {
                length += q.distance(point(nav, ordered[i - 1]));
            }
            assert!((number(v[5]) - length).abs() < 0.000002);
        }
        assert!((length - 455.350244).abs() < 0.000001);
    }
    Route {
        start,
        name,
        rows,
        ids,
        legs,
    }
}
