//! How high a thing hangs when it is set down and nobody has said (contract 490D1b), as a table a builder owns (contract 493H).
//! The starter's rows are `library/mounting-heights.csv`, one for each thing drawn as something that hangs on a wall. A job
//! holds only its own rows (`pl::mounting`): one that says what the starter's says is not kept, so a job where nobody changed
//! a height saves as it always did. A row's figure is a starting place, as sure as the row says; a height typed or measured
//! always wins, and a thing already set down keeps the height it has.
//! A row may be named for one item of the job (contract 499M): that item hangs by it, and the rest of its kind by the kind's.

use bevy_ecs::prelude::Component;
use serde::{Deserialize, Serialize};

use super::*;
use crate::building::{forms, shape};
use crate::components::Node;
use crate::units::Len;
use crate::{Item, Level, Placed};

/// The mounting heights the program ships with (`library/mounting-heights.csv`).
pub const STARTER_MOUNTING: &str = include_str!("../../../../library/mounting-heights.csv");

pub const K_MOUNTING: &str = "pl::mounting";

/// The headings of the table of mounting heights as this program writes it.
pub const MOUNTING_HEADINGS: [&str; 4] = ["Drawn as", "Hangs", "How sure", "Where from"];

const MOUNTING_COLUMNS: [(&str, &[&str]); 4] = [
    ("drawn", &["drawn as"]),
    ("hangs", &["hangs", "mounting height"]),
    ("status", &["how sure", "status"]),
    ("source", &["where from", "source"]),
];

const MOUNTING_NEEDED: [&str; 2] = ["drawn", "hangs"];

/// What of a thing its mounting height is measured to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HungBy {
    Top,
    Center,
}

impl HungBy {
    const ALL: [HungBy; 2] = [HungBy::Top, HungBy::Center];

    fn word(self) -> &'static str {
        match self {
            HungBy::Top => "top",
            HungBy::Center => "center",
        }
    }
}

/// Where one kind of thing hangs: its top or its center, so far above its level's floor.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mounting {
    pub by: HungBy,
    pub up: Val<Len>,
}

/// `pl::mounting`: on the job, its own mounting heights by what a thing is drawn as. The starter's rows stand for the rest.
#[derive(Component, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MountingHeights(pub BTreeMap<String, Mounting>);

/// A mounting height as the table writes it: "top 6 ft up". Nothing where it is not known.
fn hangs_out(m: &Mounting) -> String {
    if m.up.value.is_none() {
        return String::new();
    }
    let length = super::assemblies::length_out(&m.up);
    // Feet and inches in words, as the table's other rows are: "1 ft 6 in", not 1' 6".
    let in_words = length.replace("' ", " ft ").replace('"', " in");
    let same = units::parse_length(&in_words).is_ok_and(|(len, unit)| m.up.value == Some(len) && m.up.unit == unit);
    format!("{} {} up", m.by.word(), if same { &in_words } else { &length })
}

fn hangs_said(m: &Mounting) -> String {
    if m.up.value.is_none() { "no height".into() } else { hangs_out(m) }
}

/// The words a height above the floor is written with after its figure, longest first. AFF: above finished floor.
const ABOVE_FLOOR: [&str; 5] = ["above finished floor", "above the floor", "a.f.f.", "aff", "up"];

/// `text` less one of `endings`, in any capitals, and whether it had one.
fn less_ending<'a>(text: &'a str, endings: &[&str]) -> (&'a str, bool) {
    let text = text.trim();
    let cut = |end: &&str| text.len().checked_sub(end.len()).filter(|at| text.get(*at..).is_some_and(|t| t.eq_ignore_ascii_case(end)));
    endings.iter().find_map(cut).map_or((text, false), |at| (text[..at].trim_end(), true))
}

/// Read a mounting height as the trade writes one (contract 499M): "top 6 ft up", "top 6 ft AFF", "center 18 in", "18 in to center":
/// what it is measured to, the length, and the unit it was typed in. A height that does not say top or center is refused.
fn hangs_read(cell: &str) -> Result<(HungBy, Len, &'static str), String> {
    let how = || format!("{cell:?} is not a mounting height: write \"top 6 ft up\" or \"center 4 ft up\"");
    let word = |w: &str| HungBy::ALL.into_iter().find(|b| b.word().eq_ignore_ascii_case(w)).or_else(|| w.eq_ignore_ascii_case("centre").then_some(HungBy::Center));
    let typed = cell.trim();
    let (first, rest) = typed.split_once(char::is_whitespace).unwrap_or((typed, ""));
    let (by, length) = match word(first) {
        Some(by) => (by, less_ending(rest, &ABOVE_FLOOR).0),
        None => {
            let (figure, above) = less_ending(typed, &ABOVE_FLOOR);
            let after = figure.rsplit_once(char::is_whitespace).and_then(|(before, last)| Some((word(last)?, less_ending(before, &["to the", "to"]))));
            match after {
                Some((by, (figure, true))) => (by, less_ending(figure, &ABOVE_FLOOR).0),
                // "48 in AFF": a height, and nothing says of what.
                _ if above && !less_ending(typed, &["up"]).1 && units::parse_length(figure).is_ok() => {
                    return Err(format!("{cell:?} does not say top or center: write \"top {figure} up\" or \"center {figure} up\""));
                }
                _ => return Err(how()),
            }
        }
    };
    if length.is_empty() {
        return Err(how());
    }
    let (len, unit) = units::parse_length(length)?;
    Ok((by, len, unit))
}

const NO_HEIGHT: &str = "it has no height";

/// One row's cells read, whichever table they are of. A row with no height says it is Unknown.
fn row_read(hangs: &str, status: &str, source: &str) -> Result<Mounting, String> {
    let status = status_read(status).ok_or("it does not say how sure it is (Known, Assumed or Unknown)")?;
    if source.is_empty() {
        return Err("it does not say where its height came from".into());
    }
    let (by, value, unit) = match hangs.trim() {
        "" => (HungBy::Top, None, "ft"),
        said if said.eq_ignore_ascii_case("unknown") => (HungBy::Top, None, "ft"),
        said => hangs_read(said).map(|(by, len, unit)| (by, Some(len), unit))?,
    };
    if value.is_some() && status == Status::Unknown {
        return Err("it has a height and says the height is Unknown".into());
    }
    if value.is_none() && status != Status::Unknown {
        return Err(NO_HEIGHT.into());
    }
    let row = Mounting { by, up: Val { value, unit: unit.into(), status, source: source.into() } };
    height_ok("its height", &row)?;
    Ok(row)
}

fn height_ok(what: &str, m: &Mounting) -> Result<(), String> {
    m.up.check_length(what)?;
    match m.up.feet() {
        Some(up) if up <= 0.0 => Err(format!("{what}: must be above the floor")),
        Some(up) if up > check::MAX_COORDINATE_FT => Err(format!("{what}: is too high to be a mounting height")),
        _ => Ok(()),
    }
}

/// The starter's rows, in the file's order.
fn starter() -> Result<Vec<(String, Mounting)>, String> {
    let rows = shape::csv_rows(STARTER_MOUNTING);
    rows.iter()
        .skip(1)
        .filter(|row| !row.is_empty())
        .map(|row| {
            let [drawn_as, hangs, status, source] = row.as_slice() else { return Err(format!("a mounting height has four cells, not {}", row.len())) };
            Ok((drawn_as.clone(), row_read(hangs, status, source)?))
        })
        .collect()
}

/// The rows in force: the starter's in their order, each as the job has it where the job has its own, then the job's others.
fn in_force(own: &MountingHeights) -> Vec<(String, Mounting)> {
    let mut rows = starter().unwrap_or_default();
    for (name, m) in &own.0 {
        match rows.iter_mut().find(|(n, _)| n.eq_ignore_ascii_case(name)) {
            Some(row) => row.1 = m.clone(),
            None => rows.push((name.clone(), m.clone())),
        }
    }
    rows
}

/// Whether a name has this word, or these words together, in it: "Panelboard, garage" is a panelboard; "Switchgear" is no switch.
fn names(name: &str, drawn_as: &str) -> bool {
    let words = |s: &str| s.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_lowercase).collect::<Vec<_>>();
    let (name, wanted) = (words(name), words(drawn_as));
    !wanted.is_empty() && name.windows(wanted.len()).any(|w| w == wanted)
}

/// How one of an item hangs when no height is said.
pub(crate) enum Hung {
    /// Its foot is this far above its level's floor; the row it hangs by, as a person reads it, and how high up that row is, in feet.
    At { foot: Val<Len>, row: String, up: f64 },
    /// A row is for it and cannot be used, and why: it stands on the floor.
    Floor(String),
    /// No row is for it: it stands on the floor.
    NoRow,
}

/// The row an item hangs by: its own, by its name, then its kind's, by what it is drawn as, or by the words of its name where
/// it says nothing of that (contract 499M). A row named for another item is that item's alone.
fn row_for<'a>(rows: &'a [(String, Mounting)], shapes: &[shape::Shape], name: &str, item: &Item) -> Option<&'a (String, Mounting)> {
    let kind = |(drawn_as, _): &&(String, Mounting)| match item.form.as_deref() {
        Some(form) => form.eq_ignore_ascii_case(drawn_as),
        None => names(name, drawn_as) && shape::check_drawn_as(shapes, drawn_as).is_ok(),
    };
    rows.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).or_else(|| rows.iter().find(kind))
}

/// How far up the foot of a thing this high is by a row; under the floor where it is too tall for it.
fn foot_of(row: &Mounting, high: f64) -> Option<f64> {
    let up = row.up.feet()?;
    Some(match row.by {
        HungBy::Top => up - high,
        HungBy::Center => up - high / 2.0,
    })
}

/// How far above its level's floor the foot of one of this item is when no height is said, by the row it hangs by.
pub(crate) fn hung(own: &MountingHeights, shapes: &[shape::Shape], name: &str, item: &Item) -> Hung {
    let rows = in_force(own);
    let Some((of, row)) = row_for(&rows, shapes, name, item) else { return Hung::NoRow };
    let said = format!("{of}, {}", hangs_said(row));
    let Some(up) = row.up.feet() else { return Hung::Floor(format!("its mounting height is not known ({of})")) };
    let Some(high) = item.height.feet() else { return Hung::Floor(format!("its own height is not known, and its mounting height needs it ({said})")) };
    match foot_of(row, high) {
        Some(foot) if foot >= 0.0 => Hung::At { foot: Val { value: Some(Len::One(foot)), unit: "ft".into(), status: row.up.status, source: row.up.source.clone() }, row: said, up },
        _ => Hung::Floor(format!("{} high is too tall for its mounting height ({said})", units::feet_as_ft_in(high, 16))),
    }
}

/// What is said of a mounting height above the top of a level (contract 499M): taken, and cautioned.
pub(crate) fn above_level(hangs: &str, up: f64, level: &str, high: Option<f64>) -> Option<String> {
    high.filter(|h| up > h + 1e-9).map(|h| format!("{hangs} is higher than {level} ({} ft)", crate::view::num(h)))
}

/// The table as the file holds it, or as it is about to be put: the job's, each kind of thing named once, above the floor.
pub(crate) fn check_mounting(path: &str, kind: Kind, own: &MountingHeights) -> Result<(), String> {
    if kind != Kind::Job {
        return Err(format!("{path}: mounting heights are the job's; {kind:#} cannot carry them"));
    }
    let mut seen: Vec<&String> = Vec::new();
    for (name, m) in &own.0 {
        if name.trim().is_empty() || name.trim() != name {
            return Err(format!("the mounting heights name {name:?}, which is neither an item nor what a thing is drawn as"));
        }
        if let Some(other) = seen.iter().find(|s| s.eq_ignore_ascii_case(name)) {
            return Err(format!("the mounting heights name one thing twice: {other:?} and {name:?}"));
        }
        seen.push(name);
        height_ok(&format!("the mounting height of a {name}"), m)?;
    }
    Ok(())
}

impl Job {
    /// The job's own mounting heights; empty where nobody changed one.
    pub fn mounting_heights(&self) -> MountingHeights {
        self.order.first().and_then(|root| self.world.get::<MountingHeights>(*root)).cloned().unwrap_or_default()
    }

    /// Put the job's own rows in place of those it has, less any that say what the starter's say. With none left the job says
    /// nothing of mounting heights.
    fn put_mounting_heights(&mut self, mut own: MountingHeights) -> Result<(), String> {
        let ships = starter()?;
        own.0.retain(|name, m| !ships.iter().any(|(n, s)| n.eq_ignore_ascii_case(name) && s == m));
        check_mounting("the job", Kind::Job, &own)?;
        let root = self.root();
        if own.0.is_empty() {
            self.world.entity_mut(root).remove::<MountingHeights>();
        } else {
            self.world.entity_mut(root).insert(own);
        }
        Ok(())
    }

    /// An item's own row goes by the item's name: renamed with it, or taken out with it (`now` None). A row that is its kind's as
    /// well stays the kind's.
    pub(crate) fn mounting_follows_item(&mut self, was: &str, now: Option<&str>) -> Result<(), String> {
        let mut own = self.mounting_heights();
        let Some(key) = own.0.keys().find(|k| k.eq_ignore_ascii_case(was)).cloned() else { return Ok(()) };
        if shape::check_drawn_as(&self.shapes, &key).is_ok() {
            return Ok(());
        }
        let Some(row) = own.0.remove(&key) else { return Ok(()) };
        if let Some(now) = now {
            if own.0.keys().any(|k| k.eq_ignore_ascii_case(now)) || shape::check_drawn_as(&self.shapes, now).is_ok() {
                return Err(format!("{was} has a mounting height of its own, and {now} is another row's name in that table: give it another name, or take its row out first"));
            }
            own.0.insert(now.to_string(), row);
        }
        self.put_mounting_heights(own)
    }

    /// The things set down from items, for each row that is too low for any: how many.
    fn too_tall_for(&mut self, rows: &[(String, Mounting)]) -> BTreeMap<String, usize> {
        let items: BTreeMap<String, (String, Item)> = self.world.query::<(&Node, &Item)>().iter(&self.world).map(|(n, it)| (n.path.clone(), (n.name.clone(), it.clone()))).collect();
        let mut out = BTreeMap::new();
        for p in self.world.query::<&Placed>().iter(&self.world) {
            let Some((name, item)) = p.item.as_ref().and_then(|i| items.get(i)) else { continue };
            let Some((of, row)) = row_for(rows, &self.shapes, name, item) else { continue };
            let high = p.size_ft().map(|s| s[2]).or_else(|| item.height.feet());
            if high.and_then(|h| foot_of(row, h)).is_some_and(|foot| foot < 0.0) {
                *out.entry(of.clone()).or_insert(0) += 1;
            }
        }
        out
    }
}

/// The mounting heights in force as a table: the starter's rows, each as the job has it, then the job's own others.
pub fn mounting_heights_out(job: &mut Job) -> Vec<Vec<String>> {
    let mut rows = vec![MOUNTING_HEADINGS.map(String::from).to_vec()];
    rows.extend(in_force(&job.mounting_heights()).into_iter().map(|(name, m)| vec![name, hangs_out(&m), status_said(m.up.status).to_string(), m.up.source]));
    rows
}

/// What a row is for, as the job names it: a form's own name, a shape of the job's, an item of the job's (contract 499M).
fn drawn_name(job: &mut Job, typed: &str) -> Result<String, String> {
    let own = || job.shapes.iter().find(|s| s.name.eq_ignore_ascii_case(typed)).map(|s| s.name.clone());
    if shape::check_drawn_as(&job.shapes, typed).is_ok() {
        return Ok(forms::Form::named(typed).map(|f| f.name().to_string()).or_else(own).unwrap_or_else(|| typed.to_lowercase()));
    }
    let items: Vec<String> = job.world.query::<(&Node, &Item)>().iter(&job.world).map(|(n, _)| n.name.clone()).collect();
    items.iter().find(|n| n.eq_ignore_ascii_case(typed)).cloned().ok_or_else(|| {
        format!(
            "{typed:?} is not something a thing can be drawn as, nor an item in this job\n    for one item, its name as the Items table has it ({} in the job)\n    for every one of a kind, what it is drawn as, as the Shapes table has it (like receptacle)",
            items.len()
        )
    })
}

/// How the source of a height typed over begins, where its own source was left as it was.
const TYPED_OVER: &str = "typed in the mounting heights table; it was ";

/// A row whose height came back changed and whose source did not (contract 499M): the source is the old height's, not this one's.
/// It is Assumed, and says it was typed, what the row was and by whose figure. `ships` is the program's own row of that name: its
/// source is for its height alone, whatever the job's row says by now.
fn typed_over(was: Option<&Mounting>, ships: Option<&Mounting>, now: Mounting) -> Mounting {
    let as_high = |m: &Mounting| m.by == now.by && matches!((m.up.feet(), now.up.feet()), (Some(a), Some(b)) if (a - b).abs() < 1e-9);
    let left = |m: &Mounting| m.up.source == now.up.source;
    if now.up.value.is_none() || ships.is_some_and(|s| left(s) && as_high(s)) {
        return now;
    }
    // The table the last height was typed in, brought in again: its source is the one that height left.
    let again = was.filter(|w| w.up.source.starts_with(TYPED_OVER) && w.up.source.ends_with(&format!(": {}", now.up.source)));
    if let Some(w) = again {
        if as_high(w) {
            return w.clone();
        }
        if w.up.source == format!("{TYPED_OVER}{}: {}", hangs_said(&now), now.up.source) {
            return now;
        }
    }
    let Some(from) = again.or(was.filter(|w| left(w) && !as_high(w))).or(ships.filter(|s| left(s) && !was.is_some_and(left))) else { return now };
    // One typed over twice says the height before it, not every height before that.
    let whose = if from.up.source.starts_with(TYPED_OVER) { ", typed there too".to_string() } else { format!(": {}", from.up.source) };
    Mounting { up: Val { status: Status::Assumed, source: format!("{TYPED_OVER}{}{whose}", hangs_said(from)), ..now.up }, by: now.by }
}

/// Bring a table of mounting heights in. A kind of thing's height, or an item's, is set to its row's. A row emptied of its height
/// is taken out; one of the program's own is left as it is, and that is said. A row that cannot be used
/// says why; the others still are. Things already set down keep theirs.
pub fn mounting_heights_in(job: &mut Job, rows: &[Vec<String>], numbers: Option<&[usize]>) -> Result<Brought, String> {
    let cols = columns(rows, &MOUNTING_COLUMNS, &MOUNTING_NEEDED).ok_or_else(|| "this is not a table of mounting heights this program can read: within its first rows it has no row of headings with Drawn as and Hangs".to_string())?;
    for (what, heading) in [("how sure each height is", "status"), ("where each height came from", "source")] {
        if !cols.has(heading) {
            return Err(format!("the table of mounting heights has no column for {what}"));
        }
    }
    all_or_nothing(job, |job| {
        let mut out = Brought { rows: rows.len().saturating_sub(cols.row + 1), columns_not_used: cols.not_used.clone(), above: cols.row, ..Brought::default() };
        let mut own = job.mounting_heights();
        let had = in_force(&own);
        let ships = starter()?;
        let levels: Vec<(String, Option<f64>)> = job.world.query::<(&Node, &Level)>().iter(&job.world).map(|(n, l)| (n.name.clone(), l.height.feet())).collect();
        let mut set: Vec<String> = Vec::new();
        let mut used: Vec<(String, usize)> = Vec::new();
        let mut in_table: Vec<&str> = Vec::new();
        for (i, row) in rows.iter().enumerate().skip(cols.row + 1) {
            if row.iter().all(|c| c.trim().is_empty()) {
                continue;
            }
            let number = row_number(numbers, i);
            let typed = cols.cell(row, "drawn");
            if typed.is_empty() {
                out.not_used.push((number, "it does not say what is hung".into()));
                continue;
            }
            in_table.push(typed);
            // A row of the builder's own emptied of its height is taken out (contract 499M).
            let mine = own.0.iter().find(|(n, _)| n.eq_ignore_ascii_case(typed)).filter(|(n, m)| (m.up.value.is_some() || (cols.cell(row, "status").is_empty() && cols.cell(row, "source").is_empty())) && !ships.iter().any(|(s, _)| s.eq_ignore_ascii_case(n)));
            if let Some((name, was)) = mine.filter(|(n, _)| cols.cell(row, "hangs").trim().is_empty() && !used.iter().any(|(u, _)| u.eq_ignore_ascii_case(n))).map(|(n, m)| (n.clone(), m.clone())) {
                out.done.push(format!("{name}: taken out; it was {}", hangs_said(&was)));
                own.0.remove(&name);
                used.push((name, number));
                continue;
            }
            let read = drawn_name(job, typed).and_then(|name| match used.iter().find(|(n, _)| n.eq_ignore_ascii_case(&name)) {
                Some((_, first)) => Err(format!("row {first} of this table is the same thing, and was used")),
                None => row_read(cols.cell(row, "hangs"), cols.cell(row, "status"), cols.cell(row, "source")).map(|m| (name, m)),
            });
            let (name, now) = match read {
                Ok(read) => read,
                Err(why) => {
                    // The program's four, and only they, are not taken out by emptying one.
                    let kept = why == NO_HEIGHT && ships.iter().any(|(n, _)| n.eq_ignore_ascii_case(typed));
                    out.not_used.push((number, format!("{typed}: {why}{}", if kept { "; it is one of the program's own rows and cannot be taken out" } else { "" })));
                    continue;
                }
            };
            used.push((name.clone(), number));
            let was = had.iter().find(|(n, _)| n.eq_ignore_ascii_case(&name)).map(|(_, m)| m);
            let shipped = ships.iter().find(|(n, _)| n.eq_ignore_ascii_case(&name)).map(|(_, m)| m);
            let now = typed_over(was, shipped, now);
            if was == Some(&now) {
                out.same += 1;
                continue;
            }
            if let Some(w) = was.filter(|w| shipped.is_some() && now.up.value.is_none() && w.up.value.is_some()) {
                out.notes.push(format!("{name}: no height on its row; {} stays", hangs_said(w)));
                out.same += 1;
                continue;
            }
            out.done.push(match was {
                Some(w) if hangs_said(w) == hangs_said(&now) => format!("{name}: {} still, now {} ({})", hangs_said(&now), status_said(now.up.status), now.up.source),
                Some(w) => format!("{name}: {} becomes {}", hangs_said(w), hangs_said(&now)),
                None => format!("{name}: {}", hangs_said(&now)),
            });
            if let Some(up) = now.up.feet() {
                // One line, for the lowest of the levels it is above.
                let low = levels.iter().filter_map(|(level, high)| Some((level, (*high)?))).min_by(|a, b| a.1.total_cmp(&b.1));
                out.notes.extend(low.and_then(|(level, high)| above_level(&format!("{name}: {}", hangs_said(&now)), up, level, Some(high))));
            }
            set.push(name.clone());
            own.0.retain(|n, _| !n.eq_ignore_ascii_case(&name));
            own.0.insert(name, now);
        }
        // The program's own rows are not the job's: only a row the job holds is said to be left.
        for name in job.mounting_heights().0.keys().filter(|n| !in_table.iter().any(|t| t.eq_ignore_ascii_case(n))) {
            out.notes.push(format!("{name} is in the job and not in the table: left as it is"));
        }
        if !used.is_empty() {
            out.notes.push(format!("{} read; things already set keep theirs", if used.len() == 1 { "1 height".to_string() } else { format!("{} heights", used.len()) }));
        }
        job.put_mounting_heights(own)?;
        // What stands in the job already keeps its height; what of it could not hang by its row is counted.
        let rows = in_force(&job.mounting_heights());
        let tall = job.too_tall_for(&rows);
        for (name, m) in rows.iter().filter(|(n, _)| set.contains(n)) {
            if let Some(n) = tall.get(name) {
                out.notes.push(format!("{name}: {} in the job {} too tall to hang at {}", crate::view::so_many(*n, "thing"), if *n == 1 { "is" } else { "are" }, hangs_said(m)));
            }
        }
        Ok(out)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_reads_and_is_of_something_drawn() {
        let rows = starter().expect("the table reads");
        assert!(!rows.is_empty());
        for (drawn_as, r) in &rows {
            assert!(forms::Form::ALL.iter().any(|f| f.name() == drawn_as), "{drawn_as}");
            assert!(r.up.feet().is_some_and(|up| up > 0.0) && !r.up.source.is_empty() && r.up.status != Status::Known);
        }
    }
}
