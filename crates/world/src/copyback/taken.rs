//! What was taken from copies, kept in the job's heading (contract 544T points 6 and 9; `docs/SPEC.md`): one optional list,
//! `taken`, an entry a `take`, each the day, who took it, whose copy, and the rows of the reply as values. A job that has taken
//! nothing has none. Beside it `removed`: who took a thing out, and when, which a thing that is gone cannot say of itself.
//! Neither goes with a copy: each is this file's own.

use super::*;
use serde::{Deserialize, Serialize};

pub const TAKEN: &str = "taken";
pub const REMOVED: &str = "removed";

fn none(s: &String) -> bool {
    s.is_empty()
}

/// One take.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TakenOnce {
    pub on: String,
    /// Who took it, by the name kept on the machine it was taken on; empty where none was.
    #[serde(skip_serializing_if = "none")]
    pub by: String,
    /// Whose copy, and the day it was made.
    pub copy: String,
    #[serde(skip_serializing_if = "none")]
    pub made: String,
    pub rows: Vec<TakenRow>,
}

/// One row of the reply.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TakenRow {
    pub thing: String,
    /// The number the job has it under, or had.
    #[serde(skip_serializing_if = "none")]
    pub number: String,
    #[serde(skip_serializing_if = "none")]
    pub line: String,
    /// "changed", "both changed", "priced", "added", "removed", "put back" or "moved with it".
    pub did: String,
    /// Which value, where it is one.
    #[serde(skip_serializing_if = "none")]
    pub what: String,
    #[serde(skip_serializing_if = "none")]
    pub was: String,
    #[serde(skip_serializing_if = "none")]
    pub was_source: String,
    #[serde(skip_serializing_if = "none")]
    pub is: String,
    #[serde(skip_serializing_if = "none")]
    pub is_source: String,
    /// What a thing removed had in the job cost.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<f64>,
}

/// One thing, or one cost line of one, taken out of this file by a person with a name kept.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RemovedOnce {
    pub thing: String,
    pub number: String,
    #[serde(skip_serializing_if = "none")]
    pub line: String,
    pub by: String,
    pub on: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<f64>,
}

fn list<T: serde::de::DeserializeOwned>(job: &Job, key: &str) -> Vec<T> {
    job.header.extra.get(key).and_then(Value::as_array).into_iter().flatten().filter_map(|v| serde_json::from_value(v.clone()).ok()).collect()
}

/// An entry put at the end of a list as it stands: what a later version of the program wrote in it is kept.
fn put(job: &mut Job, key: &str, entry: impl Serialize) {
    let Ok(entry) = serde_json::to_value(entry) else { return };
    if let Some(all) = job.header.extra.entry(key.into()).or_insert_with(|| json!([])).as_array_mut() {
        all.push(entry);
    }
}

/// Every take of this job's, the oldest first.
pub fn taken(job: &Job) -> Vec<TakenOnce> {
    list(job, TAKEN)
}

pub(super) fn keep(job: &mut Job, once: TakenOnce) {
    put(job, TAKEN, once);
}

/// Who took the last of them: the name kept on this machine, which the model does not know.
pub fn taken_by_whom(job: &mut Job, who: &Who) {
    if let Some(last) = job.header.extra.get_mut(TAKEN).and_then(Value::as_array_mut).and_then(|a| a.last_mut()) {
        last["by"] = json!(who.said());
    }
}

/// What a thing, or one line of it, has in the job cost.
pub(super) fn cost_of(est: &view::Estimate, path: &str, line: Option<&str>) -> Option<f64> {
    let lines = est.lines.iter().filter(|l| l.path == path && l.in_the_price() && line.is_none_or(|d| l.description == d)).filter_map(|l| l.amount.value);
    let allowed = est.allowance_on.iter().filter(|(p, _, _)| p == path && line.is_none()).filter_map(|(_, _, d)| d.value);
    let all: Vec<f64> = lines.chain(allowed).collect();
    (!all.is_empty()).then(|| crate::lines::cents(all.iter().sum()))
}

/// The things of a job by number, to be read before one is taken out: a thing that is gone has no name.
pub fn names(job: &mut Job) -> HashMap<String, String> {
    job.world.query::<&Node>().iter(&job.world).map(|n| (n.path.clone(), n.name.clone())).collect()
}

/// Things taken out of this file, or one cost line of one, by whom: `before` is the estimate as it stood.
pub fn note_removed(job: &mut Job, who: &Who, gone: &[String], line: Option<&str>, names: &HashMap<String, String>, before: &view::Estimate) {
    for path in gone {
        let thing = names.get(path).cloned().unwrap_or_default();
        put(job, REMOVED, RemovedOnce { thing, number: path.clone(), line: line.unwrap_or("").into(), by: who.said(), on: day_of(&now()).into(), cost: cost_of(before, path, line) });
    }
}

/// Who took a thing out of a job and when, and what it had in the job cost, where the file says.
#[derive(Clone, Debug, Default)]
pub(super) struct Gone {
    pub(super) by: String,
    pub(super) cost: Option<f64>,
}

/// What a job says of a thing that is no longer in it, or of a line that is off it.
pub(super) fn gone(job: &Job, path: &str, line: Option<&str>) -> Option<Gone> {
    let line = line.unwrap_or("");
    if let Some(r) = list::<RemovedOnce>(job, REMOVED).into_iter().rev().find(|r| r.number == path && r.line == line) {
        return Some(Gone { by: format!("{}, {}", r.by, r.on), cost: r.cost });
    }
    taken(job).into_iter().rev().find_map(|t| {
        let r = t.rows.iter().find(|r| r.did == "removed" && r.number == path && r.line == line)?;
        let by = [r.is_source.as_str(), &format!("taken from the copy ({}) on {}", t.copy, t.on)].iter().filter(|s| !s.is_empty()).map(|s| s.to_string()).collect::<Vec<_>>().join(", ");
        Some(Gone { by, cost: r.cost })
    })
}

impl TakenRow {
    /// "first-floor trunk (duct-0102), height above its level".
    pub fn named(&self) -> String {
        let number = if self.number.is_empty() { String::new() } else { format!(" ({})", self.number) };
        let line = if self.line.is_empty() { String::new() } else { format!(", line {}", self.line) };
        let what = if self.what.is_empty() { String::new() } else { format!(", {}", self.what) };
        format!("{}{number}{line}{what}", self.thing)
    }
    fn with(said: &str, source: &str) -> String {
        match (said.is_empty(), source.is_empty()) {
            (_, true) => said.to_string(),
            (true, false) => source.to_string(),
            _ => format!("{said} ({source})"),
        }
    }
    /// What it is now, or that it is gone.
    pub fn now_said(&self) -> String {
        match self.did.as_str() {
            "removed" => format!("removed{}", if self.is_source.is_empty() { String::new() } else { format!(" ({})", self.is_source) }),
            "added" | "put back" => TakenRow::with(&[self.did.as_str(), &self.is].iter().filter(|s| !s.is_empty()).map(|s| s.to_string()).collect::<Vec<_>>().join(", "), &self.is_source),
            _ => TakenRow::with(&self.is, &self.is_source),
        }
    }
    /// What it was before, where it was anything.
    pub fn was_said(&self) -> String {
        TakenRow::with(&self.was, &self.was_source)
    }
}

impl TakenOnce {
    /// "2026-12-28, Dana Pruitt, Project manager, from the copy made for Aerotech on 2026-12-21".
    pub fn said(&self) -> String {
        let by = if self.by.is_empty() { String::new() } else { format!(", {}", self.by) };
        let made = if self.made.is_empty() { String::new() } else { format!(" on {}", self.made) };
        format!("{}{by}, from the copy made for {}{made}", self.on, self.copy)
    }
}

/// The list as it is read, the newest take first.
pub fn taken_said(job: &Job) -> Vec<String> {
    let all = taken(job);
    if all.is_empty() {
        return vec!["TAKEN FROM COPIES: nothing yet".into()];
    }
    let mut out = vec!["TAKEN FROM COPIES, the newest first".to_string()];
    for t in all.iter().rev() {
        out.push(String::new());
        out.push(format!("  {}", t.said()));
        for r in &t.rows {
            let also = if r.did == "both changed" || r.did == "moved with it" { format!("; {}", r.did) } else { String::new() };
            out.push(format!("    {}: {}{also}", r.named(), r.now_said()));
            let was = r.was_said();
            if !was.is_empty() {
                out.push(format!("      was {was}"));
            }
        }
    }
    out
}

/// Who took out each thing and each line that a file says of, by `gone_key`: the last where it says more than once.
pub(super) fn all_gone(job: &Job) -> HashMap<String, String> {
    let mut keys: Vec<(String, String)> = taken(job).into_iter().flat_map(|t| t.rows).filter(|r| r.did == "removed").map(|r| (r.number, r.line)).collect();
    keys.extend(list::<RemovedOnce>(job, REMOVED).into_iter().map(|r| (r.number, r.line)));
    keys.into_iter().filter_map(|(number, line)| {
        let line = (!line.is_empty()).then_some(line);
        Some((gone_key(&number, line.as_deref()), gone(job, &number, line.as_deref())?.by))
    }).collect()
}

/// The rows a change taken is kept as: `number` is what the job calls the thing now, `cost` what a thing removed had in the job cost.
pub(super) fn rows_of(c: &Change, number: Option<&String>, cost: Option<f64>) -> Vec<TakenRow> {
    let level = c.level.as_ref().map(|l| format!(", {l}")).unwrap_or_default();
    let of = TakenRow {
        thing: format!("{}{level}", c.name),
        number: number.cloned().unwrap_or_else(|| c.path.clone()),
        line: c.line.clone().unwrap_or_default(),
        ..TakenRow::default()
    };
    let whole = |lead: &str| std::iter::once(lead).chain(c.lines.iter().map(String::as_str)).filter(|s| !s.is_empty()).collect::<Vec<_>>().join("; ");
    let said = |v: &str, else_: &str| if v.is_empty() { else_.to_string() } else { v.to_string() };
    let a_whole_line = matches!(&c.how, Do::Line(_, all) if all.iter().any(|(way, _)| way.len() == 3)) && (c.word == Word::Added || c.word == Word::Removed || c.copy_has == "taken off");
    let taken_out = matches!(c.how, Do::Remove(_)) || a_whole_line && c.word != Word::Added;
    match &c.how {
        _ if taken_out => vec![TakenRow { did: "removed".into(), was: said(&whole(&c.is), &c.job_has), was_source: c.job_source.clone(), is_source: c.copy_source.clone(), cost, ..of }],
        Do::Add(_) => vec![TakenRow { did: "added".into(), is: whole(&c.is), is_source: c.copy_source.clone(), ..of }],
        _ if a_whole_line => vec![TakenRow { did: "added".into(), is: c.is.clone(), is_source: c.copy_source.clone(), ..of }],
        Do::Back(_) => vec![TakenRow { did: "put back".into(), was: "not in the job".into(), was_source: c.job_source.clone(), is: c.copy_has.clone(), is_source: c.copy_source.clone(), ..of }],
        _ => std::iter::once((&c.what, &c.job_has, &c.copy_has, &c.job_source, &c.copy_source))
            .chain(c.also.iter().map(|d| (&d.what, &d.job_has, &d.copy_has, &d.job_source, &d.copy_source)))
            .map(|(what, was, is, was_source, is_source)| TakenRow { did: c.word.said().into(), what: what.clone(), was: was.clone(), is: is.clone(), was_source: was_source.clone(), is_source: is_source.clone(), ..of.clone() })
            .collect(),
    }
}
