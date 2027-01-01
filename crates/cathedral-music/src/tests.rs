use super::*;

#[test]
fn every_tune_reads_and_lasts_as_long_as_it_should() {
    for tune in Tune::ALL {
        for company in [Company::Band, Company::Alone] {
            let played = arrange::Performance::read(tune, company)
                .unwrap_or_else(|why| panic!("{}: {why}", tune.id()));
            println!("{:32} {company:?} {:5.1} s", tune.id(), played.seconds);
            assert!((40.0..=95.0).contains(&played.seconds), "{}", tune.id());
            for (player, part) in &played.parts {
                assert!(
                    part.iter().all(|e| e.at + e.len < played.seconds),
                    "{player:?} plays past the end of {}",
                    tune.id()
                );
            }
        }
        assert_eq!(Tune::from_id(tune.id()), Some(tune));
    }
}
