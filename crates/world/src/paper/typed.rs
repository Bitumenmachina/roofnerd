//! Lettering as text, in two of the fourteen faces every PDF reader has (Helvetica and Helvetica-Bold), so that a
//! page can be searched, copied and read aloud (call 469 point 5). Ours, not BIMCraft's, and beside the stroke
//! lettering the plan sheets use, which is not changed. No font file goes into the PDF, and none needs a licence.
//! The widths are the faces' published metrics (Adobe's Core 14 AFM files), in thousandths of the size.

use std::fmt::Write as _;

use super::font;
use super::letters::Letter;
use super::{pdf, Drawing, Rgb};

/// How high a capital and how low a descender stand, as parts of the size (the AFM's CapHeight and Descender).
pub const CAP: f32 = 0.718;
pub const DESCENT: f32 = 0.207;

/// One run of lettering: its left end on the baseline (y up), its size, weight and colour.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub bold: bool,
    pub color: Rgb,
    pub text: String,
}

/// A page of text: the runs, and beside them the drawing that holds its rules, the box of each run (`letters`, its
/// height the capitals') and what was not lettered as written.
#[derive(Clone, Debug, PartialEq)]
pub struct Typed {
    pub drawing: Drawing,
    pub runs: Vec<Run>,
}

/// Space to `~`, Helvetica.
const PLAIN: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556, 556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556,
    1015, 667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611, 278, 278, 278, 469, 556,
    333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556, 556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584,
];
/// Space to `~`, Helvetica-Bold.
const BOLD: [u16; 95] = [
    278, 333, 474, 556, 556, 889, 722, 238, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556, 556, 556, 556, 556, 556, 556, 556, 333, 333, 584, 584, 584, 611,
    975, 722, 722, 722, 722, 667, 611, 778, 722, 278, 556, 722, 611, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611, 333, 278, 333, 584, 556,
    333, 556, 611, 556, 611, 556, 333, 611, 611, 278, 278, 556, 278, 889, 611, 611, 611, 611, 389, 556, 333, 611, 556, 778, 556, 556, 500, 389, 280, 389, 584,
];

/// The code a character has in WinAnsiEncoding, the encoding the text is written in; None where it has none.
fn code(c: char) -> Option<u8> {
    Some(match c {
        ' '..='~' | '\u{A0}'..='\u{FF}' => c as u8,
        '\u{20AC}' => 0x80,
        '\u{2018}' => 0x91,
        '\u{2019}' => 0x92,
        '\u{201C}' => 0x93,
        '\u{201D}' => 0x94,
        '\u{2022}' => 0x95,
        '\u{2013}' => 0x96,
        '\u{2014}' => 0x97,
        _ => return None,
    })
}

/// `text` as it can be written: a letter the encoding lacks as its plain letter (`font::unlike` names it), or `?`.
fn written(text: &str, unlettered: &mut Vec<(char, Option<char>)>) -> String {
    text.chars()
        .map(|c| {
            if code(c).is_some() {
                return c;
            }
            let plain = font::unlike(&c.to_string()).first().and_then(|u| u.1);
            unlettered.push((c, plain));
            plain.map_or('?', |p| if c.is_lowercase() { p.to_ascii_lowercase() } else { p })
        })
        .collect()
}

/// An accented letter is as wide as the letter under its mark.
fn unaccented(c: char) -> char {
    match c {
        'À'..='Å' => 'A',
        'Ç' => 'C',
        'È'..='Ë' => 'E',
        'Ì'..='Ï' => 'I',
        'Ñ' => 'N',
        'Ò'..='Ö' | 'Ø' => 'O',
        'Ù'..='Ü' => 'U',
        'Ý' => 'Y',
        'à'..='å' => 'a',
        'ç' => 'c',
        'è'..='ë' => 'e',
        'ì'..='ï' => 'i',
        'ñ' => 'n',
        'ò'..='ö' | 'ø' => 'o',
        'ù'..='ü' => 'u',
        'ý' | 'ÿ' => 'y',
        other => other,
    }
}

/// How wide `text` is at `size` points.
pub fn width(text: &str, size: f32, bold: bool) -> f32 {
    let table = if bold { &BOLD } else { &PLAIN };
    let of = |c: char| match unaccented(c) {
        c @ ' '..='~' => table[c as usize - 32],
        '\u{A0}' => 278,
        '\u{2018}' | '\u{2019}' => if bold { 278 } else { 222 },
        '\u{201C}' | '\u{201D}' => if bold { 500 } else { 333 },
        '\u{2014}' => 1000,
        _ => 556,
    };
    text.chars().map(|c| f32::from(of(c))).sum::<f32>() * size / 1000.0
}

/// `text` broken at its spaces into lines no wider than `wide`; a word wider than that is broken where it must be.
pub fn lines_of(text: &str, size: f32, bold: bool, wide: f32) -> Vec<String> {
    let fits = |s: &str| width(s, size, bold) <= wide;
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let joined = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
        if fits(&joined) {
            line = joined;
            continue;
        }
        if !line.is_empty() {
            lines.push(std::mem::take(&mut line));
        }
        for c in word.chars() {
            line.push(c);
            if !fits(&line) && line.chars().count() > 1 {
                line.pop();
                lines.push(std::mem::replace(&mut line, c.to_string()));
            }
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

impl Typed {
    pub fn new(width: f32, height: f32) -> Typed {
        Typed { drawing: Drawing::new(width, height), runs: Vec::new() }
    }

    /// `text` with its left end at `(x, y)` on the baseline, level.
    pub fn text(&mut self, text: &str, (x, y): (f32, f32), size: f32, bold: bool, color: Rgb) {
        if text.trim().is_empty() {
            return;
        }
        let text = written(text, &mut self.drawing.unlettered);
        let (w, cap, under) = (width(&text, size, bold), CAP * size, DESCENT * size);
        self.drawing.letters.push(Letter { text: text.clone(), height: cap, centre: (x + w / 2.0, y + (cap - under) / 2.0), half: (w / 2.0, (cap + under) / 2.0), angle: 0.0 });
        self.runs.push(Run { x, y, size, bold, color, text });
    }

    /// The page as a PDF file: its rules as lines, its lettering as text.
    pub fn pdf(&self, title: &str, subject: &str) -> Vec<u8> {
        let mut s = pdf::contents(&self.drawing);
        for r in &self.runs {
            let c = r.color;
            let _ = write!(s, "BT /F{} {:.2} Tf {:.3} {:.3} {:.3} rg {:.2} {:.2} Td <", if r.bold { 2 } else { 1 }, r.size, f32::from(c.0) / 255.0, f32::from(c.1) / 255.0, f32::from(c.2) / 255.0, r.x, r.y);
            for c in r.text.chars() {
                let _ = write!(s, "{:02X}", code(c).unwrap_or(b'?'));
            }
            s.push_str("> Tj ET\n");
        }
        pdf::document(&[(self.drawing.width, self.drawing.height, s)], &["Helvetica", "Helvetica-Bold"], title, subject, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths_are_the_faces_own_and_an_accent_adds_none() {
        // From the AFM: a digit is 556, the dollar sign 556, the comma and period 278.
        assert_eq!(width("$1,000.00", 1000.0, false), 556.0 * 7.0 + 278.0 * 2.0);
        assert_eq!(width("é", 10.0, false), width("e", 10.0, false));
        assert!(width("Price", 10.0, true) > width("Price", 10.0, false));
    }

    #[test]
    fn a_long_line_is_broken_at_its_spaces_and_a_long_word_where_it_must_be() {
        let lines = lines_of("one two three four five", 10.0, false, 45.0);
        assert!(lines.len() > 1 && lines.iter().all(|l| width(l, 10.0, false) <= 45.0));
        assert_eq!(lines.join(" "), "one two three four five");
        assert_eq!(lines_of(&"m".repeat(40), 10.0, false, 45.0).concat(), "m".repeat(40));
    }
}
