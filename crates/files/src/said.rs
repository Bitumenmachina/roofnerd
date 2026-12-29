//! The words a brought-in table or a plan is said in: moved from the command line with the verbs that use them (call 242).

use std::fmt::Write as _;

pub fn count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// What bringing a table in did, said so that every row and column of the file is
/// accounted for: used, the same as the job already had, or not used and why.
pub fn brought_said(file: &str, sheet: &buildos_sheets::Sheet, b: &buildos_world::tables::Brought) -> String {
    let from = if sheet.name.is_empty() { sheet.sort.said().to_string() } else { format!("{}, sheet {:?}", sheet.sort.said(), sheet.name) };
    // The rows of a price list or of an estimate counted in one unit, over the replies: a reply is said for a material added and for each
    // line priced by its name too, so their number is not the rows' (contract 490E).
    let counted = b.count_said().map(|said| format!("  {said}\n")).unwrap_or_default();
    format!("{file} ({from}): {} under its headings\n{counted}{}", count(b.rows, "row", "rows"), brought_body(b, &sheet.lost))
}

/// Said once under the held rows of a price list brought in at the command line (contract 410Y4 point 1).
pub const HELD_SAID: &str = "a held price is not taken: if it is right, set it, or bring the list again with --take-far";

/// Whether a table brought in did nothing and has nothing for a person to know: every row of it is as the job has it.
pub fn nothing_to_say(b: &buildos_world::tables::Brought, lost: &[String]) -> bool {
    b.done.is_empty() && b.held.is_empty() && b.not_used.is_empty() && b.notes.is_empty() && b.above == 0 && b.columns_not_used.is_empty() && b.columns_by_more.is_empty() && lost.is_empty()
}
/// Said once under the rows that say no size (call 543): where the list's reader takes it from.
pub const NO_SIZE_SAID: &str = "say each row's size in a column headed Size, in the words above, and bring the list again";

/// What bringing a table in did, line by line: the same words for one table brought in alone and for each tab of a database.
pub fn brought_body(b: &buildos_world::tables::Brought, lost: &[String]) -> String {
    let mut out = String::new();
    // The rows of a list counted as `count_said` counts them, where it does (call 538).
    let _ = writeln!(out, "  set: {}", b.counts.as_ref().map_or(b.done.len(), |c| c.taken));
    for d in &b.done {
        let _ = writeln!(out, "    {d}");
    }
    // Prices far from what they are compared with, not set (contract 410Y4 point 1): counted beside what was set, each
    // row said, and once under them what to do.
    if !b.held.is_empty() {
        let _ = writeln!(out, "  held: {}", b.counts.as_ref().map_or(b.held.len(), |c| c.held));
        for h in &b.held {
            let _ = writeln!(out, "    {h}");
        }
        let _ = writeln!(out, "    {HELD_SAID}");
    }
    // Each of them by its name, the first ten (call 533), a name once whatever its rows (call 543).
    let mut names: Vec<&str> = Vec::new();
    let mut had = std::collections::HashSet::new();
    names.extend(b.same_named.iter().map(String::as_str).filter(|n| had.insert(*n)));
    let same: Vec<&str> = names.iter().take(10).copied().collect();
    let more = if names.len() > 10 { format!("; and {} more", names.len() - 10) } else { String::new() };
    let _ = writeln!(out, "  the same as the job already has: {}{}{more}", b.same, if same.is_empty() { String::new() } else { format!(": {}", same.join("; ")) });
    let _ = writeln!(out, "  not used: {}", b.not_used.len());
    for (row, why) in &b.not_used {
        let _ = writeln!(out, "    row {row}: {why}");
    }
    if b.not_used.iter().any(|(_, why)| why.contains("its row says no size")) {
        let _ = writeln!(out, "    {NO_SIZE_SAID}");
    }
    for note in &b.notes {
        let _ = writeln!(out, "  NOTE: {note}");
    }
    if b.above > 0 {
        let _ = writeln!(out, "  not read: {} above the headings", count(b.above, "row", "rows"));
    }
    for c in &b.columns_not_used {
        let _ = writeln!(out, "  not read: the column {c:?}");
    }
    for c in &b.columns_by_more {
        let _ = writeln!(out, "  not read: the column {c:?}: priced by more than one");
    }
    for lost in lost {
        let _ = writeln!(out, "  not read: {lost}");
    }
    out
}

/// "My database" written out: one workbook with a tab for each table, or a folder with a CSV file for each. Each is the table's own

/// A table as it is written to a file: a workbook where the name ends .xlsx, CSV where it does not. (A workbook is a workbook: it was CSV text under
/// a name ending .xlsx, which no spreadsheet opens, and the importing side called it CSV; call 213 point 10.)
/// `job` is the job's name, at the foot of a workbook's pages.
pub fn table_bytes(job: &str, out: &str, name: &str, rows: &[Vec<String>]) -> Result<Vec<u8>, String> {
    if out.to_lowercase().ends_with(".xlsx") {
        let widths = rows.first().map(|h| h.iter().map(|c| (c.chars().count() as f64 + 6.0).clamp(10.0, 40.0)).collect()).unwrap_or_default();
        let tab = buildos_sheets::Tab { name: name.into(), rows: rows.iter().map(|r| r.iter().map(|c| if c.is_empty() { buildos_sheets::Cell::Empty } else { buildos_sheets::Cell::Text(c.clone()) }).collect()).collect(), head: 0, widths };
        buildos_sheets::xlsx_of(job, &[tab])
    } else {
        Ok(buildos_sheets::csv(rows).into_bytes())
    }
}

pub fn page_unit(sort: buildos_plans::Sort) -> &'static str {
    match sort {
        buildos_plans::Sort::Pdf => "points",
        buildos_plans::Sort::Dxf => "drawing units",
        _ => "dots",
    }
}

/// A CAD drawing's curves are straight pieces here, so its count is of pieces, not of what the drawing holds.
pub fn pieces_said(sort: buildos_plans::Sort, n: usize) -> String {
    if sort == buildos_plans::Sort::Dxf { format!("{n} straight pieces to snap to") } else { lines_said(n) }
}

pub fn lines_said(n: usize) -> String {
    match n {
        0 => "no lines to snap to".to_string(),
        1 => "1 straight line to snap to".to_string(),
        n => format!("{n} straight lines to snap to"),
    }
}


/// A plan file's path as the job keeps it: from the folder the job is in.
pub fn from_the_jobs_folder(job: &str, file: &str) -> Result<String, String> {
    use std::path::{Component, Path, PathBuf};
    let folder = Path::new(job).parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let folder = folder.canonicalize().map_err(|e| format!("cannot find the job's folder: {e}"))?;
    let file = Path::new(file).canonicalize().map_err(|e| format!("cannot find {file}: {e}"))?;
    let (a, b): (Vec<Component>, Vec<Component>) = (folder.components().collect(), file.components().collect());
    let shared = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let mut out = PathBuf::new();
    for _ in shared..a.len() {
        out.push("..");
    }
    for part in &b[shared..] {
        out.push(part);
    }
    out.to_str().map(str::to_string).ok_or_else(|| "the plan file's path is not text this program can keep".to_string())
}
