//! How a reply writes what the model has worked out (call 465; contract 465W3). Nothing is worked out or rounded here: each takes the
//! figure as the model writes it and changes the writing alone.

use buildos_world::name::WORD;
use buildos_world::value::Status;
use buildos_world::units;

/// A figure with its unit: "35.00", "sheet" is "35 sheets"; "480.0000", "hr" is "480 hr"; "20.00", "LF" stays "20.00 LF". `x` is the
/// figure as a number, to tell one from more than one.
pub(crate) fn counted(figure: &str, x: f64, unit: &str) -> String {
    let said = units::counted(x, unit);
    let word = said.split_once(' ').map_or(unit, |(_, word)| word);
    let a_whole = |figure: &str| match figure.split_once('.') {
        Some((whole, part)) if part.bytes().all(|b| b == b'0') => whole.to_string(),
        _ => figure.to_string(),
    };
    let counts = units::counted(2.0, unit) != format!("2 {unit}");
    let figure = match unit {
        "hr" if figure.contains('.') => figure.trim_end_matches('0').trim_end_matches('.').to_string(),
        _ if counts => a_whole(figure),
        _ => figure.to_string(),
    };
    format!("{figure} {word}")
}

/// A figure of the model's as `show` lists it: "10 %" is "10%", and "0.002088889 pail/SF" is "2.088889 pails per 1,000 SF", the same
/// figure with its point three places on, and "13.2891 sheet" is "13.2891 sheets".
pub(crate) fn figure(text: &str) -> String {
    per_thousand(text).or_else(|| so_many(text)).unwrap_or_else(|| percent(text))
}

/// A count over one is plural: "16 piece" is "16 pieces"; "0.381 roll" and "14 CY" are as they were, and so is anything but a figure and its unit.
fn so_many(text: &str) -> Option<String> {
    let (figure, unit) = text.split_once(' ').filter(|(f, unit)| is_a_figure(f) && !unit.contains([' ', '/', '%']))?;
    let said = units::counted(figure.replace(',', "").parse().ok()?, unit);
    said.split_once(' ').map(|(_, word)| format!("{figure} {word}"))
}

/// "10 %" is "10%"; anything else as it is.
pub(crate) fn percent(text: &str) -> String {
    text.strip_suffix(" %").filter(|t| is_a_figure(t)).map_or_else(|| text.to_string(), |figure| format!("{figure}%"))
}

fn is_a_figure(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b',' | b'-'))
}

/// Only a factor under a hundredth, which nobody reads.
fn per_thousand(text: &str) -> Option<String> {
    let (figure, unit) = text.split_once(' ')?;
    let (bought, of) = unit.split_once('/').filter(|(a, b)| !a.contains([' ', '$']) && !b.contains([' ', '/']))?;
    let part = figure.strip_prefix("0.00").filter(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))?;
    let digits = format!("00{part:0<1}");
    let (whole, rest) = digits.split_at(3);
    let whole = whole.trim_start_matches('0');
    let moved = [if whole.is_empty() { "0" } else { whole }, rest].join(".");
    let moved = moved.trim_end_matches('.');
    let said = units::counted(moved.parse().ok()?, bought);
    Some(format!("{moved} {} per 1,000 {of}", said.split_once(' ').map_or(bought, |(_, word)| word)))
}

/// A note of an assembly's line, "(waste: ~ 5 %; ordered by the pail: ~ 0.002088889 pail/SF; ...)", each figure in it as `figure` writes one.
pub(crate) fn note(text: &str) -> String {
    let Some((line, of)) = text.split_once("   (") else { return text.to_string() };
    let of = of.strip_suffix(')').unwrap_or(of);
    let parts = of.split("; ").map(|part| match part.split_once(": ") {
        Some((what, value)) => {
            let (flag, value) = value.strip_prefix("~ ").map_or(("", value), |v| ("~ ", v));
            format!("{what}: {flag}{}", figure(value))
        }
        None => part.to_string(),
    });
    format!("{line}   ({})", parts.collect::<Vec<_>>().join("; "))
}

/// "includes 5 % waste", as the model says it, with its percent written close.
pub(crate) fn waste(said: String) -> String {
    said.replacen(" % waste", "% waste", 1)
}

/// The label of a row; what a thing is priced by is its assembly.
pub(crate) fn label(label: &str) -> String {
    if label == "condition" { "assembly".into() } else { buildos_world::view::words(label) }
}

/// The size of a run as its trade writes it: "12 in × 8 in" is "12x8 in", "6 in round" is `6" round`.
pub(crate) fn size(text: &str) -> String {
    let part = |s: &str| s.strip_suffix(" in").map(str::to_string);
    if let Some((w, d)) = text.split_once(" × ") {
        if let Some(d) = d.find(" in").map(|i| (&d[..i], &d[i..])) {
            if let Some(w) = part(w).filter(|w| !w.contains(' ') && !d.0.contains(' ')) {
                return format!("{w}x{}{}", d.0, d.1);
            }
        }
        return text.to_string();
    }
    match text.split_once(" in round") {
        Some((d, rest)) => format!("{d}\" round{rest}"),
        None => text.to_string(),
    }
}

/// A fitting by its trade's word: an elbow, not a bend.
pub(crate) fn fitting(kind: buildos_world::FittingKind) -> &'static str {
    if kind == buildos_world::FittingKind::Bend { "Elbow" } else { kind.title() }
}

/// Why a file was not read: that it is not there, or the machine's reason.
pub(crate) fn not_read(path: &str, e: &std::io::Error) -> String {
    if e.kind() == std::io::ErrorKind::NotFound { format!("File not found: {path}") } else { format!("cannot read {path}: {e}") }
}

/// Why a scan was not read, its file's name first: a file that is no scan at all is said to be that (call 465, row 29); one that is a scan,
/// and is not whole, says what is wrong with it.
pub(crate) fn not_a_scan(why: String) -> String {
    match why.split_once(": it is not a PLY file") {
        Some((path, _)) => format!("Not a scan file: {path} (PLY, LAS, LAZ or E57)"),
        None => why,
    }
}

/// A status as it was typed; what is asked where it is none of those a verb takes.
pub(crate) fn status(typed: Option<&str>, of: &[Status]) -> Result<Status, String> {
    let words: Vec<String> = of.iter().map(|s| format!("{s:?}")).collect();
    let asked = match words.as_slice() {
        [one] => format!("{one}?"),
        [first @ .., last] => format!("{} or {last}?", first.join(", ")),
        [] => String::new(),
    };
    match typed {
        Some(word) => of.iter().find(|s| format!("{s:?}") == word).copied().ok_or_else(|| format!("{word:?}: {asked}")),
        None => Err(format!("--status: {asked}")),
    }
}

/// Known or Assumed: what a thing is drawn or taken with.
pub(crate) const SURE: [Status; 2] = [Status::Known, Status::Assumed];
/// Any of the three: what a value is set with.
pub(crate) const ANY: [Status; 3] = [Status::Known, Status::Assumed, Status::Unknown];

/// What stands where a total has no figure: "none" where nothing is in it, "Unknown" where something is and none of it is priced.
/// (Which of the two is the model's own rule, call 452, W7: only its word is said the reply's way.)
pub(super) fn absent(total: &buildos_world::view::MoneyTotal) -> &'static str {
    if total.no_figure() == "none" { "none" } else { "Unknown" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_figure_keeps_its_digits() {
        for (is, reads) in [
            ("0.002088889 pail/SF", "2.088889 pails per 1,000 SF"),
            ("0.00148 roll/SF", "1.48 rolls per 1,000 SF"),
            ("0.0027 lb/SF", "2.7 lb per 1,000 SF"),
            ("0.001 roll/SF", "1 roll per 1,000 SF"),
            ("0.0094 gal/SF", "9.4 gal per 1,000 SF"),
            ("0.0004 roll/SF", "0.4 roll per 1,000 SF"),
            ("0.03125 sheet/SF", "0.03125 sheet/SF"),
            ("10 %", "10%"),
            ("a note of 10 %", "a note of 10 %"),
            ("unknown", "unknown"),
        ] {
            assert_eq!(figure(is), reads);
        }
    }

    #[test]
    fn a_count_is_whole_and_plural_only_where_it_is() {
        for (figure, x, unit, reads) in [
            ("35.00", 35.0, "sheet", "35 sheets"),
            ("13.2891", 13.2891, "sheet", "13.2891 sheets"),
            ("1.00", 1.0, "roll", "1 roll"),
            ("0.381", 0.381, "roll", "0.381 roll"),
            ("480.0000", 480.0, "hr", "480 hr"),
            ("7.5000", 7.5, "hr", "7.5 hr"),
            ("20.00", 20.0, "LF", "20.00 LF"),
            ("9.00", 9.0, "piece", "9 pieces"),
        ] {
            assert_eq!(counted(figure, x, unit), reads);
        }
    }

    #[test]
    fn a_size_is_as_its_trade_writes_it() {
        for (is, reads) in [("12 in × 8 in", "12x8 in"), ("6 in round", "6\" round"), ("1 1/2 in round", "1 1/2\" round"), ("size unknown", "size unknown"), ("12 in × 8 in elbow", "12x8 in elbow"), ("4 1/2 in × 3 in", "4 1/2 in × 3 in")] {
            assert_eq!(size(is), reads);
        }
    }
}

/// How a line whose hours a production rate works is made a subcontractor's, after the refusal that it is not one (call 543): taken
/// off, and put on again with the quantity it had. Nothing for any other refusal.
pub(crate) fn by_a_subcontractor(job: &mut buildos_world::Job, file: &str, thing: &str, line: Option<&str>, class: buildos_world::Class) -> String {
    let est = buildos_world::view::estimate(job);
    let its = est.lines.iter().find(|l| l.path == thing && line.is_none_or(|d| l.description == d));
    let Some(l) = its.filter(|l| class == buildos_world::Class::Subcontract && l.rate.is_some()).cloned() else { return String::new() };
    // The quantity it had, by its formula; one that rests on a value entered on the line itself goes with it, so the figure it
    // came to is given in its place, and typed hours are none of his.
    let on_the_line = job.find(thing).and_then(|e| job.world.get::<buildos_world::components::Cost>(e)).and_then(|c| c.lines.iter().find(|x| x.description == l.description)).is_some_and(|x| !x.inputs.is_empty() || x.stretch_out.is_some());
    let figure = |x: String| format!("{x:?} --status {:?} --source \"<where from>\"", if l.quantity.status == Status::Known { Status::Known } else { Status::Assumed });
    let quantity = match l.quantity.value {
        _ if l.hours_typed() => figure("1 LS".into()),
        Some(x) if on_the_line => figure(format!("{} {}", buildos_world::view::num(x), l.quantity.unit)),
        _ => format!("{:?}", job.shown(thing, "quantity", Some(&l.description)).unwrap_or_default()),
    };
    format!(". Take it off and put it on as his: {WORD} remove-line {file} {thing} {:?}, then {WORD} line {file} {thing} {:?} {quantity} --cost-type subcontract, then set its unit cost", l.description, l.description)
}

/// A quantity as the sheet shows it, said in a sentence: "57 EA", "13.2891 sheets".
pub(crate) fn as_shown(x: f64, places: usize, unit: &str) -> String {
    let figure = buildos_world::view::figure(x, places);
    let figure = if figure.contains('.') { figure.trim_end_matches('0').trim_end_matches('.') } else { figure.as_str() };
    counted(figure, x, unit)
}
