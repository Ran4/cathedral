//! Chains and closed loops of levels, including ones without a solution.

use crate::city::foundations::levels::*;

fn want(low: i64, high: i64, want: i64) -> Want {
    Want { low, high, want }
}

fn tie(a: usize, b: usize, most: i64) -> Tie {
    Tie { ends: [a, b], most }
}

/// Solve again with every name replaced and both lists in another order.
fn renamed(wants: &[Want], ties: &[Tie], step: usize) -> Vec<Option<i64>> {
    let n = wants.len();
    let name = |i: usize| (i * step + 3) % n;
    let mut other = wants.to_vec();
    for (i, w) in wants.iter().enumerate() {
        other[name(i)] = *w;
    }
    let turned: Vec<_> = ties
        .iter()
        .rev()
        .map(|t| tie(name(t.ends[1]), name(t.ends[0]), t.most))
        .collect();
    let there = by_member(&settle(&other, &turned), n);
    (0..n).map(|i| there[name(i)]).collect()
}

fn by_member(groups: &[Group], n: usize) -> Vec<Option<i64>> {
    let mut all = vec![None; n];
    for g in groups {
        for (k, &i) in g.members.iter().enumerate() {
            all[i] = g.levels.as_ref().ok().map(|l| l[k]);
        }
    }
    all
}

fn obeys(wants: &[Want], ties: &[Tie], levels: &[Option<i64>]) {
    for (w, y) in wants.iter().zip(levels) {
        assert!((w.low..=w.high).contains(&y.unwrap()), "{w:?} {y:?}");
    }
    for t in ties {
        let [a, b] = t.ends.map(|i| levels[i].unwrap());
        assert!((a - b).abs() <= t.most, "{t:?} {a} {b}");
    }
}

#[test]
fn a_chain_and_a_closed_loop_have_one_answer_in_every_order() {
    let wants = [
        want(-500, 500, 0),
        want(-500, 500, 40),
        want(-500, 500, 900),
        want(-500, 260, 300),
        want(100, 500, 100),
        want(-500, 500, -77),
        want(-500, 500, 12),
    ];
    let chain: Vec<_> = (0..6).map(|i| tie(i, i + 1, 100)).collect();
    let mut ring = chain.clone();
    ring.push(tie(6, 0, 30));
    // Two overlapping landings halfway round share one level.
    ring.push(tie(2, 3, 0));
    let mut answers = Vec::new();
    for ties in [&chain, &ring] {
        let groups = settle(&wants, ties);
        assert_eq!(groups.len(), 1);
        let levels = by_member(&groups, 7);
        obeys(&wants, ties, &levels);
        for step in 1..7 {
            assert_eq!(renamed(&wants, ties, step), levels, "{step}");
        }
        answers.push(levels);
    }
    assert_ne!(answers[0], answers[1]);
    assert_eq!(answers[1][2], answers[1][3]);
}

#[test]
fn without_intervals_the_largest_move_is_the_smallest_possible() {
    let free = |y| want(-100_000, 100_000, y);
    // 1000 apart with 200 allowed: both must move, and 400 each is enough.
    let groups = settle(&[free(0), free(1000)], &[tie(0, 1, 200)]);
    assert_eq!(groups[0].levels, Ok(vec![400, 600]));
    // An untied house keeps its own wish, also at an odd or negative level.
    let alone = settle(&[free(-7), free(13)], &[]);
    assert_eq!(by_member(&alone, 2), [Some(-7), Some(13)]);
}

#[test]
fn a_landing_without_a_bound_of_its_own_follows_its_neighbour() {
    let free = want(at_least(f64::NEG_INFINITY), at_most(f64::INFINITY), 5);
    let groups = settle(&[free, want(100, 200, 150)], &[tie(0, 1, 10)]);
    assert_eq!(groups[0].levels, Ok(vec![115, 125]));
    assert_eq!(settle(&[free], &[])[0].levels, Ok(vec![5]));
}

#[test]
fn an_impossible_loop_names_both_ends_and_leaves_other_groups_alone() {
    let wants = [
        want(1000, 2000, 1500),
        want(-9000, 9000, 0),
        want(-2000, 0, 0),
        want(-9000, 9000, 0),
        want(0, 10, 5),
        want(20, 10, 15),
    ];
    // Two ways round from 0 to 2: 600 through 1 and 800 through 3.
    let ties = [
        tie(0, 1, 300),
        tie(1, 2, 300),
        tie(2, 3, 400),
        tie(3, 0, 400),
    ];
    let groups = settle(&wants, &ties);
    assert_eq!(groups.len(), 3);
    assert_eq!(
        groups[0].levels,
        Err(Clash {
            low: 0,
            high: 2,
            short: 400
        })
    );
    assert_eq!(groups[1].levels, Ok(vec![5]));
    assert_eq!(
        groups[2].levels,
        Err(Clash {
            low: 5,
            high: 5,
            short: 10
        })
    );
    // One metre is not the point: exactly 400 more and the loop closes.
    let mut wider = ties;
    wider[0].most += 400;
    let groups = settle(&wants, &wider);
    let clash = groups[0].levels.as_ref().unwrap_err();
    assert_eq!(clash.short, 200, "the other way round is now shortest");
    wider[2].most += 200;
    let levels = by_member(&settle(&wants, &wider), 6);
    obeys(&wants[..4], &wider, &levels[..4]);
}

#[test]
fn a_level_is_the_same_number_in_the_mesh_and_bounds_never_round_outward() {
    for y in [-19.03, -0.1, 0., 0.3, 1.591646681, 18.6, 31.999] {
        assert!((metres(closest(y)) - y).abs() <= 0.5 / 524_288.);
        assert!(metres(at_least(y)) >= y && metres(at_most(y)) <= y);
        for level in [closest(y), at_least(y), at_most(y)] {
            let level = metres(level);
            assert_eq!(f64::from(level as f32), level);
        }
    }
}
