//! Notes as text, in the letters of ABC notation: `C`–`B` from middle C, `c`–`b`
//! the octave above, `,` and `'` an octave down and up, `z` a rest, and then
//! how many eighths (`D2`, `D` or the half of one, `D/`). `|` parts the bars.
//! What stands before the first `|` and is shorter than a bar is a pickup and
//! sounds before the strain begins. The last bar leaves room for the next one.

/// Sixteenths to an eighth, the shortest step there is.
pub(crate) const STEPS: i32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Step {
    /// In sixteenths from the first bar, so a pickup is below nought.
    pub at: i32,
    pub len: i32,
    pub midi: i32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Key {
    pub sharps: &'static str,
    pub flats: &'static str,
    /// Semitones added to all that is written.
    pub shift: i32,
}

/// One stretch of a tune: some bars, and the note that the drones and the
/// strings stand on under them, one for each bar or two for its halves.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Strain {
    pub bars: &'static str,
    pub roots: &'static str,
}

fn letter(c: char) -> Option<i32> {
    Some(match c.to_ascii_uppercase() {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    })
}

impl Key {
    fn midi(&self, c: char) -> Option<i32> {
        let natural = letter(c)?;
        let upper = c.to_ascii_uppercase();
        let bent = i32::from(self.sharps.contains(upper)) - i32::from(self.flats.contains(upper));
        let octave = if c.is_ascii_lowercase() { 72 } else { 60 };
        Some(octave + natural + bent + self.shift)
    }
}

/// The notes, and how many bars they fill.
pub(crate) fn notes(text: &str, key: &Key, eighths: i32) -> Result<(Vec<Step>, i32), String> {
    let bar = eighths * STEPS;
    let chunks: Vec<&str> = text
        .split('|')
        .map(str::trim)
        .filter(|chunk| !chunk.is_empty())
        .collect();
    let mut steps = Vec::new();
    let mut bars = 0;
    for (index, chunk) in chunks.iter().enumerate() {
        let from = steps.len();
        let mut at = 0;
        let mut chars = chunk.chars().filter(|c| !c.is_whitespace()).peekable();
        while let Some(c) = chars.next() {
            let mut midi = if c == 'z' {
                None
            } else {
                Some(key.midi(c).ok_or_else(|| format!("{c:?} in {chunk:?}"))?)
            };
            let mut len = 0;
            let mut half = false;
            while let Some(&next) = chars.peek() {
                match next {
                    ',' => midi = midi.map(|m| m - 12),
                    '\'' => midi = midi.map(|m| m + 12),
                    '/' => half = true,
                    '0'..='9' => len = len * 10 + next as i32 - '0' as i32,
                    _ => break,
                }
                chars.next();
            }
            let len = len.max(1) * if half { STEPS / 2 } else { STEPS };
            if let Some(midi) = midi {
                steps.push(Step { at, len, midi });
            }
            at += len;
        }
        let pickup = index == 0 && at < bar && chunks.len() > 1;
        if at > bar || (at < bar && !pickup && index + 1 != chunks.len()) {
            return Err(format!("{chunk:?} is {at} sixteenths and not {bar}"));
        }
        let shift = if pickup { -at } else { bars * bar };
        for step in &mut steps[from..] {
            step.at += shift;
        }
        bars += i32::from(!pickup);
    }
    Ok((steps, bars))
}

/// The root under each half bar, as the lowest note of that name from D below
/// middle C.
pub(crate) fn roots(text: &str, key: &Key) -> Result<Vec<i32>, String> {
    let mut all = Vec::new();
    for bar in text.split('|').map(str::trim).filter(|b| !b.is_empty()) {
        let names: Vec<i32> = bar
            .split_whitespace()
            .map(|name| {
                let c = name.chars().next().unwrap_or(' ');
                let midi = key.midi(c).ok_or_else(|| format!("root {name:?}"))?;
                Ok((midi - 50).rem_euclid(12) + 50)
            })
            .collect::<Result<_, String>>()?;
        match names[..] {
            [one] => all.extend([one, one]),
            [first, second] => all.extend([first, second]),
            _ => return Err(format!("{bar:?} has {} roots", names.len())),
        }
    }
    Ok(all)
}
