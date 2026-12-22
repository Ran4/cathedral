//! What a private job can ask for, and the tables it brings. They are mounted
//! read-only by the service runner.
use super::directory;
use crate::city::Stairs;
use bevy::math::Vec3;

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

fn number(s: &str) -> f64 {
    let v: f64 = s.parse().unwrap();
    assert!(v.is_finite());
    v
}
