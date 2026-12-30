//! Units. US measurements, entered the way the drawing or the tape gives them.
//!
//! A length is held exactly as it was entered, in one of three units:
//!
//! * `ft`: decimal feet. `25.5 ft`.
//! * `in`: inches. `306 in`, `19 1/2 in`.
//! * `ft-in`: feet and inches. `25' 6 1/2"`, held as the pair `[25, 6.5]`.
//!
//! Nothing is converted when a value is entered, shown or saved. A value is converted to
//! feet only inside arithmetic, and the derived figure's formula says so (`÷ 12`).
//! Halves down to sixty-fourths of an inch are exact in a 64-bit number, so `25' 6 1/2"`
//! and `306.5 in` are the same length to the last bit.
//!
//! A unit this program does not know is refused by name. It is never read as feet, and
//! neither is a number with no unit. Metric is not taken (PROPOSALS.md).

use serde::de::{self, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub const FT: &str = "ft";
pub const IN: &str = "in";
pub const FT_IN: &str = "ft-in";
/// Pitch: inches of rise for every 12 inches of run.
pub const PITCH: &str = "in/12";

/// The number part of an entered length. Which it is goes with the unit beside it:
/// one number for `ft` or `in`, a pair for `ft-in`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Len {
    /// A plain number of feet or of inches.
    One(f64),
    /// `[whole feet, inches]`. Both carry the sign of the whole length.
    FtIn([f64; 2]),
}

impl Serialize for Len {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Len::One(x) => x.serialize(s),
            Len::FtIn(pair) => pair.serialize(s),
        }
    }
}

impl<'de> Deserialize<'de> for Len {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Len;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a length: one number, or [feet, inches]")
            }
            fn visit_f64<E>(self, v: f64) -> Result<Len, E> {
                Ok(Len::One(v))
            }
            fn visit_i64<E>(self, v: i64) -> Result<Len, E> {
                Ok(Len::One(v as f64))
            }
            fn visit_u64<E>(self, v: u64) -> Result<Len, E> {
                Ok(Len::One(v as f64))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Len, A::Error> {
                let wrong = || de::Error::custom("a feet-and-inches length is exactly two numbers: [feet, inches]");
                let feet: f64 = seq.next_element()?.ok_or_else(wrong)?;
                let inches: f64 = seq.next_element()?.ok_or_else(wrong)?;
                if seq.next_element::<de::IgnoredAny>()?.is_some() {
                    return Err(wrong());
                }
                Ok(Len::FtIn([feet, inches]))
            }
        }
        d.deserialize_any(V)
    }
}

/// Metric units by the names people give them. Named so the refusal can say what it is.
const METRIC: [&str; 20] = [
    "m", "mm", "cm", "dm", "km", "meter", "meters", "metre", "metres", "millimeter", "millimeters", "millimetre", "millimetres", "centimeter", "centimeters", "centimetre", "centimetres", "sqm", "m2", "m²",
];

/// The sentence refusing a unit a length cannot be in. `taken` is what the field takes.
pub fn refuse_length_unit(unit: &str, taken: &str) -> String {
    let u = unit.trim();
    if u.is_empty() {
        return format!("has no unit; say which it is ({taken}). A number with no unit is never read as feet");
    }
    if METRIC.contains(&u.to_lowercase().as_str()) {
        return format!("is in {unit:?}, which is metric; this program takes US measurements only ({taken}) and does not convert metric");
    }
    format!("is in {unit:?}, which is not a unit this program knows; it takes {taken} and reads nothing else as feet")
}

const SCALAR_UNITS: &str = "\"ft\", \"in\" or \"ft-in\"";
const COORD_UNITS: &str = "\"ft\" or \"in\"";

impl Len {
    /// This length in feet, for arithmetic. Fails with the reason if the unit is not one
    /// this program knows, or the number does not suit the unit.
    pub fn feet(&self, unit: &str) -> Result<f64, String> {
        match (unit, self) {
            (FT, Len::One(x)) => Ok(*x),
            (IN, Len::One(x)) => Ok(*x / 12.0),
            (FT_IN, Len::FtIn([feet, inches])) => {
                if !feet.is_finite() || !inches.is_finite() {
                    return Err("is not a usable number".into());
                }
                if feet.fract() != 0.0 {
                    return Err(format!("has {feet} for its feet; in a feet-and-inches length the feet are a whole number and the rest goes in the inches"));
                }
                if inches.abs() >= 12.0 {
                    return Err(format!("has {inches} for its inches; in a feet-and-inches length the inches are less than 12"));
                }
                if (*feet > 0.0 && *inches < 0.0) || (*feet < 0.0 && *inches > 0.0) {
                    return Err("has feet and inches of opposite signs; a length below zero carries the minus on both".into());
                }
                // Through inches, so 25' 6 1/2" and 306.5 in are the same number of feet.
                Ok((*feet * 12.0 + *inches) / 12.0)
            }
            (FT | IN, Len::FtIn(_)) => Err(format!("is a [feet, inches] pair but its unit is {unit:?}; the unit for a pair is \"ft-in\"")),
            (FT_IN, Len::One(_)) => Err("has the unit \"ft-in\" but is a single number; write it as [feet, inches]".into()),
            _ => Err(refuse_length_unit(unit, SCALAR_UNITS)),
        }
    }
}

/// Is this a unit a single length can be entered in? Checked even when the value itself
/// is Unknown, so the unit waiting for it is a real one.
pub fn scalar_unit(unit: &str) -> Result<(), String> {
    match unit {
        FT | IN | FT_IN => Ok(()),
        _ => Err(refuse_length_unit(unit, SCALAR_UNITS)),
    }
}

/// What plan coordinates in this unit are divided by to give feet. Coordinates are plain
/// numbers in feet or in inches; feet-and-inches is for a single dimension.
pub fn coord_divisor(unit: &str) -> Result<f64, String> {
    match unit {
        FT => Ok(1.0),
        IN => Ok(12.0),
        FT_IN => Err("is in \"ft-in\"; plan coordinates are plain numbers in \"ft\" or \"in\"".into()),
        _ => Err(refuse_length_unit(unit, COORD_UNITS)),
    }
}

/// How a derived figure's formula names a length it converts: nothing for feet, `÷ 12`
/// for inches, the sum for feet and inches.
pub fn to_feet_text(name: &str, unit: &str) -> String {
    match unit {
        IN => format!("{name} ÷ 12"),
        FT_IN => format!("{name} (feet + inches ÷ 12)"),
        _ => name.to_string(),
    }
}

// ---- Showing ----

/// Inches as a tape reads them: a whole number and a fraction when the figure is an exact
/// sixty-fourth, a decimal otherwise. No sign.
fn inches_text(x: f64) -> String {
    let whole = x.floor();
    let sixty_fourths = (x - whole) * 64.0;
    if sixty_fourths == 0.0 || sixty_fourths.fract() != 0.0 || whole >= 1.0e15 {
        return format!("{x}");
    }
    let (mut n, mut d) = (sixty_fourths as u32, 64u32);
    while n % 2 == 0 {
        n /= 2;
        d /= 2;
    }
    if whole == 0.0 {
        format!("{n}/{d}")
    } else {
        format!("{whole} {n}/{d}")
    }
}

/// An entered length as text, in the unit it was entered in.
pub fn show_length(len: &Len, unit: &str) -> String {
    match (unit, len) {
        (IN, Len::One(x)) => format!("{}{} in", if *x < 0.0 { "-" } else { "" }, inches_text(x.abs())),
        (FT_IN, Len::FtIn([feet, inches])) => {
            let minus = if *feet < 0.0 || *inches < 0.0 { "-" } else { "" };
            // 25' 0 1/2", not 25' 1/2": after feet, the whole inches are written even when none.
            let inch = inches_text(inches.abs());
            let inch = if inches.abs() > 0.0 && inches.abs() < 1.0 && inch.contains('/') { format!("0 {inch}") } else { inch };
            format!("{minus}{}' {inch}\"", feet.abs())
        }
        // Adding zero shows a "-0" from a file as plain 0.
        (_, Len::One(x)) => format!("{} {unit}", *x + 0.0).trim().to_string(),
        (_, Len::FtIn([feet, inches])) => format!("[{feet}, {inches}] {unit}").trim().to_string(),
    }
}

// ---- Reading what an estimator types ----

/// Marks and fractions as they arrive pasted from a drawing, turned into the plain ones.
fn plain(text: &str) -> String {
    let mut out = String::new();
    for c in text.trim().chars() {
        match c {
            '\u{2032}' | '\u{2019}' | '\u{2018}' => out.push('\''),
            '\u{2033}' | '\u{201D}' | '\u{201C}' => out.push('"'),
            '\u{00BD}' => out.push_str(" 1/2"),
            '\u{00BC}' => out.push_str(" 1/4"),
            '\u{00BE}' => out.push_str(" 3/4"),
            '\u{215B}' => out.push_str(" 1/8"),
            '\u{215C}' => out.push_str(" 3/8"),
            '\u{215D}' => out.push_str(" 5/8"),
            '\u{215E}' => out.push_str(" 7/8"),
            '\u{2212}' | '\u{2013}' => out.push('-'),
            c => out.extend(c.to_lowercase()),
        }
    }
    // Two apostrophes are an inch mark typed the long way.
    out.replace("''", "\"").trim().to_string()
}

struct Scan<'a> {
    s: &'a [u8],
    at: usize,
}

impl<'a> Scan<'a> {
    fn new(s: &'a str) -> Scan<'a> {
        Scan { s: s.as_bytes(), at: 0 }
    }
    fn peek(&self) -> Option<u8> {
        self.s.get(self.at).copied()
    }
    fn done(&self) -> bool {
        self.at >= self.s.len()
    }
    fn spaces(&mut self) {
        while self.peek() == Some(b' ') {
            self.at += 1;
        }
    }
    fn eat(&mut self, c: u8) -> bool {
        if self.peek() == Some(c) {
            self.at += 1;
            true
        } else {
            false
        }
    }
    fn digits(&mut self) -> &'a str {
        let start = self.at;
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.at += 1;
        }
        std::str::from_utf8(&self.s[start..self.at]).unwrap_or("")
    }
    fn letters(&mut self) -> &'a str {
        let start = self.at;
        while self.peek().is_some_and(|c| c.is_ascii_alphabetic() || c == b'.') {
            self.at += 1;
        }
        std::str::from_utf8(&self.s[start..self.at]).unwrap_or("")
    }

    /// `n/d` where d is 2, 4, 8, 16, 32 or 64 and the fraction is less than one.
    /// Call with the scanner on the numerator's first digit.
    fn fraction(&mut self, numerator: &str) -> Result<f64, String> {
        let d = self.digits();
        let (n, d): (u32, u32) = match (numerator.parse(), d.parse()) {
            (Ok(n), Ok(d)) => (n, d),
            _ => return Err("has a fraction that is not two whole numbers".into()),
        };
        if ![2, 4, 8, 16, 32, 64].contains(&d) {
            return Err(format!("has the fraction {n}/{d}; a fraction is in halves, quarters, eighths, sixteenths, thirty-seconds or sixty-fourths. Write anything else as a decimal"));
        }
        if n == 0 || n >= d {
            return Err(format!("has the fraction {n}/{d}; a fraction is more than nothing and less than one"));
        }
        Ok(f64::from(n) / f64::from(d))
    }

    /// A plain number as an estimator writes one: `25`, `25.5`, `.5`, `1/2`, `6 1/2`,
    /// `6-1/2`. No exponents, no thousands commas. Returns the number and whether it
    /// was written with a decimal point.
    fn quantity(&mut self) -> Result<(f64, bool), String> {
        let start = self.at;
        let whole = self.digits();
        if self.peek() == Some(b'/') && !whole.is_empty() {
            self.at += 1;
            return Ok((self.fraction(whole)?, false));
        }
        let mut decimal = false;
        if self.peek() == Some(b'.') {
            self.at += 1;
            decimal = true;
            let after = self.digits();
            if whole.is_empty() && after.is_empty() {
                return Err("is not a number".into());
            }
        } else if whole.is_empty() {
            return Err("is not a number".into());
        }
        let text = std::str::from_utf8(&self.s[start..self.at]).unwrap_or("");
        let mut x: f64 = text.parse().map_err(|_| "is not a number".to_string())?;
        if !x.is_finite() {
            return Err("is not a usable number".into());
        }
        // Written as something, held as nothing: too small for a 64-bit number.
        if x == 0.0 && text.bytes().any(|c| (b'1'..=b'9').contains(&c)) {
            return Err("is too small a number to hold; it would be stored as zero".into());
        }
        // A fraction after a whole number: "6 1/2" or "6-1/2".
        let save = self.at;
        if self.eat(b' ') || self.eat(b'-') {
            self.spaces();
            let n = self.digits();
            if !n.is_empty() && self.peek() == Some(b'/') {
                if decimal {
                    return Err("has both a decimal point and a fraction; use one or the other".into());
                }
                self.at += 1;
                x += self.fraction(n)?;
                return Ok((x, false));
            }
            self.at = save;
        }
        Ok((x, decimal))
    }
}

#[derive(PartialEq)]
enum Mark {
    Feet,
    Inches,
    None,
}

fn mark(scan: &mut Scan, whole_text: &str) -> Result<Mark, String> {
    scan.spaces();
    if scan.eat(b'\'') {
        return Ok(Mark::Feet);
    }
    if scan.eat(b'"') {
        return Ok(Mark::Inches);
    }
    let word = scan.letters();
    match word.trim_end_matches('.') {
        "" => Ok(Mark::None),
        "ft" | "foot" | "feet" => Ok(Mark::Feet),
        "in" | "inch" | "inches" => Ok(Mark::Inches),
        other => Err(format!("{whole_text:?} {}", refuse_length_unit(other, "feet (25.5 ft), inches (306 in) or feet and inches (25' 6 1/2\")"))),
    }
}

/// The fraction a laser's display writes after the inch mark: `2'2"13/32`, `26"13/32`.
/// Nothing when the text ends at the mark. The inches before the mark are then whole.
/// `by_mark` says the inches were closed with `"` and not with the word.
fn fraction_after_mark(scan: &mut Scan, inches: f64, by_mark: bool) -> Result<f64, String> {
    scan.spaces();
    if scan.done() {
        return Ok(0.0);
    }
    let n = scan.digits();
    if !by_mark || n.is_empty() || !scan.eat(b'/') {
        return Err("has something after the inches".into());
    }
    if inches.fract() != 0.0 {
        return Err("has a part of an inch before the inch mark and a fraction after it; write one or the other".into());
    }
    let fraction = scan.fraction(n)?;
    scan.spaces();
    if !scan.done() {
        return Err("has something after the inches".into());
    }
    Ok(fraction)
}

/// What is said of a thing that is no measurement at all. It names the way the trades write feet and inches, and says nothing
/// of commas: there are none in most of what lands here (call 209 point 5).
fn not_a_measure_said() -> String {
    "is not a measurement this program can read; write it like 25.5 ft, 306 in, 12-6 (twelve feet six) or 25' 6 1/2\"".into()
}

/// The dash after a number with a space before it ("12 - 6") is a range or a subtraction, not feet and inches.
fn spaced_dash(scan: &Scan) -> bool {
    scan.at > 0 && scan.s[scan.at - 1] == b' '
}

/// Read a length as typed: `25.5 ft`, `306 in`, `19 1/2"`, `25' 6"`, `25'-6 1/2"`,
/// `25 ft 6 in`, `12-6` (twelve feet six, as the trades write it), and as a laser types its display: `2'2"13/32`, `26"13/32`, `23.46ft`.
/// Gives the number and the unit it was entered in. A bare number is refused: it is
/// never read as feet.
pub fn parse_length(text: &str) -> Result<(Len, &'static str), String> {
    let typed = text.trim();
    let s = plain(text);
    if !s.is_ascii() {
        return Err(format!("{typed:?} has a character that is not part of a measurement"));
    }
    let fail = |why: String| format!("{typed:?} {why}");
    let mut scan = Scan::new(&s);
    let negative = scan.eat(b'-');
    if !negative {
        scan.eat(b'+');
    }
    scan.spaces();
    let sign = if negative { -1.0 } else { 1.0 };
    let (first, first_decimal) = scan.quantity().map_err(&fail)?;
    match mark(&mut scan, typed)? {
        // Nothing is nothing in any unit: "0" needs none (J18-5).
        Mark::None if scan.done() && first == 0.0 => Ok((Len::One(0.0), FT)),
        Mark::None => {
            if scan.done() {
                // Asked of the number that was typed: "9" was answered with "25.5 ft,
                // 306 in, or 25' 6"", a thickness of twenty-five feet (J22B-36, -41).
                let t = typed.trim();
                Err(fail(format!("has no unit: is it {t} ft or {t} in? Type the unit with it. A number with no unit is never read as feet (a laser has to be set to send its unit with the reading)")))
            } else if scan.peek() == Some(b',') {
                Err(fail("has a comma, and 1,234 is a thousand to one reader and one and a bit to another; write the decimal with a point, like 25.5 ft, and no comma in the thousands (a laser can be set to send a point)".into()))
            } else if scan.peek() == Some(b'-') && !spaced_dash(&scan) {
                // 12-6, 12-6 1/2, 12-6-1/2: feet and inches, written as the trades write them (call 209 point 5). Only
                // with the dash hard against the feet; "12 - 6" and "12-6 ft" are ranges, and are not read.
                scan.eat(b'-');
                if !scan.peek().is_some_and(|c| c.is_ascii_digit() || c == b'.') {
                    return Err(fail(not_a_measure_said()));
                }
                let (mut inches, _) = scan.quantity().map_err(&fail)?;
                match mark(&mut scan, typed)? {
                    Mark::Feet => return Err(fail("has feet after the inches; write twelve feet six as 12-6, 12' 6\" or 12 ft 6 in".into())),
                    Mark::Inches => {
                        let by_mark = scan.s[scan.at - 1] == b'"';
                        inches += fraction_after_mark(&mut scan, inches, by_mark).map_err(&fail)?;
                    }
                    Mark::None => {
                        scan.spaces();
                        if !scan.done() {
                            return Err(fail("has something after the inches".into()));
                        }
                    }
                }
                if first_decimal || first.fract() != 0.0 {
                    return Err(fail("has a part of a foot and inches as well; write the feet as a whole number, or the whole length as decimal feet".into()));
                }
                if inches >= 12.0 {
                    return Err(fail(format!("has {inches} inches after the feet; the inches of a feet-and-inches length are less than 12")));
                }
                Ok((Len::FtIn([sign * first + 0.0, sign * inches + 0.0]), FT_IN))
            } else {
                Err(fail(not_a_measure_said()))
            }
        }
        Mark::Inches => {
            let by_mark = scan.s[scan.at - 1] == b'"';
            let fraction = fraction_after_mark(&mut scan, first, by_mark).map_err(&fail)?;
            Ok((Len::One(sign * (first + fraction) + 0.0), IN))
        }
        Mark::Feet => {
            scan.spaces();
            if scan.done() {
                return Ok((Len::One(sign * first + 0.0), FT));
            }
            // 25'-6" and 25' - 6": the dash between feet and inches is a separator, not a
            // minus. A dash hard against the inches with a space before it (25' -6") reads
            // as a minus on the inches, which means nothing; it is refused, not dropped.
            let spaced = scan.at > 0 && scan.s[scan.at - 1] == b' ';
            if scan.eat(b'-') {
                if spaced && scan.peek() != Some(b' ') {
                    return Err(fail("has a minus on the inches; a length below zero carries its minus in front (-2' 6\"), and the dash in 25'-6\" goes hard against the feet mark".into()));
                }
                scan.spaces();
            }
            let (mut inches, _) = scan.quantity().map_err(&fail)?;
            match mark(&mut scan, typed)? {
                Mark::Feet => return Err(fail("gives feet twice".into())),
                Mark::Inches => {
                    let by_mark = scan.s[scan.at - 1] == b'"';
                    inches += fraction_after_mark(&mut scan, inches, by_mark).map_err(&fail)?;
                }
                Mark::None => {
                    scan.spaces();
                    if !scan.done() {
                        return Err(fail("has something after the inches".into()));
                    }
                }
            }
            if first_decimal || first.fract() != 0.0 {
                return Err(fail("has a part of a foot and inches as well; write the feet as a whole number, or the whole length as decimal feet".into()));
            }
            if inches >= 12.0 {
                return Err(fail(format!("has {inches} inches after the feet; the inches of a feet-and-inches length are less than 12")));
            }
            Ok((Len::FtIn([sign * first + 0.0, sign * inches + 0.0]), FT_IN))
        }
    }
}

/// The units a typed measure (a value entered on a line that is not a length of the
/// model's own) is given in: a length, an area, a roofer's square, a volume, a count.
pub const MEASURE_UNITS: [&str; 5] = ["LF", "SF", "SQ", "CY", "EA"];

/// The units a cost line's quantity is typed in (call 538): the five a figure of the house is measured in, and what a lump
/// sum, an hour, a rental and a package are counted in. Every one of them is a unit the estimate prints.
pub const LINE_UNITS: [&str; 19] = ["LF", "SF", "SQ", "CY", "EA", "LS", "hr", "day", "wk", "mo", "sheet", "roll", "box", "bag", "pail", "gal", "lb", "bundle", "M"];

/// Is this one of the units of a typed measure?
pub fn is_measure_unit(unit: &str) -> bool {
    MEASURE_UNITS.contains(&unit)
}

/// Is this one of the units a line's quantity is typed in?
pub fn is_line_unit(unit: &str) -> bool {
    LINE_UNITS.contains(&unit)
}

/// Where the kinds of a quantity that are no length, area or volume start (call 538): each unit of `LINE_UNITS` counted by
/// itself is its own kind, so that hours are never added to sheets, nor either to feet.
pub(crate) const COUNTED: i32 = 1000;

/// The kind of a quantity counted in this unit, by its place in `LINE_UNITS`.
pub(crate) fn counted_in(unit: &str) -> Option<i32> {
    LINE_UNITS.iter().position(|u| *u == unit).map(|at| COUNTED + at as i32)
}

/// The unit of a quantity of such a kind.
pub(crate) fn unit_counted(dim: i32) -> Option<&'static str> {
    usize::try_from(dim - COUNTED).ok().and_then(|at| LINE_UNITS.get(at).copied())
}

/// What a typed measure counts in, as a formula works it: its dimension (a count 0, a
/// length 1, an area 2, a volume 3) and what one of its unit is in feet to that power (a
/// square is 100 SF, a cubic yard 27 CF). A unit of `LINE_UNITS` beside those five is a kind of its own (`counted_in`).
pub fn measure_dimension(unit: &str) -> Option<(i32, f64)> {
    match unit {
        "EA" => Some((0, 1.0)),
        "LF" => Some((1, 1.0)),
        "SF" => Some((2, 1.0)),
        "SQ" => Some((2, 100.0)),
        "CY" => Some((3, 27.0)),
        _ => counted_in(unit).map(|kind| (kind, 1.0)),
    }
}

/// The words a unit is written in by a yard, an estimator or another program, by the unit they mean: the one table of them
/// (call 461 point 5, contract 461S). Capitals, full stops and spaces are set aside before a word is looked for ("Sq. Ft."
/// is "sqft"). A word not here is a unit as it is written, and is only itself.
///
/// Each word is in a published list, read 2026-12-25:
/// - National Construction Estimator's list, <https://intercom.help/craftsman/en/articles/9072580-abbreviations-and-symbols>:
///   SF, LF, Ea, Gal, Sq (100 square feet), SY, CY, Lb(s), Bdle, BF, M (one thousand), C (one hundred), MBF, MLF, MSF, CLF, CSF, Hr(s);
/// - a materials ordering program's accepted units, <https://intercom.help/structshare/en/articles/9574423-understanding-units-of-measure>:
///   each, pc, pcs, piece(s), lbs, pound(s), bx, bxs, box(es), gallon(s), linear foot/feet, lft, rl, rls, rol, roll, bg, bag(s), sht, sh, sheet(s), hour(s);
/// - a takeoff company's, <https://help.hover.to/en/articles/9268755-units-of-measurement>: SQFT, BDL, RL, PC, BX, BG, SH, GAL;
/// - <https://ww1.namm.org/node/1706>: BND (bundle), SHT; <https://academics.triton.edu/faculty/fheitzman/abbrev.html>: BDL, BG, SHT, SQ, M (brick);
/// - <https://support.procore.com/references/construction-management/acronyms-and-abbreviations>: SQ. FT, CU. YD, LFT;
/// - <https://woodbin.com/?p=1701>: lineal foot and feet, lin. ft.;
/// - <https://doa.la.gov/media/r4roqhpi/unitofmeasurecodes.pdf>: YD3, FT2; and WPI's STARS Units of Measure: SFT, SYD;
/// - a supplier's listing, <https://www.proconsupplies.com/products/dakota-3-tab-slate-grey-32-3-sf-bndl>: BNDL.
///
/// Call 538: LS, Mo, Wk and lump sum are in the first of them (read again 2026-12-28); day and pail are the words themselves.
///
/// LNFT is in none of them: the comparison with a prior estimate read it before this table was made, and it is kept.
const UNIT_WORDS: [(&str, &[&str]); 28] = [
    ("SF", &["sf", "sqft", "squarefeet", "squarefoot", "sft", "ft2"]),
    ("LF", &["lf", "linft", "linearfeet", "linearfoot", "linealfeet", "linealfoot", "lft", "lnft"]),
    ("EA", &["ea", "each"]),
    // A count too (`counted_by`); a thing bought by the piece stays the piece (call 390, Y6).
    ("piece", &["piece", "pieces", "pc", "pcs"]),
    ("sheet", &["sheet", "sheets", "sht", "sh"]),
    ("gal", &["gal", "gallon", "gallons"]),
    ("roll", &["roll", "rolls", "rl", "rls", "rol"]),
    ("box", &["box", "boxes", "bx", "bxs"]),
    ("bundle", &["bundle", "bundles", "bdl", "bdle", "bnd", "bndl"]),
    ("bag", &["bag", "bags", "bg"]),
    ("lb", &["lb", "lbs", "pound", "pounds"]),
    ("SQ", &["sq", "square", "squares"]),
    ("SY", &["sy", "syd", "squareyard", "squareyards"]),
    ("CY", &["cy", "cuyd", "yd3", "cubicyard", "cubicyards"]),
    ("BF", &["bf", "boardfoot", "boardfeet"]),
    ("M", &["m", "thousand"]),
    ("C", &["c", "hundred"]),
    ("MBF", &["mbf"]),
    ("MSF", &["msf"]),
    ("MLF", &["mlf"]),
    ("CSF", &["csf"]),
    ("CLF", &["clf"]),
    ("hr", &["hr", "hrs", "hour", "hours"]),
    ("LS", &["ls", "lumpsum"]),
    ("day", &["day", "days"]),
    ("wk", &["wk", "wks", "week", "weeks"]),
    ("mo", &["mo", "mos", "month", "months"]),
    ("pail", &["pail", "pails"]),
];

/// The units a count over one is written in the plural of: what is counted by the package or the piece. The one table of them
/// (contract 490E, call 490 point 7). An abbreviation (SF, CY, EA, SQ, gal, lb) is written one way whatever the count.
const UNIT_PLURALS: [(&str, &str); 11] = [
    ("piece", "pieces"),
    ("sheet", "sheets"),
    ("roll", "rolls"),
    ("box", "boxes"),
    ("bundle", "bundles"),
    ("bag", "bags"),
    ("carton", "cartons"),
    ("pail", "pails"),
    ("tube", "tubes"),
    ("case", "cases"),
    ("day", "days"),
];

/// So many of a unit, as a trade writes it: "31 sheets", "1 sheet", "2 boxes", "14 CY".
pub fn counted(x: f64, unit: &str) -> String {
    let x = x + 0.0;
    format!("{x} {}", unit_for(x, unit))
}

/// The unit's word after a count: its plural over one ("sheets", "boxes"), as written otherwise. One table, `UNIT_PLURALS`.
pub fn unit_for(x: f64, unit: &str) -> &str {
    if x > 1.0 { UNIT_PLURALS.iter().find(|(one, _)| *one == unit).map_or(unit, |(_, many)| *many) } else { unit }
}

/// The unit a word means, by `UNIT_WORDS`; None for a word it does not have.
pub fn unit_word(word: &str) -> Option<&'static str> {
    let key: String = word.to_lowercase().chars().filter(|c| *c != '.' && !c.is_whitespace()).map(|c| match c { '\u{b2}' => '2', '\u{b3}' => '3', c => c }).collect();
    UNIT_WORDS.iter().find(|(_, words)| words.contains(&key.as_str())).map(|(unit, _)| *unit)
}

/// A unit as someone else wrote it, by the word this program writes for it: "SHT" is "sheet", "Sq. Ft." is "SF". One
/// written as the program writes it but for its capitals is left as written, less a full stop after it.
pub fn unit_meant(word: &str) -> String {
    let written = word.trim().trim_end_matches('.').trim_end();
    match unit_word(written) {
        Some(unit) if !written.eq_ignore_ascii_case(unit) => unit.to_string(),
        _ => written.to_string(),
    }
}

/// Whether two words are one unit.
pub fn same_unit_word(a: &str, b: &str) -> bool {
    unit_meant(a).eq_ignore_ascii_case(&unit_meant(b))
}

/// Whether a unit is a count: the each, or the piece.
pub fn counted_by(unit: &str) -> bool {
    matches!(unit_word(unit), Some("EA" | "piece"))
}

/// "SF/sht" with each side's unit by the program's word for it (`unit_meant`).
pub fn per_meant(per: &str) -> String {
    per.trim().split('/').map(unit_meant).collect::<Vec<_>>().join("/")
}

/// A price by one size of a measure as a price by another size of the same measure: $450.00 by the SQ is $4.50 by the SF.
/// Only where the sizes are exact and need nothing the row does not say (call 461 point 5): the SF, the SY (9 SF), the
/// SQ and the CSF (100 SF) and the MSF; the LF, the CLF and the MLF; the BF and the MBF; and the trade's thousand and hundred (M, C) of the
/// each, the LF or the BF. None for every other pair: a piece against a length, a roll against an area.
pub fn price_by(price: f64, from: &str, to: &str) -> Option<f64> {
    let size = |unit: &str| -> Option<(&'static str, f64)> {
        Some(match unit_word(unit)? {
            "SF" => ("area", 1.0),
            "SY" => ("area", 9.0),
            "SQ" | "CSF" => ("area", 100.0),
            "MSF" => ("area", 1000.0),
            "LF" => ("length", 1.0),
            "CLF" => ("length", 100.0),
            "MLF" => ("length", 1000.0),
            "BF" => ("lumber", 1.0),
            "MBF" => ("lumber", 1000.0),
            "EA" => ("count", 1.0),
            "C" => ("of", 100.0),
            "M" => ("of", 1000.0),
            _ => return None,
        })
    };
    let ((a, held), (b, wanted)) = (size(from)?, size(to)?);
    let one = |measure: &str, size: f64| size == 1.0 && matches!(measure, "count" | "length" | "lumber");
    if !(a == b || (a == "of" && one(b, wanted)) || (b == "of" && one(a, held))) {
        return None;
    }
    // To ten places: 7.33 by the C is 0.0733, and not the last bit beside it.
    Some((price * wanted / held * 1.0e10).round() / 1.0e10)
}

/// A price typed by the square, or by any other unit of area (`price_by`: the SF, the SY, the MSF), for what is bought by a piece of which so many go to the square: $105.00 by the
/// SQ, or $1.05 by the SF, at 3 bundles to the square, is $35.00 by the bundle (contract 452B2, the lead's rulings: a roofer
/// prices shingles by the square as often as by the bundle). `bought` is what it is bought by; `ordered` is the row's own
/// figure, "3 bundle/SQ". None for every other unit typed and every other way a thing is ordered.
pub fn price_of_the_square(price: f64, typed: &str, bought: &str, ordered: Option<&crate::components::Order>) -> Option<f64> {
    let to_the_square = so_many_to_the_square(bought, ordered)?;
    let price = price_by(price, typed, "SQ")?;
    // To the four places a price is held and shown to: what the sheet shows is what multiplies.
    Some((price / to_the_square * 1.0e4).round() / 1.0e4)
}

/// How many of what it is bought by go to the square, where that is how a thing is ordered ("3 bundle/SQ").
fn so_many_to_the_square(bought: &str, ordered: Option<&crate::components::Order>) -> Option<f64> {
    let o = ordered?;
    let (piece, base) = o.factor.unit.split_once('/')?;
    let so_ordered = unit_word(base) == Some("SQ") && same_unit_word(piece, bought.trim_start_matches("$/")) && !same_unit_word(piece, base);
    o.factor.value.filter(|f| *f > 0.0 && so_ordered)
}

/// What follows a price refused for its unit on such a thing: the units it takes. Nothing on any other.
pub(crate) fn takes_by_the_square(bought: &str, ordered: Option<&crate::components::Order>) -> String {
    so_many_to_the_square(bought, ordered).map(|_| format!("; it takes a price by the {} or a unit of area (SF, SQ, SY, MSF)", bought.trim_start_matches("$/"))).unwrap_or_default()
}

/// The figure of a price a person typed by the square or another unit of area on such a thing ("$105/SQ", "$1.05/SF"), and what it works to by the piece.
/// None where it is not one: what is typed is then read by `parse_price`, and refused in its words.
pub fn parse_price_of_the_square(text: &str, bought: &str, ordered: Option<&crate::components::Order>) -> Option<(f64, f64)> {
    let typed = text.split_once('/')?.1.trim();
    price_of_the_square(1.0, typed, bought, ordered)?;
    let x = parse_price(text, typed).ok()?;
    Some((x, price_of_the_square(x, typed, bought, ordered)?))
}

/// The unit a measure's last word is, by `UNIT_WORDS`: one of `MEASURE_UNITS`, a piece being a count; and, where it is typed
/// on a line (`on_line`), one of `LINE_UNITS` (call 538), and ft, a length of the line. In any capitals, with or without
/// stops, but for the M: a small m is a meter, which is not taken, and never a thousand.
fn measure_unit_word(word: &str, on_line: bool) -> Option<&'static str> {
    let written = word.trim().trim_end_matches('.');
    if on_line && written.eq_ignore_ascii_case("ft") {
        return Some("LF");
    }
    match unit_word(word)? {
        "piece" => Some("EA"),
        "M" if written == "m" => None,
        unit if on_line => LINE_UNITS.into_iter().find(|m| *m == unit),
        unit => MEASURE_UNITS.into_iter().find(|m| *m == unit),
    }
}

/// What a typed measure is refused with when it is not one: the units it takes.
fn not_a_measure(typed: &str, on_line: bool) -> String {
    if on_line {
        return format!("{typed:?} is not a measure; a measure is a number and one of {}, like 60 SF, 1 LS, 8 hr or 2 sheets", LINE_UNITS.join(", "));
    }
    format!("{typed:?} is not a measure; a measure is a number and one of {}, like 60 SF, 24 LF, 2 CY, 3 SQ or 4 EA", MEASURE_UNITS.join(", "))
}

/// Read what is typed as a measure, where it is one: a number (with a comma for the
/// thousands, `1,200`) and a unit as estimators write it. None when it is not a number
/// and a unit at all; Some(Err) when it is one and is not right (below zero, a comma
/// that is no thousands mark); `on_line` takes every unit a line is typed in (`LINE_UNITS`), and "ft" as LF.
pub fn read_measure(text: &str, on_line: bool) -> Option<Result<(f64, &'static str), String>> {
    let typed = text.trim();
    // The figure of "yd3" and "ft2" is the unit's own, and not the measure's.
    let lower = typed.to_ascii_lowercase();
    let body = ["yd3", "ft2"].iter().find_map(|w| lower.strip_suffix(w)).map_or(typed.len(), str::len);
    let split = typed[..body].rfind(|c: char| c.is_ascii_digit())? + 1;
    let (number, unit) = (typed[..split].trim(), typed[split..].trim());
    let unit = measure_unit_word(unit, on_line)?;
    let plain = if number.contains(',') {
        if !commas_part_thousands(number) {
            return Some(Err(format!("{typed:?} has a comma that is not a thousands mark; write 1,200 or 1200, and a part of a unit with a point")));
        }
        number.replace(',', "")
    } else {
        number.to_string()
    };
    let x = match parse_number(&plain) {
        Ok(x) => x,
        Err(_) => return Some(Err(not_a_measure(typed, on_line))),
    };
    if x < 0.0 {
        return Some(Err(format!("{typed:?} is below zero; a measure is zero or more")));
    }
    Some(Ok((x, unit)))
}

/// Read a measure as typed: a number and one of LF, SF, SQ, CY or EA (`60 SF`, `2 CY`,
/// `24 LF`, `1,200 SF`, `60 sq ft`), in any capitals. A number alone is a count and is not
/// read here; a length in feet or inches is `parse_length`'s.
pub fn parse_measure(text: &str) -> Result<(f64, &'static str), String> {
    read_measure(text, false).unwrap_or_else(|| Err(not_a_measure(text.trim(), false)))
}

/// As `parse_measure`, for a figure typed on a line to be bought by: any of `LINE_UNITS`, and a length is LF.
pub fn parse_measure_on_line(text: &str) -> Result<(f64, &'static str), String> {
    read_measure(text, true).unwrap_or_else(|| Err(not_a_measure(text.trim(), true)))
}

/// Does what is typed as a quantity look like a measure someone meant to write, a number
/// and then words (`60 boards`, `-3 SF`, `24 ft`), and so is to be read as one or refused
/// with the units a measure takes? A formula has an operator or a name of its own.
pub fn looks_like_measure(text: &str) -> bool {
    let t = text.trim();
    let digits_then_words = |t: &str| {
        let split = t.find(|c: char| !(c.is_ascii_digit() || c == ',' || c == '.' || c == ' ')).unwrap_or(t.len());
        let (number, words) = (&t[..split], &t[split..]);
        number.chars().any(|c| c.is_ascii_digit()) && !words.is_empty() && words.chars().all(|c| c.is_ascii_alphabetic() || c == '.' || c == ' ') && words.chars().any(|c| c.is_ascii_alphabetic())
    };
    digits_then_words(t.strip_prefix('-').unwrap_or(t).trim_start())
}

/// Read a pitch as typed: rise in inches for 12 of run. `6`, `6:12`, `6/12`, `6 in/12`,
/// `1/4:12`, `1/4 in/ft`. Anything else (degrees, percent, a run other than 12, a bare
/// fraction such as `3/4`) is refused.
pub fn parse_pitch(text: &str) -> Result<f64, String> {
    let typed = text.trim();
    let s: String = plain(text).replace('"', " in ").replace("in.", "in");
    // One space between words, none around the marks that join a rise to its run.
    let squeezed: String = s.split_whitespace().collect::<Vec<_>>().join(" ").replace(" /", "/").replace("/ ", "/").replace(" :", ":").replace(": ", ":");
    let how = "a pitch is the rise in inches for 12 of run: write 6, 6:12 or 1/4:12";
    if squeezed.contains("deg") || squeezed.contains('°') {
        return Err(format!("{typed:?} is in degrees; {how}"));
    }
    if squeezed.contains('%') || squeezed.contains("percent") {
        return Err(format!("{typed:?} is a percentage; {how}"));
    }
    let mut body = squeezed.as_str();
    let mut run_given = false;
    if !squeezed.is_ascii() {
        return Err(format!("{typed:?} has a character that is not part of a pitch; {how}"));
    }
    // The most specific ending first, so "6in/12" is not read as "6in" over 12.
    for suffix in [" in per ft", " in per foot", " in/ft", "in/ft", " in/12", "in/12", " in:12", "in:12", " in 12", ":12", "/12"] {
        if let Some(rest) = body.strip_suffix(suffix) {
            body = rest.trim_end();
            run_given = true;
            break;
        }
    }
    // A bare fraction is two things to two people: 3/4 is a rise of 3/4 in 12 to one and
    // 3 in 4 (9:12) to another, and "1/2 pitch" once meant 12:12. Only a/12 is read
    // without its run, as a in 12. Any other fraction has to say its run.
    let bare = body.trim_start_matches(['-', '+']);
    if !run_given && bare.contains('/') && !bare.contains(' ') && !bare.contains('-') {
        return Err(format!("{typed:?} could be a rise of {bare} in 12 or a rise of {} in {}; write the rise with its run, like {bare}:12; {how}", bare.split('/').next().unwrap_or(""), bare.split('/').nth(1).unwrap_or("")));
    }
    let mut scan = Scan::new(body);
    let negative = scan.eat(b'-');
    if !negative {
        scan.eat(b'+');
    }
    let (x, _) = scan.quantity().map_err(|why| format!("{typed:?} {why}; {how}"))?;
    if !scan.done() {
        return Err(format!("{typed:?} is not a pitch this program can read; {how}"));
    }
    let rise = if negative { -x } else { x };
    Ok(rise + 0.0)
}

/// Whether every comma in a figure is a thousands mark: one to three figures, then
/// threes, and none after the point. `1,250` and `12,500.75` are; `1,25`, `9,05` and
/// `1.204,50` are not (each is how a decimal is written somewhere, and would be read a
/// hundred or a thousand times out). The one rule for a comma in a figure, wherever a
/// figure is read: a price typed, and a figure in a list brought in.
pub fn commas_part_thousands(number: &str) -> bool {
    let number = number.trim().trim_start_matches(['-', '+']);
    let whole = number.split('.').next().unwrap_or("");
    let groups: Vec<&str> = whole.split(',').collect();
    let digits = |g: &str| !g.is_empty() && g.chars().all(|c| c.is_ascii_digit());
    number.matches('.').count() <= 1 && !number.split('.').nth(1).is_some_and(|f| f.contains(',')) && groups.len() > 1 && digits(groups[0]) && groups[0].len() <= 3 && groups[1..].iter().all(|g| g.len() == 3 && digits(g))
}

/// Read a plain number as typed: `2`, `10`, `1.25`, `1/2`. No unit, no exponent, no comma.
/// A price as it is typed: `4.25`, `$4.25`, `$4.25/SF`, `4.25 $/SF`. `per` is the unit the
/// price is for (`$/SF`); a unit that is typed has to be that one. Thousands may be
/// written with commas.
pub fn parse_price(text: &str, per: &str) -> Result<f64, String> {
    let t = text.trim();
    let wanted = per.trim_start_matches('$').trim_start_matches('/');
    let (number, unit) = match t.find('/') {
        Some(i) => (t[..i].trim(), Some(t[i + 1..].trim())),
        None => (t, None),
    };
    let number = number.trim_end_matches('$').trim().trim_start_matches('$').trim();
    if let Some(unit) = unit {
        if !same_unit_word(unit, wanted) {
            return Err(format!("{text:?} is a price per {unit}, and this is priced per {wanted}; a price does not carry from one unit to another"));
        }
    }
    // A comma is a thousands mark and nothing else: 1,250 and 12,500.75, never 1,25
    // (which somewhere means one and a quarter, and would be read a hundred times out).
    if number.contains(',') && !commas_part_thousands(number) {
        return Err(format!("{text:?} has a comma that is not a thousands mark; write thousands as 1,250 or 1250, and a decimal with a point, like 1.25"));
    }
    let plain: String = number.chars().filter(|c| *c != ',').collect();
    let value = parse_number(&plain).map_err(|_| format!("{text:?} is not a price; write it as a number of dollars, like 4.25 or $4.25/{wanted}"))?;
    if value < 0.0 {
        return Err(format!("{text:?} is below zero; a price is zero or more"));
    }
    Ok(value)
}

pub fn parse_number(text: &str) -> Result<f64, String> {
    let typed = text.trim();
    let s = plain(text);
    if !s.is_ascii() {
        return Err(format!("{typed:?} has a character that is not part of a number"));
    }
    let mut scan = Scan::new(&s);
    let negative = scan.eat(b'-');
    if !negative {
        scan.eat(b'+');
    }
    let (x, _) = scan.quantity().map_err(|why| format!("{typed:?} {why}"))?;
    if !scan.done() {
        return Err(format!("{typed:?} is not a plain number"));
    }
    let x = if negative { -x } else { x };
    Ok(x + 0.0)
}

/// A thing's size, wide by deep by high, given in feet and written the way its maker's
/// sheet and the trade write it: in inches while every side is under 8 ft (`16 × 16 ×
/// 8 in`, `24 × 30 × 60 in`), to the sixteenth; in feet and inches when a side is longer.
/// A length in feet as inches to the sixteenth, no unit written: `4 13/16`, `6`, `3 5/8`.
fn sixteenths(feet: f64) -> String {
    let parts = (feet.abs() * 12.0 * 16.0).round() as u64;
    let (whole, mut top, mut bottom) = (parts / 16, parts % 16, 16);
    while top > 0 && top % 2 == 0 {
        top /= 2;
        bottom /= 2;
    }
    match (whole, top) {
        (w, 0) => format!("{w}"),
        (0, t) => format!("{t}/{bottom}"),
        (w, t) => format!("{w} {t}/{bottom}"),
    }
}

/// A length in feet as a person says inches in a sentence, to the sixteenth: "4 13/16 in", "6 in". A distance too small to reach
/// a sixteenth is said so, and never as nothing.
pub fn inches_said(feet: f64) -> String {
    if feet.is_finite() && feet.abs() > 0.0 && (feet.abs() * 12.0 * 16.0).round() < 1.0 {
        return "less than 1/16 in".to_string();
    }
    format!("{} in", sixteenths(feet))
}

/// A length in feet as a builder says it in a sentence (call 226 point 2): "10 ft", "7 ft 6 in", "14 in", "4 13/16 in"; never "10.00 ft".
/// Said to the sixteenth of an inch where the length is one (to within a hundredth of an inch); a length that is not (0.4 in) is said as it
/// is, to two places, and is not rounded to a sixteenth it is not. Feet are separated in thousands as the estimate's figures are.
/// A **quantity** on a line of the estimate or of a list is not a sentence and is not said this way (`view::figure`).
pub fn length_said(feet: f64) -> String {
    if !feet.is_finite() {
        return "unknown".to_string();
    }
    let inches = feet.abs() * 12.0;
    let sixteenths = (inches * 16.0).round();
    let (whole_ft, inch_text) = if (inches * 16.0 - sixteenths).abs() <= 0.16 {
        let ft = (sixteenths / 192.0).floor();
        let rest = sixteenths - ft * 192.0;
        let (whole, mut top, mut bottom) = ((rest / 16.0).floor() as u64, (rest % 16.0) as u64, 16u64);
        while top > 0 && top % 2 == 0 {
            top /= 2;
            bottom /= 2;
        }
        let text = match (whole, top) {
            (w, 0) => format!("{w}"),
            (0, t) => format!("{t}/{bottom}"),
            (w, t) => format!("{w} {t}/{bottom}"),
        };
        (ft, text)
    } else {
        let hundredths = (inches * 100.0).round() / 100.0;
        let ft = (hundredths / 12.0).floor();
        (ft, crate::view::num(hundredths - ft * 12.0))
    };
    let minus = if feet < 0.0 && (whole_ft > 0.0 || inch_text != "0") { "-" } else { "" };
    let ft_text = crate::view::figure(whole_ft, 0);
    match (whole_ft > 0.0, inch_text == "0") {
        (true, true) => format!("{minus}{ft_text} ft"),
        (true, false) => format!("{minus}{ft_text} ft {inch_text} in"),
        (false, _) => format!("{minus}{inch_text} in"),
    }
}

/// A length in feet said in inches however long it is, for what is cut or drilled ("14 in", "4 13/16 in", "0.4 in"): the sixteenth where it
/// is one, else as it is to two places (call 226 point 2: a hole is "14 in by 8 in", never "14.00 in by 8.00 in").
pub fn across_said(feet: f64) -> String {
    if !feet.is_finite() {
        return "unknown".to_string();
    }
    let inches = feet.abs() * 12.0;
    let sixteenths = (inches * 16.0).round();
    let minus = if feet < 0.0 && sixteenths > 0.0 { "-" } else { "" };
    if (inches * 16.0 - sixteenths).abs() <= 0.16 {
        format!("{minus}{} in", sixteenths_text(sixteenths as u64))
    } else {
        format!("{minus}{} in", crate::view::num((inches * 100.0).round() / 100.0))
    }
}

/// Sixteenths of an inch as inches: 70 is "4 3/8", 96 is "6".
fn sixteenths_text(parts: u64) -> String {
    let (whole, mut top, mut bottom) = (parts / 16, parts % 16, 16);
    while top > 0 && top % 2 == 0 {
        top /= 2;
        bottom /= 2;
    }
    match (whole, top) {
        (w, 0) => format!("{w}"),
        (0, t) => format!("{t}/{bottom}"),
        (w, t) => format!("{w} {t}/{bottom}"),
    }
}

pub fn size_said(sides: [f64; 3]) -> String {
    if sides.iter().any(|x| !x.is_finite()) {
        return "unknown".into();
    }
    if sides.iter().any(|x| x.abs() >= 8.0) {
        return sides.map(|x| feet_as_ft_in(x, 16)).join(" × ");
    }
    format!("{} in", sides.map(sixteenths).join(" × "))
}

/// A number of feet written as feet and inches to the nearest `denominator`th of an inch
/// (16 for a sixteenth), the way a tape reads: `25' 6 3/16"`. For showing a position; an
/// entered value is shown as it was entered.
pub fn feet_as_ft_in(feet: f64, denominator: u32) -> String {
    if !feet.is_finite() {
        return "unknown".into();
    }
    let parts = (feet.abs() * 12.0 * f64::from(denominator)).round();
    let per_foot = 12.0 * f64::from(denominator);
    let whole_feet = (parts / per_foot).floor();
    let inch_parts = parts - whole_feet * per_foot;
    let inches = inch_parts / f64::from(denominator);
    let minus = if feet < 0.0 && parts > 0.0 { "-" } else { "" };
    show_length(&Len::FtIn([whole_feet, inches]), FT_IN).replacen("", minus, 1)
}
