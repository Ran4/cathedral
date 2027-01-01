//! What rain asks of the simulation, counted and not timed. A thousand more people are out, as
//! in the measurements of the game.
use super::*;
use cathedral_sim::work::Work;

/// The first five seconds of rain are the worst, for then everybody wants a roof at once. After
/// them come those who found none and ask again.
const POLLS: [usize; 2] = [100, 400];

/// The nodes that were opened and the heads that were counted, for each poll of the two stretches.
fn work(kind: WeatherKind) -> [[f64; 2]; 2] {
    let mut city = City::with_crowd(Office::Dayspring, FAR_CORNER, 1000);
    // Everybody finds out where they are bound for in the first poll, whatever the weather.
    city.step(vec![EngineCommand::SetWeatherOverride {
        kind,
        intensity: Some(0.8),
    }]);
    POLLS.map(|polls| {
        let before = Work::done();
        for _ in 0..polls {
            city.step(Vec::new());
        }
        let done = Work::since(before);
        [done.nodes, done.heads].map(|n| n as f64 / polls as f64)
    })
}

#[test]
fn rain_costs_the_round_little_more_than_a_dry_day() {
    let [dry, wet] = [WeatherKind::Clear, WeatherKind::Rain].map(work);
    println!("nodes and heads a poll: dry {dry:.0?}, wet {wet:.0?}");
    let cast = 1520.0;
    // With a way asked for to every roof of the city there were 323 000 nodes a poll in the first
    // stretch and 72 000 in the second, and thirty times that all were counted.
    for ([dry_nodes, dry_heads], [nodes, heads]) in dry.into_iter().zip(wet) {
        assert!(
            nodes < 1.5 * dry_nodes + 2_000.0,
            "{nodes:.0} and {dry_nodes:.0}"
        );
        assert!(heads > 0.0 && heads < 12.0 * cast, "{heads:.0}");
        assert_eq!(dry_heads, 0.0);
    }
}

on_level_ground![rain_costs_the_round_little_more_than_a_dry_day];
