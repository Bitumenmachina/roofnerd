//! What is written for one party, and a party's copy come back: the homeowner's page as a PDF, the job as one page for a
//! browser, a copy of the job sent out, compared and taken. Moved from the command line (contract 498X) so that it and the window
//! call the one function. The words typed after a verb are still the command line's to read.

use std::fmt::Write as _;
use std::path::Path;

use buildos_world::copyback::{self, Comparison, Sent, Which};
use buildos_world::name::WORD;
use buildos_world::page::{page_cut, Party};
use buildos_world::{view, Job};

macro_rules! say {
    ($out:expr, $($arg:tt)*) => {{
        let _ = writeln!($out, $($arg)*);
    }};
}

/// What is said when no date is given: a homeowner's page carries no blank.
pub const NO_DATE: &str = "\"Price good until\" is left off: no date given (--good-until 2027-01-31)";

/// What is said to the builder and is not on the homeowner's page: what the price counts twice, or may (call 480 point 6).
pub fn twice_said(job: &mut Job) -> Vec<String> {
    view::pricing(job).twice_in_the_price_said()
}

/// What is said to the builder, and is not on the homeowner's page: why the page has no price.
pub fn no_price_said(job: &mut Job) -> Option<String> {
    let est = view::estimate(job);
    if est.price.value.is_none() && copyback::price_not_sent(job) {
        return Some(buildos_world::owner::NOT_SENT.to_string());
    }
    est.price.value.is_none().then(|| match view::price_needs(&est) {
        Some(needs) => format!("the page has no Contract price yet: it {}", needs.said(false)),
        None => format!("the page has no Contract price yet: {}", est.price.note),
    })
}

/// The proposal of a job as it stands today, good until the date where one is given.
pub fn proposed(job: &mut Job, date: Option<&str>) -> Result<buildos_world::owner::Proposal, String> {
    let mut page = buildos_world::owner::proposal(job, &buildos_world::job::now());
    if let Some(d) = date {
        page.good_until(d)?;
    }
    Ok(page)
}

/// Whether the homeowner's page may be written to this file; true when it is written over a PDF that is there. Never over the
/// job, over another job, or over anything that is not a PDF.
pub fn owner_refuse(path: &str, out: &str) -> Result<bool, String> {
    if !out.to_ascii_lowercase().ends_with(".pdf") {
        return Err(format!("{out} does not end in .pdf: the homeowner's page is written as a PDF. Name it {out}.pdf"));
    }
    if let (Ok(a), Ok(b)) = (std::fs::canonicalize(path), std::fs::canonicalize(out)) {
        if a == b {
            return Err(format!("{out} is the job itself: the homeowner's page is not written over it. Give it a name of its own"));
        }
    }
    match std::fs::read(out) {
        Ok(old) if old.starts_with(b"%PDF") => Ok(true),
        Ok(_) => Err(format!("{out} is there and is not a PDF: it is not written over. Give the page a name that is not in use")),
        Err(_) => Ok(false),
    }
}

/// The homeowner's page written as a PDF, and what is said of it. `over` is what `owner_refuse` said.
pub fn owner(job: &mut Job, out: &str, date: Option<&str>, over: bool) -> Result<String, String> {
    let mut told = String::new();
    let page = proposed(job, date)?;
    let drawn = page.drawing();
    std::fs::write(out, page.pdf()).map_err(|e| format!("cannot write {out}: {e}"))?;
    if over {
        say!(told, "wrote over the PDF that was there");
    }
    say!(told, "wrote {out}: the homeowner's page, {}", page.price.map_or_else(|| "with no price".to_string(), |x| format!("Price {}", view::money(x))));
    if let Some(why) = no_price_said(job) {
        say!(told, "  {why}");
    }
    for said in twice_said(job) {
        say!(told, "  {said}");
    }
    if date.is_none() {
        say!(told, "  {NO_DATE}");
    }
    if let Some(said) = page.past_said() {
        say!(told, "  {said}");
    }
    if !drawn.unlettered.is_empty() {
        let mut letters: Vec<String> = drawn.unlettered.iter().map(|(c, p)| format!("{c} as {}", p.unwrap_or('?'))).collect();
        letters.sort();
        letters.dedup();
        say!(told, "  not lettered as written: {}", letters.join(", "));
    }
    Ok(told)
}

/// Whether a party's page may be written to this file.
pub fn page_refuse(path: &str, out: &str) -> Result<(), String> {
    if !out.to_ascii_lowercase().ends_with(".html") {
        return Err(format!("{out}: the page is written as a .html file; name the file with that"));
    }
    crate::write::refuse_over_a_job(path, out)
}

/// The job as one page a party opens in a browser (contract 396P), and what is said of it. The job is read and is not changed.
pub fn page(job: &mut Job, path: &str, out: &str, party: Party, division: Option<&str>, date: Option<&str>) -> Result<String, String> {
    page_on(job, path, out, party, division, None, date)
}

/// The same, cut to one system of a subcontractor's trade where one is named (contract 499P).
pub fn page_on(job: &mut Job, path: &str, out: &str, party: Party, division: Option<&str>, system: Option<&str>, date: Option<&str>) -> Result<String, String> {
    let mut told = String::new();
    let house = buildos_ifc::gltf::export(job);
    let written = page_cut(job, party, division, system, house.as_ref().map(|h| h.bytes.as_slice()).map_err(String::as_str), &buildos_world::job::now(), date)?;
    std::fs::write(out, &written.html).map_err(|e| format!("cannot write {out}: {e}"))?;
    say!(told, "wrote {out}: {path} as one page for the {}, {} KB; it opens in any browser with nothing installed", party.said(), written.html.len().div_ceil(1024));
    match &house {
        Ok(h) => say!(told, "  the house in 3D: {} parts, a switch for each trade", h.parts),
        Err(why) => say!(told, "  no house on it: {why}"),
    }
    if party == Party::Owner {
        for said in twice_said(job) {
            say!(told, "  {said}");
        }
        if date.is_none() {
            say!(told, "  {NO_DATE}");
        }
        if let Some(said) = date.map(|d| proposed(job, Some(d))).transpose()?.and_then(|p| p.past_said()) {
            say!(told, "  {said}");
        }
    }
    say!(told, "  {}", written.lists.iter().map(|(what, n)| format!("{what}: {n}")).collect::<Vec<_>>().join(", "));
    Ok(told)
}

/// Whether a copy may be written to this name: never over a file that is there.
pub fn copy_refuse(to: &str) -> Result<(), String> {
    if Path::new(to).exists() {
        return Err(format!("{to} is already there; a copy is not written over a file. Give it a name that is not in use"));
    }
    Ok(())
}

/// A copy of the job for a party (contract 379C), with what `sent` says goes with it and no other party's price (contract 499Y),
/// and what is said of it: where it is, how it comes back, and what went and what did not.
pub fn copy(job: &mut Job, from: &str, to: &str, party: &str, sent: Sent) -> Result<String, String> {
    let copy = copyback::copy_sent(job, party, sent)?;
    std::fs::write(to, copy.text).map_err(|e| format!("cannot write {to}: {e}"))?;
    Ok(format!("wrote {to}: a copy for {}. When it comes back: {WORD} compare {from} {to}\n{}\n", party.trim(), copy.said.join("\n")))
}

/// What a copy that came back has that the job has not. Neither is changed. `file` is the copy as it is said.
pub fn compare(job: &mut Job, copy: &mut Job, file: &str) -> Result<Comparison, String> {
    copyback::compare(job, copy).map_err(|e| format!("{file}: {e}"))
}

/// The copy's changes made in the job, those that were asked for; what is said, and whether the job changed.
pub fn take(job: &mut Job, copy: &mut Job, file: &str, which: &Which) -> Result<crate::Done, String> {
    let done = copyback::take(job, copy, which).map_err(|e| format!("{file}: {e}"))?;
    Ok(crate::Done { said: format!("{}\n", done.lines().join("\n")), changed: !done.taken.is_empty() })
}
