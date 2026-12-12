//! The pawnshop's hoist on the Tallage (M8): from 07:00 to 18:00 a load is
//! drawn up the shop's front to the loading hatch, held, lowered and rested,
//! over and over. The lift is the time the counter stands unwatched while the
//! keeper sees it up.
//!
//! Pure functions of the day fraction ([`WorldTime::fraction`]), so nothing
//! here is saved, nothing reaches the host but the clock it already has, and
//! the HUD clock times a lift to the minute.
//!
//! [`WorldTime::fraction`]: crate::clock::WorldTime::fraction

/// Clock minutes from the load leaving the stone to its reaching the hatch.
pub const LIFT_MINUTES: f64 = 12.0;
/// Then it hangs at the hatch while it is unloaded,
pub const HELD_MINUTES: f64 = 2.0;
/// is let down again,
pub const LOWERING_MINUTES: f64 = 6.0;
/// and rests on the stone while the next is roped.
pub const REST_MINUTES: f64 = 2.0;
/// How long before the load is up a walker sent off as it left must be back,
/// for it to count as done within the lift: 8 s at 1x on the shipped day.
pub const SPARE_MINUTES: f64 = 3.2;

const CYCLE_MINUTES: f64 = LIFT_MINUTES + HELD_MINUTES + LOWERING_MINUTES + REST_MINUTES;
const FIRST_LIFT_MINUTE: f64 = 7.0 * 60.0;
/// Thirty whole cycles end here, with the load on the stone.
const DAY_END_MINUTE: f64 = 18.0 * 60.0;
const LAST_LIFT_MINUTE: f64 = DAY_END_MINUTE - CYCLE_MINUTES;

/// Minutes into the hoist's current cycle, or `None` outside its day.
fn cycle_minute(fraction: f64) -> Option<f64> {
    let minute = fraction.rem_euclid(1.0) * 24.0 * 60.0;
    (FIRST_LIFT_MINUTE..DAY_END_MINUTE)
        .contains(&minute)
        .then(|| (minute - FIRST_LIFT_MINUTE).rem_euclid(CYCLE_MINUTES))
}

/// While the load rises: the clock minutes since it left the stone.
pub fn lift(fraction: f64) -> Option<f64> {
    cycle_minute(fraction).filter(|&minute| minute < LIFT_MINUTES)
}

/// How far up the load is, from 0 on the stone to 1 at the hatch.
pub fn height(fraction: f64) -> f64 {
    let Some(minute) = cycle_minute(fraction) else {
        return 0.0;
    };
    let lowering = minute - LIFT_MINUTES - HELD_MINUTES;
    if minute < LIFT_MINUTES {
        minute / LIFT_MINUTES
    } else if lowering < 0.0 {
        1.0
    } else {
        (1.0 - lowering / LOWERING_MINUTES).max(0.0)
    }
}

/// Whether another lift leaves today: from the first at 07:00 until the last
/// leaves at 17:38.
pub fn lifts_again(fraction: f64) -> bool {
    let minute = fraction.rem_euclid(1.0) * 24.0 * 60.0;
    (FIRST_LIFT_MINUTE..=LAST_LIFT_MINUTE).contains(&minute)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(hour: f64, minute: f64) -> f64 {
        (hour * 60.0 + minute) / (24.0 * 60.0)
    }

    #[test]
    fn the_load_is_on_the_stone_at_the_ends_of_the_day_and_all_night() {
        assert_eq!(height(at(7.0, 0.0)), 0.0);
        assert_eq!(height(at(18.0, 0.0)), 0.0);
        for minute in (0..7 * 60).chain(18 * 60..24 * 60) {
            let fraction = at(0.0, minute as f64);
            assert_eq!(height(fraction), 0.0, "minute {minute}");
            assert_eq!(lift(fraction), None, "minute {minute}");
        }
        assert!((height(1.0 + at(12.0, 6.0)) - height(at(12.0, 6.0))).abs() < 1e-9);
    }

    #[test]
    fn the_day_is_thirty_whole_cycles() {
        assert_eq!(CYCLE_MINUTES, 22.0);
        assert_eq!((DAY_END_MINUTE - FIRST_LIFT_MINUTE) / CYCLE_MINUTES, 30.0);
        let close = |got: f64, want: f64| assert!((got - want).abs() < 1e-9, "{got} != {want}");
        for cycle in 0..30 {
            let start = 7.0 * 60.0 + 22.0 * cycle as f64;
            close(lift(at(0.0, start + 0.5)).unwrap(), 0.5);
            close(height(at(0.0, start + 6.0)), 0.5);
            close(lift(at(0.0, start + 11.9)).unwrap(), 11.9);
            assert_eq!(height(at(0.0, start + 13.0)), 1.0);
            assert_eq!(lift(at(0.0, start + 13.0)), None);
            close(height(at(0.0, start + 17.0)), 0.5);
            assert_eq!(height(at(0.0, start + 21.0)), 0.0);
        }
        // Read off the clock a quarter-minute at a time, thirty lifts leave.
        let rising = (0..24 * 60 * 4)
            .map(|quarter| lift(at(0.0, quarter as f64 / 4.0)).is_some())
            .collect::<Vec<_>>();
        let lifts = rising.windows(2).filter(|pair| !pair[0] && pair[1]).count();
        assert_eq!(lifts, 30);
    }

    #[test]
    fn no_lift_leaves_after_seventeen_thirty_eight() {
        assert!(lifts_again(at(7.0, 0.0)));
        assert!(lifts_again(at(17.0, 38.0)));
        assert!(!lifts_again(at(17.0, 38.5)));
        assert!(!lifts_again(at(6.0, 59.0)));
        for quarter in 0..24 * 60 * 4 {
            let minute = quarter as f64 / 4.0;
            if let Some(up) = lift(at(0.0, minute)) {
                let left = minute - up;
                assert!(
                    (7.0 * 60.0 - 1e-9..=17.0 * 60.0 + 38.0 + 1e-9).contains(&left),
                    "a lift left at minute {left}"
                );
            }
        }
    }
}
