//! The tunes. They are written for the city, in the old modes and over a
//! drone. The words are the lore's (`lore/second_sun/08_folk_culture.md`),
//! spelled as they sound, a syllable to a note:
//!
//! vowels `i` see, `I` sit, `e` bed, `a` man, `A` far, `O` law, `o` go, `U` good,
//! `u` moon, `V` sun, `3` bird, `@` the; `T` thin, `D` this, `S` she, `C` church,
//! `J` judge, `N` sing. Two vowels together glide: `aI`, `eI`, `oU`, `aU`, `OI`.

use crate::Tune;
use crate::arrange::{Beat, Line, Pass, Strum};
use crate::score::{Key, Strain};

pub(crate) struct Piece {
    pub key: Key,
    /// Eighths in a bar.
    pub eighths: i32,
    /// Eighths in a minute.
    pub pace: f32,
    /// Semitone of the tonic, and the fifth over it, for the drones.
    pub tonic: i32,
    pub passes: &'static [Pass],
}

const WHITE: Key = Key {
    sharps: "",
    flats: "",
    shift: 0,
};

const fn strain(bars: &'static str, roots: &'static str) -> Strain {
    Strain { bars, roots }
}

// ---------------------------------------------------------------------------
// The Water Knows One. The boatmen's song of Maren's Green: a haul on every
// beat, and a refrain for the whole room. Verses one, two and five.

const WATER_VERSE_ROOTS: &str = "D D|G D|F D|C A|D F|D C|D A|D D";
#[rustfmt::skip]
const WATER_1: Strain = strain(
    "A,|D D E F E F|G2 A A2 A|c A G A G F/F/|E F G E2 E|A A B c B A|d c A G2 G/G/|A G F E D E/E/|F2 E D3|",
    WATER_VERSE_ROOTS,
);
#[rustfmt::skip]
const WATER_2: Strain = strain(
    "A,|D D E F E F|G G A A2 A|c A G A G F/F/|E F G E2 E|A A B c B A|d c A G2 G|A G F E D E/E/|F F E D3|",
    WATER_VERSE_ROOTS,
);
#[rustfmt::skip]
const WATER_5: Strain = strain(
    "A,|D D E F E F|G G A A2 A|c A G A G F/F/|E F G E2 E|A A B c B A|d c A G2 G|A G F E D E|F F E D3|",
    WATER_VERSE_ROOTS,
);
#[rustfmt::skip]
const WATER_REFRAIN: Strain = strain(
    "A A A d2 c|A G F A2 A|c c A G F G|A G F E2 E/E/|F2 G A A A|d c A c2 c|d d c A G F/F/|E D C D2|",
    "D D|F D|F C|D A|F D|D F|G D|C D",
);
#[rustfmt::skip]
const WATER_UNDER: &str =
    "F F F A2 A|F E D F2 F|A A F E D E|F E D C2 C/C/|D2 E F F F|A A F A2 A|B B A F E D/D/|C B, C D2|";
const WATER_TAIL: Strain = strain("c|d d c A G F|E D C D2|", "G D|C D");

const WATER_WORDS: [&str; 4] = [
    "oUld ma r@n keIm floU tIN D@ rON weI hoUm \
     Vp strim tu h3 mU rIN Tru D@ wIr and D@ foUm \
     D@ rI v3 kraId pAr d@n D@ ridz tUk h3 In \
     and Si kips D@ draUnd taI di tIl wIr draUnd @ gen",
    "D@ yIr Vv D@ greIt frOst DeI roUs tId an Oks \
     D@ bU C3z eIt brIs kIt In Der hO lI deI smOks \
     D@ boUts stUd In aIs and D@ boUt m@n stUd baI \
     wil peI fOr Dat dI n3 wen D@ rI v3 rVnz draI",
    "soU drINk tu DI ist geIt Dat emp tiz D@ taUn \
     It lets D@ freIt si w3d and It let @ man daUn \
     sIN loU baI D@ slus bOIz and poUl fOr D@ sVn \
     D@ wO t3 noUz wVn bOIz D@ wO t3 noUz wVn",
    "hOl On D@ draI roUp poUl On D@ stoUn \
     D@ wO t3 noUz wVn bOIz D@ wO t3 noUz wVn \
     let D@ tOl haUs kip wOt D@ tOl haUs haz wVn \
     D@ s3l ne v3 ka rid bVt D@ wVn bOIz D@ wVn",
];

const WATER: [Pass; 8] = [
    Pass {
        fiddle: Line::Lead,
        gittern: Strum::Light,
        ..Pass::new(&WATER_TAIL, 0.7)
    },
    Pass {
        singer: Some(WATER_WORDS[0]),
        fiddle: Line::Drone,
        gittern: Strum::Light,
        ..Pass::new(&WATER_1, 0.72)
    },
    Pass {
        singer: Some(WATER_WORDS[3]),
        second: Some(WATER_UNDER),
        room: true,
        fiddle: Line::Lead,
        gittern: Strum::Full,
        beat: Beat::Light,
        ..Pass::new(&WATER_REFRAIN, 0.9)
    },
    Pass {
        singer: Some(WATER_WORDS[1]),
        fiddle: Line::Drone,
        gittern: Strum::Light,
        beat: Beat::Light,
        ..Pass::new(&WATER_2, 0.76)
    },
    Pass {
        singer: Some(WATER_WORDS[3]),
        second: Some(WATER_UNDER),
        room: true,
        fiddle: Line::Lead,
        pipe: Line::Lead,
        gittern: Strum::Full,
        beat: Beat::Full,
        ..Pass::new(&WATER_REFRAIN, 0.95)
    },
    Pass {
        singer: Some(WATER_WORDS[2]),
        fiddle: Line::Drone,
        gittern: Strum::Light,
        beat: Beat::Light,
        ..Pass::new(&WATER_5, 0.78)
    },
    Pass {
        singer: Some(WATER_WORDS[3]),
        second: Some(WATER_UNDER),
        room: true,
        fiddle: Line::Lead,
        pipe: Line::Lead,
        gittern: Strum::Full,
        beat: Beat::Full,
        ..Pass::new(&WATER_REFRAIN, 1.0)
    },
    Pass {
        fiddle: Line::Lead,
        pipe: Line::Lead,
        gittern: Strum::Full,
        beat: Beat::Full,
        ..Pass::new(&WATER_TAIL, 1.0)
    },
];

// ---------------------------------------------------------------------------
// The Dry Race. A leaping dance after the boat that is poled down the dry Cut
// once a year. Four strains, each played twice: first it ends open, on D, and
// then it ends shut, on G.

macro_rules! race {
    ($body:literal, $roots:literal) => {
        [
            strain(
                concat!($body, "|d2 c B A G|A2 F D2 F|G A B A2 D|A3 A2 D|"),
                concat!($roots, "|G G|F D|G D|D D"),
            ),
            strain(
                concat!($body, "|d2 c B A G|A2 F D2 F|G A F G2 D|G3 G2 D|"),
                concat!($roots, "|G G|F D|F G|G G"),
            ),
        ]
    };
}
#[rustfmt::skip]
const RACE_1: [Strain; 2] = race!("G2 B A2 G|F G A B2 A|G2 B d2 B|c B A B3", "G G|F G|G G|C G");
#[rustfmt::skip]
const RACE_2: [Strain; 2] = race!("d2 d e d c|d2 B G2 B|c2 c d c B|c2 A F2 A", "G G|G G|C C|F F");
#[rustfmt::skip]
const RACE_3: [Strain; 2] = race!("g2 f e d e|f2 d d3|e2 d c B c|d2 B B3", "G C|D D|C C|G G");
#[rustfmt::skip]
const RACE_4: [Strain; 2] = race!("G B d G B d|F A c F A c|G B d e d c|B c A B2 G", "G G|F F|G C|G G");

const RACE: [Pass; 8] = [
    Pass {
        pipe: Line::Lead,
        beat: Beat::Light,
        ..Pass::new(&RACE_1[0], 0.78)
    },
    Pass {
        pipe: Line::Lead,
        fiddle: Line::Lead,
        beat: Beat::Full,
        gittern: Strum::Light,
        ..Pass::new(&RACE_1[1], 0.86)
    },
    Pass {
        fiddle: Line::Lead,
        beat: Beat::Light,
        gittern: Strum::Full,
        ..Pass::new(&RACE_2[0], 0.84)
    },
    Pass {
        fiddle: Line::Lead,
        pipe: Line::Lead,
        beat: Beat::Full,
        gittern: Strum::Full,
        ..Pass::new(&RACE_2[1], 0.92)
    },
    Pass {
        fiddle: Line::Lead,
        beat: Beat::Light,
        gittern: Strum::Lead,
        ..Pass::new(&RACE_3[0], 0.84)
    },
    Pass {
        fiddle: Line::Lead,
        pipe: Line::Lead,
        beat: Beat::Full,
        gittern: Strum::Full,
        ..Pass::new(&RACE_3[1], 0.94)
    },
    Pass {
        fiddle: Line::Lead,
        pipe: Line::Lead,
        beat: Beat::Full,
        gittern: Strum::Full,
        room: true,
        pace: 1.06,
        ..Pass::new(&RACE_4[0], 0.97)
    },
    Pass {
        fiddle: Line::Lead,
        pipe: Line::Lead,
        beat: Beat::Full,
        gittern: Strum::Full,
        room: true,
        pace: 1.10,
        ..Pass::new(&RACE_4[1], 1.0)
    },
];

// ---------------------------------------------------------------------------
// The Butchers' Ox. A ring dance with two stamps at the end of every other
// bar, in the bright common mode. The room claps the stamps.

const BRIGHT: Key = Key {
    sharps: "FC",
    flats: "",
    shift: 0,
};
#[rustfmt::skip]
const OX_A: Strain = strain("D2 D E F2 A2|B A G F E2 E2|D2 D E F2 A2|G F E2 D2 D2|", "D D|G A|D D|A D");
#[rustfmt::skip]
const OX_B: Strain = strain("A2 A B A G F2|G2 G A G F E2|F2 F G A2 d2|B A G F E2 E2|", "D D|G A|D D|G A");
#[rustfmt::skip]
const OX_C: Strain = strain("A2 A B A G F2|G2 G A G F E2|F2 F G A2 d2|c A F E D2 D2|", "D D|G A|D D|A D");

const fn ox(strain: &'static Strain, loud: f32, pace: f32) -> Pass {
    Pass {
        fiddle: Line::Lead,
        beat: Beat::Full,
        gittern: Strum::Full,
        room: true,
        pace,
        ..Pass::new(strain, loud)
    }
}
const OX: [Pass; 8] = [
    Pass {
        beat: Beat::Light,
        gittern: Strum::Light,
        ..ox(&OX_A, 0.78, 1.0)
    },
    ox(&OX_A, 0.84, 1.0),
    ox(&OX_B, 0.86, 1.02),
    ox(&OX_C, 0.88, 1.04),
    Pass {
        fiddle: Line::Drone,
        pipe: Line::Lead,
        ..ox(&OX_A, 0.86, 1.08)
    },
    Pass {
        pipe: Line::Lead,
        ..ox(&OX_A, 0.92, 1.12)
    },
    Pass {
        pipe: Line::Lead,
        ..ox(&OX_B, 0.96, 1.18)
    },
    Pass {
        pipe: Line::Lead,
        ..ox(&OX_C, 1.0, 1.24)
    },
];

// ---------------------------------------------------------------------------
// Rain on the Reeds. A slow lament. Its second note from the bottom is only a
// half tone up, which is what makes it so dark.

const LOW: Key = Key {
    sharps: "",
    flats: "",
    shift: -2,
};
#[rustfmt::skip]
const RAIN_STRAIN: Strain = strain(
    "B4 A G|A4 G2|F4 G A|E6|B4 B2|d2 c2 B2|c2 B3 A|B6|e4 d c|d2 B2 A B|c2 B4|A6|G4 A B|A2 F4|G2 F4|E6|",
    "E|A|F|E|E|G|A|E|A|G|F|A|E|F|F|E",
);
const RAIN_TAIL: Strain = strain("G4 A B|A2 F4|G2 F4|E6|", "E|F|F|E");
const RAIN_WORDS: [&str; 2] = [
    "reIn On D@ ridz and reIn On D@ wOl \
     Tri wiks reI nIN and noU sVn at Ol \
     wVn lI t@l kan d@l In D@ bIg stoUn rum \
     hu kept It b3 nIN doUnt seI hum",
    "hu kept It b3 nIN doUnt seI hum",
];
const RAIN: [Pass; 3] = [
    Pass {
        fiddle: Line::Lead,
        gittern: Strum::Light,
        ..Pass::new(&RAIN_STRAIN, 0.7)
    },
    Pass {
        singer: Some(RAIN_WORDS[0]),
        fiddle: Line::Drone,
        gittern: Strum::Light,
        ..Pass::new(&RAIN_STRAIN, 0.78)
    },
    Pass {
        singer: Some(RAIN_WORDS[1]),
        fiddle: Line::Lead,
        gittern: Strum::Light,
        ..Pass::new(&RAIN_TAIL, 0.6)
    },
];

// ---------------------------------------------------------------------------
// Three Went In Walking. The children's rhyme as a round: once through by one
// voice, and then one after another of three, two bars apart.

const ROUND: Key = Key {
    sharps: "",
    flats: "",
    shift: 2,
};
#[rustfmt::skip]
const WALKING: Strain = strain(
    "D D D A2 A|G2 E F2 D|F F F F E D|E F G A2 A|A A A d c A|c A G A2 d/d/|c2 A G2 F|E3 C3|D6|z6|",
    "D D|C D|D D|C D|D D|C D|F C|C A|D D|D D",
);
const WALKING_IN: Strain = strain("D D D A2 A|G2 E F2 D|", "D D|C D");
#[rustfmt::skip]
const WALKING_ROUND: Strain = strain(
    "D D D A2 A|G2 E F2 D|F F F F E D|E F G A2 A|A A A d c A|c A G A2 d/d/|c2 A G2 F|E3 C3|D6|z6|z6|z6|z6|z6|",
    "D D|C D|D D|C D|D D|C D|D D|C D|D D|C D|F C|C A|D D|D D",
);
const WALKING_WORDS: &str = "Tri went In wO kIN wO kIN wO kIN \
     Tri went In wO kIN and noU bO di tO kIN \
     tu keIm aUt raI dIN and wVn keIm aUt koUld \
     and D@ glas wOz gUd az goUld goUld goUld";
const WALK: [Pass; 5] = [
    Pass {
        pipe: Line::Lead,
        beat: Beat::Light,
        ..Pass::new(&WALKING_IN, 0.75)
    },
    Pass {
        singer: Some(WALKING_WORDS),
        beat: Beat::Light,
        gittern: Strum::Light,
        ..Pass::new(&WALKING, 0.78)
    },
    Pass {
        pipe: Line::Lead,
        fiddle: Line::Lead,
        beat: Beat::Full,
        gittern: Strum::Full,
        ..Pass::new(&WALKING, 0.86)
    },
    Pass {
        singer: Some(WALKING_WORDS),
        round: true,
        room: true,
        fiddle: Line::Drone,
        beat: Beat::Light,
        gittern: Strum::Light,
        ..Pass::new(&WALKING_ROUND, 0.92)
    },
    Pass {
        pipe: Line::Lead,
        fiddle: Line::Lead,
        beat: Beat::Full,
        gittern: Strum::Full,
        ..Pass::new(&WALKING_IN, 0.9)
    },
];

// ---------------------------------------------------------------------------
// One More Turn. The air that the fiddler over Crookneck Lane practises
// (`src/soundscape/fiddler/recording.rs`), and the second half that nobody there
// has heard yet.

#[rustfmt::skip]
const TURN_A: Strain = strain(
    "D2 F A2 G|F2 D E3|G2 A c2 A|d3 c B A|D2 F A2 G|F2 A B2 c|A2 G F2 E|A,2 C D3|",
    "D D|D C|F C|D A|D D|F G|D C|A D",
);
#[rustfmt::skip]
const TURN_B: Strain = strain(
    "d2 d c2 A|B2 G A3|c2 A G2 E|F2 D E3|d2 d c2 A|B2 c d3|c A G F2 E|A,2 C D3|",
    "D F|G D|F C|D A|D F|G D|F D|A D",
);
const TURN: [Pass; 6] = [
    Pass {
        fiddle: Line::Lead,
        ..Pass::new(&TURN_A, 0.76)
    },
    Pass {
        fiddle: Line::Lead,
        beat: Beat::Light,
        gittern: Strum::Light,
        ..Pass::new(&TURN_A, 0.82)
    },
    Pass {
        fiddle: Line::Lead,
        beat: Beat::Light,
        gittern: Strum::Full,
        ..Pass::new(&TURN_B, 0.86)
    },
    Pass {
        fiddle: Line::Under,
        pipe: Line::Lead,
        beat: Beat::Full,
        gittern: Strum::Full,
        ..Pass::new(&TURN_B, 0.9)
    },
    Pass {
        fiddle: Line::Lead,
        pipe: Line::Lead,
        beat: Beat::Full,
        gittern: Strum::Full,
        ..Pass::new(&TURN_A, 0.95)
    },
    Pass {
        fiddle: Line::Lead,
        gittern: Strum::Light,
        beat: Beat::Light,
        ..Pass::new(&TURN_A, 0.82)
    },
];

// ---------------------------------------------------------------------------
// Three Notes for the Lamplighter. It begins with the three notes that the
// lamplighters whistle at every corner, and keeps coming back to them.

#[rustfmt::skip]
const LAMP_A: Strain = strain(
    "D2 G2 A2|B4 A G|A2 F2 D2|E6|D2 G2 A2|B2 c2 d2|c B A2 F2|G6|",
    "G|G|D|C|G|G|F|G",
);
#[rustfmt::skip]
const LAMP_B: Strain = strain(
    "d2 B2 c2|d4 e d|c2 A2 B2|c4 d c|B2 G2 A2|B2 c2 d2|c B A2 F2|G6|",
    "G|G|F|C|G|G|F|G",
);
const LAMP_TAIL: Strain = strain("D2 G2 A2|d2 g2 a2|g6|", "G|G|G");

const fn lamp(strain: &'static Strain, loud: f32) -> Pass {
    Pass {
        fiddle: Line::Lead,
        gittern: Strum::Light,
        ..Pass::new(strain, loud)
    }
}
const LAMP: [Pass; 5] = [
    lamp(&LAMP_A, 0.72),
    Pass {
        pipe: Line::Lead,
        ..lamp(&LAMP_A, 0.8)
    },
    lamp(&LAMP_B, 0.84),
    Pass {
        pipe: Line::Lead,
        ..lamp(&LAMP_A, 0.8)
    },
    Pass {
        fiddle: Line::Drone,
        pipe: Line::Lead,
        ..lamp(&LAMP_TAIL, 0.66)
    },
];

pub(crate) fn piece(tune: Tune) -> Piece {
    match tune {
        Tune::WaterKnowsOne => Piece {
            key: WHITE,
            eighths: 6,
            pace: 246.0,
            tonic: 50,
            passes: &WATER,
        },
        Tune::DryRace => Piece {
            key: WHITE,
            eighths: 6,
            pace: 384.0,
            tonic: 55,
            passes: &RACE,
        },
        Tune::ButchersOx => Piece {
            key: BRIGHT,
            eighths: 8,
            pace: 208.0,
            tonic: 50,
            passes: &OX,
        },
        Tune::RainOnTheReeds => Piece {
            key: LOW,
            eighths: 6,
            pace: 160.0,
            tonic: 50,
            passes: &RAIN,
        },
        Tune::ThreeWentInWalking => Piece {
            key: ROUND,
            eighths: 6,
            pace: 318.0,
            tonic: 52,
            passes: &WALK,
        },
        Tune::OneMoreTurn => Piece {
            key: WHITE,
            eighths: 6,
            pace: 300.0,
            tonic: 50,
            passes: &TURN,
        },
        Tune::Lamplighter => Piece {
            key: WHITE,
            eighths: 6,
            pace: 172.0,
            tonic: 55,
            passes: &LAMP,
        },
    }
}
