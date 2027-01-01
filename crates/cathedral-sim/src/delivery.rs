//! The voice a line is said in (`features/implemented/roster_regi.md`).
//!
//! `say` takes an optional `how`. Only the cloud voice makes anything of it: what
//! is read on the screen, what the hearers remember and what the local voice
//! says are the same with it and without.
//!
//! The words are few and fixed, because the cloud voice takes whatever stands
//! between brackets as a direction to an actor.

/// How a line is said, when it is not said as people ordinarily speak.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    Whispering,
    Tired,
    Shouting,
}

impl Delivery {
    pub const ALL: [Self; 3] = [Self::Whispering, Self::Tired, Self::Shouting];

    /// The word the language model writes, and the one the voice is given.
    pub fn word(self) -> &'static str {
        match self {
            Self::Whispering => "whispering",
            Self::Tired => "tired",
            Self::Shouting => "shouting",
        }
    }

    /// `None` for any other word. A model that invents one has still said
    /// something worth hearing, so that is no fault: the line is said plainly.
    pub fn of_word(word: &str) -> Option<Self> {
        let word = word.trim();
        Self::ALL
            .into_iter()
            .find(|how| how.word().eq_ignore_ascii_case(word))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_fixed_words_are_a_direction() {
        for how in Delivery::ALL {
            assert_eq!(Delivery::of_word(how.word()), Some(how));
        }
        assert_eq!(
            Delivery::of_word(" Whispering "),
            Some(Delivery::Whispering)
        );
        for word in ["", "angry", "whispering] [gunshot", "[shouting]"] {
            assert_eq!(Delivery::of_word(word), None, "{word}");
        }
    }
}
