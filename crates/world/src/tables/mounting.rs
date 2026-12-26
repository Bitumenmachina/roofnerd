//! How high a thing hangs when it is set down and nobody has said (contract 490D1b), as a table a builder owns (contract 493H).
//! The starter's rows are `library/mounting-heights.csv`, one for each thing drawn as something that hangs on a wall. A job
//! holds only its own rows (`pl::mounting`): one that says what the starter's says is not kept, so a job where nobody changed
//! a height saves as it always did. A row's figure is a starting place, as sure as the row says; a height typed or measured
//! always wins, and a thing already set down keeps the height it has.

use bevy_ecs::prelude::Component;
use serde::{Deserialize, Serialize};

use super::*;
use crate::building::{forms, shape};
use crate::units::Len;
use crate::Item;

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

/// Read "top 6 ft up": what it is measured to, the length, and the unit it was typed in.
fn hangs_read(cell: &str) -> Result<(HungBy, Len, &'static str), String> {
    let how = || format!("{cell:?} is not a mounting height: write \"top 6 ft up\" or \"center 4 ft up\"");
    let (word, rest) = cell.trim().split_once(char::is_whitespace).ok_or_else(how)?;
    let by = HungBy::ALL.into_iter().find(|b| b.word().eq_ignore_ascii_case(word)).ok_or_else(how)?;
    let rest = rest.trim();
    let at = rest.len().checked_sub(2).filter(|at| rest.get(*at..).is_some_and(|end| end.eq_ignore_ascii_case("up"))).ok_or_else(how)?;
    let (len, unit) = units::parse_length(&rest[..at])?;
    Ok((by, len, unit))
}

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
        return Err("it has no height".into());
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

/// How far above its level's floor the foot of one of this item is when no height is said: by what the item is drawn as, or by
/// its name where it says nothing of that. None where no row is for it, where its height is not known, or where it is taller than
/// it hangs: it stands on the floor then.
pub(crate) fn hung(own: &MountingHeights, name: &str, item: &Item) -> Option<Val<Len>> {
    let (_, row) = in_force(own).into_iter().find(|(drawn_as, _)| item.form.as_deref().map_or_else(|| names(name, drawn_as), |d| d.eq_ignore_ascii_case(drawn_as)))?;
    let (up, high) = (row.up.feet()?, item.height.feet()?);
    let foot = match row.by {
        HungBy::Top => up - high,
        HungBy::Center => up - high / 2.0,
    };
    (foot >= 0.0).then(|| Val { value: Some(Len::One(foot)), unit: "ft".into(), status: row.up.status, source: row.up.source })
}

/// The table as the file holds it, or as it is about to be put: the job's, each kind of thing named once, above the floor.
pub(crate) fn check_mounting(path: &str, kind: Kind, own: &MountingHeights) -> Result<(), String> {
    if kind != Kind::Job {
        return Err(format!("{path}: mounting heights are the job's; {kind:#} cannot carry them"));
    }
    let mut seen: Vec<&String> = Vec::new();
    for (name, m) in &own.0 {
        if name.trim().is_empty() || name.trim() != name {
            return Err(format!("the mounting heights name {name:?}, which is not what a thing is drawn as"));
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
}

/// The mounting heights in force as a table: the starter's rows, each as the job has it, then the job's own others.
pub fn mounting_heights_out(job: &mut Job) -> Vec<Vec<String>> {
    let mut rows = vec![MOUNTING_HEADINGS.map(String::from).to_vec()];
    rows.extend(in_force(&job.mounting_heights()).into_iter().map(|(name, m)| vec![name, hangs_out(&m), status_said(m.up.status).to_string(), m.up.source]));
    rows
}

/// What a thing is drawn as, as the program names it: a form's own name, a shape of the job's as the job has it.
fn drawn_name(job: &Job, typed: &str) -> Result<String, String> {
    shape::check_drawn_as(&job.shapes, typed)?;
    let own = || job.shapes.iter().find(|s| s.name.eq_ignore_ascii_case(typed)).map(|s| s.name.clone());
    Ok(forms::Form::named(typed).map(|f| f.name().to_string()).or_else(own).unwrap_or_else(|| typed.to_lowercase()))
}

/// Bring a table of mounting heights in. A kind of thing's height is set to its row's; a row with no height leaves one that is
/// there as it is, and says so. A row that cannot be used says why; the others still are. Things already set down keep theirs.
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
            let read = drawn_name(job, typed).and_then(|name| match used.iter().find(|(n, _)| n.eq_ignore_ascii_case(&name)) {
                Some((_, first)) => Err(format!("row {first} of this table is the same thing, and was used")),
                None => row_read(cols.cell(row, "hangs"), cols.cell(row, "status"), cols.cell(row, "source")).map(|m| (name, m)),
            });
            let (name, now) = match read {
                Ok(read) => read,
                Err(why) => {
                    out.not_used.push((number, format!("{typed}: {why}")));
                    continue;
                }
            };
            used.push((name.clone(), number));
            let was = had.iter().find(|(n, _)| n.eq_ignore_ascii_case(&name)).map(|(_, m)| m);
            if was == Some(&now) {
                out.same += 1;
                continue;
            }
            if let Some(w) = was.filter(|w| now.up.value.is_none() && w.up.value.is_some()) {
                out.notes.push(format!("{name}: no height on its row; {} stays", hangs_said(w)));
                out.same += 1;
                continue;
            }
            out.done.push(match was {
                Some(w) if hangs_said(w) == hangs_said(&now) => format!("{name}: {} still, now {} ({})", hangs_said(&now), status_said(now.up.status), now.up.source),
                Some(w) => format!("{name}: {} becomes {}", hangs_said(w), hangs_said(&now)),
                None => format!("{name}: {}", hangs_said(&now)),
            });
            own.0.retain(|n, _| !n.eq_ignore_ascii_case(&name));
            own.0.insert(name, now);
        }
        for (name, _) in had.iter().filter(|(n, _)| !in_table.iter().any(|t| t.eq_ignore_ascii_case(n))) {
            out.notes.push(format!("{name} is in the job and not in the table: left as it is"));
        }
        if !used.is_empty() {
            out.notes.push(format!("{} read; things already set keep theirs", if used.len() == 1 { "1 height".to_string() } else { format!("{} heights", used.len()) }));
        }
        job.put_mounting_heights(own)?;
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
