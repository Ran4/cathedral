use super::*;

#[test]
fn six_real_low_windows_keep_their_filtered_local_address() {
    // Facade opening keys in original order. f0136 lacks its first
    // column. Gaunt lacks its second, so rank two is column three.
    let rows: &[(u32, usize, usize, &[u32], u32)] = &[
        (170, 2, 1, &[4140223138, 880043159], 880043159),
        (136, 0, 0, &[2717945467], 2717945467),
        (396, 2, 1, &[285802685, 3552292488], 3552292488),
        (164, 0, 1, &[3567945765, 370681360], 370681360),
        (220, 2, 1, &[4108722362, 911511183], 911511183),
        (5, 2, 2, &[762082365, 2819172439, 1702133410], 1702133410),
    ];
    let low = 2.05_f32 - 0.51;
    assert_eq!(low + 0.46, 2.);
    for &(owner, edge, index, keys, chosen) in rows {
        let address = Address { owner, edge, index };
        let template = Opening {
            owner,
            edge,
            id: 0,
            local_min_y: low,
            window: true,
            shutters: false,
        };
        let mut openings = vec![
            Opening {
                owner: 99,
                ..template
            },
            Opening {
                edge: 9,
                ..template
            },
            Opening {
                local_min_y: 2.,
                ..template
            },
            Opening {
                window: false,
                ..template
            },
            Opening {
                shutters: true,
                ..template
            },
        ];
        openings.extend(keys.iter().map(|&id| Opening { id, ..template }));
        assert_eq!(sill(&openings, address), Ok(chosen));
        let high: Vec<_> = openings
            .iter()
            .map(|o| Opening {
                local_min_y: o.local_min_y + 0.46,
                ..*o
            })
            .collect();
        assert_eq!(sill(&high, address), Err(Problem::MissingOpening));
    }
}

#[test]
fn three_day_spots_rain_and_roof_use_solved_paws_without_finding_a_street() {
    use Kind::*;
    let rounds = [
        [Sill, Step, Lid, Step, Ridge],
        [Step, Sill, Lid, Step, Ridge],
        [Sill, Sill, Lid, Step, Ridge],
        [Step, Sill, Lid, Step, Ridge],
        [Crate, Sill, Lid, Step, Roof],
    ];
    let mut count = 0;
    for (i, round) in rounds.into_iter().enumerate() {
        for (j, kind) in round.into_iter().enumerate() {
            // Fixed solved outlets stand in for the host. Include real
            // XZ and local offsets for f0220 and i0474.
            let at = match (i, j) {
                (3, 1) => WorldPoint::new([31.8664792, 294.0473544], 10.316577 + 1.54),
                (3, 3) => WorldPoint::new([34.7262813, 280.7195304], 10.950740 + 0.095),
                (4, 0) => WorldPoint::new([-164.9358657, 38.8332038], 8.078300 + 0.58),
                (4, 3) => WorldPoint::new([-166.3166704, 36.7563544], 7.990522 + 0.095),
                (4, 4) => WorldPoint::new([-157.56, 15.1], 8.848017 + 10.08),
                _ => WorldPoint::new([i as f64, j as f64], 3. + j as f64),
            };
            let root = fixture((5 * i + j) as u32, kind, at);
            let feet = [-1., 1.].map(|side| {
                let id = if side < 0. { 0 } else { 1 };
                let xz = [at.xz[0] + 0.0775, at.xz[1] + side * 0.036];
                let key = AnchorKey {
                    outlet: 10 + id,
                    ..root.key
                };
                let paw = Anchor {
                    key,
                    at: WorldPoint::new(xz, at.world_y),
                    ..root
                };
                Foot {
                    on: Footing::Fixed(paw),
                    ..foot(id, [0., 0.])
                }
            });
            let mut out = [None; 2];
            let p = place(&pose(Site::Fixed(root), &feet), &Readings(&[]), &mut out).unwrap();
            assert_eq!(p.root.at, at);
            assert_eq!(p.stats.point_queries, 0);
            for f in out.into_iter().flatten() {
                assert!((f.sole.world_y - at.world_y).abs() < 0.006);
                near(f.local_joint[0], 0.0775, 1e-12);
                near(f.local_joint[2].abs(), 0.036, 1e-12);
            }
            count += 1;
        }
    }
    assert_eq!(count, 25);
}

#[test]
fn gaunt_voice_has_its_own_xz_and_old_locks_cannot_follow_a_perch_change() {
    let roof = fixture(5, Kind::Roof, WorldPoint::new([-157.56, 15.1], 18.9));
    let sound = fixture(
        5,
        Kind::Sound,
        WorldPoint::new([-157.8, 15.1], 10.5 + 8.824673),
    );
    let voice = sound.sound(sound.key).unwrap();
    near(roof.at.xz[0] - voice.xz[0], 0.24, 1e-12);
    assert_eq!(roof.sound(sound.key), Err(Problem::WrongAnchor));
    assert_eq!(
        Site::<u32>::Fixed(sound).resolve(&Readings(&[])),
        Err(Problem::WrongAnchor)
    );
    let mut paw = Foot {
        on: Footing::Fixed(roof),
        ..foot(0, [0., 0.])
    };
    let mut out = [None; 1];
    place(&pose(Site::Fixed(roof), &[paw]), &Readings(&[]), &mut out).unwrap();
    let step = fixture(
        474,
        Kind::Step,
        WorldPoint::new([-166.3166704, 36.7563544], 8.085522),
    );
    paw.phase = Phase::Hold(out[0].unwrap().lock.unwrap());
    paw.on = Footing::Fixed(step);
    let fail = place(&pose(Site::Fixed(step), &[paw]), &Readings(&[]), &mut out).unwrap_err();
    assert_eq!(fail.problem, Problem::InvalidContact);
    assert_eq!(fail.anchor, Some(step.key));
    assert_eq!(out, [None]);
}
