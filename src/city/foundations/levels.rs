//! Settle many coupled levels at once, in whole steps of 2^-19 m.
//!
//! Every level has an interval and a wish. A tie bounds the difference between
//! two of them. The ties form chains and closed loops, so no level can be
//! chosen before the others. Shortest paths over the ties give the tightest
//! bound between every pair in a group. The answer is the midpoint of the
//! upper and lower envelopes of the wishes under those bounds. It obeys every
//! interval and every tie, and it has no first house and no visiting order.
//!
//! Whole steps make this exact. A level up to 32 m is also the same number
//! in the f32 mesh, so a shared landing cannot open by one rounding.

use std::collections::BTreeMap;

const STEPS_PER_M: f64 = 524_288.;
/// Stands for no bound at all. Small enough to add a distance to.
const FREE: f64 = (i64::MAX / 8) as f64;

pub(super) fn metres(level: i64) -> f64 {
    level as f64 / STEPS_PER_M
}

pub(super) fn closest(y: f64) -> i64 {
    (y * STEPS_PER_M + 0.5).floor() as i64
}

/// The lowest whole step that is not below y.
pub(super) fn at_least(y: f64) -> i64 {
    (y * STEPS_PER_M).ceil().clamp(-FREE, FREE) as i64
}

/// The highest whole step that is not above y.
pub(super) fn at_most(y: f64) -> i64 {
    (y * STEPS_PER_M).floor().clamp(-FREE, FREE) as i64
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Want {
    pub low: i64,
    pub high: i64,
    pub want: i64,
}

/// The two levels differ by at most this. Zero joins overlapping landings.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Tie {
    pub ends: [usize; 2],
    pub most: i64,
}

/// The two members whose own intervals cannot both be met, and by how much.
/// They may be several ties apart, or one and the same member.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Clash {
    pub low: usize,
    pub high: usize,
    pub short: i64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Group {
    /// Ascending. The levels are listed in the same order.
    pub members: Vec<usize>,
    pub levels: Result<Vec<i64>, Clash>,
}

fn root(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

pub(super) fn settle(wants: &[Want], ties: &[Tie]) -> Vec<Group> {
    let mut parent: Vec<usize> = (0..wants.len()).collect();
    for tie in ties {
        assert!(tie.most >= 0, "a tie is a distance");
        let [a, b] = tie.ends.map(|i| root(&mut parent, i));
        parent[a.max(b)] = a.min(b);
    }
    let mut groups = BTreeMap::<usize, (Vec<usize>, Vec<Tie>)>::new();
    for i in 0..wants.len() {
        groups.entry(root(&mut parent, i)).or_default().0.push(i);
    }
    for tie in ties {
        let key = root(&mut parent, tie.ends[0]);
        groups.entry(key).or_default().1.push(*tie);
    }
    groups
        .into_values()
        .map(|(members, ties)| Group {
            levels: levels(wants, &members, &ties),
            members,
        })
        .collect()
}

fn levels(wants: &[Want], members: &[usize], ties: &[Tie]) -> Result<Vec<i64>, Clash> {
    // Large enough to lose every comparison, small enough to add twice.
    const FAR: i64 = i64::MAX / 4;
    let n = members.len();
    let mut reach = vec![FAR; n * n];
    for i in 0..n {
        reach[i * n + i] = 0;
    }
    for tie in ties {
        let [a, b] = tie
            .ends
            .map(|i| members.binary_search(&i).expect("both ends share a group"));
        for at in [a * n + b, b * n + a] {
            reach[at] = reach[at].min(tie.most);
        }
    }
    for via in 0..n {
        for i in 0..n {
            for j in 0..n {
                let through = reach[i * n + via] + reach[via * n + j];
                reach[i * n + j] = reach[i * n + j].min(through);
            }
        }
    }
    let mut wishes = Vec::with_capacity(n);
    let mut worst: Option<Clash> = None;
    for i in 0..n {
        let near = |j: usize| (wants[members[j]], reach[i * n + j], members[j]);
        // The first member wins an equal bound, so the names are stable too.
        let (mut low, mut high) = ((i64::MIN, 0), (i64::MAX, 0));
        for (want, away, id) in (0..n).map(near) {
            if want.low - away > low.0 {
                low = (want.low - away, id);
            }
            if want.high + away < high.0 {
                high = (want.high + away, id);
            }
        }
        if low.0 > high.0 {
            let clash = Clash {
                low: low.1,
                high: high.1,
                short: low.0 - high.0,
            };
            if worst.is_none_or(|w| clash.short > w.short) {
                worst = Some(clash);
            }
            continue;
        }
        wishes.push(wants[members[i]].want.clamp(low.0, high.0));
    }
    if let Some(clash) = worst {
        return Err(clash);
    }
    Ok((0..n)
        .map(|i| {
            let reach = &reach[i * n..(i + 1) * n];
            let pairs = || wishes.iter().zip(reach);
            let above = pairs().map(|(y, r)| y + r).min().expect("not empty");
            let below = pairs().map(|(y, r)| y - r).max().expect("not empty");
            (above + below).div_euclid(2)
        })
        .collect())
}
