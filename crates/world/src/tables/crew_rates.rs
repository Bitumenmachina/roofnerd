use super::*;
use crate::crews::{self, CrewRates, NO_RATE};

/// The headings of the table of crew rates as this program writes it.
pub const CREW_HEADINGS: [&str; 4] = ["Trade", "Rate", "How sure", "Where from"];

const CREW_COLUMNS: [(&str, &[&str]); 4] = [
    ("trade", &["trade", "crew"]),
    ("rate", &["rate", "crew rate", "rate an hour", "$/hr", "labor rate"]),
    ("status", &["how sure", "status"]),
    ("source", &["where from", "source"]),
];

const CREW_NEEDED: [&str; 2] = ["trade", "rate"];

/// Whether a table's rows have the headings the crew rates' reader needs. The reader's own test, run without reading the rows in.
pub fn crew_rates_headings(rows: &[Vec<String>]) -> bool {
    columns(rows, &CREW_COLUMNS, &CREW_NEEDED).is_some()
}

/// The job's crew rates as a table (call 464 part B): a row for each of the sixteen divisions' own trades and for every other
/// the job holds or names, with an empty rate where none is entered, so that it is written out to be filled in.
pub fn crew_rates_out(job: &mut Job) -> Vec<Vec<String>> {
    let mut rows = vec![CREW_HEADINGS.iter().map(|h| h.to_string()).collect::<Vec<_>>()];
    let rates = job.crew_rates();
    for name in crews::names(job) {
        rows.push(match rates.of(&name).map(|(_, v)| v) {
            // In full, so that reading it gives the same rate: "$55.00/hr", and a rate to a part of a cent as it is.
            Some(v) => vec![name, v.value.map(|x| if (crate::lines::cents(x) - x).abs() < 1e-12 { format!("${x:.2}/hr") } else { format!("${}/hr", exact(x)) }).unwrap_or_default(), status_said(v.status).to_string(), v.source.clone()],
            None => vec![name, String::new(), status_said(Status::Unknown).to_string(), NO_RATE.to_string()],
        });
    }
    rows
}

/// Whether the job says anything of crews that its database workbook has to carry: a rate, or a trade a line names.
pub fn says_crews(job: &mut Job) -> bool {
    !job.crew_rates().0.is_empty() || !crews::named(job).is_empty()
}

/// Bring a table of crew rates in. A trade's rate is set to its row's; a row with no rate leaves a rate the job has as it is,
/// and says so. A row that cannot be used says why; the others still are.
pub fn crew_rates_in(job: &mut Job, rows: &[Vec<String>], numbers: Option<&[usize]>) -> Result<Brought, String> {
    let cols = columns(rows, &CREW_COLUMNS, &CREW_NEEDED).ok_or_else(|| "this is not a table of crew rates this program can read: within its first rows it has no row of headings with Trade and Rate".to_string())?;
    for (what, heading) in [("how sure each rate is", "status"), ("where each rate came from", "source")] {
        if !cols.has(heading) {
            return Err(format!("the table of crew rates has no column for {what}"));
        }
    }
    all_or_nothing(job, |job| {
        let mut out = Brought { rows: rows.len().saturating_sub(cols.row + 1), columns_not_used: cols.not_used.clone(), above: cols.row, ..Brought::default() };
        // The trades the job has already, with or without a rate: a blank row for one says nothing new.
        let there: Vec<String> = crews::names(job);
        let mut used: Vec<(String, usize)> = Vec::new();
        for (i, row) in rows.iter().enumerate().skip(cols.row + 1) {
            if row.iter().all(|c| c.trim().is_empty()) {
                continue;
            }
            let number = row_number(numbers, i);
            let typed = cols.cell(row, "trade");
            if typed.is_empty() {
                out.not_used.push((number, "it names no trade".into()));
                continue;
            }
            let mut read = || -> Result<Option<String>, String> {
                let name = crews::trade_name(typed)?;
                if let Some((_, first)) = used.iter().find(|(n, _)| check::same_name(n, &name)) {
                    return Err(format!("row {first} of this table is the same trade, and was used"));
                }
                let status = status_read(cols.cell(row, "status")).ok_or("it does not say how sure it is (Known, Assumed or Unknown)")?;
                let source = cols.cell(row, "source");
                if source.is_empty() {
                    return Err("it does not say where its rate came from".into());
                }
                let cell = cols.cell(row, "rate");
                let value = if cell.is_empty() || cell.eq_ignore_ascii_case("unknown") || cell.starts_with("$?") { None } else { Some(cell) };
                if value.is_some() && status == Status::Unknown {
                    return Err("it has a rate and says the rate is Unknown".into());
                }
                if value.is_none() && status != Status::Unknown {
                    return Err("it has no rate".into());
                }
                let was = job.crew_rates().of(&name).map(|(_, v)| v.clone());
                used.push((name.clone(), number));
                if value.is_none() {
                    // Nothing entered for a trade that has none: nothing to hold. One the job has a rate for keeps it.
                    if let Some(v) = was.as_ref().filter(|v| v.value.is_some()) {
                        out.notes.push(format!("{name}: no rate on its row; the job's {} stays", crews::said(v)));
                        return Ok(None);
                    }
                    if was.is_none() && source == NO_RATE && there.iter().any(|t| check::same_name(t, &name)) {
                        return Ok(None);
                    }
                }
                let name = job.set_crew_rate(&name, value, status, source)?;
                let now = job.crew_rates().of(&name).map(|(_, v)| v.clone());
                Ok((was != now).then(|| crew_said(&name, was.as_ref(), now.as_ref())))
            };
            match read() {
                Ok(Some(done)) => out.done.push(done),
                Ok(None) => out.same += 1,
                Err(why) => out.not_used.push((number, format!("{typed}: {why}"))),
            }
        }
        Ok(out)
    })
}

/// A crew's rate set, against what it was: "6 Wood and Plastics crew: $52.00/hr becomes $55.00/hr".
pub(super) fn crew_said(name: &str, was: Option<&Val<f64>>, now: Option<&Val<f64>>) -> String {
    let said = |v: Option<&Val<f64>>| v.map(crews::said).unwrap_or_else(|| "no rate".into());
    match was.filter(|v| v.value.is_some()) {
        Some(w) if now.is_some_and(|n| n.value == w.value) => format!("{name} crew: {} still, now {} ({})", said(now), now.map(|n| status_said(n.status)).unwrap_or_default(), now.map(|n| n.source.as_str()).unwrap_or_default()),
        Some(w) => format!("{name} crew: {} becomes {}", crews::said(w), said(now)),
        None => format!("{name} crew: {}", said(now)),
    }
}

/// One trade priced by a price list: what its rows by the hour say, and what was made of them (call 464 part B).
pub(super) struct CrewRow<'a> {
    pub trade: &'a str,
    pub price: Option<f64>,
    pub status: Status,
    pub source: &'a str,
    /// A rate far from the one held is taken, as the estimator said, or because a person typed it.
    pub take_far: bool,
}

pub(super) enum CrewSet {
    Same,
    Held(String),
    Set { done: String, note: Option<String>, had_none: bool },
}

/// A price list's row set as its crew's rate: by the rule a material's price is (far from the job's, it is held).
pub(super) fn crew_priced(job: &mut Job, row: CrewRow) -> Result<CrewSet, String> {
    let rates: CrewRates = job.crew_rates();
    let was = rates.of(row.trade).map(|(_, v)| v.clone());
    let held = was.as_ref().and_then(|v| v.value);
    let mut note = None;
    if let (Some(x), Some(c)) = (row.price, held) {
        if let Some(far) = prices::far_from(x, c) {
            if !row.take_far {
                return Ok(CrewSet::Held(prices::held_said(&format!("{} crew", row.trade), x, c, "hr", "the job's", far, None)));
            }
            note = Some(prices::far_note(&format!("{} crew", row.trade), x, c, "hr", far));
        }
    }
    let typed = row.price.map(exact);
    let name = job.set_crew_rate(row.trade, typed.as_deref(), row.status, row.source)?;
    let now = job.crew_rates().of(&name).map(|(_, v)| v.clone());
    if was == now {
        return Ok(CrewSet::Same);
    }
    Ok(CrewSet::Set { done: crew_said(&name, was.as_ref(), now.as_ref()), note, had_none: held.is_none() && row.price.is_some() })
}
