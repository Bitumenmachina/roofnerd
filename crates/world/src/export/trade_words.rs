//! What a run and a fitted thing are called to the trade that puts them in (contract 499P): `1/2" pipe, copper, type L`, `12/2 NM-B
//! cable`, `1/2" elbow`. The size is the type's own; the material is what the type's name, what the thing is made of or its lines
//! name, and what none of them names is said to be not said. Nothing is guessed.
//!
//! Ours. BIMCraft writes a run's type by its name.

use crate::building::SegmentType;
use crate::export::by_size::{run_size, says};
use crate::{units, Kind};

/// A run in two readings: as a sub quotes it, and as a drawing has it, which does not say what is missing beside the size.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Run {
    pub said: String,
    pub drawn: String,
}

/// Words that name what a pipe, a duct or a conduit is made of.
const MATERIALS: [&str; 41] = [
    "copper", "pvc", "cpvc", "pex", "pex-a", "pex-b", "abs", "iron", "steel", "stainless", "galvanized", "brass", "polyethylene", "hdpe", "pe", "polybutylene", "polypropylene", "aluminum", "metal", "flex", "flexible", "fiberglass", "ductboard", "plastic", "clay", "concrete", "csst", "dwv",
    "emt", "imc", "rmc", "rgs", "rigid", "ent", "fmc", "lfmc", "lfnc", "gypsum", "vinyl", "bronze", "cement",
];

/// Cable by the letters on its jacket, and the everyday names of two of them.
const CABLES: [&str; 24] = ["nm", "nm-b", "uf", "uf-b", "mc", "ac", "bx", "se", "ser", "seu", "use", "use-2", "tc", "tc-er", "thhn", "thwn", "xhhw", "romex", "coax", "cat5e", "cat6", "cat6a", "rg6", "fiber"];

fn bare(word: &str) -> String {
    word.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase()
}

fn a_figure(word: &str) -> bool {
    !word.is_empty() && word.bytes().all(|b| b.is_ascii_digit() || b == b'.' || b == b'/') && word.bytes().any(|b| b.is_ascii_digit())
}

/// Inches as a trade writes them: `1 1/2 in` reads `1 1/2"`, and `16 in × 8 in` reads `16" x 8"`. The other words stay.
pub(crate) fn inches(text: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut marked = false;
    for w in text.split_whitespace() {
        let (word, end) = w.strip_suffix(',').map_or((w, ""), |w| (w, ","));
        match out.last_mut() {
            Some(last) if word == "in" && a_figure(last) => {
                last.push('"');
                last.push_str(end);
                marked = true;
            }
            _ => out.push(w.to_string()),
        }
    }
    let said = out.join(" ");
    if marked { said.replace('×', "x") } else { said }
}

/// Feet to the nearest quarter inch, as a drawing writes them: `6'-8"`, `1'-0 1/4"`.
pub(crate) fn on_a_drawing(feet: f64) -> String {
    units::feet_as_ft_in(if (feet * 48.0).round() == 0.0 { 0.0 } else { feet }, 4).replacen("' ", "'-", 1)
}

/// The figures in feet inside a name, as a drawing writes them: `Window 5 ft × 3.5 ft` reads `Window 5'-0" x 3'-6"`, and
/// `Door 3 ft × 6 ft 8 in` reads `Door 3'-0" x 6'-8"`.
pub(crate) fn feet_and_inches(name: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut marked = false;
    for w in name.split_whitespace() {
        let (word, end) = w.strip_suffix(',').map_or((w, ""), |w| (w, ","));
        // The inches of "6 ft 8 in", whose feet are written already: `6'-8"`.
        if word == "in" {
            let figure = out.last().and_then(|l| l.parse::<f64>().ok());
            let feet = out.len().checked_sub(2).and_then(|i| out[i].strip_suffix("'-0\"")?.parse::<f64>().ok());
            if let (Some(inches), Some(feet)) = (figure.filter(|i| *i < 12.0), feet) {
                out.truncate(out.len() - 2);
                out.push(format!("{}{end}", on_a_drawing(feet + inches / 12.0)));
                continue;
            }
        }
        let feet = out.last().filter(|_| word == "ft").and_then(|l| l.parse::<f64>().ok());
        match feet {
            Some(x) => {
                out.pop();
                out.push(format!("{}{end}", on_a_drawing(x)));
                marked = true;
            }
            None => out.push(w.to_string()),
        }
    }
    let said = out.join(" ");
    if marked { said.replace('×', "x") } else { said }
}

/// What a type's name says beside its kind and the size it has: "Copper, type L" of itself, nothing of "Pipe 1/2 in round, assumed".
fn beside_the_size(name: &str, kind: Kind, size: Option<&str>) -> String {
    let sized = size.is_some_and(|s| says(name, s));
    let parts = name.split([',', ';']).map(|part| {
        let words: Vec<&str> = part.split_whitespace().collect();
        let by = |w: Option<&&str>| w.is_some_and(|w| matches!(*w, "x" | "×"));
        let of_size = |i: usize| {
            let w = words[i];
            let after = words.get(i + 1);
            let before = i.checked_sub(1).and_then(|b| words.get(b));
            // A whole number before its fraction is of the size with it: "1 1/2 in".
            let whole = after.is_some_and(|f| f.contains('/') && a_figure(f));
            match w {
                "in" => before.is_some_and(|b| a_figure(b)),
                "x" | "×" => before.is_some_and(|b| a_figure(b) || *b == "in"),
                w if a_figure(w) => whole || w.contains('/') || after == Some(&"in") || by(after) || by(before),
                w => w.strip_suffix('"').is_some_and(a_figure),
            }
        };
        (0..words.len())
            .filter(|i| {
                let w = bare(words[*i]);
                !(w == kind.said() || w == "round" || w == "assumed" || (sized && of_size(*i)))
            })
            .map(|i| words[i])
            .collect::<Vec<_>>()
            .join(" ")
    });
    parts.filter(|p| !p.is_empty()).collect::<Vec<_>>().join(", ")
}

/// The part of a text that names a material, a word of ordinary writing in small letters: "copper", "PVC".
fn material(text: &str, kind: Kind) -> Option<String> {
    let of = text.split([',', ';']).find(|part| part.split_whitespace().any(|w| MATERIALS.contains(&bare(w).as_str())))?;
    Some(lowered(&beside_the_size(of, kind, None))).filter(|s| !s.is_empty())
}

/// "Copper" within a line is "copper"; "PVC", and a name that is no material, stay as they are written.
fn lowered(text: &str) -> String {
    let first = text.split_whitespace().next().unwrap_or_default();
    let ordinary = MATERIALS.contains(&bare(first).as_str()) || matches!(bare(first).as_str(), "cast" | "sheet" | "black" | "duct");
    if ordinary && first.chars().skip(1).all(|c| !c.is_uppercase()) { text.replacen(first, &first.to_lowercase(), 1) } else { text.to_string() }
}

/// A run by its type, and by whatever else the job says it is of: what it is made of, then its lines.
pub(crate) fn run(kind: Kind, of: Option<(&str, &SegmentType)>, also: &[String]) -> Run {
    if kind == Kind::Cable {
        return cable(of.map(|t| t.0), of.and_then(|t| run_size(t.1)).as_deref(), also);
    }
    let size = of.and_then(|t| run_size(t.1));
    let word = kind.said();
    let sized = match &size {
        None => format!("{word}, size unknown"),
        Some(s) => match s.split_once(" x ") {
            Some((w, d)) => format!("{w}\" x {} {word}", inches(d)),
            None if kind == Kind::Duct => format!("{} round {word}", inches(s)),
            None => format!("{} {word}", inches(s)),
        },
    };
    let named = of.map(|t| lowered(&beside_the_size(t.0, kind, size.as_deref()))).unwrap_or_default();
    let has = material(&named, kind).is_some();
    let other = if has { None } else { also.iter().find_map(|t| material(t, kind)) };
    let known = has || other.is_some();
    let drawn = [Some(sized), Some(named), other].into_iter().flatten().filter(|s| !s.is_empty()).collect::<Vec<_>>();
    let drawn = drawn.join(", ");
    Run { said: if known { drawn.clone() } else { format!("{drawn}, material not said") }, drawn }
}

/// "12/2" and "14-3": the gauge and the conductors on a cable's jacket. 1/2 is half an inch.
fn conductors(word: &str) -> Option<String> {
    let (gauge, wires) = word.split_once(['/', '-'])?;
    let (g, n) = (gauge.parse::<u32>().ok()?, wires.parse::<u32>().ok()?);
    (matches!(g, 1..=4 | 6 | 8 | 10 | 12 | 14 | 16 | 18) && (2..=9).contains(&n) && g >= n).then(|| format!("{g}/{n}"))
}

fn cable(name: Option<&str>, size: Option<&str>, also: &[String]) -> Run {
    let texts: Vec<&str> = name.into_iter().chain(also.iter().map(String::as_str)).collect();
    let words = |t: &&str| t.split([' ', ',', ';']).filter(|w| !w.is_empty()).map(str::to_string).collect::<Vec<_>>();
    let wires = texts.iter().find_map(|t| words(t).iter().find_map(|w| conductors(w)));
    // A gauge alone: "12 gauge", "10 AWG".
    let gauge = texts.iter().find_map(|t| words(t).windows(2).find(|p| p[0].parse::<u32>().is_ok() && matches!(bare(&p[1]).as_str(), "gauge" | "awg" | "ga")).map(|p| format!("{} gauge", p[0])));
    let sort = texts.iter().find_map(|t| words(t).into_iter().find(|w| CABLES.contains(&bare(w).as_str())));
    let missing = match (&wires, &gauge, &sort) {
        (Some(_), _, Some(_)) => "",
        (Some(_), _, None) => "kind",
        (None, Some(_), Some(_)) => "conductors",
        (None, Some(_), None) => "conductors and kind",
        (None, None, Some(_)) => "gauge and conductors",
        (None, None, None) => "gauge, conductors and kind",
    };
    // What the type's name says beside those, which is not dropped.
    let rest = beside_the_size(name.unwrap_or_default(), Kind::Cable, size);
    let taken = |w: &str| conductors(w.trim_end_matches(',')).is_some() || CABLES.contains(&bare(w).as_str()) || (gauge.as_deref().is_some_and(|g| g.split(' ').next() == Some(w)) || matches!(bare(w).as_str(), "gauge" | "awg" | "ga"));
    let rest = rest.split_whitespace().filter(|w| !taken(w)).collect::<Vec<_>>().join(" ");
    let drawn = [wires.clone().or(gauge.clone()), sort, Some("cable".to_string())].into_iter().flatten().collect::<Vec<_>>().join(" ");
    let drawn = [drawn, rest.trim_matches([' ', ',']).to_string()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
    Run { said: if missing.is_empty() { drawn.clone() } else { format!("{drawn}, {missing} not said") }, drawn }
}

/// A fitting, a fixture or a device by what it is: a fitting with its size, a device with its amperage and whether it is GFCI. What
/// is not held is said. None where there is nothing to say beside the thing's name.
pub(crate) fn placed(kind: Kind, name: &str, what: Option<&str>, item: Option<&str>) -> Option<String> {
    let has_a_figure = |t: &str| t.chars().any(|c| c.is_ascii_digit());
    if kind == Kind::Fitting {
        return Some(match what {
            None => "size unknown".to_string(),
            Some(w) if has_a_figure(w) => inches(w),
            Some(w) => format!("{w}, size unknown"),
        });
    }
    let all = [what, item, Some(name)].into_iter().flatten().collect::<Vec<_>>().join(" ").to_lowercase();
    let amps = {
        let words: Vec<&str> = all.split([' ', ',', ';', '(', ')']).filter(|w| !w.is_empty()).collect();
        let figure = |w: &str| w.parse::<u32>().is_ok();
        words.iter().any(|w| ["a", "amp", "-amp"].iter().any(|u| w.strip_suffix(u).is_some_and(figure))) || words.windows(2).any(|p| figure(p[0]) && matches!(p[1].trim_end_matches('.'), "a" | "amp" | "amps"))
    };
    let is = |of: &[&str]| what.unwrap_or(name).to_lowercase().split(|c: char| !c.is_alphabetic()).any(|w| of.contains(&w));
    let missing: Vec<&str> = if is(&["receptacle", "outlet"]) {
        [(!amps).then_some("amperage"), (!all.contains("gfci")).then_some("GFCI")].into_iter().flatten().collect()
    } else if !amps && is(&["switch", "dimmer", "panelboard", "breaker", "disconnect"]) {
        vec!["amperage"]
    } else {
        Vec::new()
    };
    let what = what.map(inches).filter(|w| !w.eq_ignore_ascii_case(name.trim()));
    let missing = (!missing.is_empty()).then(|| format!("{} not said", missing.join(" and ")));
    let said = [what, missing].into_iter().flatten().collect::<Vec<_>>().join(", ");
    (!said.is_empty()).then_some(said)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_length_is_read_to_the_quarter_inch() {
        for (feet, reads) in [(6.0 + 8.0 / 12.0, "6'-8\""), (1.0198, "1'-0 1/4\""), (0.0, "0'-0\""), (20.0, "20'-0\""), (-4.0, "-4'-0\""), (0.5, "0'-6\"")] {
            assert_eq!(on_a_drawing(feet), reads, "{feet}");
        }
    }

    #[test]
    fn a_name_keeps_all_it_says_but_its_size() {
        for (name, size, rest) in [("Pipe 1 1/2 in round", "1 1/2 in", ""), ("Schedule 40 PVC, 3 in", "3 in", "Schedule 40 PVC"), ("Duct 16 in × 8 in, assumed", "16 x 8 in", ""), ("Pipe 1/2 in round", "3/4 in", "1/2 in")] {
            assert_eq!(beside_the_size(name, if name.starts_with("Duct") { Kind::Duct } else { Kind::Pipe }, Some(size)), rest, "{name}");
        }
    }

    #[test]
    fn a_device_says_what_is_not_held() {
        assert_eq!(placed(Kind::Fixture, "receptacle", Some("Duplex receptacle"), None).as_deref(), Some("Duplex receptacle, amperage and GFCI not said"));
        assert_eq!(placed(Kind::Fixture, "receptacle", Some("GFCI receptacle, 20 A"), None).as_deref(), Some("GFCI receptacle, 20 A"));
        assert_eq!(placed(Kind::Equipment, "panel", Some("Panelboard, 200 A"), None).as_deref(), Some("Panelboard, 200 A"));
        assert_eq!(placed(Kind::Fixture, "Kitchen sink", Some("Kitchen sink"), None), None);
        assert_eq!(placed(Kind::Fitting, "elbow 1", Some("6 in round elbow"), None).as_deref(), Some("6\" round elbow"));
    }
}
