//! Which city a run plays in.

use bevy::prelude::*;
use cathedral_sim::terrain::Profile;

/// The two cities have the same houses and streets on the same plan. A run plays in
/// one of them from its first frame to its last, so ask this resource and keep no
/// choice of your own.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum City {
    /// The city on level ground, at Y = 0.
    #[default]
    Level,
    /// The city that climbs from the river to the cathedral at 30 m.
    Terraces,
}

impl City {
    fn named(name: &str) -> Option<Self> {
        match name.trim() {
            "level" => Some(Self::Level),
            "terraces" => Some(Self::Terraces),
            _ => None,
        }
    }

    /// The city of this run: the one that `CATHEDRAL_CITY` names, or else the one in
    /// `config.ron`. A name that is neither is worth a word, and then it is not used.
    pub fn for_this_run(file: &str, run: Option<&str>) -> Self {
        let known = |name: &str| {
            let city = Self::named(name);
            if city.is_none() {
                eprintln!("There is no city {name:?}, only \"level\" and \"terraces\".");
            }
            city
        };
        run.and_then(known)
            .or_else(|| known(file))
            .unwrap_or_default()
    }

    /// The ground that this city stands on.
    #[allow(dead_code)] // Until the streets of the game are built on it.
    pub fn profile(self) -> Profile {
        match self {
            Self::Level => Profile::Flat,
            Self::Terraces => Profile::City,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::AppConfig;

    #[test]
    fn nobody_leaves_the_level_city_without_asking() {
        let shipped = AppConfig::default().city;
        assert_eq!(City::for_this_run(&shipped, None), City::Level);
        assert_eq!(City::Level.profile(), Profile::Flat);
        // A file from before there were two, and the one that is committed.
        let old: AppConfig = ron::from_str("(fullscreen: false)").unwrap();
        assert_eq!(old.city, shipped);
        let committed = std::fs::read_to_string(crate::config::DEFAULT_CONFIG_PATH).unwrap();
        let committed: AppConfig = ron::from_str(&committed).unwrap();
        assert_eq!(committed.city, shipped);
    }

    #[test]
    fn the_run_has_the_last_word_and_a_wrong_name_has_none() {
        for (file, run, wanted) in [
            ("terraces", None, City::Terraces),
            ("level", Some("terraces"), City::Terraces),
            ("terraces", Some("level"), City::Level),
            ("terraces", Some("terrace"), City::Terraces),
            ("hills", None, City::Level),
            ("hills", Some(""), City::Level),
        ] {
            assert_eq!(City::for_this_run(file, run), wanted, "{file:?} {run:?}");
        }
        assert_eq!(City::Terraces.profile(), Profile::City);
    }

    /// One wrong word must not cost the player the rest of the file.
    #[test]
    fn a_wrong_name_leaves_the_other_settings_alone() {
        let config: AppConfig = ron::from_str("(width: 1280, city: \"hills\")").unwrap();
        assert_eq!(config.width, 1280);
        assert_eq!(City::for_this_run(&config.city, None), City::Level);
    }
}
