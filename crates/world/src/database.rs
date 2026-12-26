//! "My database" (call 223): every table the program works from, written out as one and
//! brought back whole.
//!
//! Each tab is exactly what its table's own writing-out gives (`tables`), and each is brought
//! back by the reader that table already has; this module only puts them in the order they
//! depend on one another and holds them to all of it or none of it. Nothing here reads a
//! file: the command line and the window read a workbook or a folder into `Given` tabs.
//! What a person changed in it in a spreadsheet comes back changed (call 461 point 3): a price is their own, an assembly is
//! changed under its own name, and a row taken out is said (`tables::prices_in_database`, `assemblies_in_database`).

use crate::editing::all_or_nothing;
use crate::tables::{self, Brought};
use crate::{check, view, Job};

/// The tabs, in the order they are written in a workbook and listed to a person.
pub const TABS: [&str; 6] = ["Shapes", "Items", "Cabinet codes", "Connections", "Assemblies", "Prices"];

/// The tab of the job's crew rates (call 464 part B): written after the others, by a job that has any or whose lines name a
/// trade. A job that says nothing of crews writes the six it always did.
pub const CREWS_TAB: &str = "Crew rates";

/// The tab of the mounting heights (contract 493H): written last, by every job, since every job hangs things by them.
pub const MOUNTING_TAB: &str = "Mounting heights";

/// Every tab this program reads: the six, the crew rates and the mounting heights.
const READ: [&str; 8] = [TABS[0], TABS[1], TABS[2], TABS[3], TABS[4], TABS[5], CREWS_TAB, MOUNTING_TAB];

/// The order of need (call 361): each tab after every tab it names things from. An item is drawn as a
/// shape and may be priced as an assembly, where things connect is a row of an item, a price is of an
/// item or a material. No tab names things round a ring, so one order serves. It is the second try of
/// `bring_in`: a workbook that comes in as it is written is taken as it is written.
const TAKEN: [&str; 8] = ["Shapes", "Cabinet codes", "Assemblies", "Items", "Connections", "Prices", CREWS_TAB, MOUNTING_TAB];

/// One tab of a workbook, or one file of a folder, as it was read.
#[derive(Clone, Debug, Default)]
pub struct Given {
    /// The tab's name, or the file's name without what it ends in.
    pub name: String,
    pub rows: Vec<Vec<String>>,
    /// Each row's number in its file, counted from 1 as a spreadsheet counts them.
    pub numbers: Vec<usize>,
    /// What the file held that is not in the rows (as `buildos_sheets::Sheet::lost`).
    pub lost: Vec<String>,
}

/// What one tab did.
#[derive(Clone, Debug, Default)]
pub struct TabIn {
    pub name: &'static str,
    pub brought: Brought,
    /// With the starter database: how many of a table's rows are for something the job has
    /// already, which keeps what it has.
    pub kept: usize,
    pub lost: Vec<String>,
}

/// What bringing a database in did, tab by tab, in the order they were brought in.
#[derive(Clone, Debug, Default)]
pub struct Whole {
    pub tabs: Vec<TabIn>,
    /// Tabs the program has no table for: named, and left alone.
    pub not_read: Vec<String>,
    /// Tabs of a database that this one did not have: the job's own are left as they are.
    pub absent: Vec<&'static str>,
}

/// Every table written out: its tab's name and its rows, headings first. The tables are
/// written by their own functions, called, not copied.
pub fn out(job: &mut Job) -> Vec<(&'static str, Vec<Vec<String>>)> {
    let mut tabs = vec![
        ("Shapes", tables::shapes_out(job)),
        ("Items", tables::items_out(job)),
        ("Cabinet codes", tables::cabinet_rules_out(job)),
        ("Connections", tables::connections_out(job)),
        ("Assemblies", tables::assemblies_out(job)),
        ("Prices", tables::prices_out(job)),
    ];
    if tables::says_crews(job) {
        tabs.push((CREWS_TAB, tables::crew_rates_out(job)));
    }
    tabs.push((MOUNTING_TAB, tables::mounting_heights_out(job)));
    tabs
}

/// The tables the program comes with, each as the text of its file: the starter database.
/// (There is no starter price list: prices are the person's. The program's own cabinet rules and mounting heights are in force whatever a job holds, so they are no tab of it.)
pub fn starter_files() -> [(&'static str, &'static str); 4] {
    [("Shapes", tables::STARTER_SHAPES), ("Items", tables::STARTER_ITEMS), ("Connections", tables::STARTER_CONNECTIONS), ("Assemblies", tables::STARTER_LIBRARY)]
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// Bring a database in, whole. Every tab it has a table for is brought in by that table's own
/// reader, in the order they depend on one another, wherever the tabs lie in the file. If any
/// tab is refused, or any row of one cannot be used, nothing at all is brought in and the
/// reply names each tab and row and why. With `starter`, what the program ships with is
/// brought in as it is by the single tables: it adds what the job lacks and writes over
/// nothing the job has.
pub fn bring_in(job: &mut Job, given: &[Given], starter: bool) -> Result<Whole, String> {
    // Which of the tables each tab is.
    let mut found: Vec<Option<&Given>> = vec![None; READ.len()];
    let mut not_read = Vec::new();
    for g in given {
        match READ.iter().position(|t| t.eq_ignore_ascii_case(g.name.trim())) {
            Some(i) if found[i].is_some() => return Err(format!("the tab \"{}\" is in it twice, and there is no telling which is meant: nothing was brought in", READ[i])),
            Some(i) => found[i] = Some(g),
            None => not_read.push(g.name.clone()),
        }
    }
    if found.iter().all(Option::is_none) {
        let has = if given.is_empty() { "it has no tabs".to_string() } else { format!("it has: {}", given.iter().map(|g| format!("\"{}\"", g.name)).collect::<Vec<_>>().join(", ")) };
        return Err(format!("this is not a database this program can read: it has none of the tabs of one ({}); {has}. Nothing was brought in", READ.join(", ")));
    }
    // There is no starter price list, and the program's own cabinet rules are always in force: the starter database has neither tab.
    // A workbook with no tab of crew rates lacks it only where the job has rates to be left as they are.
    let has_rates = !job.crew_rates().0.is_empty();
    // Nor one of mounting heights, but where the job has some of its own.
    let has_heights = !job.mounting_heights().0.is_empty();
    let wanted: Vec<&str> = if starter { TABS.iter().copied().filter(|t| !matches!(*t, "Prices" | "Cabinet codes")).collect() } else { TABS.to_vec() };
    let absent: Vec<&'static str> = READ.iter().enumerate().filter(|(i, t)| found[*i].is_none() && (wanted.contains(t) || (**t == CREWS_TAB && has_rates && !starter) || (**t == MOUNTING_TAB && has_heights && !starter))).map(|(_, t)| *t).collect();

    // What the job had before any of it: what a row changed in the workbook is said against.
    let had: Vec<(&'static str, Vec<Vec<String>>)> = if starter { Vec::new() } else { out(job) };
    let had_prices: std::collections::HashSet<String> = had.iter().filter(|(n, _)| *n == "Prices").flat_map(|(_, rows)| rows.iter().skip(1)).filter_map(|r| r.first()).map(|n| check::plain_name(n)).collect();
    // One try, the tabs taken in `order`. Each refusal comes with its tab's place in `READ`: what is said to a person is in the order the tabs are written in.
    let attempt = |job: &mut Job, order: &[&'static str; 8]| {
        let mut refused: Vec<(usize, String)> = Vec::new();
        let done = all_or_nothing(job, |job| {
            let mut tabs = Vec::new();
            for name in order.iter() {
                let i = READ.iter().position(|t| t == name).unwrap_or(0);
                let Some(g) = found[i] else { continue };
                let numbers = Some(g.numbers.as_slice());
                if g.rows.is_empty() {
                    let mut brought = Brought::default();
                    brought.notes.push("the tab has nothing in it".to_string());
                    tabs.push(TabIn { name, brought, kept: 0, lost: g.lost.clone() });
                    continue;
                }
                let mut alone: Vec<usize> = Vec::new();
                let (brought, kept) = match (*name, starter) {
                    ("Shapes", _) => (tables::shapes_in(job, &g.rows, numbers), 0),
                    ("Items", false) => (tables::items_in(job, &g.rows, numbers), 0),
                    ("Items", true) => match tables::items_in_missing(job, &g.rows, numbers) {
                        Ok((b, kept)) => (Ok(b), kept.len()),
                        Err(why) => (Err(why), 0),
                    },
                    ("Cabinet codes", _) => (tables::cabinet_rules_in(job, &g.rows, numbers), 0),
            ("Connections", false) => (tables::connections_in(job, &g.rows, numbers), 0),
                    ("Connections", true) => match tables::connections_in_missing(job, &g.rows, numbers) {
                        Ok((b, kept)) => (Ok(b), kept.len()),
                        Err(why) => (Err(why), 0),
                    },
                    (CREWS_TAB, _) => (tables::crew_rates_in(job, &g.rows, numbers), 0),
                    (MOUNTING_TAB, _) => (tables::mounting_heights_in(job, &g.rows, numbers), 0),
                    ("Assemblies", true) => (tables::assemblies_in(job, &g.rows, numbers), 0),
                    // An assembly the tab writes otherwise is changed, under its own name (call 461 point 3).
                    ("Assemblies", false) => (tables::assemblies_in_database(job, &g.rows, numbers), 0),
                    // A price may be for a material only the price list knows: it is made, as it was when it was written out.
                    // The workbook of the job's own tables, come back: a far price is taken, with its note, as before (contract 410Y4).
                    (_, true) => (tables::prices_in_taking(job, &g.rows, numbers, &[], None, true, None, true), 0),
                    // A price left empty refuses its own row and no other (call 461 point 3).
                    (_, false) => match tables::prices_in_database(job, &g.rows, numbers, &had_prices) {
                        Ok((b, rows)) => {
                            alone = rows;
                            (Ok(b), 0)
                        }
                        Err(why) => (Err(why), 0),
                    },
                };
                match brought {
                    Ok(brought) => {
                        // The rows left out only for the company they keep are counted, not listed.
                        let (beside, at_fault): (Vec<_>, Vec<_>) = brought.not_used.iter().filter(|(row, _)| !alone.contains(row)).partition(|(_, why)| why.contains("nothing wrong with this row"));
                        for (n, (row, why)) in at_fault.iter().enumerate() {
                            let others = match beside.len() {
                                0 => String::new(),
                                _ if n + 1 < at_fault.len() => String::new(),
                                1 => "\n    (1 other row has nothing wrong)".to_string(),
                                b => format!("\n    ({b} other rows have nothing wrong)"),
                            };
                            refused.push((i, format!("  tab {name}, row {row}: {why}{others}")));
                        }
                        tabs.push(TabIn { name, brought, kept, lost: g.lost.clone() });
                    }
                    Err(why) => refused.push((i, format!("  tab {name}: {why}"))),
                }
            }
            if refused.is_empty() {
                tabs.sort_by_key(|t: &TabIn| READ.iter().position(|n| *n == t.name).unwrap_or(0));
                Ok(tabs)
            } else {
                Err(String::new())
            }
        });
        (done, refused)
    };
    // The tabs are taken as they are written, which is the order a job made by taking them one table at a time has (the
    // same numbering of what is made). A workbook whose rows name what is in a tab taken later (an item priced as an
    // assembly the workbook also holds) is refused by that try and taken again in the order of need, each tab after every
    // tab it names things from (call 361). The job is as it was between the two (`all_or_nothing`).
    let (mut done, mut refused) = attempt(job, &READ);
    if done.is_err() && !refused.is_empty() {
        (done, refused) = attempt(job, &TAKEN);
    }
    match done {
        Ok(mut tabs) => {
            for t in &mut tabs {
                let (Some(rows), Some(g)) = (had.iter().find(|(n, _)| *n == t.name).map(|(_, r)| r), TABS.iter().position(|n| *n == t.name).and_then(|i| found[i])) else { continue };
                if !g.rows.is_empty() {
                    let missing = not_in_the_tab(job, t.name, rows, &g.rows);
                    t.brought.notes.extend(missing);
                }
            }
            Ok(Whole { tabs, not_read, absent })
        }
        Err(why) if refused.is_empty() => Err(why),
        Err(_) => {
            refused.sort_by_key(|(i, _)| *i);
            let refused: Vec<String> = refused.into_iter().map(|(_, why)| why).collect();
            Err(format!(
                "nothing was brought in: a database comes in whole or not at all, and {} cannot be used\n{}\nthe job is as it was",
                plural(refused.len(), "place in it", "places in it"),
                refused.join("\n")
            ))
        }
    }
}

/// How many are named one by one before the rest are counted.
const NAMED: usize = 6;

/// What the job had a row for (`had`, the table as it was written out before) and the tab has none for: said, and left as it
/// is (call 461 point 3). A material whose row was renamed is a new one beside the old, and the lines on the old stay there.
fn not_in_the_tab(job: &mut Job, table: &str, had: &[Vec<String>], tab: &[Vec<String>]) -> Vec<String> {
    let names = |rows: &[Vec<String>]| -> Vec<(String, String, String)> { tables::rows_named(rows, had.first().and_then(|h| h.first()).map(String::as_str).unwrap_or(""), table == "Prices") };
    let (was, now) = (names(had), names(tab));
    let key = |r: &(String, String, String)| (check::plain_name(&r.0), check::plain_name(&r.1));
    let has: std::collections::HashSet<(String, String)> = now.iter().map(key).collect();
    let had_keys: std::collections::HashSet<(String, String)> = was.iter().map(key).collect();
    let mut missing: Vec<&(String, String, String)> = Vec::new();
    for r in was.iter().filter(|r| !has.contains(&key(r))) {
        if !missing.iter().any(|m| key(m) == key(r)) {
            missing.push(r);
        }
    }
    if missing.is_empty() {
        return Vec::new();
    }
    let gone = |name: &str| missing.iter().any(|m| m.1.is_empty() && check::same_name(&m.0, name));
    // A row renamed stands where the old one stood: after the same row, or before the same row, and bought by the same unit.
    let owns = |rows: &[(String, String, String)]| -> Vec<(String, String, String)> { rows.iter().filter(|r| r.1.is_empty()).cloned().collect() };
    let (was_own, now_own) = (owns(&was), owns(&now));
    let beside = |rows: &[(String, String, String)], i: usize| (i.checked_sub(1).map(|p| check::plain_name(&rows[p].0)), rows.get(i + 1).map(|r| check::plain_name(&r.0)));
    let mut taken: Vec<usize> = Vec::new();
    let mut renamed: Vec<(String, String)> = Vec::new();
    if table == "Prices" {
        for (i, old) in was_own.iter().enumerate().filter(|(_, r)| gone(&r.0)) {
            let (before, after) = beside(&was_own, i);
            let found = now_own.iter().enumerate().find(|(j, new)| {
                let (b, a) = beside(&now_own, *j);
                !taken.contains(j) && !had_keys.contains(&key(new)) && new.2.eq_ignore_ascii_case(&old.2) && (b == before || a == after)
            });
            if let Some((j, new)) = found {
                taken.push(j);
                renamed.push((old.0.clone(), new.0.clone()));
            }
        }
    }
    let mut out = Vec::new();
    // Each supplier's row of a material that is itself not in the tab goes unsaid beside it.
    let said: Vec<&(String, String, String)> = missing.iter().copied().filter(|m| m.1.is_empty() || !gone(&m.0)).collect();
    let lines = if table == "Prices" { view::estimate(job).lines } else { Vec::new() };
    let on = |name: &str| lines.iter().filter(|l| l.material.as_deref().is_some_and(|m| check::same_name(m, name))).count();
    let called = |m: &(String, String, String)| if m.1.is_empty() { m.0.clone() } else { format!("{} from {}", m.0, m.1) };
    let (is_renamed, only_gone): (Vec<_>, Vec<_>) = said.into_iter().partition(|m| m.1.is_empty() && renamed.iter().any(|(old, _)| *old == m.0));
    for m in &is_renamed {
        let new = renamed.iter().find(|(old, _)| *old == m.0).map(|(_, new)| new.as_str()).unwrap_or("");
        let stay = match on(&m.0) {
            0 => format!("no line is on {}", m.0),
            1 => format!("1 line stays on {}", m.0),
            n => format!("{n} lines stay on {}", m.0),
        };
        out.push(format!("{} is in the job and not in the tab: left as it is. {new} is new beside {}: {stay}", m.0, m.0));
    }
    if only_gone.len() <= NAMED {
        out.extend(only_gone.iter().map(|m| format!("{} is in the job and not in the tab: left as it is", called(m))));
    } else {
        let first: Vec<String> = only_gone[..NAMED].iter().map(|m| called(m)).collect();
        out.push(format!("{} are in the job and not in the tab: left as they are: {}; and {} more", only_gone.len(), first.join("; "), only_gone.len() - NAMED));
    }
    out
}

/// How many of these tab names are tables of the program's (`READ`, by name, capitals not mattering).
pub fn tabs_named(names: &[String]) -> usize {
    names.iter().filter(|n| READ.iter().any(|t| t.eq_ignore_ascii_case(n.trim()))).count()
}

/// Whether tabs of these names are a database's: two or more are named as the tables of the program, whatever other tabs there are
/// (an owner's database with a tab of notes is still theirs: `bring_in` names the tab and leaves it alone). With one it is a
/// workbook with a table in it, said by that table (call 247 point 3).
pub fn is_database(names: &[String]) -> bool {
    tabs_named(names) >= 2
}
