use super::*;
use Travel::{IntoCity, OutOfCity};

#[test]
fn old_nodes_are_in_the_barrier_but_candidate_holds_and_retreats_are_not() {
    for (gate, node, inside, outside, in_last, out_last, foot_last) in [
        (
            Gate::River,
            28,
            -343.375,
            -357.375,
            -339.891161,
            -361.12,
            -349.609296,
        ),
        (
            Gate::Stone,
            20,
            336.625,
            350.625,
            333.898683,
            354.12,
            343.137696,
        ),
    ] {
        let [x, z] = nav().node_xz(node);
        let sign = if gate == Gate::River { 1. } else { -1. };
        assert_eq!(x, gate.center()[0] + 0.125);
        assert_eq!((inside - x).abs(), 10.);
        assert_eq!((outside - x).abs(), 4.);
        assert!(nav().is_walkable(x, z));
        let p = prepare(gate, Model::Flat);
        for model in PROFILES {
            let (out, street) = approach(gate, model);
            let g = out.gates[0];
            let b = g.barrier.unwrap();
            assert!((x - b.x as f64).abs() < b.half_size()[0] as f64);
            for (travel, hold, last, dir) in [
                (IntoCity, outside, in_last, sign),
                (OutOfCity, inside, out_last, -sign),
            ] {
                for body in [foot(z), load(z)] {
                    let closed = g.crossing(body, travel, SHUT).unwrap();
                    assert!(closed.barrier_active && !closed.fits_pose());
                    assert!(closed.leaf_m < 0.);
                    assert!(!closed.before_swing(x) && !closed.tail_clear(x));
                    let open = g.crossing(body, travel, OPEN).unwrap();
                    assert!(open.fits_pose() && !open.barrier_active);
                    assert_eq!(closed.sweep_x, open.sweep_x);
                    assert_eq!(closed.leader_x, open.leader_x);
                    let [first, release] = open.leader_x;
                    if body.rear > 7. {
                        close(release, last);
                        // The leader is across. The last part of the wagon is not.
                        assert!(!open.tail_clear(release - dir * 5.55));
                    } else if travel == IntoCity {
                        close(first, gate.center()[0] - dir * 0.872);
                        close(release, foot_last);
                    }
                    assert!(!open.before_swing(first));
                    assert!(open.before_swing(first - dir * 0.01));
                    assert!(!open.tail_clear(release));
                    let done = release + dir * 0.01;
                    assert!(open.tail_clear(done));
                    let retreat = hold - dir;
                    assert!(closed.before_swing(hold) && closed.before_swing(retreat));
                    let stop = closed.footprint(retreat, hold).unwrap();
                    let passage = open.footprint(hold, done).unwrap();
                    for area in [stop, passage] {
                        assert!(g.floor(&street, area).unwrap().triangles > 0);
                        for tower in &p.masonry {
                            assert!(tower.margin(area).unwrap() > 0.);
                        }
                    }
                    if travel == IntoCity {
                        let rear = hold - dir * body.rear;
                        if body.rear > 7. {
                            assert!(!nav().is_walkable(rear, z));
                        }
                    }
                }
            }
        }
    }
    assert!(nav().is_walkable(-355.49, -94.625));
    assert!(!nav().is_walkable(-355.51, -94.625));
    assert!(nav().is_walkable(353.24, 94.625));
    assert!(!nav().is_walkable(353.26, 94.625));
}

#[test]
fn complete_swing_has_an_interior_extreme_and_separate_headroom() {
    for (gate, z, head, side) in [
        (Gate::River, -94.625, 7.58, 7.233),
        (Gate::Stone, 94.625, 8.5, 0.233),
    ] {
        let g = gate_at(gate);
        let b = g.barrier.unwrap();
        let cart = load(z);
        let open = g.crossing(cart, IntoCity, OPEN).unwrap();
        close(open.overhead_m, head - cart.height);
        close(open.side_m, side);
        let closed = g.crossing(cart, IntoCity, SHUT).unwrap();
        let cycle = g.sweep(cart, IntoCity, SHUT, OPEN).unwrap();
        let back = g.sweep(cart, OutOfCity, OPEN, SHUT).unwrap();
        assert!(cycle.leaf_m < closed.leaf_m);
        assert_eq!(cycle.leaf_m, back.leaf_m);
        assert_eq!(cycle.sweep_x, back.sweep_x);
        assert!(!cycle.fits_pose());
        let near = ((b.z[1] - b.z[0]) as f64) / 2. - 0.125 - cart.half_width;
        close(cycle.leaf_m, near - (b.leaf_length() - 0.0125).hypot(0.23));
        for step in 0..=100 {
            let f = step as f64 / 100.;
            let current = g
                .crossing(
                    cart,
                    IntoCity,
                    Drive {
                        openness: f,
                        bar_lift: f,
                        active: false,
                    },
                )
                .unwrap();
            assert!(current.leaf_m >= cycle.leaf_m - 1e-10);
            assert!(current.overhead_m >= cycle.overhead_m);
        }
        let clear = Drive {
            openness: 0.6,
            active: true,
            ..OPEN
        };
        let open_part = g.sweep(cart, IntoCity, clear, OPEN).unwrap();
        assert!(open_part.fits_pose() && open_part.barrier_active);
        let tall = Envelope {
            height: head + 0.01,
            ..cart
        };
        let blocked = g.crossing(tall, IntoCity, OPEN).unwrap();
        assert!(blocked.leaf_m > 0. && blocked.side_m > 0. && !blocked.fits_pose());
        for v in [f64::NAN, f64::INFINITY, -0.0001, 1.0001] {
            assert_eq!(
                g.crossing(
                    cart,
                    IntoCity,
                    Drive {
                        openness: v,
                        ..OPEN
                    }
                )
                .unwrap_err(),
                WallFault::InvalidMotion
            );
        }
        assert!(open.footprint(f64::NAN, 0.).is_err());
    }
    let low = Drive {
        bar_lift: 0.,
        ..OPEN
    };
    let g = gate_at(Gate::River);
    let load = Envelope {
        height: 3.02,
        ..load(-94.625)
    };
    let bar = g.sweep(load, IntoCity, low, OPEN).unwrap();
    close(bar.overhead_m, -0.01);
    assert!(!bar.fits_pose() && !bar.barrier_active && bar.leaf_m > 0.);
    assert!(g.crossing(load, IntoCity, OPEN).unwrap().fits_pose());
}

#[test]
fn current_stone_entry_does_not_wait_for_the_leaves() {
    let g = gate_at(Gate::Stone);
    let b = g.barrier.unwrap();
    let [x, z] = nav().node_xz(20);
    let leader = x - 2.5;
    let horse = leader + 2.12;
    let bed = leader + 5.55;
    close(leader, 344.125);
    close(horse, 346.245);
    close(bed, 349.675);
    assert!((horse - b.x as f64).abs() < b.half_size()[0] as f64);
    assert!(nav().is_walkable(bed - 1., z));
    assert!(nav().is_walkable(bed + 1., z));
    let crossing = g.crossing(load(z), IntoCity, OPEN).unwrap();
    assert!(!crossing.before_swing(leader) && !crossing.tail_clear(leader));
    // The full-length test uses the straight approach only. The existing
    // leader turns before the required straight-line release point.
    assert!(!crossing.tail_clear(334.5));
}

#[test]
fn weather_slots_are_neither_a_vault_outline_nor_safe_queuing_space() {
    let g = gate_at(Gate::River);
    let b = g.barrier.unwrap();
    let stone = Rect::bounds(&g.store.unwrap().footprint);
    let [over, end] = [crate::city::STORE_OVERHANG, crate::city::STORE_END].map(f64::from);
    let roof = |[x, z]: Xz| (x + 353.5).abs() <= 3.5 + over && (z + 94.5).abs() <= 41. - end + over;
    let [x, z] = nav().node_xz(4524);
    assert!(!roof([x, z]) && !stone.contains([x, z]));
    let off = g.sweep(foot(z), IntoCity, SHUT, OPEN).unwrap();
    assert!(off.tail_clear(x));
    let mut counts = [0; 4];
    for slot in &nav().resident_places().shelter_spots {
        if slot.shelter != "river_gate_vault" {
            continue;
        }
        let [x, z] = slot.spot.xz;
        counts[0] += 1;
        counts[1] += usize::from(roof([x, z]));
        counts[2] += usize::from(stone.contains([x, z]));
        let body = square([x, z], 0.352);
        counts[3] += usize::from(body.corners().into_iter().all(roof));
        let crossed = g.sweep(foot(z), IntoCity, SHUT, OPEN).unwrap();
        assert!(!crossed.before_swing(x) && !crossed.tail_clear(x));
        // Independent witness. At the angle of this radial line a 0.352 m
        // body overlaps an actual oak plank, even if centred on a 25 mm gap.
        let dz = (z + 111.).min(-78. - z);
        let dx = x + 353.5;
        let r = dx.hypot(dz);
        let drive = Drive {
            openness: dx.atan2(dz) / std::f64::consts::FRAC_PI_2,
            ..OPEN
        };
        let mut struck = false;
        b.visit_motion(drive, |part| {
            if matches!(part.part, MovingPart::Plank(_)) {
                struck |= part.margin(body, [0., 1.804]).unwrap() < 0.;
            }
        })
        .unwrap();
        assert!(struck, "{}", slot.spot.id);
        let pitch = b.leaf_length() / 15.;
        let plank = (r / pitch).floor();
        assert!(dx > 0. && dz > 0. && (0.0..15.0).contains(&plank));
        assert!(r + 0.352 > plank * pitch + 0.0125 && r - 0.352 < (plank + 1.) * pitch - 0.0125);
    }
    // The roof was turned by 45° over the store and reached over four of them.
    assert_eq!(counts, [14, 1, 1, 1]);
}

#[test]
fn the_ten_metre_timber_is_a_separate_centre_referenced_load() {
    for (gate, z, inside, outside, limits) in [
        (
            Gate::River,
            -94.625,
            -343.375,
            -357.375,
            [-359.02, -342.256737],
        ),
        (Gate::Stone, 94.625, 336.625, 350.625, [352.02, 336.219296]),
    ] {
        let g = gate_at(gate);
        let timber = Envelope {
            z,
            half_width: 1.2,
            front: 5.,
            rear: 5.,
            height: 3.8,
        };
        let entering = g.crossing(timber, IntoCity, OPEN).unwrap();
        let leaving = g.crossing(timber, OutOfCity, OPEN).unwrap();
        assert!(entering.fits_pose() && leaving.fits_pose());
        for (i, x) in limits.into_iter().enumerate() {
            close(entering.leader_x[i], x);
            close(leaving.leader_x[1 - i], x);
        }
        // Do not transplant the leader's holds to the middle of the timber.
        assert!(!entering.before_swing(outside) && !leaving.before_swing(inside));
        if gate == Gate::River {
            close(
                g.crossing(timber, IntoCity, SHUT).unwrap().overhead_m,
                -0.79,
            );
            close(entering.overhead_m, 3.78);
        } else {
            close(entering.overhead_m, 4.7);
        }
    }
}
