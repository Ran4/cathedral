//! Capitals as a hand writes them with a piece of chalk or a brush: a few straight strokes each.
//! For the boards and the doors that say something in the game itself.

use super::MeshData;
use bevy::{math::vec2, prelude::*};

/// A letter is four units wide and six high. Each stroke goes from point to point, and a point is
/// written `xy`, with `y` counted up from the line.
fn strokes(letter: char) -> &'static [&'static [u8]] {
    match letter.to_ascii_uppercase() {
        'A' => &[&[0, 26, 40], &[12, 32]],
        'B' => &[&[0, 6, 36, 45, 44, 33, 3], &[33, 42, 41, 30, 0]],
        'C' => &[&[45, 36, 16, 5, 1, 10, 30, 41]],
        'D' => &[&[0, 6, 26, 44, 42, 20, 0]],
        'E' => &[&[46, 6, 0, 40], &[3, 33]],
        'F' => &[&[46, 6, 0], &[3, 33]],
        'G' => &[&[45, 36, 16, 5, 1, 10, 30, 41, 43, 23]],
        'H' => &[&[0, 6], &[40, 46], &[3, 43]],
        'I' => &[&[20, 26]],
        'J' => &[&[46, 41, 30, 10, 1]],
        'K' => &[&[0, 6], &[46, 3, 40]],
        'L' => &[&[6, 0, 40]],
        'M' => &[&[0, 6, 23, 46, 40]],
        'N' => &[&[0, 6, 40, 46]],
        'O' => &[&[16, 5, 1, 10, 30, 41, 45, 36, 16]],
        'P' => &[&[0, 6, 36, 45, 44, 33, 3]],
        'Q' => &[&[16, 5, 1, 10, 30, 41, 45, 36, 16], &[22, 40]],
        'R' => &[&[0, 6, 36, 45, 44, 33, 3], &[23, 40]],
        'S' => &[&[45, 36, 16, 5, 4, 42, 41, 30, 10, 1]],
        'T' => &[&[6, 46], &[26, 20]],
        'U' => &[&[6, 1, 10, 30, 41, 46]],
        'V' => &[&[6, 20, 46]],
        'W' => &[&[6, 10, 23, 30, 46]],
        'X' => &[&[6, 40], &[46, 0]],
        'Y' => &[&[6, 23, 46], &[23, 20]],
        'Z' => &[&[6, 46, 0, 40]],
        '0' => &[&[16, 5, 1, 10, 30, 41, 45, 36, 16], &[1, 45]],
        '1' => &[&[15, 26, 20]],
        '2' => &[&[5, 16, 36, 45, 44, 0, 40]],
        '3' => &[&[5, 16, 36, 45, 33, 41, 30, 10, 1], &[33, 13]],
        '4' => &[&[30, 36, 2, 42]],
        '5' => &[&[46, 6, 4, 34, 43, 41, 30, 10, 1]],
        '6' => &[&[36, 5, 1, 10, 30, 41, 42, 33, 3]],
        '7' => &[&[6, 46, 10]],
        '8' => &[&[13, 4, 5, 16, 36, 45, 44, 33, 13, 2, 1, 10, 30, 41, 42, 33]],
        '9' => &[&[43, 13, 4, 5, 16, 36, 45, 41, 10]],
        '.' => &[&[10, 11]],
        ',' => &[&[11, 0]],
        '-' => &[&[3, 33]],
        '\'' => &[&[26, 14]],
        _ => &[],
    }
}

/// Letter and the space after it, in units.
const PITCH: f32 = 5.6;

/// How wide a line is at this height of its capitals.
pub(super) fn width(line: &str, high: f32) -> f32 {
    let letters = line.chars().count() as f32;
    (letters * PITCH - (PITCH - 4.0)).max(0.0) * high / 6.0
}

/// Writes a line with its middle at `middle`, on a face that looks along `out`. The strokes stand a
/// hair before the face. `right` is the way one reads.
pub(super) fn write(
    mesh: &mut MeshData,
    line: &str,
    middle: Vec3,
    right: Vec3,
    out: Vec3,
    high: f32,
) {
    let unit = high / 6.0;
    let thick = unit * 0.36;
    let start = -width(line, high) * 0.5;
    for (nth, letter) in line.chars().enumerate() {
        let from = start + nth as f32 * PITCH * unit;
        // No hand writes every letter at one height.
        let hop = ((nth * 7 + letter as usize) % 5) as f32 * 0.05 - 0.1;
        for stroke in strokes(letter) {
            let at = |point: u8| {
                vec2(
                    from + f32::from(point / 10) * unit,
                    (f32::from(point % 10) - 3.0 + hop) * unit,
                )
            };
            for pair in stroke.windows(2) {
                let (a, b) = (at(pair[0]), at(pair[1]));
                let way = (b - a).normalize_or_zero();
                // A little longer than from point to point, so that the corners close.
                let (a, b) = (a - way * thick * 0.5, b + way * thick * 0.5);
                let side = way.perp() * thick * 0.5;
                let place = |p: Vec2| middle + right * p.x + Vec3::Y * p.y;
                mesh.facing_quad(
                    [a - side, b - side, b + side, a + side].map(place),
                    out,
                    [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y],
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_capital_and_figure_has_strokes_within_its_field() {
        for letter in ('A'..='Z').chain('0'..='9') {
            let drawn = strokes(letter);
            assert!(!drawn.is_empty(), "{letter}");
            for stroke in drawn {
                assert!(stroke.len() > 1, "{letter}");
                assert!(stroke.iter().all(|p| p / 10 <= 4 && p % 10 <= 6), "{letter}");
            }
        }
        assert!(strokes(' ').is_empty());
    }

    #[test]
    fn a_line_lies_about_its_middle_and_looks_out() {
        let mut mesh = MeshData::default();
        let middle = Vec3::new(3.0, 2.0, 1.0);
        write(&mut mesh, "ROOM TO LET", middle, Vec3::X, Vec3::Z, 0.06);
        let half = width("ROOM TO LET", 0.06) * 0.5 + 0.01;
        for corner in &mesh.positions {
            let off = Vec3::from_array(*corner) - middle;
            assert!(off.x.abs() <= half && off.y.abs() < 0.04 && off.z.abs() < 1e-6, "{off}");
        }
        assert!(mesh.normals.iter().all(|n| *n == [0.0, 0.0, 1.0]));
    }
}
