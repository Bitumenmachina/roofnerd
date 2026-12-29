//! A size as a yard writes it, read and set against the job's (call 538): 9', 9 ft, 9'-0", 108 in and the sheet's own
//! 9'-0" wall are one length; 4x8, 4' x 8' and 48x96 one sheet; 9x100 and 900 SF one roll.
//!
//! What a retailer's and a supply house's listings write was looked at on 2026-12-28: "2 in. x 6 in. x 92-5/8 in.",
//! "2x4x8", "4 ft. x 8 ft.", "1/2 in.". The shorter ways are trade usage; no published page of a yard's own quote was found.

/// What a size is a size of, which decides what a bare figure in it is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Of {
    /// A stick: its section in inches, its length in feet.
    Lumber,
    /// A sheet: so many feet by so many, so many inches thick.
    Sheet,
    /// A roll, a pail, a bag, a box: what is in it.
    Package,
}

/// What a size says, each part where it says it. Lengths are in inches, areas in square feet.
#[derive(Clone, Default, PartialEq, Debug)]
pub(crate) struct Says {
    section: Option<(f64, f64)>,
    length: Option<f64>,
    sheet: Option<(f64, f64)>,
    thick: Option<f64>,
    area: Option<f64>,
    gallons: Option<f64>,
    pounds: Option<f64>,
    treated: bool,
    /// It has a word that is no part of a size: "two weeks out".
    pub other_words: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Unit {
    None,
    Ft,
    In,
    Sf,
    Gal,
    Lb,
}

#[derive(Clone, PartialEq, Debug)]
enum Token {
    Figure { x: f64, unit: Unit, fraction: bool },
    By,
    Word(String),
}

/// The unit that begins a text, and how many letters it is: the marks, and the words a counter writes.
fn unit_at(text: &str) -> Option<(Unit, usize, f64)> {
    const WORDS: [(&str, Unit, f64); 27] = [
        ("sq. ft.", Unit::Sf, 1.0),
        ("sq ft", Unit::Sf, 1.0),
        ("sq. ft", Unit::Sf, 1.0),
        ("sqft", Unit::Sf, 1.0),
        ("sf", Unit::Sf, 1.0),
        ("squares", Unit::Sf, 100.0),
        ("square", Unit::Sf, 100.0),
        ("sq", Unit::Sf, 100.0),
        ("inches", Unit::In, 1.0),
        ("inch", Unit::In, 1.0),
        ("in.", Unit::In, 1.0),
        ("in", Unit::In, 1.0),
        ("\"", Unit::In, 1.0),
        ("\u{201d}", Unit::In, 1.0),
        ("feet", Unit::Ft, 1.0),
        ("foot", Unit::Ft, 1.0),
        ("ft.", Unit::Ft, 1.0),
        ("ft", Unit::Ft, 1.0),
        ("lf", Unit::Ft, 1.0),
        ("'", Unit::Ft, 1.0),
        ("\u{2019}", Unit::Ft, 1.0),
        ("gallon", Unit::Gal, 1.0),
        ("gal.", Unit::Gal, 1.0),
        ("gal", Unit::Gal, 1.0),
        ("pound", Unit::Lb, 1.0),
        ("lb", Unit::Lb, 1.0),
        ("#", Unit::Lb, 1.0),
    ];
    let found = WORDS.iter().find(|(w, _, _)| {
        text.strip_prefix(w).is_some_and(|rest| !w.ends_with(|c: char| c.is_alphabetic()) || !rest.starts_with(|c: char| c.is_alphabetic() && c != 'x' && c != 's'))
    })?;
    Some((found.1, found.0.len(), found.2))
}

/// A plain figure that begins a text: so many digits, with a point. Its length in the text too.
fn figure_at(text: &str) -> Option<(f64, usize)> {
    let n = text.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(text.len());
    let said = text[..n].trim_end_matches('.');
    said.starts_with(|c: char| c.is_ascii_digit() || c == '.').then(|| said.parse().ok()).flatten().map(|x| (x, said.len()))
}

/// 5/8, 7/16.
fn fraction_at(text: &str) -> Option<(f64, usize)> {
    let (a, n) = figure_at(text)?;
    let (b, m) = figure_at(text[n..].strip_prefix('/')?)?;
    (b > 0.0).then_some((a / b, n + 1 + m))
}

fn tokens(text: &str, of: Of) -> Vec<Token> {
    let text = text.to_lowercase().replace("''", "\"");
    let mut out: Vec<Token> = Vec::new();
    let mut rest = text.as_str();
    loop {
        // A lumber's grade is no size of it: #2.
        if let Some(grade) = rest.trim_start().strip_prefix('#') {
            rest = grade.trim_start_matches(|c: char| c.is_ascii_digit());
        }
        rest = rest.trim_start_matches(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '-' | '(' | ')' | ':'));
        let Some(first) = rest.chars().next() else { return out };
        if first.is_ascii_digit() || first == '.' {
            let (mut x, mut n, fraction) = match (fraction_at(rest), figure_at(rest)) {
                (Some((x, n)), _) => (x, n, true),
                (None, Some((x, n))) => (x, n, false),
                (None, None) => {
                    rest = &rest[1..];
                    continue;
                }
            };
            // 92-5/8 and 1 1/2 are one figure. After the x of a sheet, 8 7/16 is its length and how thick it is.
            if !fraction {
                let tail = &rest[n..];
                if let Some((more, m)) = tail.strip_prefix(['-', ' ']).and_then(fraction_at).filter(|_| !(of == Of::Sheet && out.last() == Some(&Token::By))) {
                    (x, n) = (x + more, n + 1 + m);
                }
            }
            rest = &rest[n..];
            let gap = rest.len() - rest.trim_start_matches([' ', '-']).len();
            let mut unit = Unit::None;
            if let Some((u, m, times)) = unit_at(&rest[gap..]) {
                (unit, x) = (u, x * times);
                rest = rest[gap + m..].trim_start_matches('s');
            }
            // The inches after the feet: 9'-0", 9 ft 6 in.
            if let (Unit::In, Some(Token::Figure { x: feet, unit: Unit::Ft, .. })) = (unit, out.last_mut()) {
                if x < 12.0 {
                    *feet += x / 12.0;
                    continue;
                }
            }
            out.push(Token::Figure { x, unit, fraction });
        } else if matches!(first, 'x' | '×') && !rest[first.len_utf8()..].starts_with(|c: char| c.is_alphabetic()) {
            out.push(Token::By);
            rest = &rest[first.len_utf8()..];
        } else {
            let n = rest.find(|c: char| !c.is_alphanumeric()).filter(|n| *n > 0).unwrap_or(first.len_utf8().max(if first.is_alphanumeric() { rest.len() } else { 0 }));
            let word = &rest[..n];
            if word == "by" {
                out.push(Token::By);
            } else if word.chars().any(char::is_alphanumeric) {
                out.push(Token::Word(word.to_string()));
            }
            rest = &rest[n..];
        }
    }
}

/// A bare figure for a stick's length: 9 is feet, 92-5/8 inches.
fn stick(x: f64, unit: Unit) -> f64 {
    match unit {
        Unit::In => x,
        Unit::None if x > 40.0 => x,
        _ => x * 12.0,
    }
}

/// Read a size.
/// A window's or a door's width and height in inches as a yard writes them: 3'-0" x 6'-8", 3-0 x 6-8, 36 x 80, 3068. A figure with
/// no unit is feet to 12 and inches over it. None where the words give no two.
pub(crate) fn width_and_height(text: &str) -> Option<(f64, f64)> {
    let all = tokens(text, Of::Sheet);
    let figure = |t: &Token| if let Token::Figure { x, unit, .. } = t { Some((*x, *unit)) } else { None };
    let Some(at) = all.iter().position(|t| *t == Token::By) else {
        // 3068: 3 ft 0 by 6 ft 8.
        let mut its = all.iter().filter_map(figure).filter(|(x, u)| *u == Unit::None && x.fract() == 0.0 && (1000.0..10_000.0).contains(x));
        let (x, _) = its.next().filter(|_| all.iter().filter_map(figure).count() == 1)?;
        let side = |two: f64| (two / 10.0).floor() * 12.0 + two % 10.0;
        return Some((side((x / 100.0).floor()), side(x % 100.0)));
    };
    let side = |its: &[(f64, Unit)]| match its {
        [(x, Unit::Ft)] => Some(x * 12.0),
        [(x, Unit::In)] => Some(*x),
        [(x, Unit::None)] => Some(if *x <= 12.0 { x * 12.0 } else { *x }),
        [(feet, Unit::None), (inches, Unit::None)] if *inches < 12.0 => Some(feet * 12.0 + inches),
        _ => None,
    };
    let before: Vec<_> = all[..at].iter().rev().map_while(figure).collect::<Vec<_>>().into_iter().rev().collect();
    let after: Vec<_> = all[at + 1..].iter().map_while(figure).collect();
    Some((side(&before)?, side(&after)?))
}

pub(crate) fn read(text: &str, of: Of) -> Says {
    /// What may stand in a size and says nothing of it.
    const WITH_A_SIZE: [&str; 25] = ["wall", "walls", "stud", "studs", "long", "length", "lengths", "precut", "pc", "pcs", "piece", "sheet", "sheets", "roll", "rolls", "pail", "pails", "bag", "bags", "box", "boxes", "thick", "tall", "size", "of"];
    let all = tokens(text, of);
    let mut says = Says::default();
    let mut i = 0;
    while i < all.len() {
        let Token::Figure { x, unit, fraction } = all[i] else {
            if let Token::Word(w) = &all[i] {
                if w == "treated" || w == "pt" {
                    says.treated = true;
                } else if !WITH_A_SIZE.contains(&w.as_str()) {
                    says.other_words = true;
                }
            }
            i += 1;
            continue;
        };
        // Figures with an x between them, together.
        let mut its = vec![(x, unit, fraction)];
        while let (Some(Token::By), Some(Token::Figure { x, unit, fraction })) = (all.get(i + 1), all.get(i + 2)) {
            its.push((*x, *unit, *fraction));
            i += 2;
        }
        i += 1;
        match (of, its.as_slice()) {
            (Of::Lumber, [(a, ua, _), (b, ub, _), more @ ..]) => {
                if *ua == Unit::Ft || *ub == Unit::Ft {
                    says.other_words = true;
                    continue;
                }
                says.section = Some((*a, *b));
                if let [(l, unit, _)] = more {
                    says.length = Some(stick(*l, *unit));
                }
            }
            (Of::Lumber, [(l, unit, _)]) => match unit {
                Unit::None | Unit::Ft | Unit::In if says.length.is_none() => says.length = Some(stick(*l, *unit)),
                // 9-0: nine feet and no inches.
                Unit::None if *l < 12.0 => says.length = says.length.map(|x| x + l),
                _ => says.other_words = true,
            },
            (Of::Sheet, [_, _, ..]) => {
                // Of three, the one under two inches is how thick it is.
                let thick = (its.len() > 2).then(|| its.iter().position(|(x, unit, fraction)| *fraction || (*unit == Unit::In || *unit == Unit::None) && *x < 2.0)).flatten();
                if let Some(at) = thick {
                    says.thick = Some(its.remove(at).0);
                }
                if let [(a, ua, _), (b, ub, _)] = its.as_slice() {
                    let bare_inches = *ua == Unit::None && *ub == Unit::None && *a > 16.0 && *b > 16.0;
                    let side = |x: f64, unit: Unit| if unit == Unit::In || bare_inches { x } else { x * 12.0 };
                    let (a, b) = (side(*a, *ua), side(*b, *ub));
                    says.sheet = Some((a.min(b), a.max(b)));
                    says.area = Some(a * b / 144.0);
                }
            }
            (Of::Sheet, [(x, unit, fraction)]) => match unit {
                Unit::In => says.thick = Some(*x),
                Unit::None if *fraction => says.thick = Some(*x),
                Unit::Sf => says.area = Some(*x),
                Unit::Ft => says.length = Some(*x * 12.0),
                _ => says.other_words = true,
            },
            (Of::Package, [(a, ua, _), (b, ub, _), ..]) => {
                let side = |x: f64, unit: Unit| if unit == Unit::In { x } else { x * 12.0 };
                let (a, b) = (side(*a, *ua), side(*b, *ub));
                says.area = Some(a * b / 144.0);
                says.length = Some(a.max(b));
            }
            (Of::Package, [(x, unit, _)]) => match unit {
                Unit::Ft => says.length = Some(*x * 12.0),
                Unit::Sf => says.area = Some(*x),
                Unit::Gal => says.gallons = Some(*x),
                Unit::Lb => says.pounds = Some(*x),
                // How wide a roll of tape is, how thick a membrane: not how much is on it.
                _ => {}
            },
            (_, []) => {}
        }
    }
    says
}

impl Says {
    /// Whether it says a size at all: for a stick, how long.
    pub fn any(&self, of: Of) -> bool {
        match of {
            Of::Lumber => self.length.is_some(),
            Of::Sheet => self.sheet.is_some() || self.thick.is_some() || self.area.is_some() || self.length.is_some(),
            Of::Package => self.length.is_some() || self.area.is_some() || self.gallons.is_some() || self.pounds.is_some(),
        }
    }

    /// Two readings of one thing together: what the first does not say, the second does.
    pub fn or(self, other: Says) -> Says {
        // A sheet's own measure stands whole: its area is worked from it.
        let area = if self.sheet.is_some() || self.length.is_some() { self.area } else { self.area.or(other.area) };
        Says {
            section: self.section.or(other.section),
            length: self.length.or(other.length),
            sheet: self.sheet.or(other.sheet),
            thick: self.thick.or(other.thick),
            area,
            gallons: self.gallons.or(other.gallons),
            pounds: self.pounds.or(other.pounds),
            treated: self.treated || other.treated,
            other_words: self.other_words || other.other_words,
        }
    }

    /// Whether a yard's size can be the job's: nothing both say differs. A sixteenth of an inch in a length or a sheet, and one
    /// in a hundred of what is on a roll (3 ft by 167 ft is sold as 500 SF), are the same.
    pub fn can_be(&self, ours: &Says) -> bool {
        let same = |a: Option<f64>, b: Option<f64>, near: f64| a.zip(b).is_none_or(|(a, b)| (a - b).abs() <= near + 1e-9);
        let part = |a: Option<f64>, b: Option<f64>| a.zip(b).is_none_or(|(a, b)| (a - b).abs() <= 0.01 * b + 1e-9);
        let pair = |a: Option<(f64, f64)>, b: Option<(f64, f64)>| a.zip(b).is_none_or(|((a, b), (c, d))| (a - c).abs() < 0.07 && (b - d).abs() < 0.07);
        // What a roll holds by its area says all its length does.
        let length = if self.area.is_some() && ours.area.is_some() { true } else { same(self.length, ours.length, 0.07) || part(self.length, ours.length) && ours.length.is_some_and(|l| l > 480.0) };
        // How long a sheet is, where that is all that is said of it.
        let long = self.sheet.is_some() || same(self.length, ours.sheet.map(|s| s.1), 0.07);
        length && long && pair(self.section, ours.section) && pair(self.sheet, ours.sheet) && same(self.thick, ours.thick, 0.01) && part(self.area, ours.area) && part(self.gallons, ours.gallons) && part(self.pounds, ours.pounds)
    }

    /// Whether the two have anything to be set against each other by.
    pub fn against(&self, ours: &Says) -> bool {
        let both = |a: bool, b: bool| a && b;
        both(self.length.is_some(), ours.length.is_some())
            || both(self.length.is_some(), ours.sheet.is_some())
            || both(self.area.is_some(), ours.area.is_some())
            || both(self.sheet.is_some(), ours.sheet.is_some())
            || both(self.thick.is_some(), ours.thick.is_some())
            || both(self.gallons.is_some(), ours.gallons.is_some())
            || both(self.pounds.is_some(), ours.pounds.is_some())
            || both(self.section.is_some(), ours.section.is_some())
    }
}

/// How much is in one of what a thing is bought by, as the job has it: from what it is ordered at (900 SF/roll), or from the
/// words that say where that is from ("bought by the 250 ft roll", "the 4.5 gal pail", "a 50 lb bag"). What a bag or a pail
/// covers is no size of it. With it, how it is said.
pub(crate) fn package(by: &str, order: &crate::components::Order) -> Option<(Says, String)> {
    let mut by = crate::units::unit_meant(by).to_lowercase();
    // One of a counted thing, by how long it is: "a 10 ft piece lapped 2 in" (call 542).
    let piece = crate::units::counted_by(&by);
    if piece {
        by = "piece".to_string();
    } else if !["sheet", "roll", "pail", "bag", "box", "carton"].contains(&by.as_str()) {
        return None;
    }
    if let (Some(x), Some((measure, per))) = (order.factor.value, order.factor.unit.split_once('/')) {
        let is_size = matches!(by.as_str(), "sheet" | "roll" | "box" | "carton") && crate::units::same_unit_word(per, &by);
        let measure = crate::units::unit_word(measure);
        let said = |unit: &str| format!("{} {unit} {by}", crate::view::num(x));
        match (is_size, measure) {
            (true, Some("SF")) => return Some((Says { area: Some(x), ..Says::default() }, said("SF"))),
            (true, Some("SQ")) => return Some((Says { area: Some(x * 100.0), ..Says::default() }, said("SQ"))),
            (true, Some("LF")) => return Some((Says { length: Some(x * 12.0), ..Says::default() }, said("ft"))),
            _ => {}
        }
    }
    // The figure and its unit that stand right before the word.
    let words = tokens(&order.factor.source, Of::Package);
    let in_words = words.windows(2).find_map(|w| match w {
        [Token::Figure { unit, .. }, _] if piece && *unit != Unit::Ft => None,
        [Token::Figure { x, unit, .. }, Token::Word(word)] if *word == by => {
            let (says, unit) = match unit {
                Unit::Ft => (Says { length: Some(x * 12.0), ..Says::default() }, "ft"),
                Unit::Sf => (Says { area: Some(*x), ..Says::default() }, "SF"),
                Unit::Gal => (Says { gallons: Some(*x), ..Says::default() }, "gal"),
                Unit::Lb => (Says { pounds: Some(*x), ..Says::default() }, "lb"),
                _ => return None,
            };
            Some((says, format!("{} {unit} {by}", crate::view::num(*x))))
        }
        _ => None,
    });
    in_words.or_else(|| {
        let (x, (measure, per)) = (order.factor.value?, order.factor.unit.split_once('/')?);
        (piece && crate::units::counted_by(per) && crate::units::unit_word(measure) == Some("LF")).then(|| (Says { length: Some(x * 12.0), ..Says::default() }, format!("{} ft piece", crate::view::num(x))))
    })
}

/// Whether some words are how much is in one of what a thing is bought by, as `package` says it: "900 SF roll".
pub(crate) fn is_a_package(part: &str) -> bool {
    let words: Vec<&str> = part.split(' ').collect();
    matches!(words.as_slice(), [x, "SF" | "SQ" | "ft" | "gal" | "lb", "roll" | "pail" | "bag" | "box" | "carton" | "piece"] if x.replace(',', "").parse::<f64>().is_ok())
}

/// Whether a cell reads as a size and nothing else, under whatever head it stands: a figure with its unit, or figures with an x
/// between them ("4x12", "12 ft", "4.5 gal").
pub(crate) fn is_a_size(text: &str, of: Of) -> bool {
    marked(text) && !read(text, of).other_words
}

/// Whether a text has a figure with its unit, or figures with an x between them.
pub(crate) fn marked(text: &str) -> bool {
    let all = tokens(text, Of::Sheet);
    all.iter().any(|t| matches!(t, Token::Figure { unit, .. } if *unit != Unit::None)) || all.windows(3).any(|w| matches!(w, [Token::Figure { .. }, Token::By, Token::Figure { .. }]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_opening_is_its_width_and_height() {
        for w in ["3'-0\" x 6'-8\"", "3-0 x 6-8", "36 x 80", "36\" x 80\"", "3068", "3' 0\" × 6' 8\"", "3 ft x 80 in"] {
            assert_eq!(width_and_height(w), Some((36.0, 80.0)), "{w}");
        }
        for w in ["casement", "", "36", "two weeks", "includes 10 % waste"] {
            assert_eq!(width_and_height(w), None, "{w}");
        }
    }

    #[test]
    fn a_stick_is_one_length_however_it_is_written() {
        let nine = read("9'-0\" wall", Of::Lumber);
        for w in ["9'", "9 ft", "9'-0\"", "108 in", "9 ft wall", "108\"", "9", "2x6x9", "2x6 9'", "2x6-9", "9-0", "2 in. x 6 in. x 9 ft.", "9' 0\"", "9ft."] {
            let r = read(w, Of::Lumber);
            assert!(r.any(Of::Lumber) && !r.other_words && r.can_be(&nine), "{w}: {r:?}");
        }
        for w in ["8'", "9'-6\"", "104-5/8 in", "2x6x104-5/8", "104 5/8\"", "10"] {
            assert!(!read(w, Of::Lumber).can_be(&nine), "{w}: {:?}", read(w, Of::Lumber));
        }
        assert!(!read("2x4x9", Of::Lumber).can_be(&read("2x6, 9 ft", Of::Lumber)));
        assert!(!read("2x6", Of::Lumber).any(Of::Lumber));
        assert!(read("two weeks out", Of::Lumber).other_words && read("52 cuts from 8 ft", Of::Lumber).other_words);
    }

    #[test]
    fn a_sheet_is_its_two_sides_and_how_thick() {
        let ours = read("4x8, 1/2 in", Of::Sheet);
        for w in ["4x8", "4' x 8'", "48x96", "1/2x4x8", "4x8x1/2", "4 ft. x 8 ft. x 1/2 in.", "4x8 1/2", "8x4", "1/2 in"] {
            assert!(read(w, Of::Sheet).can_be(&ours) && read(w, Of::Sheet).any(Of::Sheet), "{w}: {:?}", read(w, Of::Sheet));
        }
        for w in ["4x12", "4x9 7/16", "4x8, 5/8 in", "5/8", "4'x10'", "48x120"] {
            assert!(!read(w, Of::Sheet).can_be(&ours), "{w}");
        }
    }

    #[test]
    fn a_rolls_a_pails_and_a_bags_size_is_what_is_in_it() {
        let of = |unit: &str, x: f64, source: &str| crate::components::Order { unit: "x".into(), factor: crate::value::Val { value: Some(x), unit: unit.into(), status: crate::value::Status::Assumed, source: source.into() }, round_up: false };
        let (wrap, said) = package("roll", &of("SF/roll", 900.0, "")).unwrap();
        assert_eq!(said, "900 SF roll");
        assert!(read("9x100", Of::Package).can_be(&wrap) && read("9' x 100' roll", Of::Package).can_be(&wrap) && !read("9x150", Of::Package).can_be(&wrap));
        let (tape, said) = package("roll", &of("roll/SF", 0.00148, "370 ft of joint tape; bought by the 250 ft roll: a sheet")).unwrap();
        assert_eq!(said, "250 ft roll");
        assert!(read("250'", Of::Package).can_be(&tape) && !read("500 ft roll", Of::Package).can_be(&tape));
        assert_eq!(package("pail", &of("pail/SF", 0.002, "9.4 gal; bought by the 4.5 gal pail: a maker")).unwrap().1, "4.5 gal pail");
        // What a bag covers is not its size; the pounds in it are.
        assert_eq!(package("bag", &of("SF/bag", 85.0, "85 to 95 SF to a 50 lb bag")).unwrap().1, "50 lb bag");
        assert!(package("bag", &of("SF/bag", 39.9, "39.9 SF the most one bag covers")).is_none());
        assert!(package("gal", &of("SF/gal", 200.0, "")).is_none());
    }
}
