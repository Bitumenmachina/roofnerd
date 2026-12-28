//! A type priced as an assembly that is for another thickness than its own (call 533, contract 533A): said, and nothing changed. The
//! assembly is the estimator's to choose; an 8 in slab priced as "Slab on grade, 4 in" bought half its concrete without a word.
//!
//! What thickness an assembly is for is read from its own words: a slab's or a poured wall's from "4 in" in its name, or in a line of
//! its concrete; a framed wall's from its studs. One whose lines are worked from the thickness is for any. One that names none is not
//! questioned.
//!
//! Ours: BIMCraft has no assembly and no cost line (`PORTMAP.md`).

use super::*;
use std::collections::BTreeMap;

/// The depth of a stock stud, by what it is called, in inches (American Softwood Lumber Standard, PS 20: dressed sizes).
const STUDS: [(&str, f64); 6] = [("2x3", 2.5), ("2x4", 3.5), ("2x6", 5.5), ("2x8", 7.25), ("2x10", 9.25), ("2x12", 11.25)];

/// What stands against a stud wall and makes it thicker by more than board and siding.
const THICKENS: [&str; 6] = ["brick", "stone", "veneer", "masonry", "block", "stucco"];

/// An assembly as it is read here: its name, what it goes on, and each line's words and quantity.
struct Words {
    name: String,
    on: Vec<Kind>,
    lines: Vec<(String, String)>,
}

impl Words {
    /// Whether some line of it is worked from the thickness of what it is on.
    fn by_the_thickness(&self) -> bool {
        self.lines.iter().any(|(_, q)| crate::formula::parse(q).is_ok_and(|x| crate::formula::names(&x).iter().any(|n| n == "thickness")))
    }

    /// Its name before the first comma: "Slab on grade".
    fn family(&self) -> String {
        check::plain_name(self.name.split(',').next().unwrap_or_default())
    }
}

/// The thickness an assembly is for: so many inches, or the studs it is framed with.
enum IsFor {
    Inches(f64),
    Studs(&'static str),
}

/// The inches a text names as a thickness: "4 in" standing alone between commas (`alone`), or beside what is that thick ("4 in slab").
/// A spacing ("at 16 in"), a height and a bolt are none.
fn inches_named(text: &str, alone: bool) -> Option<f64> {
    const SOLID: [&str; 6] = ["slab", "wall", "concrete", "block", "cmu", "icf"];
    text.split(',').find_map(|part| {
        let part = part.trim().to_lowercase().replace('"', " in ");
        let words: Vec<&str> = part.split(|c: char| c.is_whitespace() || c == '-').filter(|w| !w.is_empty()).collect();
        let at = words.iter().position(|w| matches!(*w, "in" | "inch" | "inches"))?;
        let figure = |w: &str| w.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'/'));
        let first = words[..at].iter().rposition(|w| !figure(w)).map_or(0, |i| i + 1);
        let rest: Vec<&&str> = words[..first].iter().chain(&words[at + 1..]).collect();
        let is_one = if rest.is_empty() { alone } else { !rest.iter().any(|w| matches!(**w, "at" | "base")) && (rest.iter().any(|w| SOLID.contains(*w)) || (alone && rest.iter().all(|w| matches!(**w, "thick" | "deep")))) };
        let (len, unit) = units::parse_length(&format!("{} in", words[first..at].join(" "))).ok()?;
        is_one.then(|| len.feet(unit).ok().map(|ft| ft * 12.0)).flatten()
    })
}

fn stud_named(text: &str) -> Option<&'static str> {
    let text = text.to_lowercase().replace(['\u{00D7}', ' '], "x");
    text.split(|c: char| !(c.is_ascii_digit() || c == 'x')).find_map(|w| STUDS.iter().find(|s| s.0 == w.trim_matches('x')).map(|s| s.0))
}

fn is_for(a: &Words, kind: Kind) -> Option<IsFor> {
    if a.by_the_thickness() {
        return None;
    }
    if let Some(inches) = inches_named(&a.name, true).or_else(|| a.lines.iter().find_map(|(d, _)| inches_named(d, false))) {
        return Some(IsFor::Inches(inches));
    }
    let studs = || a.lines.iter().filter(|(d, _)| d.to_lowercase().contains("stud")).find_map(|(d, _)| stud_named(d));
    (kind == Kind::Wall).then(|| stud_named(&a.name).or_else(studs)).flatten().map(IsFor::Studs)
}

/// What an assembly is for, where it is not for a thing `inches` thick: "4 in", "2x4 studs". A stud wall is its studs and what is on them:
/// it is never thinner than its studs, nor so thick that the next stud would go in it, unless masonry stands against it.
fn not_for(a: &Words, kind: Kind, inches: f64) -> Option<String> {
    const CLOSE: f64 = 0.05;
    match is_for(a, kind)? {
        IsFor::Inches(x) => ((x - inches).abs() > CLOSE).then(|| units::show_length(&Len::One(x), units::IN)),
        IsFor::Studs(name) => {
            let at = STUDS.iter().position(|s| s.0 == name)?;
            let thickened = std::iter::once(&a.name).chain(a.lines.iter().map(|l| &l.0)).any(|t| THICKENS.iter().any(|w| t.to_lowercase().contains(w)));
            let over = STUDS.get(at + 1).is_some_and(|next| inches > next.1 + CLOSE) && !thickened;
            (over || inches < STUDS[at].1 - CLOSE).then(|| format!("{name} studs"))
        }
    }
}

/// The assemblies of the starter set, as they are read here.
fn starters() -> Vec<Words> {
    let mut out: Vec<Words> = Vec::new();
    for row in building::shape::csv_rows(crate::tables::STARTER_LIBRARY).iter().skip(1) {
        let cell = |i: usize| row.get(i).map(|c| c.trim().to_string()).unwrap_or_default();
        let on = cell(1).split([',', ';', '/']).filter_map(kind_said).collect();
        match out.iter_mut().find(|a| a.name == cell(0)) {
            Some(a) => a.lines.push((cell(7), cell(9))),
            None => out.push(Words { name: cell(0), on, lines: vec![(cell(7), cell(9))] }),
        }
    }
    out
}

/// A type, and what is drawn of it, priced as an assembly that is for another thickness.
#[derive(Clone, Debug, PartialEq)]
pub struct ForAnotherSize {
    /// The type, by its path.
    pub of: String,
    pub assembly: String,
    /// "\"S8\" is 8 in thick and \"Slab on grade, 4 in\" is for 4 in; \"Slab on grade, by its thickness\" goes by the thickness".
    pub said: String,
    /// What is drawn of the type and has the assembly, by path, and the assembly's lines, by description.
    pub things: Vec<String>,
    pub lines: Vec<String>,
}

impl ForAnotherSize {
    /// Whether a line of a thing is one of those it is said of.
    pub fn is_of(&self, thing: &str, line: &str) -> bool {
        self.things.iter().any(|t| t == thing) && self.lines.iter().any(|l| l == line)
    }
}

/// Every wall or floor type that is priced as, or has something drawn of it priced as, an assembly for another thickness. Nothing is
/// changed: the choice is the estimator's.
pub fn for_another_size(job: &mut Job) -> Vec<ForAnotherSize> {
    // Each type's name, thickness and kind.
    let mut types: BTreeMap<String, (String, f64, String, Kind)> = BTreeMap::new();
    // Each type with each assembly on it, and what is drawn of it with that assembly.
    let mut on: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    {
        let mut q = job.world.query::<(&Node, Option<&WallType>, Option<&crate::FloorType>)>();
        for (n, w, f) in q.iter(&job.world) {
            let (thickness, rule, kind) = match (w, f) {
                (Some(w), _) if !w.footing => (&w.thickness, &w.priced_as, Kind::Wall),
                (_, Some(f)) => (&f.thickness, &f.priced_as, Kind::Floor),
                _ => continue,
            };
            let (Some(feet), Some(len)) = (thickness.feet(), &thickness.value) else { continue };
            types.insert(n.path.clone(), (n.name.clone(), feet * 12.0, units::show_length(len, &thickness.unit), kind));
            if let Some(a) = rule {
                on.entry((n.path.clone(), a.clone())).or_default();
            }
        }
    }
    {
        let mut q = job.world.query::<(&Node, &Condition, Option<&Wall>, Option<&crate::Floor>)>();
        for (n, c, w, f) in q.iter(&job.world) {
            let of = w.map(|w| &w.type_name).or(f.map(|f| &f.type_name)).and_then(|v| v.value.clone());
            if let (Some(of), Some(a)) = (of.filter(|t| types.contains_key(t)), c.0.value.clone()) {
                on.entry((of, a)).or_default().push(n.path.clone());
            }
        }
    }
    if on.is_empty() {
        return Vec::new();
    }
    let all: Vec<Words> = {
        let mut q = job.world.query::<(&Node, &Recipe)>();
        q.iter(&job.world).map(|(n, r)| Words { name: n.name.clone(), on: r.applies_to.clone(), lines: r.cost.lines.iter().map(|l| (l.description.clone(), l.quantity.clone())).collect() }).collect()
    };
    let mut out = Vec::new();
    for ((of, named), mut things) in on {
        let (Some((name, inches, shown, kind)), Some(a)) = (types.get(&of), all.iter().find(|a| check::same_name(&a.name, &named))) else { continue };
        let Some(is) = not_for(a, *kind, *inches) else { continue };
        // The one of its family that is worked from the thickness: the job's own, else the starter's.
        let goes = |list: &[Words]| list.iter().find(|b| b.on.contains(kind) && b.family() == a.family() && b.by_the_thickness()).map(|b| b.name.clone());
        let instead = goes(&all).or_else(|| goes(&starters())).map(|b| format!("; {b:?} goes by the thickness")).unwrap_or_default();
        // A size in a name has its inch mark, which reads as the end of a quotation: such a name is not quoted (contract 500W).
        let quoted = if name.contains('"') { name.clone() } else { format!("{name:?}") };
        things.sort();
        out.push(ForAnotherSize { said: format!("{quoted} is {shown} thick and {:?} is for {is}{instead}", a.name), of, assembly: a.name.clone(), things, lines: a.lines.iter().map(|l| l.0.clone()).collect() });
    }
    out
}

/// Of what is said so now, each that was not before: what the reply of the step that made it says.
pub fn newly_for_another_size(before: &[ForAnotherSize], now: &[ForAnotherSize]) -> Vec<String> {
    now.iter().filter(|n| !before.iter().any(|b| b.said == n.said)).map(|n| n.said.clone()).collect()
}
