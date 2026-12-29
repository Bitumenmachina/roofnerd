//! A manufacturer's sheet read into what a thing is: its name, its maker, its model
//! number, how wide, deep and high it is, and what it weighs.
//!
//! Ours. BIMCraft has no reader of cut sheets (`grep -rni "spec sheet\|cut sheet\|
//! submittal" crates/` finds nothing). There is no standard for how a cut sheet is laid
//! out, which is why this reads only what a sheet says in so many words and makes
//! nothing up: a size is taken when the sheet writes it with a unit and says which way
//! it runs (36" W, Depth: 21 in), or writes three in a row the way sheets do (24 x 18 x
//! 30 in), and the line it came from is kept, as written, to be the value's source.
//! Everything read is Assumed until someone checks it against the thing or the sheet;
//! everything not found is left for the caller to mark Unknown and ask for.
//!
//! The words are the trade's: width, depth and height are a cut sheet's own; a sheet
//! that gives length and width (furniture) has its length taken as the width along
//! the wall and its width as the depth out from it, and the note says so.
//!
//! A size read wrong and said to be the sheet's is worse than one not read (contract 543P): a line that names its order
//! (W x D x H) gives each figure its own name or none; a size with another part's name before it (a duct collar's, the
//! carton's) is not the item's; a range, or two sizes that differ, is Unknown and quoted; a sheet of more than one model
//! (`models.rs`) is read for the one that is named; and each line with a figure that was not used is kept, to be said.

mod models;

/// Something read off the sheet: its value, the line it was read from as written, and
/// anything a reader should know about how it was read.
#[derive(Clone, Debug, PartialEq)]
pub struct Found<T> {
    pub value: T,
    pub line: String,
    pub note: Option<String>,
}

/// What a sheet says. Sizes are in inches and the weight in pounds; a size written in
/// millimetres is turned to inches and its note gives the millimetres as written.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sheet {
    pub name: Option<Found<String>>,
    pub maker: Option<Found<String>>,
    pub model: Option<Found<String>>,
    pub width: Option<Found<f64>>,
    pub depth: Option<Found<f64>>,
    pub height: Option<Found<f64>>,
    pub weight: Option<Found<f64>>,
    /// What the sheet says and gives no one figure for: a range, or two lines that differ. It is Unknown, and says why.
    pub unsure: Vec<Unsure>,
    /// Every model the sheet gives, in its order. More than one and none asked for: nothing else is read.
    pub models: Vec<String>,
    /// The sheet's own words for the kind of thing it is, where the name does not say: the kind and the words.
    pub kind: Option<(crate::Kind, String)>,
    /// The lines with a figure that were not used, as written.
    pub not_read: Vec<String>,
}

/// A size or a weight the sheet speaks of and does not settle.
#[derive(Clone, Debug, PartialEq)]
pub struct Unsure {
    /// "width", "depth", "height" or "weight".
    pub what: &'static str,
    /// "33 to 35 in on the sheet: say which".
    pub why: String,
    /// The line or lines it is on, as written.
    pub lines: Vec<String>,
}

impl Sheet {
    /// What the item is called. The sheet's title, where it says what the thing is and which ("Harbor Vanity 36"), or where
    /// the sheet gives no model; otherwise its maker and its model, so that two models of one maker are two items.
    pub fn called(&self) -> Option<String> {
        let title = self.name.as_ref().map(|f| f.value.clone());
        let Some(model) = self.model.as_ref().map(|f| f.value.clone()) else { return title };
        let own = |t: &String| self.models.len() < 2 && kind_said(t).is_some() && t.chars().any(|c| c.is_ascii_digit());
        if title.as_ref().is_some_and(own) {
            return title;
        }
        Some(match self.maker.as_ref().map(|f| f.value.clone()).or(title) {
            Some(who) if !who.contains(&model) => format!("{who} {model}"),
            Some(who) => who,
            None => model,
        })
    }

    /// What kind of thing it is, and what says so: its name, or the sheet's own words.
    pub fn what_it_is(&self, name: &str) -> Option<(crate::Kind, String)> {
        kind_said(name).map(|(kind, word)| (kind, format!("its name says \u{201c}{word}\u{201d}"))).or_else(|| self.kind.as_ref().map(|(kind, words)| (*kind, format!("the sheet says \u{201c}{words}\u{201d}"))))
    }

    /// The lines not read, said in one line: how many, and the first few as written. None where every figure was used.
    pub fn not_read_said(&self) -> Option<String> {
        const FEW: usize = 8;
        let n = self.not_read.len();
        let quoted: Vec<String> = self.not_read.iter().take(FEW).map(|l| format!("\u{201c}{l}\u{201d}")).collect();
        (n > 0).then(|| format!("{} with a figure not read: {}{}", crate::view::so_many(n, "line"), quoted.join("; "), if n > FEW { format!("; and {} more", n - FEW) } else { String::new() }))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Unit {
    In,
    Ft,
    Mm,
    Cm,
    M,
}

impl Unit {
    fn inches(self, x: f64) -> f64 {
        match self {
            Unit::In => x,
            Unit::Ft => x * 12.0,
            Unit::Mm => x / 25.4,
            Unit::Cm => x / 2.54,
            Unit::M => x * 1000.0 / 25.4,
        }
    }
}

/// Which way a size runs, as a sheet's letter or word says it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    W,
    D,
    H,
    L,
    /// Across a round thing: as wide as it is deep.
    Dia,
}

/// One length written in a line.
#[derive(Clone, Debug)]
struct Length {
    number: f64,
    unit: Option<Unit>,
    /// Where it starts and ends in the line's characters.
    span: (usize, usize),
    /// As written, for a note.
    written: String,
}

/// The line with the marks a sheet may use for inches, feet and "by" made plain.
fn plain(line: &str) -> Vec<char> {
    let c: Vec<char> = line
        .chars()
        .map(|c| match c {
            '\u{2033}' | '\u{201d}' | '\u{201c}' => '"',
            '\u{2032}' | '\u{2019}' | '\u{2018}' => '\'',
            '\u{00d7}' | '\u{2715}' => 'x',
            '\u{2013}' | '\u{2014}' => '-',
            other => other,
        })
        .collect();
    // "36x21x34" is written "36 x 21 x 34".
    let mut out = Vec::with_capacity(c.len());
    for (i, &ch) in c.iter().enumerate() {
        let between = matches!(ch, 'x' | 'X') && i > 0 && (c[i - 1].is_ascii_digit() || matches!(c[i - 1], '"' | '\'')) && c.get(i + 1).is_some_and(char::is_ascii_digit);
        if between {
            out.extend([' ', 'x', ' ']);
        } else {
            out.push(ch);
        }
    }
    out
}

fn word_at(c: &[char], at: usize, word: &str) -> bool {
    let w: Vec<char> = word.chars().collect();
    at + w.len() <= c.len() && c[at..at + w.len()].iter().zip(&w).all(|(a, b)| a.eq_ignore_ascii_case(b)) && !c.get(at + w.len()).is_some_and(|n| n.is_ascii_alphabetic())
}

/// A unit starting at `at`, and where it ends.
fn unit_at(c: &[char], at: usize) -> Option<(Unit, usize)> {
    if c.get(at) == Some(&'"') {
        return Some((Unit::In, at + 1));
    }
    if c.get(at) == Some(&'\'') {
        // Two ticks are inches.
        return Some(if c.get(at + 1) == Some(&'\'') { (Unit::In, at + 2) } else { (Unit::Ft, at + 1) });
    }
    for (word, unit) in [("inches", Unit::In), ("inch", Unit::In), ("in.", Unit::In), ("in", Unit::In), ("feet", Unit::Ft), ("foot", Unit::Ft), ("ft.", Unit::Ft), ("ft", Unit::Ft), ("mm", Unit::Mm), ("millimeters", Unit::Mm), ("millimetres", Unit::Mm), ("cm", Unit::Cm), ("centimeters", Unit::Cm), ("centimetres", Unit::Cm), ("meters", Unit::M), ("metres", Unit::M), ("meter", Unit::M), ("metre", Unit::M)] {
        let bare = word.trim_end_matches('.');
        if word_at(c, at, bare) {
            let end = at + bare.len();
            return Some((unit, if word.ends_with('.') && c.get(end) == Some(&'.') { end + 1 } else { end }));
        }
    }
    // A meter is a small m: a capital is a thousand, or a maker.
    (c.get(at) == Some(&'m') && !c.get(at + 1).is_some_and(|n| n.is_ascii_alphanumeric())).then_some((Unit::M, at + 1))
}

/// A whole number or a decimal starting at `at`, and where it ends.
fn digits_at(c: &[char], at: usize) -> Option<(f64, usize)> {
    let mut i = at;
    while c.get(i).is_some_and(|d| d.is_ascii_digit()) {
        i += 1;
    }
    if i == at {
        return None;
    }
    if c.get(i) == Some(&'.') && c.get(i + 1).is_some_and(|d| d.is_ascii_digit()) {
        i += 1;
        while c.get(i).is_some_and(|d| d.is_ascii_digit()) {
            i += 1;
        }
    }
    c[at..i].iter().collect::<String>().parse().ok().map(|x| (x, i))
}

/// Every length written in a line: 36", 34-1/2", 34 1/2 in, 3/4", 3'-6", 914 mm, and a
/// bare number (its unit to come from the one it is written "by").
fn lengths(c: &[char]) -> Vec<Length> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let starts = c[i].is_ascii_digit() && (i == 0 || !(c[i - 1].is_ascii_alphanumeric() || c[i - 1] == '.' || c[i - 1] == '/'))
            // "NV-3621", "AH-24": a number hyphened to letters is part of a name.
            // (A hyphen right after a length's unit is a range's: "28 in-32 in".)
            && !(i >= 2 && c[i - 1] == '-' && c[i - 2].is_ascii_alphabetic() && !out.last().is_some_and(|l: &Length| l.unit.is_some() && l.span.1 == i - 1));
        let Some((whole, mut end)) = starts.then(|| digits_at(c, i)).flatten() else {
            i += 1;
            continue;
        };
        let mut number = whole;
        // A fraction on its own (3/4), or after a space or a hyphen (34-1/2, 34 1/2).
        let fraction = |from: usize| -> Option<(f64, usize)> {
            let (top, slash) = digits_at(c, from)?;
            if c.get(slash) != Some(&'/') {
                return None;
            }
            let (bottom, end) = digits_at(c, slash + 1)?;
            (bottom > 0.0 && top < bottom).then_some((top / bottom, end))
        };
        if c.get(end) == Some(&'/') {
            if let Some((bottom, e)) = digits_at(c, end + 1) {
                if bottom > 0.0 {
                    (number, end) = (whole / bottom, e);
                }
            }
        } else if matches!(c.get(end), Some(' ') | Some('-')) {
            if let Some((part, e)) = fraction(end + 1) {
                (number, end) = (whole + part, e);
            }
        }
        // Its unit, with or without a space before it.
        let after = if c.get(end) == Some(&' ') { end + 1 } else { end };
        let mut unit = None;
        if let Some((u, e)) = unit_at(c, after) {
            (unit, end) = (Some(u), e);
            // Feet and then inches: 3'-6", 3' 6".
            if u == Unit::Ft {
                let next = if matches!(c.get(end), Some(' ') | Some('-')) { end + 1 } else { end };
                if let Some((inches, e)) = digits_at(c, next) {
                    let (inches, e) = match fraction(e + 1).filter(|_| matches!(c.get(e), Some(' ') | Some('-'))) {
                        Some((part, e2)) => (inches + part, e2),
                        None => (inches, e),
                    };
                    if let Some((Unit::In, e2)) = unit_at(c, if c.get(e) == Some(&' ') { e + 1 } else { e }) {
                        (number, unit, end) = (number * 12.0 + inches, Some(Unit::In), e2);
                    }
                }
            }
        }
        out.push(Length { number, unit, span: (i, end), written: c[i..end].iter().collect() });
        i = end.max(i + 1);
    }
    out
}

fn way_of(word: &str) -> Option<Way> {
    match word.trim_matches(|c: char| !c.is_ascii_alphabetic()).to_ascii_lowercase().as_str() {
        "w" | "wide" | "width" => Some(Way::W),
        "d" | "deep" | "depth" => Some(Way::D),
        "h" | "high" | "height" | "tall" | "ht" => Some(Way::H),
        "l" | "long" | "length" | "lg" => Some(Way::L),
        "diameter" | "dia" | "diam" => Some(Way::Dia),
        _ => None,
    }
}

/// The word that stands right after a place in the line, and the one right before.
fn word_after(c: &[char], at: usize) -> String {
    let mut i = at;
    while c.get(i).is_some_and(|x| *x == ' ' || *x == '(') {
        i += 1;
    }
    c[i.min(c.len())..].iter().take_while(|x| x.is_ascii_alphabetic()).collect()
}

fn word_before(c: &[char], at: usize) -> String {
    let mut i = at;
    while i > 0 && matches!(c[i - 1], ' ' | ':' | '=' | ')' | '.') {
        i -= 1;
    }
    let end = i;
    while i > 0 && c[i - 1].is_ascii_alphabetic() {
        i -= 1;
    }
    c[i..end].iter().collect()
}

/// Whether what stands between two lengths is only "x" or "by": the two are written
/// as one size.
fn by_between(c: &[char], from: usize, to: usize) -> bool {
    let between: String = c[from.min(to)..to].iter().collect::<String>().to_ascii_lowercase();
    let mut words = between.split(|ch: char| !ch.is_ascii_alphabetic()).filter(|w| !w.is_empty());
    let mut by = false;
    for w in &mut words {
        if w == "x" || w == "by" {
            by = true;
        } else if way_of(w).is_none() {
            return false;
        }
    }
    by
}

/// One figure of a line: a length, or a range or a choice of lengths, which is no one size.
#[derive(Clone, Debug)]
struct Figure {
    number: f64,
    unit: Option<Unit>,
    span: (usize, usize),
    written: String,
    /// The range or the choice as written ("33 to 35 in"); None for one length.
    range: Option<String>,
}

/// A size a line gives: which way it runs, and its value in inches, or the range it is written as.
#[derive(Clone, Debug)]
struct Size {
    way: Way,
    value: Result<f64, String>,
    /// What a size not in inches was on the sheet.
    said: String,
}

/// What a line's figures come to.
#[derive(Clone, Debug, Default)]
struct Sizes {
    sizes: Vec<Size>,
    /// No order was named and none of the figures was: read by position.
    by_position: bool,
}

/// How near two figures for one size are the same size, in inches: a sixteenth, which is what a sheet rounds
/// millimetres to.
const SAME_SIZE_IN: f64 = 1.0 / 16.0 + 1.0e-9;

/// A unit written apart from its figure: "Width (in): 21", "Dimensions (W x D x H, mm)", "in inches". None where the line
/// names two ("Width (in/mm)"): which figure is in which is not said.
fn unit_apart(c: &[char]) -> Option<Unit> {
    let mut found: Vec<(Unit, bool)> = Vec::new();
    let mut i = 0;
    while i < c.len() {
        if !c[i].is_ascii_alphabetic() || (i > 0 && c[i - 1].is_ascii_alphanumeric()) {
            i += 1;
            continue;
        }
        let word_end = (i..c.len()).find(|&j| !c[j].is_ascii_alphabetic()).unwrap_or(c.len());
        // Not a figure's own unit: what stands before it is no figure.
        let after_figure = (0..i).rev().find(|&b| c[b] != ' ').is_some_and(|b| c[b].is_ascii_digit());
        if let Some((unit, end)) = unit_at(c, i).filter(|_| !after_figure) {
            let short = word_end - i <= 2 && !matches!(unit, Unit::Mm | Unit::Cm);
            // "in inches": the first is no unit.
            let leads = short && c.get(end) == Some(&' ') && unit_at(c, end + 1).is_some();
            if !leads {
                found.push((unit, !short || (c.get(end) == Some(&')') && c[..i].contains(&'('))));
            }
        }
        i = word_end;
    }
    let (unit, sure) = *found.first()?;
    (found.iter().all(|f| f.0 == unit) && (sure || found.iter().any(|f| f.1))).then_some(unit)
}

fn text(c: &[char], from: usize, to: usize) -> String {
    c[from.min(c.len())..to.min(c.len()).max(from.min(c.len()))].iter().collect()
}

/// Every figure of a line, a range taken as one ("33 to 35 in", "14-16 in", "28 in - 32 in").
fn figures(c: &[char]) -> Vec<Figure> {
    let mut out: Vec<Figure> = Vec::new();
    for l in lengths(c) {
        if let Some(last) = out.last_mut() {
            let between = text(c, last.span.1, l.span.0).trim().to_ascii_lowercase();
            if matches!(between.as_str(), "-" | "to" | "thru" | "through" | "or") || (between == "and" && word_before(c, last.span.0).eq_ignore_ascii_case("between")) {
                last.span.1 = l.span.1;
                last.unit = l.unit.or(last.unit);
                last.written = text(c, last.span.0, l.span.1);
                last.range = Some(last.written.clone());
                continue;
            }
        }
        out.push(Figure { number: l.number, unit: l.unit, span: l.span, written: l.written, range: None });
    }
    for f in &mut out {
        // "33 in min." is where a size starts, not the size.
        let next = word_after(c, f.span.1).to_ascii_lowercase();
        if f.range.is_none() && matches!(next.as_str(), "min" | "max" | "minimum" | "maximum") {
            f.range = Some(format!("{} {next}", f.written.trim()));
        }
    }
    // In "24 x 18 x 30 in" the unit is written once, at the end.
    for i in (0..out.len().saturating_sub(1)).rev() {
        if out[i].unit.is_none() && out[i + 1].unit.is_some() && by_between(c, out[i].span.1, out[i + 1].span.0) {
            out[i].unit = out[i + 1].unit;
        }
    }
    if let Some(unit) = out.iter().any(|f| f.unit.is_none()).then(|| unit_apart(c)).flatten() {
        // Written once for the line, it is the unit of every figure only where no figure has one of its own.
        if out.iter().all(|f| f.unit.is_none()) {
            out.iter_mut().for_each(|f| f.unit = Some(unit));
        }
    }
    out
}

/// The order a line names its sizes in ("W x D x H", "Width x Depth x Height", "(H/W/D)"), and where it stands. Two
/// names or more with nothing but "x", "by", a slash or a comma between them.
fn order_named(c: &[char]) -> Option<(Vec<Way>, (usize, usize))> {
    let mut words: Vec<(String, usize, usize)> = Vec::new();
    let mut i = 0;
    while i < c.len() {
        if !c[i].is_ascii_alphabetic() {
            i += 1;
            continue;
        }
        let from = i;
        while c.get(i).is_some_and(char::is_ascii_alphabetic) {
            i += 1;
        }
        // A letter that is part of a figure or a model ("3W", "D2") names no size.
        if !(from > 0 && c[from - 1].is_ascii_digit()) && !c.get(i).is_some_and(char::is_ascii_digit) {
            words.push((text(c, from, i), from, i));
        }
    }
    // "WxDxH" and "WDH" are one word each.
    for (word, from, to) in &words {
        let lower = word.to_ascii_lowercase();
        let parts: Vec<Option<Way>> = if lower.contains('x') && lower.len() >= 3 {
            lower.split('x').map(way_of).collect()
        } else if word.len() == 3 && word.chars().all(|ch| matches!(ch, 'W' | 'D' | 'H' | 'L')) {
            word.chars().map(|ch| way_of(&ch.to_string())).collect()
        } else {
            continue;
        };
        if let Some(ways) = parts.into_iter().collect::<Option<Vec<Way>>>() {
            return Some((ways, (*from, *to)));
        }
    }
    let (mut ways, mut span): (Vec<Way>, (usize, usize)) = (Vec::new(), (0, 0));
    let mut joined = false;
    for (word, from, to) in &words {
        let gap_is = |ok: &str| text(c, span.1, *from).chars().all(|ch| ch == ' ' || ok.contains(ch));
        let lower = word.to_ascii_lowercase();
        if !ways.is_empty() && (lower == "x" || lower == "by") && gap_is(".") {
            joined = true;
            span.1 = *to;
        } else if let Some(way) = way_of(word) {
            let gap = text(c, span.1, *from);
            let marked = gap.chars().any(|ch| "/*,\u{d7}".contains(ch));
            if !ways.is_empty() && gap_is("./*,\u{d7}") && (joined || marked) {
                ways.push(way);
                span.1 = *to;
            } else {
                if ways.len() >= 2 {
                    break;
                }
                (ways, span) = (vec![way], (*from, *to));
            }
            joined = false;
        } else {
            if ways.len() >= 2 {
                break;
            }
            (ways, joined) = (Vec::new(), false);
        }
    }
    (ways.len() >= 2).then_some((ways, span))
}

/// The words of a piece of a line, in small letters.
fn words_of(piece: &str) -> Vec<String> {
    piece.to_ascii_lowercase().split(|ch: char| !ch.is_ascii_alphabetic()).filter(|w| !w.is_empty()).map(str::to_string).collect()
}

/// A word that leaves a size the item's own: the ruled five, and those that say only that a size follows.
fn own_word(word: &str) -> bool {
    matches!(word, "cabinet" | "unit" | "overall" | "product" | "net" | "dimension" | "dimensions" | "dim" | "dims" | "size" | "sizes" | "measurements" | "measures" | "specification" | "specifications" | "specs" | "approx" | "approximate" | "the" | "in" | "inches" | "inch" | "mm" | "cm")
        || way_of(word).is_some()
        || matches!(word, "x" | "by")
}

/// A word that makes a size another part's, wherever it stands by it: what it is packed in, what it fits, what joins it.
fn part_word(word: &str) -> bool {
    const PARTS: [&str; 42] = [
        "shipping", "ship", "shipped", "carton", "crate", "crated", "package", "packaged", "packaging", "packed", "pallet", "boxed", "rough", "opening", "openings", "cutout", "cut", "clearance", "clearances", "duct",
        "ducts", "collar", "supply", "return", "flue", "vent", "venting", "pipe", "piping", "connection", "connections", "inlet", "outlet", "drain", "hole", "holes", "filter", "filters", "interior", "inside", "hose", "cord",
    ];
    PARTS.contains(&word)
}

/// Whether a piece of a line names a part of the thing, and not the thing: "Gas Range 30 in W" is a range.
fn names_a_part(piece: &str) -> bool {
    // Parts whose words stand in the names of whole things too.
    let either = |w: &str| matches!(w, "gas" | "coil" | "door" | "drawer" | "bowl" | "basin" | "shelf" | "pad" | "grille" | "clear");
    let words = words_of(piece);
    words.iter().any(|w| part_word(w)) || (words.iter().any(|w| either(w)) && kind_said(piece).is_none())
}

/// Whether what stands before a size leaves it the item's own. What runs up to a colon, or to the size's own word, names
/// what is measured, and it is the item's only in the item's words; a title before the figures ("Harbor Vanity 36 in W")
/// is the item, unless it names a part.
fn heads_own(head: &str, names_the_size: bool) -> bool {
    let near = head.rsplit("   ").next().unwrap_or(head);
    if names_a_part(head) {
        return false;
    }
    let strict = names_the_size || near.contains(':');
    !strict || words_of(near).iter().all(|w| own_word(w))
}

/// Whether what stands after a size, up to the next stop, leaves it the item's own.
fn tail_own(tail: &str) -> bool {
    !names_a_part(tail.split([',', ';']).next().unwrap_or(tail))
}

/// The sizes a line gives, each with the way it runs, in inches. Empty where it gives none, or none that is the item's.
fn sizes_in(line: &str) -> Sizes {
    let c = plain(line);
    let found = figures(&c);
    let said = |f: &Figure, u: Unit| match u {
        Unit::In => f.written.clone(),
        Unit::Ft => format!("{} on the sheet", f.written.trim()),
        Unit::Mm => format!("{} mm on the sheet", f.number),
        Unit::Cm => format!("{} cm on the sheet", f.number),
        Unit::M => format!("{} m on the sheet", f.number),
    };
    let size = |way: Way, f: &Figure| {
        let unit = f.unit?;
        let value = match &f.range {
            Some(range) => Err(range.trim().to_string()),
            None => Ok(unit.inches(f.number)),
        };
        Some(Size { way, value, said: said(f, unit) })
    };
    if found.is_empty() {
        return Sizes::default();
    }
    // The figures written as one size: with "x" or "by" between them; a comma or a slash too, where the line names its order.
    let runs = |comma: bool| -> Vec<Vec<Figure>> {
        let mut runs: Vec<Vec<Figure>> = Vec::new();
        for f in &found {
            let joins = runs.last().and_then(|r| r.last()).is_some_and(|last| {
                let between = text(&c, last.span.1, f.span.0);
                by_between(&c, last.span.1, f.span.0) || (comma && between.contains([',', '/']) && between.chars().all(|ch| matches!(ch, ' ' | ',' | '/')))
            });
            match runs.last_mut() {
                Some(run) if joins => run.push(f.clone()),
                _ => runs.push(vec![f.clone()]),
            }
        }
        for run in &mut runs {
            if let Some(unit) = run.last().and_then(|f| f.unit) {
                run.iter_mut().filter(|f| f.unit.is_none()).for_each(|f| f.unit = Some(unit));
            }
        }
        runs
    };
    // The line names its order: each figure has the name that stands in its place, or none has.
    if let Some((ways, span)) = order_named(&c) {
        let alike = ways.iter().enumerate().any(|(i, w)| ways[..i].contains(w));
        let run = runs(true).into_iter().find(|r| r.len() == ways.len() && r.iter().all(|f| f.unit.is_some()));
        let Some(run) = run.filter(|_| !alike) else { return Sizes::default() };
        let (from, to) = (run[0].span.0, run[run.len() - 1].span.1);
        let head = text(&c, 0, span.0.min(from));
        let middle = if span.1 <= from { text(&c, span.1, from) } else { String::new() };
        if !heads_own(&head, kind_said(&head).is_none() && !head.chars().any(|ch| ch.is_ascii_digit())) || names_a_part(&middle) || !tail_own(&text(&c, to.max(span.1), c.len())) {
            return Sizes::default();
        }
        return Sizes { sizes: ways.iter().zip(&run).filter_map(|(way, f)| size(*way, f)).collect(), by_position: false };
    }
    // Labels stand before every length ("Width 21 in") or after every one ("21 in W"):
    // whichever the first length with a unit shows.
    let with_unit: Vec<Figure> = found.iter().filter(|f| f.unit.is_some()).cloned().collect();
    // The name before a figure, past a unit in brackets ("Width (in): 21", "Width in inches: 21"), and where it starts.
    let before = |f: &Figure| -> Option<(Way, usize)> {
        let mut at = f.span.0;
        loop {
            while at > 0 && matches!(c[at - 1], ' ' | ':' | '=' | ')' | '(' | '.' | ',' | '-') {
                at -= 1;
            }
            let from = (0..at).rev().take_while(|&i| c[i].is_ascii_alphabetic()).last()?;
            let word = text(&c, from, at).to_ascii_lowercase();
            if let Some(way) = way_of(&word) {
                return Some((way, from));
            }
            let is_unit = unit_at(&c, from).is_some_and(|(_, end)| end >= at) && !(from > 0 && c[from - 1].is_ascii_digit());
            if !is_unit || from == 0 {
                return None;
            }
            at = from;
        }
    };
    let mut out = Sizes::default();
    let before_first = with_unit.first().is_some_and(|f| before(f).is_some());
    let any_after = !before_first && with_unit.iter().any(|f| way_of(&word_after(&c, f.span.1)).is_some());
    // What names the whole line, up to a colon before its first size: "Shipping: Width 30 in  Depth 18 in".
    let mut last_end = 0;
    for (i, f) in with_unit.iter().enumerate() {
        let mut f = f.clone();
        if before_first {
            let Some((way, from)) = before(&f) else { continue };
            let whole = text(&c, 0, before(&with_unit[0]).map_or(0, |b| b.1));
            let head = text(&c, last_end, from);
            let sticky = whole.contains(':') && !heads_own(&whole, true);
            last_end = f.span.1;
            // Another figure for the same size: the same one in another unit, or a choice ("33 in, 35 in or 37 in").
            for more in with_unit.iter().skip(i + 1) {
                let between = text(&c, f.span.1, more.span.0).to_ascii_lowercase();
                let listed = !between.trim().is_empty() && words_of(&between).iter().all(|w| w == "or" || w == "and") && !between.contains("   ");
                if before(more).is_some() || !listed || !word_after(&c, more.span.1).is_empty() {
                    break;
                }
                let (Some(a), Some(b)) = (f.unit, more.unit) else { break };
                if f.range.is_none() && more.range.is_none() && (a.inches(f.number) - b.inches(more.number)).abs() <= SAME_SIZE_IN {
                    continue;
                }
                f.range = Some(text(&c, f.span.0, more.span.1));
                f.span.1 = more.span.1;
            }
            let tail = text(&c, f.span.1, c.len());
            // What follows is another size's name, or a word of this one's.
            let tail_words = with_unit.get(i + 1).map_or(tail.clone(), |n| text(&c, f.span.1, before(n).map_or(n.span.0, |b| b.1)));
            let next_is_labelled = with_unit.get(i + 1).is_some_and(|n| before(n).is_some());
            if sticky || !heads_own(&head, true) || (!next_is_labelled && !tail_own(&tail_words)) {
                continue;
            }
            out.sizes.extend(size(way, &f));
        } else {
            let after = word_after(&c, f.span.1);
            // The word after a range's "min" is not looked for: it is no size.
            let Some(way) = way_of(&after) else { continue };
            let end = f.span.1 + text(&c, f.span.1, c.len()).find(after.as_str()).unwrap_or(0) + after.len();
            // "6 in wide duct": the word that follows straight on says whose it is.
            let next: String = text(&c, end, c.len()).trim_start_matches([' ', '.']).chars().take_while(char::is_ascii_alphabetic).collect::<String>().to_ascii_lowercase();
            let its_own = next.is_empty() || own_word(&next) || matches!(next.as_str(), "and" | "with" | "or" | "at") || kind_said(&next).is_some();
            if its_own && heads_own(&text(&c, 0, with_unit[0].span.0), false) {
                out.sizes.extend(size(way, &f));
            }
        }
    }
    if before_first || any_after {
        return out;
    }
    // No letters: three in a row, written "by" each other, are width, depth and height.
    if let Some(run) = runs(false).into_iter().find(|r| r.len() == 3 && r.iter().all(|f| f.unit.is_some())) {
        if heads_own(&text(&c, 0, run[0].span.0), false) && tail_own(&text(&c, run[2].span.1, c.len())) {
            return Sizes { sizes: run.iter().zip([Way::W, Way::D, Way::H]).filter_map(|(f, w)| size(w, f)).collect(), by_position: true };
        }
    }
    Sizes::default()
}

/// The weight a line gives in pounds, or the range it is written as, and a note where it was in kilograms.
fn weight_in(line: &str) -> Option<(Result<f64, String>, Option<String>)> {
    let c = plain(line);
    let mut last: Option<(usize, usize)> = None;
    for i in 0..c.len() {
        if !c[i].is_ascii_digit() || (i > 0 && (c[i - 1].is_ascii_alphanumeric() || c[i - 1] == '.')) {
            continue;
        }
        let Some((x, end)) = digits_at(&c, i) else { continue };
        let at = if c.get(end) == Some(&' ') { end + 1 } else { end };
        let unit = [("lbs", 1.0), ("lb.", 1.0), ("lb", 1.0), ("pounds", 1.0), ("#", 1.0), ("kg", 2.204_622_621_8)].into_iter().find(|(w, _)| if *w == "#" { c.get(at) == Some(&'#') } else { word_at(&c, at, w.trim_end_matches('.')) });
        if let Some((word, k)) = unit {
            // "120 to 135 lb", "120 lb - 135 lb".
            let next = (at + word.len()..c.len()).find(|&j| c[j].is_ascii_digit());
            let joins = |from: usize, to: usize| matches!(text(&c, from, to).trim_start_matches([' ', '.']).trim().to_ascii_lowercase().as_str(), "-" | "to" | "or" | "/");
            if let Some((from, _)) = last.filter(|(_, e)| joins(*e, i)) {
                return Some((Err(text(&c, from, at + word.len())), None));
            }
            if let Some(j) = next.filter(|&j| joins(at + word.len(), j)) {
                let end = digits_at(&c, j).map_or(j, |d| d.1);
                let end = if word_at(&c, end + 1, word) { end + 1 + word.len() } else { end };
                return Some((Err(text(&c, i, end)), None));
            }
            return Some((Ok(x * k), (word == "kg").then(|| format!("{x} kg on the sheet, at 2.2046 lb to the kilogram"))));
        }
        last = Some((i, end));
    }
    // "Weight (lb): 96": the unit once, by the name.
    let words = words_of(line);
    let (pounds, kilos) = (words.iter().any(|w| matches!(w.as_str(), "lb" | "lbs" | "pounds")), words.iter().any(|w| w == "kg"));
    let only = figures(&c);
    match (pounds != kilos, only.as_slice()) {
        (true, [f]) if f.unit.is_none() && f.range.is_none() => Some(if pounds { (Ok(f.number), None) } else { (Ok(f.number * 2.204_622_621_8), Some(format!("{} kg on the sheet, at 2.2046 lb to the kilogram", f.number))) }),
        _ => None,
    }
}

/// What follows a label in a line: "Model: NV-3621" gives "NV-3621".
fn after_label(line: &str, labels: &[&str]) -> Option<String> {
    let lower = line.to_ascii_lowercase();
    for label in labels {
        let Some(at) = lower.find(label) else { continue };
        // The label is a word of its own: "model", not "remodel".
        if at > 0 && lower.as_bytes()[at - 1].is_ascii_alphabetic() {
            continue;
        }
        let mut rest = line[at + label.len()..].trim_start();
        for lead in ["number", "Number", "no.", "No.", "NO.", "no", "No", "#", ":", "="] {
            if let Some(cut) = rest.strip_prefix(lead) {
                // "no" is a lead only as a word of its own ("Model No 12", not "Model Nova").
                if lead.chars().all(|ch| ch.is_ascii_alphabetic()) && cut.chars().next().is_some_and(|ch| ch.is_ascii_alphabetic()) {
                    continue;
                }
                rest = cut.trim_start();
            }
        }
        let rest = rest.trim_start_matches([':', '#', '=']).trim();
        // To the end of its column.
        let value = rest.split("   ").next().unwrap_or("").trim();
        if !value.is_empty() {
            return Some(value.to_string());
        }
    }
    None
}

const MODEL_LABELS: [&str; 9] = ["model", "catalog no", "catalog #", "cat. no", "cat no", "item no", "item #", "part no", "sku"];
const MAKER_LABELS: [&str; 5] = ["manufacturer", "manufactured by", "made by", "mfr.", "mfr"];

/// A line of the sheet as it is to be read. A row of a table of models is read as the lines it stands for, each with the
/// row as written for its source.
#[derive(Clone, Debug)]
struct Line {
    /// What is read.
    read: String,
    /// What is quoted: the line as written.
    said: String,
    note: Option<String>,
    tall: f64,
}

/// Read a sheet's lines, each with how tall its letters are (0 where that is not known). A sheet of more than one model
/// gives its models and nothing else: `read_model` takes the one that is named.
pub fn read(lines: &[(String, f64)]) -> Sheet {
    read_model(lines, None).unwrap_or_default()
}

/// Read a sheet for one of its models, by its name on the sheet. Refused where the sheet has no such model.
pub fn read_model(lines: &[(String, f64)], model: Option<&str>) -> Result<Sheet, String> {
    let (models, its) = models::lines_of(lines, model)?;
    if models.len() > 1 && model.is_none() {
        return Ok(Sheet { models: models.into_iter().map(|f| f.value).collect(), ..Sheet::default() });
    }
    let chosen = match model {
        Some(asked) => models.iter().find(|m| models::is_called(&m.value, asked)).cloned(),
        None => models.first().cloned(),
    };
    let mut sheet = Sheet { model: chosen, models: models.into_iter().map(|f| f.value).collect(), ..Sheet::default() };
    /// A size read, with its line.
    struct Got {
        size: Size,
        line: String,
        note: Option<String>,
        by_position: bool,
    }
    let mut got: Vec<Got> = Vec::new();
    let mut weights: Vec<(bool, Result<f64, String>, Option<String>, String)> = Vec::new();
    let mut plain_lines: Vec<usize> = Vec::new();
    // Every line with a figure, by its place, and whether it was used.
    let mut used: Vec<bool> = vec![false; its.len()];
    for (n, line) in its.iter().enumerate() {
        let lower = line.read.to_ascii_lowercase();
        if after_label(&line.read, &MODEL_LABELS).is_some() {
            // What stands on the model's own line past it ("Model BX-060, Width 17 in") is read too.
            used[n] = sheet.model.as_ref().is_some_and(|m| m.line == line.said || line.read.contains(&m.value));
            if sheet.model.as_ref().is_none_or(|m| m.value.len() + 24 > line.read.len()) || sizes_in(&line.read).sizes.is_empty() {
                continue;
            }
        }
        if sheet.maker.is_none() {
            if let Some(value) = after_label(&line.read, &MAKER_LABELS) {
                sheet.maker = Some(Found { value, line: line.said.clone(), note: None });
                used[n] = true;
                continue;
            }
        }
        if lower.contains("weight") || lower.contains("wt.") || lower.contains(" wt ") {
            if let Some((value, note)) = weight_in(&line.read) {
                let head = lower.split(|ch: char| ch.is_ascii_digit()).next().unwrap_or("").replace("weight", " ").replace("wt", " ");
                weights.push((words_of(&head).iter().all(|w| own_word(w)), value, note.or_else(|| line.note.clone()), line.said.clone()));
                used[n] = true;
            }
        }
        let sizes = sizes_in(&line.read);
        if !sizes.sizes.is_empty() {
            used[n] = true;
        }
        got.extend(sizes.sizes.into_iter().map(|size| Got { size, line: line.said.clone(), note: line.note.clone(), by_position: sizes.by_position }));
        if !used[n] {
            plain_lines.push(n);
        }
    }
    // Three figures read by their places stand where no line names a size, and beside one that agrees; else the named ones do.
    let same = |a: &Result<f64, String>, b: &Result<f64, String>| matches!((a, b), (Ok(a), Ok(b)) if (a - b).abs() <= SAME_SIZE_IN);
    let mut left: Vec<String> = Vec::new();
    for g in got.iter().filter(|g| g.by_position) {
        if got.iter().any(|h| !h.by_position && h.size.way == g.size.way && !same(&g.size.value, &h.size.value)) && !left.contains(&g.line) {
            left.push(g.line.clone());
        }
    }
    got.retain(|g| !(g.by_position && left.contains(&g.line)));
    // Which of width, depth and height each is: one figure, or why there is none.
    let get = |way: Way, what: &'static str, extra: Option<&str>| -> Option<Result<Found<f64>, Unsure>> {
        let its: Vec<&Got> = got.iter().filter(|g| g.size.way == way).collect();
        let first = its.iter().find(|g| !g.by_position).or(its.first())?;
        let unsure = |why: String| {
            let mut lines: Vec<String> = Vec::new();
            for g in &its {
                if !lines.contains(&g.line) {
                    lines.push(g.line.clone());
                }
            }
            Unsure { what, why: format!("{why} on the sheet: say which"), lines }
        };
        let as_written = |g: &Got| match &g.size.value {
            Ok(_) => g.size.said.trim().trim_end_matches(" on the sheet").to_string(),
            Err(range) => range.clone(),
        };
        if its.iter().any(|g| g.size.value != first.size.value && !same(&g.size.value, &first.size.value)) {
            let mut said: Vec<String> = Vec::new();
            for g in &its {
                if !said.contains(&as_written(g)) {
                    said.push(as_written(g));
                }
            }
            return Some(Err(unsure(crate::view::listed(&said))));
        }
        let value = match &first.size.value {
            Ok(value) => *value,
            Err(range) => return Some(Err(unsure(range.clone()))),
        };
        let mut notes: Vec<String> = Vec::new();
        if first.size.said.ends_with("on the sheet") {
            notes.push(first.size.said.clone());
        }
        if first.by_position {
            notes.push("the sheet does not say which size is which: read as width by depth by height, in the order written".into());
        }
        notes.extend(extra.map(str::to_string));
        notes.extend(first.note.clone());
        Some(Ok(Found { value, line: first.line.clone(), note: (!notes.is_empty()).then(|| notes.join("; ")) }))
    };
    let has = |way: Way| got.iter().any(|g| g.size.way == way);
    const LENGTH: &str = "the sheet's length, taken as the width along the wall";
    const ROUND: &str = "the sheet's diameter: a round thing is as wide as it is deep";
    let (width, depth) = match (has(Way::W), has(Way::D), has(Way::L)) {
        // Length and width, as furniture is written: the length runs along the wall.
        (true, false, true) => (get(Way::L, "width", Some(LENGTH)), get(Way::W, "depth", Some("the sheet's width, taken as the depth out from the wall"))),
        (false, _, true) => (get(Way::L, "width", Some(LENGTH)), get(Way::D, "depth", None)),
        (false, false, false) => (get(Way::Dia, "width", Some(ROUND)), get(Way::Dia, "depth", Some(ROUND))),
        _ => {
            left.extend(got.iter().filter(|g| g.size.way == Way::Dia).map(|g| g.line.clone()));
            (get(Way::W, "width", None), get(Way::D, "depth", None))
        }
    };
    let height = get(Way::H, "height", None);
    for (read, to) in [(width, &mut sheet.width), (depth, &mut sheet.depth), (height, &mut sheet.height)] {
        match read {
            Some(Ok(found)) => *to = Some(found),
            Some(Err(why)) => sheet.unsure.push(why),
            None => {}
        }
    }
    // The item's own weight before its weight in the carton.
    let first = weights.iter().position(|w| w.0).or((!weights.is_empty()).then_some(0));
    if let Some(at) = first {
        let (own, value, note, line) = weights[at].clone();
        let others: Vec<&(bool, Result<f64, String>, Option<String>, String)> = weights.iter().filter(|w| own && w.0 && w.1 != value).collect();
        match value {
            Ok(value) if others.is_empty() => sheet.weight = Some(Found { value, line: line.clone(), note }),
            Ok(_) => sheet.unsure.push(Unsure { what: "weight", why: "two weights on the sheet: say which".into(), lines: std::iter::once(line.clone()).chain(others.iter().map(|w| w.3.clone())).collect() }),
            Err(range) => sheet.unsure.push(Unsure { what: "weight", why: format!("{range} on the sheet: say which"), lines: vec![line.clone()] }),
        }
        let quoted: Vec<String> = sheet.unsure.iter().filter(|u| u.what == "weight").flat_map(|u| u.lines.clone()).collect();
        left.extend(weights.iter().filter(|w| w.3 != line && !quoted.contains(&w.3) && !got.iter().any(|g| g.line == w.3)).map(|w| w.3.clone()));
    }
    // The name: the tallest of the first lines that say nothing else; the first of them
    // when none is taller.
    let candidates: Vec<usize> = plain_lines.into_iter().filter(|&n| n < 12 && its[n].read.chars().any(|c| c.is_alphabetic()) && !(its[n].read != its[n].said)).collect();
    let tallest = candidates.iter().map(|&n| its[n].tall).fold(0.0, f64::max);
    let title = candidates.iter().find(|&&n| its[n].tall >= tallest - 0.25).copied();
    if let Some(n) = title {
        used[n] = true;
        sheet.name = Some(Found { value: its[n].said.trim().to_string(), line: its[n].said.clone(), note: None });
        // A first line that does not say what the thing is, over a model: it is the maker's.
        let said = its[n].said.trim();
        let papers = words_of(said).iter().any(|w| matches!(w.as_str(), "submittal" | "specification" | "specifications" | "data" | "sheet" | "dimensions" | "product" | "features" | "model" | "models"));
        if sheet.maker.is_none() && sheet.model.is_some() && kind_said(said).is_none() && !papers && !said.contains(':') && !said.chars().any(|c| c.is_ascii_digit()) {
            sheet.maker = Some(Found { value: said.to_string(), line: its[n].said.clone(), note: Some("the sheet's first line, taken as the maker".into()) });
        }
    }
    sheet.kind = models::kind_on(&its);
    // What has a figure and was not used, as written and once.
    for (n, line) in its.iter().enumerate() {
        // A row of a table is used where any of its columns is.
        let a_row_used = line.read != line.said && its.iter().zip(&used).any(|(l, u)| *u && l.said == line.said);
        if (!used[n] && !a_row_used && line.said.chars().any(|c| c.is_ascii_digit()) || left.contains(&line.said)) && !sheet.not_read.contains(&line.said) {
            sheet.not_read.push(line.said.clone());
        }
    }
    Ok(sheet)
}

/// What kind of thing a name says it is, and the word that says so: a vanity is a
/// furnishing, a lavatory a fixture, an air handler a piece of equipment. None when the
/// name does not say; then whoever brings the sheet in says which.
pub fn kind_said(name: &str) -> Option<(crate::Kind, &'static str)> {
    use crate::Kind;
    const WORDS: [(&str, Kind); 46] = [
        ("air handler", Kind::Equipment), ("furnace", Kind::Equipment), ("boiler", Kind::Equipment), ("water heater", Kind::Equipment), ("heat pump", Kind::Equipment),
        ("condenser", Kind::Equipment), ("condensing unit", Kind::Equipment), ("pump", Kind::Equipment), ("fan", Kind::Equipment), ("panelboard", Kind::Equipment),
        ("load center", Kind::Equipment), ("range", Kind::Equipment), ("refrigerator", Kind::Equipment), ("dishwasher", Kind::Equipment), ("washer", Kind::Equipment),
        ("dryer", Kind::Equipment), ("heater", Kind::Equipment), ("ventilator", Kind::Equipment),
        ("lavatory", Kind::Fixture), ("water closet", Kind::Fixture), ("toilet", Kind::Fixture), ("sink", Kind::Fixture), ("bathtub", Kind::Fixture), ("tub", Kind::Fixture),
        ("shower", Kind::Fixture), ("faucet", Kind::Fixture), ("register", Kind::Fixture), ("grille", Kind::Fixture), ("diffuser", Kind::Fixture), ("receptacle", Kind::Fixture),
        ("luminaire", Kind::Fixture), ("light", Kind::Fixture),
        ("vanity", Kind::Furnishing), ("cabinet", Kind::Furnishing), ("casework", Kind::Furnishing), ("bookcase", Kind::Furnishing), ("shelving", Kind::Furnishing),
        ("shelf", Kind::Furnishing), ("table", Kind::Furnishing), ("desk", Kind::Furnishing), ("chair", Kind::Furnishing), ("sofa", Kind::Furnishing), ("bed", Kind::Furnishing),
        ("bench", Kind::Furnishing), ("wardrobe", Kind::Furnishing), ("locker", Kind::Furnishing),
    ];
    let lower = name.to_ascii_lowercase();
    let words: Vec<&str> = lower.split(|c: char| !c.is_ascii_alphabetic()).filter(|w| !w.is_empty()).collect();
    // The earliest word in the name wins: a "vanity sink top" is a vanity.
    let mut best: Option<(usize, crate::Kind, &'static str)> = None;
    for (word, kind) in WORDS {
        let parts: Vec<&str> = word.split(' ').collect();
        if let Some(at) = words.windows(parts.len()).position(|w| w == parts.as_slice()) {
            if best.is_none_or(|(was, ..)| at < was) {
                best = Some((at, kind, word));
            }
        }
    }
    best.map(|(_, kind, word)| (kind, word))
}

/// An item made from a sheet, and an account of the making: what was read and from
/// which line, and what the sheet did not say.
pub struct Made {
    pub name: String,
    pub item: crate::Item,
    /// What was read: what it is, its value as read, the line it was read from, a note.
    pub read: Vec<(&'static str, String, String, Option<String>)>,
    /// What no line of the sheet was found for, and is Unknown until someone enters it.
    pub missing: Vec<&'static str>,
    /// What the sheet speaks of and does not settle, Unknown too: a range, or two lines that differ.
    pub unsure: Vec<Unsure>,
}

/// The item a sheet describes. `called` is what the sheet is called (its file's name)
/// and `page` the page read: together with the line as written they are each value's
/// source. Everything read is Assumed: a sheet says what the maker meant to make, not
/// what is on the truck.
pub fn item_of(sheet: &Sheet, called: &str, page: usize, category: crate::Kind) -> Made {
    use crate::units::Len;
    use crate::value::{Status, Val};
    let from = |line: &str, note: &Option<String>| format!("{called}, page {page}: \u{201c}{line}\u{201d}{}", note.as_ref().map(|n| format!(" ({n})")).unwrap_or_default());
    // A range or two figures: Unknown, and the item says what the sheet says of it and where.
    let not_found = |what: &str| match sheet.unsure.iter().find(|u| u.what == what) {
        Some(u) => format!("{} ({called}, page {page}: {})", u.why, u.lines.iter().map(|l| format!("\u{201c}{l}\u{201d}")).collect::<Vec<_>>().join(", ")),
        None => format!("{what} was not found on {called}, page {page}"),
    };
    let mut read = Vec::new();
    let mut missing = Vec::new();
    let mut words = |what: &'static str, found: &Option<Found<String>>| match found {
        Some(f) => {
            read.push((what, f.value.clone(), f.line.clone(), f.note.clone()));
            Val { value: Some(f.value.clone()), unit: String::new(), status: Status::Assumed, source: from(&f.line, &f.note) }
        }
        None => {
            missing.push(what);
            Val::unknown("", &not_found(what))
        }
    };
    let maker = words("maker", &sheet.maker);
    let model = words("model", &sheet.model);
    let mut length = |what: &'static str, found: &Option<Found<f64>>| match found {
        Some(f) => {
            // Shown to the ten-thousandth of an inch; held as worked.
            read.push((what, crate::units::show_length(&Len::One((f.value * 1.0e4).round() / 1.0e4), "in"), f.line.clone(), f.note.clone()));
            Val { value: Some(Len::One(f.value)), unit: "in".to_string(), status: Status::Assumed, source: from(&f.line, &f.note) }
        }
        None => {
            missing.push(what);
            Val::unknown("in", &not_found(what))
        }
    };
    let (width, depth, height) = (length("width", &sheet.width), length("depth", &sheet.depth), length("height", &sheet.height));
    let weight = match &sheet.weight {
        Some(f) => {
            read.push(("weight", format!("{} lb", crate::view::num((f.value * 100.0).round() / 100.0)), f.line.clone(), f.note.clone()));
            Some(Val { value: Some(f.value), unit: "lb".to_string(), status: Status::Assumed, source: from(&f.line, &f.note) })
        }
        None => {
            missing.push("weight");
            Some(Val::unknown("lb", &not_found("weight")))
        }
    };
    let name = sheet.called().unwrap_or_else(|| called.to_string());
    missing.retain(|what| !sheet.unsure.iter().any(|u| u.what == *what));
    // Called by its maker and model, it is still drawn as what the sheet says it is.
    let form = match &sheet.kind {
        Some((kind, words)) if *kind == category && crate::building::forms::form_of(&name).is_none() => crate::building::forms::form_of(words).map(|f| f.name().to_string()),
        _ => None,
    };
    Made { name, item: crate::Item { category, maker, model, width, depth, height, weight, sheet: format!("{called}, page {page}"), division: None, form, priced_as: None }, read, missing, unsure: sheet.unsure.clone() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet(lines: &[(&str, f64)]) -> Sheet {
        read(&lines.iter().map(|(t, s)| (t.to_string(), *s)).collect::<Vec<_>>())
    }

    fn size(s: &Sheet) -> (Option<f64>, Option<f64>, Option<f64>) {
        let r = |f: &Option<Found<f64>>| f.as_ref().map(|f| (f.value * 1.0e4).round() / 1.0e4);
        (r(&s.width), r(&s.depth), r(&s.height))
    }

    /// Every sheet here is made up.
    #[test]
    fn a_vanity_with_its_sizes_on_one_line() {
        let s = sheet(&[("Harbor Vanity 36", 24.0), ("Manufacturer: Northfield Millwork", 12.0), ("Model: NV-3621", 11.0), ("Overall dimensions: 36\" W x 21\" D x 34-1/2\" H", 11.0), ("Shipping weight: 96 lb", 11.0)]);
        assert_eq!(s.name.as_ref().map(|f| f.value.as_str()), Some("Harbor Vanity 36"));
        assert_eq!(s.maker.as_ref().map(|f| f.value.as_str()), Some("Northfield Millwork"));
        assert_eq!(s.model.as_ref().map(|f| f.value.as_str()), Some("NV-3621"));
        assert_eq!(size(&s), (Some(36.0), Some(21.0), Some(34.5)));
        assert_eq!(s.weight.as_ref().map(|f| f.value), Some(96.0));
        // Each keeps the line it was read from, as written, and nothing was guessed.
        assert_eq!(s.height.as_ref().unwrap().line, "Overall dimensions: 36\" W x 21\" D x 34-1/2\" H");
        assert_eq!(s.height.as_ref().unwrap().note, None);
    }

    #[test]
    fn sizes_on_lines_of_their_own_with_the_word_first() {
        let s = sheet(&[("AH-24 Air Handler", 20.0), ("Model No. AH-24-B", 10.0), ("Width 21 in", 10.0), ("Depth 24 in", 10.0), ("Height 49 in", 10.0), ("Weight 135 lbs", 10.0), ("Electrical: 120 V, 15 A", 10.0)]);
        assert_eq!(s.name.as_ref().map(|f| f.value.as_str()), Some("AH-24 Air Handler"));
        assert_eq!(s.model.as_ref().map(|f| f.value.as_str()), Some("AH-24-B"));
        assert_eq!(size(&s), (Some(21.0), Some(24.0), Some(49.0)));
        assert_eq!(s.weight.as_ref().map(|f| f.value), Some(135.0));
        assert_eq!(s.maker, None);
        // The words first, all on one line.
        let one = sheet(&[("Cabinet", 0.0), ("Width 21 in  Depth 24 in  Height 49 in", 0.0)]);
        assert_eq!(size(&one), (Some(21.0), Some(24.0), Some(49.0)));
    }

    #[test]
    fn what_a_sheet_does_not_say_is_not_made_up() {
        // No height anywhere.
        let s = sheet(&[("Bookcase BK-30", 18.0), ("30 in wide, 12 in deep", 10.0)]);
        assert_eq!(size(&s), (Some(30.0), Some(12.0), None));
        assert_eq!((s.model.clone(), s.maker.clone(), s.weight.clone()), (None, None, None));
        // Two sizes with no letters could be width and depth or width and height: not taken.
        assert_eq!(size(&sheet(&[("Shelf", 0.0), ("30 x 12 in", 0.0)])), (None, None, None));
        // A number with no unit is not a size, and a model number is not one either.
        assert_eq!(size(&sheet(&[("Unit 36", 0.0), ("Series 2400, 3 speeds", 0.0), ("Model: X-36-21-34", 0.0)])), (None, None, None));
    }

    #[test]
    fn three_sizes_with_no_letters_are_read_in_the_order_written_and_say_so() {
        let s = sheet(&[("Storage cube", 0.0), ("24 x 18 x 30 in", 0.0)]);
        assert_eq!(size(&s), (Some(24.0), Some(18.0), Some(30.0)));
        assert!(s.width.as_ref().unwrap().note.as_deref().unwrap().contains("in the order written"));
        let by = sheet(&[("Storage cube", 0.0), ("24\" by 18\" by 30\"", 0.0)]);
        assert_eq!(size(&by), (Some(24.0), Some(18.0), Some(30.0)));
    }

    #[test]
    fn metric_is_turned_to_inches_and_the_millimetres_are_kept_in_the_note() {
        // 600 / 25.4 = 23.6220, 450 / 25.4 = 17.7165, 850 / 25.4 = 33.4646.
        let s = sheet(&[("Base unit", 0.0), ("600 x 450 x 850 mm", 0.0), ("Weight: 40 kg", 0.0)]);
        assert_eq!(size(&s), (Some(23.622), Some(17.7165), Some(33.4646)));
        assert!(s.width.as_ref().unwrap().note.as_deref().unwrap().contains("600 mm on the sheet"), "{:?}", s.width);
        // 40 kg at 2.2046 lb each: 88.18 lb.
        assert!((s.weight.as_ref().unwrap().value - 88.1849).abs() < 1.0e-3);
        // Inches first with millimetres after in brackets: the inches are taken.
        let both = sheet(&[("Base unit", 0.0), ("24\" W x 18\" D x 34\" H (610 x 457 x 864 mm)", 0.0)]);
        assert_eq!(size(&both), (Some(24.0), Some(18.0), Some(34.0)));
        assert_eq!(both.width.as_ref().unwrap().note, None);
    }

    #[test]
    fn fractions_feet_and_inches_and_a_sheets_own_marks() {
        let s = sheet(&[("Tub", 0.0), ("5'-0\" L x 2'-8\" W x 1' 7 1/2\" H", 0.0)]);
        // Length along the wall, width out from it: 60 by 32 by 19.5 in.
        assert_eq!(size(&s), (Some(60.0), Some(32.0), Some(19.5)));
        assert!(s.width.as_ref().unwrap().note.as_deref().unwrap().contains("length, taken as the width"));
        let marks = sheet(&[("Sink", 0.0), ("33\u{2033} W \u{00d7} 22\u{2033} D \u{00d7} 9 3/4\u{2033} H", 0.0)]);
        assert_eq!(size(&marks), (Some(33.0), Some(22.0), Some(9.75)));
        let small = sheet(&[("Bracket", 0.0), ("3/4 in W x 1.5 in D x 6 in H", 0.0)]);
        assert_eq!(size(&small), (Some(0.75), Some(1.5), Some(6.0)));
    }

    #[test]
    fn the_name_is_the_tallest_line_that_says_nothing_else() {
        let s = sheet(&[("SUBMITTAL DATA", 9.0), ("Model: Q-7", 9.0), ("Quiet Fan 80", 22.0), ("Width 9 in", 9.0)]);
        assert_eq!(s.name.as_ref().map(|f| f.value.as_str()), Some("Quiet Fan 80"));
        // With no sizes of letters to go by, the first line.
        let flat = sheet(&[("Quiet Fan 80", 0.0), ("Ceiling exhaust fan", 0.0)]);
        assert_eq!(flat.name.as_ref().map(|f| f.value.as_str()), Some("Quiet Fan 80"));
        assert_eq!(sheet(&[]).name, None);
    }

    #[test]
    fn a_name_says_what_kind_of_thing_it_is_or_does_not() {
        use crate::Kind;
        assert_eq!(kind_said("Harbor Vanity 36"), Some((Kind::Furnishing, "vanity")));
        assert_eq!(kind_said("AH-24 Air Handler"), Some((Kind::Equipment, "air handler")));
        assert_eq!(kind_said("Wall-hung lavatory"), Some((Kind::Fixture, "lavatory")));
        // The earliest word wins; a word inside another is not it.
        assert_eq!(kind_said("Vanity with sink top"), Some((Kind::Furnishing, "vanity")));
        assert_eq!(kind_said("Stable door"), None);
        assert_eq!(kind_said("Model 4400"), None);
    }
}
