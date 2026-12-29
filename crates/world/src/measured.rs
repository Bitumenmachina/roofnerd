//! The day a value was measured or checked on site (DECISIONS.md call 462 part C, loop 13).
//! Who and how is the value's own source, as it always was; the day is kept beside it, on the
//! same thing, by the value's name, with what the value was when it was taken: a value
//! entered again since is not the one that was measured, and its day is not said.

use std::collections::BTreeMap;

use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};

use crate::value::Status;
use crate::view::Row;
use crate::{Job, Kind};

pub const K_MEASURED_ON: &str = "pl::measured_on";

/// One value as it was taken: what it read, on whose word, and the day.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Taken {
    pub value: String,
    pub source: String,
    pub on: String,
}

/// The values of a thing taken on site, each by its name as the screen has it.
#[derive(Component, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MeasuredOn(pub BTreeMap<String, Taken>);

/// A day as the job keeps it, 2026-12-25; anything else is refused.
pub fn day(text: &str) -> Result<String, String> {
    let text = text.trim();
    let bad = || format!("{text:?} is not a day: write it as year, month and day, like 2026-12-25");
    let parts: Vec<&str> = text.split('-').collect();
    let [y, m, d] = parts.as_slice() else { return Err(bad()) };
    if (y.len(), m.len(), d.len()) != (4, 2, 2) || !parts.iter().all(|p| p.bytes().all(|b| b.is_ascii_digit())) {
        return Err(bad());
    }
    let (y, m, d): (u32, u32, u32) = (y.parse().map_err(|_| bad())?, m.parse().map_err(|_| bad())?, d.parse().map_err(|_| bad())?);
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let days = match m {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return Err(bad()),
    };
    if y == 0 || d == 0 || d > days {
        return Err(bad());
    }
    Ok(text.to_string())
}

/// `pl::measured_on` as a file has it, checked.
pub fn check(path: &str, kind: Kind, m: &MeasuredOn) -> Result<(), String> {
    if m.0.is_empty() {
        return Err(format!("{path}: {} says a value was measured and names none; leave it out", kind.said()));
    }
    for (name, t) in &m.0 {
        if name.trim().is_empty() || t.source.trim().is_empty() {
            return Err(format!("{path}: a day a value was measured names the value and who measured it"));
        }
        day(&t.on).map_err(|why| format!("{path} {name}: {why}"))?;
    }
    Ok(())
}

/// Every entered value that is Known, by its thing and its name: what it reads and its source.
fn known(job: &mut Job) -> BTreeMap<(String, String), (String, String)> {
    crate::view::elements(job).into_iter().flat_map(|el| el.rows).filter(|r| !r.derived && r.status == Status::Known).map(|r| ((r.path, r.label), (r.text, r.basis))).collect()
}

/// Do a measurement, and keep the day on every value it made Known or took again: the one
/// measured, and what followed it (the floor above, which stands where the level height puts it).
pub fn on_day<T>(job: &mut Job, on: &str, measure: impl FnOnce(&mut Job) -> Result<T, String>) -> Result<T, String> {
    let on = day(on)?;
    let before = known(job);
    let done = measure(job)?;
    let mut taken: BTreeMap<String, MeasuredOn> = BTreeMap::new();
    for ((path, label), (value, source)) in known(job) {
        // The note that a thing is at the price of what it was is no measurement of it (contract 542E).
        let same = before.get(&(path.clone(), label.clone())).is_some_and(|(v, s)| *v == value && (*s == source || crate::found_other::bare(s) == crate::found_other::bare(&source)));
        if !same {
            taken.entry(path).or_default().0.insert(label, Taken { value, source, on: on.clone() });
        }
    }
    for (path, new) in taken {
        let mut all = job.find(&path).and_then(|e| job.world.get::<MeasuredOn>(e)).cloned().unwrap_or_default();
        all.0.extend(new.0);
        job.put(&path, all)?;
    }
    Ok(done)
}

/// The day a value was measured, where the job keeps one for the value as it is now.
pub fn day_of(job: &mut Job, row: &Row) -> Option<String> {
    let e = job.find(&row.path)?;
    let t = job.world.get::<MeasuredOn>(e)?.0.get(&row.label)?;
    (row.status == Status::Known && t.value == row.text && t.source == row.basis).then(|| t.on.clone())
}

/// Whether a source's own words say the value was found on site.
pub(crate) fn on_site(source: &str) -> bool {
    source.contains("found as drawn") || source.contains("found the same again") || source.starts_with("measured in the field") || source.starts_with("measured on site")
}

/// Who measured a Known value, how, and the day: "JM with the laser, measured 2026-12-20".
/// One its source says was found on site and that has no day says so. A field sheet's day is
/// in its source already. None for a value that is worked out, or is not Known.
pub fn said(job: &mut Job, row: &Row) -> Option<String> {
    if row.derived || row.status != Status::Known || row.basis.trim().is_empty() {
        return None;
    }
    let dated = row.basis.split_once(": field sheet ").is_some_and(|(by, _)| by.contains(" on "));
    Some(match day_of(job, row) {
        Some(on) => format!("{}, measured {on}", row.basis),
        None if on_site(&row.basis) && !dated => format!("{}, no day kept", row.basis),
        None => row.basis.clone(),
    })
}

/// Whether a value is Known because someone measured or checked it: it has its day, or its source says so.
pub fn was_measured(job: &mut Job, row: &Row) -> bool {
    !row.derived && row.status == Status::Known && (day_of(job, row).is_some() || on_site(&row.basis))
}
