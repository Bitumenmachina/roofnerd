//! The bid request's own words (contract 501F): the Ref a spreadsheet leaves alone, what a row is still to have checked, how
//! much of it there is as its trade writes it, and what stood in those places on a request sent before, which reads back still.
//!
//! Ours.

use crate::export::by_size::at_the_counter;

/// The request's second row, and the same before the Ref was explained on it.
pub(crate) const SAYS: &str = "Scope and quantities. Price each row, or write one Total. None of our prices or hours are in this list. Ref: our line; leave as is.";
pub(crate) const SAID_BEFORE: &str = "Scope and quantities. Price each row, or write one Total. None of our prices or hours are in this list.";

/// What a row's Note says where its thing is in the list to verify. What there is to verify is the builder's list.
pub(crate) const VERIFY: &str = "verify on site";

/// What a row's Note says where its thing is drawn and we have nothing priced on it (contract 533E point 7).
pub(crate) const NO_PRICE: &str = "no price of ours";

/// What heads the fixtures that are on the system a request is cut to, and are priced on another's.
pub(crate) fn priced_on(system: &str) -> String {
    format!("Priced on the request for {system}, not here:")
}

/// What the job has none of, in a sentence: each a line and where it is.
pub(super) fn none_of(lines: &[(String, String)]) -> String {
    let on = |(line, place): &(String, String)| if place == "the job" { line.clone() } else { format!("{line} on {place}") };
    match lines {
        [one] => format!("There is no {}, so it has no row to price.", on(one)),
        all => format!("There is none of these on the job, so they have no row to price: {}.", all.iter().map(on).collect::<Vec<_>>().join("; ")),
    }
}

/// A row's quantity as its trade writes it: the yard's rule (`at_the_counter`), a count, a roll and a sheet whole and rounded up
/// once, a length and an area to two places. Concrete too is to two places: a truck is ordered for the pour, not for the footing.
pub(super) fn quantity(worked: f64, unit: &str) -> f64 {
    at_the_counter(worked, if crate::tables::list_unit(unit) == "CY" { "" } else { unit }).0
}

/// Letters some spreadsheets have no place for, written with those every one has: "½" is "1/2", "×" is "x".
fn plain_letters(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        let part = match c {
            '½' => "1/2",
            '¼' => "1/4",
            '¾' => "3/4",
            '⅛' => "1/8",
            '⅜' => "3/8",
            '⅝' => "5/8",
            '⅞' => "7/8",
            '⅓' => "1/3",
            '⅔' => "2/3",
            _ => "",
        };
        match c {
            _ if !part.is_empty() => {
                // "2½" is "2 1/2".
                if out.ends_with(|c: char| c.is_ascii_digit()) {
                    out.push(' ');
                }
                out.push_str(part);
            }
            '×' => out.push('x'),
            '\u{2013}' | '\u{2014}' | '\u{2212}' => out.push('-'),
            '\u{201c}' | '\u{201d}' | '\u{201e}' | '\u{2033}' => out.push('"'),
            '\u{2018}' | '\u{2019}' | '\u{2032}' => out.push('\''),
            '\u{a0}' => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// A line's Ref on the request: "No. 4: Gypsum board". It opens with a word, so that no spreadsheet makes a date, a time or a sum
/// of it, and has no quotes round the line, which one curls or drops.
pub(super) fn reference(number: &str, line: &str) -> String {
    format!("No. {number}: {}", plain_letters(line).split_whitespace().collect::<Vec<_>>().join(" "))
}

/// The thing and the line a Ref names: as `reference` writes it.
pub(super) fn read(text: &str) -> Option<(String, String)> {
    let t = text.trim();
    t.get(..3).filter(|w| w.eq_ignore_ascii_case("no."))?;
    let (number, line) = t[3..].split_once(':')?;
    let (number, line) = (number.trim(), line.trim());
    (!number.is_empty() && !line.is_empty() && !number.contains(char::is_whitespace)).then(|| (number.to_string(), line.to_string()))
}

/// A Ref whose quotes are gone or not in pairs: its first word, and the rest. Only for a word that is a thing of the job's, and a
/// line that thing has: "4 extra boxes" reads so too.
pub(crate) fn loosely(text: &str) -> Option<(String, String)> {
    let t = plain_letters(text).replace('"', " ");
    let t = t.trim();
    read(t).or_else(|| t.split_once(char::is_whitespace).map(|(on, line)| (on.to_string(), line.trim().to_string()))).filter(|(_, line)| !line.is_empty())
}

/// A line as two Refs to it are compared: no quotes, no capitals, one space where there are more, in letters every spreadsheet has.
pub(crate) fn same_line(a: &str, b: &str) -> bool {
    let key = |t: &str| plain_letters(t).replace(['"', '\''], "").to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ");
    key(a) == key(b)
}

/// Whether his words are ours but for letters lost on the way: "Backer board ? in" for "Backer board ½ in". Only a letter past
/// the plain ones is lost, and only to a question mark or the mark for a letter not known.
pub(crate) fn lost_letters(ours: &str, his: &str) -> bool {
    let one = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
    let (ours, his) = (one(ours), one(his));
    if ours.is_ascii() || ours.chars().count() != his.chars().count() {
        return false;
    }
    let mut lost = 0;
    ours.chars().zip(his.chars()).all(|(o, h)| {
        let gone = !o.is_ascii() && matches!(h, '?' | '\u{fffd}');
        lost += usize::from(gone);
        gone || o == h
    }) && lost > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ref_reads_back_as_it_was_written() {
        for (line, written) in [("Gypsum board", "No. 4: Gypsum board"), ("Backer board ½ in × 3 ft", "No. 4: Backer board 1/2 in x 3 ft"), ("Trim: 1½ in", "No. 4: Trim: 1 1/2 in"), ("30", "No. 4: 30")] {
            assert_eq!(reference("4", line), written);
            let (on, back) = read(written).unwrap();
            assert!(on == "4" && same_line(line, &back), "{line}: {back}");
        }
        for not in ["No. 4", "No. : x", "No. 4 5: x", "Note 4: x", "4: x", "", "n", "é. 4: x"] {
            assert_eq!(read(not), None, "{not}");
        }
    }

    #[test]
    fn only_a_letter_a_spreadsheet_cannot_keep_is_lost() {
        assert!(lost_letters("Board ½ in × 3 ft", "Board ? in ? 3 ft") && lost_letters("2½ story", "2\u{fffd} story"));
        for (ours, his) in [("Board", "Boar?"), ("Board ½ in", "Board ½ in"), ("Board ½ in", "Board ¼ in"), ("Board ½ in", "Tile ? in"), ("Board ½ in", "Board ? in, two")] {
            assert!(!lost_letters(ours, his), "{ours} / {his}");
        }
    }

    #[test]
    fn a_quantity_is_whole_or_to_two_places() {
        for (worked, unit, written) in [(0.4981, "roll", 1.0), (251.5576, "SF", 251.56), (3.9506, "CY", 3.95), (14.0, "EA", 14.0), (0.0031, "SF", 0.0031)] {
            assert_eq!(quantity(worked, unit), written, "{worked} {unit}");
        }
    }
}
