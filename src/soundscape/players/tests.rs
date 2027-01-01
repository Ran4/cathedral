use super::*;
use crate::smart_actors::music::Score;
use cathedral_sim::round::ox_room::SEATS;

/// The Ox lies askew. So far along its front, and into it.
fn there(along: f32, into: f32, high: f32) -> Vec3 {
    Vec3::new(
        -248.682_13 + 0.996_194_7 * along + 0.087_155_74 * into,
        high,
        -351.675_17 - 0.087_155_74 * along + 0.996_194_7 * into,
    )
}

/// In the room one hears each of them, and in the loft over it all of them dully, from under the
/// floor.
#[test]
fn the_band_is_bright_in_the_room_and_dull_in_the_loft_over_it() {
    let fiddle = Part::One(Player::Fiddle);
    let hears = |part: Part, ear: Vec3| heard(part, Company::Ox, ear, None);
    for (along, into) in [(14.0, 23.0), (10.0, 10.0)] {
        let ear = there(along, into, 1.6);
        assert!(hears(fiddle, ear).0 > 1.0, "{along} {into}");
        assert_eq!(hears(Part::Walls, ear).0, 0.0);
    }
    // The red chamber and its bed, and the corridor.
    for (along, into) in [(17.0, 24.0), (15.5, 26.5), (11.8, 15.0)] {
        for high in [4.6, 5.5] {
            let ear = there(along, into, high);
            assert_eq!(hears(fiddle, ear).0, 0.0, "{along} {into} {high}");
            let (gain, from) = hears(Part::Walls, ear);
            assert_eq!(gain, 1.0);
            assert!(
                from.y < 0.0 && from.distance(ear) < THROUGH_WALLS_M,
                "{from}"
            );
        }
    }
    // In the lane: dull, and a little of it past the door.
    let (bright, _) = hears(fiddle, there(10.0, -1.5, 1.6));
    assert!(bright > 0.2 && bright < 0.5, "{bright}");
}

/// The sound goes by a clock of its own. While the city stands still, or hours of it pass in a
/// frame, nothing begins, and what is heard is not begun over and over.
#[test]
fn nothing_begins_while_the_city_is_adrift() {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<Assets<Track>>()
        .init_resource::<NowPlaying>()
        .init_resource::<Shelf>()
        .add_systems(Update, play);
    let ear = there(14.0, 30.5, 1.6);
    app.world_mut()
        .spawn((PlayerCamera, GlobalTransform::from_translation(ear)));
    let tune = Tune::TheDryRace;
    let silence: Arc<[i16]> = vec![0; 1000].into();
    let sheet = Sheet::Made(Arc::new(vec![(Part::Walls, silence)]));
    let of = (tune, Company::Ox);
    app.world_mut().resource_mut::<Shelf>().sheets = vec![(of, sheet)];
    let score = Arc::new(Score::new(tune, Company::Ox));
    let mut frame = |since: f64, began: f64, adrift: bool| {
        let mut now = app.world_mut().resource_mut::<NowPlaying>();
        let score = score.clone();
        now.pieces[0] = Some(Piece {
            tune,
            since,
            began,
            cut: None,
            score,
        });
        now.adrift = adrift;
        let mut time = app.world_mut().resource_mut::<Time>();
        time.advance_by(std::time::Duration::from_millis(16));
        app.update();
        let mut voices = app.world_mut().query_filtered::<Entity, With<Voice>>();
        voices.iter(app.world()).collect::<Vec<_>>()
    };
    assert!(frame(5.0, -3.0, true).is_empty());
    let heard = frame(5.0, -3.0, false);
    assert_eq!(heard.len(), 1);
    // A dream: the tune waits for whoever wakes.
    for k in 1..20 {
        assert_eq!(frame(5.0, -3.0 + 0.016 * f64::from(k), true), heard);
    }
    assert_eq!(frame(5.0, -2.7, false), heard);
    // A night: it was another tune before the eyes were open.
    assert!(frame(90.0, -20.0, true).is_empty());
    assert_eq!(frame(90.0, -20.0, false).len(), 1);
}

/// In the room the one before whom one stands is heard over all others, be it one of the four
/// or a guest at a table, and each sound comes from whoever makes it.
#[test]
fn whoever_is_nearest_is_heard_most() {
    let four = players::PLACES.iter();
    let four = four.filter(|place| Company::Ox.members().contains(&place.who));
    let places: Vec<Vec3> = four.map(|place| place.at.as_vec3()).collect();
    assert_eq!(places.len(), 4);
    let seats = SEATS.iter().map(|spot| spot.at.as_vec3());
    let all: Vec<Vec3> = places.iter().copied().chain(seats).collect();
    let room = all.iter().sum::<Vec3>() / all.len() as f32 + HEAD;
    let one = Part::One(Player::Singer);
    for (k, at) in all.iter().enumerate() {
        let mouth = *at + HEAD;
        let ear = mouth + (room - mouth).normalize_or_zero() * 0.7;
        assert!(hungry_ox::within(ear), "{ear}");
        let (own, from) = heard(one, Company::Ox, ear, Some(*at));
        assert_eq!(from, mouth);
        assert!(mouth.distance(ear) < INDOORS_M * SPATIAL_FULL_VOLUME_FRACTION);
        for (other, place) in all.iter().enumerate().filter(|(other, _)| *other != k) {
            let (gain, _) = heard(one, Company::Ox, ear, Some(*place));
            let away = (*place + HEAD).distance(ear);
            assert!(gain <= own, "{other} before {k}: {gain} {own}");
            assert!(
                away < 2.0 || gain < 0.5 * own,
                "{other} before {k}: {gain} {own}"
            );
            assert!(away < INDOORS_M * SPATIAL_FULL_VOLUME_FRACTION, "{away}");
        }
        assert_eq!(heard(Part::Walls, Company::Ox, ear, None).0, 0.0);
    }
}

/// On the square he is louder close by, and carries as far as before.
#[test]
fn the_hurdy_gurdy_is_louder_close_by() {
    let at = Vec3::new(-5.375, 0.9, 239.875);
    let gain = |away: f32| {
        let ear = at + HEAD + Vec3::X * away;
        heard(Part::One(Player::HurdyGurdy), Company::Wheel, ear, Some(at)).0
    };
    assert!(gain(1.0) > 1.5 * gain(4.0));
    assert_eq!([gain(5.0), gain(30.0)], [1.0, 1.0]);
}
