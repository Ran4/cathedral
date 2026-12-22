//! Builder dimensions on the flat reference and two supplied sets of
//! comparison heights (A, B). The samples below stand in for delivered
//! measurements. No profile or private city data is needed at runtime.

use super::*;

fn distance(a: WorldPoint, b: WorldPoint) -> f64 {
    (a.xz[0] - b.xz[0])
        .hypot(a.xz[1] - b.xz[1])
        .hypot(a.world_y - b.world_y)
}

fn at(fit: &FixtureFit<u32>, id: u32) -> WorldPoint {
    fit.outlet(id).unwrap().at
}

#[test]
fn all_five_gate_baskets_keep_their_own_hearth_and_relative_coals() {
    // gate_fires::BASKETS in builder order. The embers are a light child.
    for (i, (xz, datums)) in [
        ([-30.65, 355.4], [0., 8.4, 10.1]),
        ([348.4, 105.65], [0., 11., 7.4]),
        ([16.65, -464.35], [0., 8., 5.5]),
        ([-355.4, -110.15], [0., 0.8, 0.8]),
        ([-308.11, -378.8], [0., 1.25, 1.45]),
    ]
    .into_iter()
    .enumerate()
    {
        let outlets = [
            outlet(0, Role::Visual, xz, -0.035),
            outlet(1, Role::Light, xz, 0.865),
            outlet(2, Role::Flame, xz, 0.865),
            outlet(6000 + i as u32, Role::Sound, xz, 0.865),
        ];
        for dy in datums {
            let key = FixtureKey {
                owner: i as u32,
                part: 1,
            };
            let result = fit(
                &FixtureInput {
                    key,
                    outlets: &outlets,
                    ..hosted(dy)
                },
                &NoQueries,
            )
            .unwrap();
            assert_eq!(result.frame.key, key);
            assert_eq!(result.reference, Reference::Host(HOST));
            assert_eq!(result.stats.point_queries, 0);
            assert_eq!(result.stats.bounds_queries, 0);
            assert_eq!(result.stats.scratch_bytes, 0);
            let light = at(&result, 1);
            assert_eq!(light, at(&result, 2));
            assert_eq!(light, at(&result, 6000 + i as u32));
            close(light.world_y - 0.90, at(&result, 0).world_y);
            close(light.world_y, dy + 0.865);
            if i == 3 {
                close(
                    distance(light, world([-353.375, -94.625], dy + 0.902)),
                    15.656551951,
                );
            }
        }
    }
}

#[test]
fn river_reversal_and_reload_do_not_drag_the_bar_sound_or_lift_the_bar_twice() {
    let gate = [-353.5, -94.5];
    let bar = [-352.92, -94.5];
    let outlets = [outlet(1, Role::Sound, gate, 4.)];
    for dy in [0., 0.8, -0.11] {
        let input = FixtureInput {
            outlets: &outlets,
            ..hosted(dy)
        };
        let bound = fit(&input, &NoQueries).unwrap();
        let emitter = at(&bound, 1);
        assert_eq!(emitter, world(gate, dy + 4.));
        // Original builder heights, in both directions. T4B's already placed
        // motion volumes must instead be used unchanged by the host.
        for y in [3.25, 5.535, 7.82, 5.535, 3.25] {
            let now = bound.frame.place(local(bar, y)).unwrap();
            assert_eq!(now, world(bar, dy + y));
            let reloaded = fit(&input, &NoQueries).unwrap();
            assert_eq!(reloaded.frame.place(local(bar, y)), Some(now));
            assert_eq!(at(&reloaded, 1), emitter);
            if y == 3.25 {
                close(distance(now, emitter), 0.948103370);
            }
            if y == 7.82 {
                close(distance(now, emitter), 3.863780532);
            }
        }
    }
}

#[test]
fn both_first_row_doors_keep_separate_hinge_ring_and_closed_latch() {
    // Real openings at 1032 and 1046. The wall is the sill centre.
    for (wall, hinge, ring, latch, datums) in [
        (
            [-317.547668457, -98.461822510],
            [-318.178140685, -98.651086267],
            [-317.040450596, -98.487726968],
            [-317.038231792, -98.527665382],
            [0., 1.591646110, 2.080294947],
        ),
        (
            [-278.373504639, -96.404937744],
            [-279.005851679, -96.587839959],
            [-277.866573505, -96.435951051],
            [-277.864757188, -96.475909792],
            [0., 2.8, 4.05],
        ),
    ] {
        for dy in datums {
            let outlets = [
                outlet(1, Role::Pivot, hinge, 0.095),
                outlet(2, Role::Visual, ring, 1.101),
                outlet(3, Role::Sound, latch, 1.175),
                outlet(4, Role::Collider, wall, 0.095),
            ];
            let bound = fit(
                &FixtureInput {
                    mount: Mount::Host {
                        source: HOST,
                        local_ref_y: 0.095,
                        world_ref_y: dy + 0.095,
                    },
                    outlets: &outlets,
                    ..hosted(dy)
                },
                &NoQueries,
            )
            .unwrap();
            close(bound.frame.dy(), dy);
            close(at(&bound, 3).world_y, dy + 1.175);
            close(at(&bound, 1).world_y, at(&bound, 4).world_y);
            close(distance(at(&bound, 2), at(&bound, 3)), 0.084118963);
            // Give the owner back a pose at its own swing angle. Only
            // the ring travels. The sound remains at the closed latch.
            let (s, c) = 89_f64.to_radians().sin_cos();
            let x = ring[0] - hinge[0];
            let z = ring[1] - hinge[1];
            let open = [hinge[0] + x * c + z * s, hinge[1] - x * s + z * c];
            let turned = bound.frame.place(local(open, 1.101)).unwrap();
            close(distance(at(&bound, 2), turned), 1.611192065);
            assert_eq!(at(&bound, 3).xz, latch);
        }
    }
}

#[test]
fn a_preexisting_step_and_shortened_leaf_stay_local_through_a_second_pass() {
    // A separate example with Cut's 25 cm lift already in both source values.
    let xz = [-218.875, 153.875];
    let sill = 0.095 + 0.25;
    let latch = sill + 1.08 * (2.405 - 0.25) / 2.405;
    for dy in [0., 7.298638197, 11.519974858] {
        let outlets = [
            outlet(1, Role::Pivot, xz, sill),
            outlet(2, Role::Sound, xz, latch),
        ];
        let input = FixtureInput {
            mount: Mount::Host {
                source: HOST,
                local_ref_y: sill,
                world_ref_y: dy + sill,
            },
            outlets: &outlets,
            ..hosted(0.)
        };
        let one = fit(&input, &NoQueries).unwrap();
        let two = fit(&input, &NoQueries).unwrap();
        assert_eq!(one, two);
        close(at(&two, 1).world_y, dy + 0.345);
        close(
            at(&two, 2).world_y - at(&one, 1).world_y,
            1.08 * 2.155 / 2.405,
        );
    }
}

#[test]
fn ricks_at_1032_and_1046_measure_the_existing_seven_sided_log_gap() {
    // The four lowest ends of the two first-row logs. The test band admits
    // the existing gap on level stone, without pulling the logs down.
    let low = 0.14 + 0.115 * (10. * std::f64::consts::PI / 7.).sin();
    close(low, 0.027883290);
    let bases = [
        [-319.944528039, -98.044133455],
        [-280.386426361, -95.945866790],
    ];
    let ends = [
        [
            [-319.416208820, -98.089307179],
            [-319.432849850, -97.789769075],
            [-320.464592186, -98.147550784],
            [-320.481233216, -97.848012680],
        ],
        [
            [-279.858589076, -95.996360979],
            [-279.872211449, -95.696670421],
            [-280.907506032, -96.044039283],
            [-280.921128404, -95.744348724],
        ],
    ];
    for (house, stone, centre, ys, span) in [
        (0, 0., 0., [0.; 4], 0.),
        (
            0,
            1.591646110,
            1.442940357,
            [1.475282184, 1.475258609, 1.411023568, 1.410961432],
            0.064320752,
        ),
        (
            0,
            2.080294947,
            1.838861824,
            [1.891354228, 1.891270864, 1.787094846, 1.786950836],
            0.104403392,
        ),
        (1, 0., 0., [0.; 4], 0.),
        (1, 2.8, 2.8, [2.8; 4], 0.),
        (1, 4.05, 4.05, [4.05; 4], 0.),
    ] {
        let mut patch = Patch::street(&[(bases[house], centre)]);
        let mut checks = Vec::new();
        for (i, p) in ends[house].into_iter().enumerate() {
            patch.hits.push(hit(STREET, p, ys[i]));
            checks.push(Check {
                rule: Rule::Contact {
                    min: 0.0278,
                    max: 0.0280,
                },
                ..foot(i as u32, Footprint::Point(p), low, 0.)
            });
        }
        let input = FixtureInput {
            checks: &checks,
            ..on(bases[house])
        };
        if span == 0. {
            let result = fit(&input, &patch).unwrap();
            assert_eq!(result.stats.point_queries, 5);
            close(result.frame.dy(), centre);
            for m in result.measurements {
                close(m.min.gap, low);
            }
        } else {
            let own = conflict(fit(&input, &patch).unwrap_err());
            assert!(!own.has_common_height());
            assert_eq!(own.measurements.len(), 4);
            close(
                own.measurements[3].max.gap - own.measurements[0].min.gap,
                span,
            );
            assert!(own.measurements[0].min.gap < 0.);
            let house_lift = FixtureInput {
                checks: &checks,
                ..hosted(stone)
            };
            let wrong = conflict(fit(&house_lift, &patch).unwrap_err());
            assert!(wrong.measurements[0].min.gap > 0.14);
            close(
                wrong.measurements[0].min.gap - own.measurements[0].min.gap,
                stone - centre,
            );
        }
    }
}

#[test]
fn occupied_gallery_entrance_keeps_the_open_leaf_separate_from_the_barrier() {
    // dev_door_a hangs inward from its first jamb. An occupied, locked
    // doorway can show the open leaf while the barrier stays at the wall.
    let doorway = [178.5, -454.];
    let jamb = [177.95, -454.];
    let open = [177.95, -454.55];
    let outlets = [
        outlet(0, Role::Pivot, jamb, 3.15),
        outlet(1, Role::Visual, doorway, 4.25),
        outlet(2, Role::Visual, open, 4.25),
        outlet(3, Role::Collider, doorway, 4.25),
        outlet(4, Role::Action, doorway, 4.06),
    ];
    for dy in [0., 8.741766428, 11.972931311] {
        let input = FixtureInput {
            outlets: &outlets,
            ..hosted(dy)
        };
        let bound = fit(&input, &NoQueries).unwrap();
        assert_eq!(at(&bound, 1), at(&bound, 3));
        close(distance(at(&bound, 2), at(&bound, 3)), 0.55 * 2_f64.sqrt());
        close(at(&bound, 1).world_y - at(&bound, 0).world_y, 1.10);
        let occupied = world([178.5, -453.6], dy + 4.06);
        let below = world(occupied.xz, dy + 0.91);
        close(distance(occupied, at(&bound, 4)), 0.4);
        close(occupied.world_y - below.world_y, 3.15);
        assert!(distance(occupied, below) < 4.); // A distance alone cannot select the floor.
        assert!((below.world_y - at(&bound, 4).world_y).abs() > 1.);
        assert_eq!(fit(&input, &NoQueries).unwrap(), bound);
    }
}

#[test]
fn tallage_service_door_table_and_reach_point_keep_room_offsets() {
    let door = [-188.9, 33.2];
    let reach = [-185.1, 34.9];
    let top = [-185.1, 36.0];
    let outlets = [
        outlet(0, Role::Action, door, 4.235),
        outlet(1, Role::Visual, top, 4.15),
        outlet(2, Role::Collider, top, 4.15),
        outlet(3, Role::Action, reach, 4.235),
    ];
    for dy in [0., 7.6, 10.4] {
        let fit = fit(
            &FixtureInput {
                outlets: &outlets,
                ..hosted(dy)
            },
            &NoQueries,
        )
        .unwrap();
        let outside = world([-189.8, 33.2], dy + 4.235);
        let inside = world([-188., 33.2], dy + 4.235);
        close(
            distance(outside, at(&fit, 0)) + distance(at(&fit, 0), inside),
            1.8,
        );
        assert_eq!(at(&fit, 1), at(&fit, 2));
        close(at(&fit, 3).world_y - at(&fit, 1).world_y, 0.085);
        close(at(&fit, 1).xz[1] - at(&fit, 3).xz[1], 1.1);
        assert!(distance(inside, at(&fit, 3)) > 3.);
    }
}

#[test]
fn lower_beam_reports_intrusion_over_the_whole_standing_area_without_adding_a_solid() {
    // The thin pan is dressing. Check the head of a 1.804 m standing
    // envelope under its centre. Only the supporting street is queried.
    let x = [-173.45_f32, -172.75];
    let z = [30.65_f32, 31.35];
    let ring = [
        [x[0] as f64, z[0] as f64],
        [x[0] as f64, z[1] as f64],
        [x[1] as f64, z[1] as f64],
        [x[1] as f64, z[0] as f64],
    ];
    let checks = [Check {
        rule: Rule::Above { required: 1.804 },
        ..foot(42, Footprint::Convex(&ring), 1.85, 0.)
    }];
    for (dy, heights, margin) in [
        (0., [0.; 4], 0.046),
        (7.6, [7.662889, 7.662601, 7.683165, 7.683546], -0.037545947),
        (
            10.4,
            [10.465461, 10.465172, 10.486564, 10.486949],
            -0.040948657,
        ),
    ] {
        let mut patch = Patch::default();
        patch.rect([x[0], z[0]], [x[1], z[1]], heights);
        let result = fit(
            &FixtureInput {
                checks: &checks,
                ..hosted(dy)
            },
            &patch,
        );
        if margin >= 0. {
            let fit = result.unwrap();
            close(fit.min_clearance.unwrap() - 1.804, margin);
        } else {
            let error = conflict(result.unwrap_err());
            let m = error.measurements[0];
            assert_eq!(m.min.at.xz, ring[3]);
            assert!((m.min.gap - 1.804 - margin).abs() < 1e-6);
            assert!(error.has_common_height());
            assert!(error.lower.unwrap().dy > dy);
        }
    }
}

#[test]
fn eight_feet_of_gradine_ten_identify_the_opposing_limits_without_levelling() {
    // Nominal post and splayed trestle axes after the builder's yaw.
    let centre = [10.300951004, 132.466903687];
    let feet = [
        ([7.727274072, 132.018922664], 16.073935278, 18.933842662),
        ([8.479903726, 134.339945801], 15.939669654, 18.741776588),
        ([12.121998282, 130.593861572], 16.169994751, 19.071554887),
        ([12.874627937, 132.914884709], 16.054109374, 18.906035344),
        ([8.406752888, 132.071918289], 16.073583577, 18.933334386),
        ([8.998986058, 133.898297151], 15.969377642, 18.784297322),
        ([11.602915950, 131.035510222], 16.145174309, 19.035986400),
        ([12.195149121, 132.861889084], 16.051599894, 18.902306524),
    ];
    for (i, y, span) in [
        (0, 0., 0.),
        (1, 16.060689327, 0.230325097),
        (2, 18.914998330, 0.329778299),
    ] {
        let mut patch = Patch::street(&[(centre, y)]);
        let mut checks = Vec::new();
        for (j, &(xz, a, b)) in feet.iter().enumerate() {
            patch.hits.push(hit(STREET, xz, [0., a, b][i]));
            checks.push(foot(j as u32, Footprint::Point(xz), 0., 0.025));
        }
        let input = FixtureInput {
            checks: &checks,
            ..on(centre)
        };
        let result = fit(&input, &patch);
        if i == 0 {
            let flat = result.unwrap();
            assert_eq!(flat.stats.point_queries, 9);
            assert_eq!(flat.stats.scratch_bytes, 0);
            assert_eq!(
                flat.stats.output_bytes,
                flat.measurements.capacity() * std::mem::size_of::<Measurement<u32>>()
            );
        } else {
            let error = conflict(result.unwrap_err());
            assert_eq!(error.stats.point_queries, 9);
            close(error.dy, y);
            assert_eq!(error.measurements.len(), 8);
            let low = error.lower.unwrap();
            let high = error.upper.unwrap();
            assert_eq!((low.check, high.check), (2, 1));
            close(low.dy - high.dy, span - 0.05);
            assert!(!error.has_common_height());
        }
    }
}

#[test]
fn bread_board_and_gradine_customer_use_the_actual_pitch_and_separate_standing_points() {
    let board = [-14.475, 251.575];
    let pitch = [-13.875, 249.875];
    let front = [-13.125, 249.875];
    let outlets = [
        outlet(1, Role::Visual, board, 0.95),
        outlet(2, Role::Action, pitch, 0.91),
        outlet(3, Role::Look, board, 0.95 + 0.098),
    ];
    for dy in [0., 11.95, 14.15] {
        let input = FixtureInput {
            outlets: &outlets,
            ..on(board)
        };
        let bound = fit(&input, &Patch::street(&[(board, dy)])).unwrap();
        close(at(&bound, 1).world_y, dy + 0.95);
        close(at(&bound, 3).world_y - at(&bound, 1).world_y, 0.098);
        close(distance(at(&bound, 2), world(front, dy + 0.91)), 0.75);
        close(
            distance(at(&bound, 1), world(front, dy + 0.95)),
            2.170829335,
        );
        assert_eq!(bound.stats.point_queries, 1);
    }
    let badge = [2.625, 133.625];
    let customer = [2.625, 136.625];
    for (dy, rise, length) in [
        (0., 0., 3.),
        (15.964770887, -0.187412746, 3.005848223),
        (18.777685692, -0.267944115, 3.011941907),
    ] {
        let outlets = [outlet(0, Role::Action, badge, 0.91)];
        let patch = Patch::street(&[(badge, dy), (customer, dy + rise)]);
        let seller = fit(
            &FixtureInput {
                outlets: &outlets,
                ..on(badge)
            },
            &patch,
        )
        .unwrap();
        let buyer = world(customer, dy + rise + 0.91);
        close(distance(at(&seller, 0), buyer), length);
        assert_eq!(at(&seller, 0).xz, badge);
        assert_eq!(seller.stats.point_queries, 1);
    }
}

#[test]
fn ford_turns_about_the_shifted_axle_and_keeps_loop_and_splash_apart() {
    let base = [88., 35.];
    let handle = [90.01, 35.];
    let outlets = [
        outlet(0, Role::Pivot, base, 2.),
        outlet(1, Role::Grip, handle, 1.7),
        outlet(2, Role::Sound, base, 1.),
        outlet(3, Role::Sound, base, -4.),
    ];
    for (dy, under_handle) in [
        (0., 0.),
        (16.330987333, 16.318741372),
        (18.995971556, 18.925297581),
    ] {
        let surface = Patch::street(&[(base, dy), (handle, under_handle)]);
        let input = FixtureInput {
            outlets: &outlets,
            ..on(base)
        };
        let bound = fit(&input, &surface).unwrap();
        let pivot = at(&bound, 0);
        let grip = at(&bound, 1);
        close(grip.xz[0] - pivot.xz[0], 2.01);
        close(pivot.world_y - grip.world_y, 0.30);
        close(at(&bound, 2).world_y - at(&bound, 3).world_y, 5.);
        // At a quarter turn the entire radial offset is along Z.
        let turned = bound.frame.place(local([90.01, 34.70], 2.)).unwrap();
        close(distance(pivot, grip), distance(pivot, turned));
        assert_eq!(fit(&input, &surface).unwrap(), bound);
        assert_eq!(bound.stats.point_queries, 1);
    }
}

#[test]
fn facade_selection_precedes_lifting_the_board_and_its_contact() {
    // omb_f0220, edge 2, second unshuttered window. Its board centre
    // projects 29 cm, the shared resting point 26 cm.
    let board = [31.863443937, 294.077200395];
    let rest = [31.866479094, 294.047354326];
    let sill = 2.05 - 1.02 / 2.;
    let outlets = [
        outlet(0, Role::Visual, board, sill - 0.04),
        outlet(1, Role::Seat, rest, sill),
    ];
    for dy in [0., 10.325414242, 11.517828225] {
        let input = FixtureInput {
            outlets: &outlets,
            ..hosted(dy)
        };
        let bound = fit(&input, &NoQueries).unwrap();
        assert!(input.outlets[1].at.local_y < 2.);
        assert_eq!(at(&bound, 1).world_y < 2., dy == 0.);
        close(at(&bound, 0).world_y + 0.04, at(&bound, 1).world_y);
        close(distance(at(&bound, 0), at(&bound, 1)), 0.05);
    }
}

#[test]
fn ox_sign_wick_sound_and_door_remain_distinct_across_from_821() {
    let door = [-238.72018, -352.54673];
    let hook = [-238.835229159, -353.861699479];
    let board = [
        -238.720184326 - 0.90 * 5_f64.to_radians().sin(),
        -352.546722412 - 0.90 * 5_f64.to_radians().cos(),
    ];
    let other = [-235.875, -355.125];
    let outlets = [
        outlet(1, Role::Visual, hook, 2.42),
        outlet(2, Role::Light, hook, 2.188),
        outlet(3, Role::Sound, door, 1.35),
        outlet(4, Role::Look, board, 2.78),
        outlet(5, Role::Action, door, 0.91),
    ];
    for (dy, street, sight) in [
        (0., 0., 3.589385),
        (1.925636282, 1.923172863, 3.590228),
        (2.392736121, 2.380400219, 3.593624),
    ] {
        let bound = fit(
            &FixtureInput {
                outlets: &outlets,
                ..hosted(dy)
            },
            &NoQueries,
        )
        .unwrap();
        let eye = world(other, street + 1.552);
        close(distance(at(&bound, 1), at(&bound, 2)), 0.232);
        close(distance(at(&bound, 3), at(&bound, 5)), 0.44);
        assert!((distance(eye, at(&bound, 4)) - sight).abs() < 0.00001);
        assert!(distance(eye, at(&bound, 2)) < 3.8);
        assert!(distance(world(other, street), at(&bound, 2)) > 3.8);
        // Being within 4 m here does not override the existing 821 exclusion.
        assert!(distance(world(other, street + 0.902), at(&bound, 5)) < 4.);
        assert_ne!(at(&bound, 5).xz, other);
    }
}

#[test]
fn gaunt_sound_needs_its_named_site_even_though_the_anchor_has_no_walkable_street() {
    let anchor = [-155., 17.]; // blocked navigation cell 5785770
    let passage = [-158.375, 15.125]; // 522
    let listener = [-164.375, 25.375]; // 6844
    let outlets = [outlet(1, Role::Sound, anchor, 0.0125)];
    let patch = Patch::street(&[(passage, 0.)]);
    let err = fit(
        &FixtureInput {
            outlets: &outlets,
            ..on(anchor)
        },
        &patch,
    )
    .unwrap_err();
    assert_eq!(
        err.reason,
        Fault::MissingSupport {
            support: STREET,
            xz: anchor
        }
    );
    // These are explicit example site references. The caller must choose
    // one even if the same XZ has no walking triangle.
    for dy in [0., 9.078088, 11.930233333] {
        let bound = fit(
            &FixtureInput {
                outlets: &outlets,
                ..hosted(dy)
            },
            &NoQueries,
        )
        .unwrap();
        let sound = at(&bound, 1);
        assert_eq!(sound, world(anchor, dy + 0.0125));
        assert_eq!(bound.stats.point_queries, 0);
        let ears = world(listener, dy + 0.91);
        close(distance(sound, ears), 12.603045515);
        close(distance(world(passage, sound.world_y), ears), 11.910835665);
    }
}

#[test]
fn the_two_passes_can_reuse_a_planted_stool_without_resampling_or_moving_it() {
    let post = [-299.875, -227.625]; // Cobb, yaw -96 degrees
    let (sin, cos) = (-96_f64).to_radians().sin_cos();
    let seat = [post[0] + 0.18 * sin, post[1] + 0.18 * cos];
    let outlets = [
        outlet(7, Role::Seat, seat, 0.45),
        outlet(8, Role::Action, post, 0.91),
    ];
    for dy in [0., 1.990936151, 2.848201505] {
        let input = FixtureInput {
            outlets: &outlets,
            ..on(post)
        };
        let result = fit(&input, &Patch::street(&[(post, dy)])).unwrap();
        let planted = at(&result, 7);
        let task = at(&result, 8);
        close(task.world_y - planted.world_y, 0.46);
        close(distance(task, planted), 0.18_f64.hypot(0.46));
        let before = result.stats;
        for _ in 0..120 {
            assert_eq!(at(&result, 7), planted);
            assert_eq!(at(&result, 8), task);
        }
        assert_eq!(result.stats, before);
        assert_eq!(before.point_queries, 1);
    }
}

#[test]
fn ilvane_handover_uses_the_cell_and_preserves_a_world_space_giver_point() {
    let cell = [142., -64.4];
    let visitor = [145.875, -64.375]; // 559
    let door = [146.375, -64.125]; // 642
    for (cell_y, chapel_y, y559, y642, length) in [
        (0., 0., 0., 0., 3.875080644),
        (
            15.133474860,
            15.879989176,
            15.124815731,
            15.118106449,
            3.875090319,
        ),
        (
            14.120769764,
            17.058584164,
            14.084919595,
            14.049880297,
            3.875246474,
        ),
    ] {
        let action = [outlet(3, Role::Action, cell, 0.91)];
        let bound = fit(
            &FixtureInput {
                outlets: &action,
                ..hosted(cell_y)
            },
            &NoQueries,
        )
        .unwrap();
        let target = at(&bound, 3);
        close(distance(world(visitor, y559 + 0.91), target), length);
        assert!(length < 4.);
        assert!(distance(world(door, y642 + 0.91), target) > 4.);
        if chapel_y > 17. {
            close(
                distance(world(visitor, y559 + 0.91), world(cell, chapel_y + 0.91)),
                4.884560468,
            );
        }

        // The game reads the actual item before clearing the giver's hand.
        // Given a sample of that world position 30 cm above the sim centre,
        // the receiving fixture contributes only its own resolved endpoint.
        let start = world(visitor, y559 + 1.21);
        close(target.world_y - start.world_y, cell_y - y559 - 0.30);
        let wrong = bound.frame.place(local(visitor, start.world_y)).unwrap();
        close(wrong.world_y - start.world_y, cell_y);
        assert_eq!(distance(wrong, target) > 4., cell_y != 0.);
    }
}

#[test]
fn the_chimney_cap_and_smoke_share_an_already_resolved_ridge() {
    // Given a ridge sample, add_chimneys centres its cap 1.30 m above it,
    // with an 8 cm half-height. ChimneyAnchor::top is another 12 cm up.
    let xz = [-317., -106.];
    let ridge = 12.35;
    let outlets = [
        outlet(1, Role::Visual, xz, ridge + 1.30),
        outlet(2, Role::Smoke, xz, ridge + 1.50),
    ];
    for dy in [0., 1.591646110, 2.080294947] {
        let input = FixtureInput {
            mount: Mount::Host {
                source: HOST,
                local_ref_y: ridge,
                world_ref_y: ridge + dy,
            },
            outlets: &outlets,
            ..hosted(0.)
        };
        let bound = fit(&input, &NoQueries).unwrap();
        close(at(&bound, 2).world_y - at(&bound, 1).world_y - 0.08, 0.12);
        close(at(&bound, 2).world_y, ridge + dy + 1.50);
    }
}

#[test]
fn chalk_keeps_the_shared_sight_point_and_reports_a_stroke_outside_its_stone() {
    // The projected half-width of a diagonal includes half the stroke.
    let half = 0.17 + 0.0175 / 2_f64.sqrt();
    let node = [146.375, -64.125];
    let wall = [145.497558594, -64.260406494];
    for (ground, stone, margin) in [
        (0., 0., 0.059625631),
        (15.118106449, 15.133474860, 0.044257221),
        (14.049880297, 14.120769764, -0.011263836),
    ] {
        let checks = [Check {
            id: 33,
            local_y: 1.46 - half,
            against: Against::Fixed {
                source: HOST,
                at: world(wall, stone + 1.218),
            },
            rule: Rule::Above { required: 0. },
        }];
        let outlets = [
            outlet(12, Role::Visual, wall, 1.46),
            outlet(13, Role::Look, wall, 1.46),
            outlet(14, Role::Action, node, 0.91),
        ];
        let input = FixtureInput {
            checks: &checks,
            outlets: &outlets,
            ..on(node)
        };
        let result = fit(&input, &Patch::street(&[(node, ground)]));
        if margin < 0. {
            let conflict = conflict(result.unwrap_err());
            close(conflict.measurements[0].min.gap, margin);
        } else {
            let bound = result.unwrap();
            close(bound.min_clearance.unwrap(), margin);
            assert_eq!(at(&bound, 12), at(&bound, 13));
            close(at(&bound, 12).world_y - at(&bound, 14).world_y, 0.55);
        }
    }
}
