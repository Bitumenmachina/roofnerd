//! A subcontractor's bid come back (call 440): the sheet read by `buildos_world::bids`, the bid kept on the job, and what it
//! comes to said. Moved from the command line (contract 498X) so that it and the window call the one function.

use buildos_world::{file, view};

use crate::bring::{Done, Flags};

/// `import bid`: the bid request filled in, from `--from`; `--tab` or `--sheet` names the tab it is on. A refusal leaves the
/// job as it was.
pub fn bring(job: &mut buildos_world::Job, other: &str, flags: &Flags) -> Result<Done, String> {
    flags.only(&["--from", "--sheet", "--tab"])?;
    // `--tab` is the estimator's pick of the tab his bid is on; `--sheet` reads as it did (call 481).
    let picked = flags.get("--tab").or_else(|| flags.get("--sheet"));
    let bytes = std::fs::read(other).map_err(|e| format!("cannot read {other}: {e}"))?;
    let mut sheet = buildos_sheets::read(&bytes, picked).map_err(|why| format!("{other}: {why}"))?;
    // A cover tab in front of the request: the tab with the request's headings is read, and the cover is said as any other
    // tab is (call 468).
    if picked.is_none() && sheet.sort == buildos_sheets::Sort::Xlsx && !buildos_world::bids::has_headings(&sheet.rows) {
        if let Some(found) = buildos_sheets::read_tabs(&bytes).ok().and_then(|tabs| tabs.into_iter().find(|t| buildos_world::bids::has_headings(&t.rows))) {
            sheet = buildos_sheets::read(&bytes, Some(&found.name)).map_err(|why| format!("{other}: {why}"))?;
        }
    }
    // What a workbook holds beside the sheet that was read marks the bid (call 454): its other tabs, and a cell that holds an
    // error. Each is said there, and not again under what was not read.
    let (mut beside, mut lost) = (buildos_world::bids::Beside::default(), sheet.lost.clone());
    let from = flags.get("--from").unwrap_or("");
    // The other tabs that are bid requests with a bid on them, each with its total; and whether there is more than one tab
    // with figures (call 481).
    let (mut priced, mut figures): (Vec<(String, f64)>, bool) = (Vec::new(), false);
    // What else he wrote on those tabs: what it leaves out and what is not read.
    let mut theirs: Vec<String> = Vec::new();
    let mut shown = buildos_world::bids::Shown::default();
    if sheet.sort == buildos_sheets::Sort::Xlsx {
        let error = |l: &String| l.contains(" an error (like #DIV/0!)");
        let others = format!("the sheet \"{}\" was read; ", sheet.name);
        match buildos_sheets::read_tabs(&bytes) {
            Ok(tabs) => {
                for tab in tabs.iter().filter(|t| t.name != sheet.name) {
                    let bare = || tab.lost.iter().find(|l| error(l) || l.contains(" a formula with no figure saved")).map(|l| format!("tab {}: {l}", tab.name));
                    let shown = buildos_sheets::shown(&bytes, &tab.name);
                    figures |= !shown.figures.is_empty();
                    // Another tab that is a request is read on a copy of the job, for its total.
                    if buildos_world::bids::has_headings(&tab.rows) {
                        match on_a_copy(job, tab, &shown, from, other) {
                            Ok((total, words)) => {
                                // Answered, and no figure on it (call 499): its words are said, and it is no bid to pick.
                                match total {
                                    Some(total) => priced.push((tab.name.clone(), total)),
                                    None => beside.unread.push(format!("tab {}: a bid request with no price on it", tab.name)),
                                }
                                theirs.extend(words.into_iter().map(|w| format!("tab {}: {w}", tab.name)));
                                continue;
                            }
                            // A copy of the request with nothing filled in and no words of his holds nothing.
                            Err(why) if why.starts_with("nothing is filled in") && !why.contains("; not read: ") => continue,
                            Err(why) => beside.unread.push(format!("tab {}: {why}", tab.name)),
                        }
                    }
                    let mut said = buildos_world::bids::tab_said(&tab.name, &tab.rows);
                    if said.unread.is_empty() && said.excluded.is_empty() {
                        said.unread.extend(bare());
                    }
                    beside.unread.extend(said.unread);
                    beside.excluded.extend(said.excluded);
                }
                lost.retain(|l| !l.starts_with(&others));
            }
            // A tab that is no table (a chart alone) cannot be looked into: that it is there is said.
            Err(_) => {
                beside.unread.extend(lost.iter().filter_map(|l| l.strip_prefix(&others)).map(|l| l.replace(" not: ", " not read: ")));
                lost.retain(|l| !l.starts_with(&others));
            }
        }
        beside.unread.extend(lost.iter().filter(|l| error(l)).cloned());
        lost.retain(|l| !error(l));
        // A text box, a picture, a comment, a chart, on whatever tab: each by its kind and its tab (call 468).
        beside.unread.extend(buildos_sheets::beside(&bytes));
        for l in lost.iter_mut().filter(|l| l.starts_with("how its cells are shown")) {
            *l = "bold, decimals and color other than white text are not read".into();
        }
        lost.push("page footers and a tab's name are not read".into());
        shown = buildos_sheets::shown(&bytes, &sheet.name);
    }
    // Until the estimator names the tab, a bid read from one of two is not like for like.
    if picked.is_none() {
        for (name, total) in &priced {
            beside.unread.push(format!("tab {name} has prices too, {}: tab {} was read; pick one with --tab \"{}\" or --tab \"{name}\"", view::money(*total), sheet.name, sheet.name));
        }
        beside.unread.append(&mut theirs);
    }
    let brought = buildos_world::bids::bring_with(job, &sheet.rows, &sheet.numbers, &sheet.unsaved, &beside, &shown, from, other).map_err(|why| {
        let others: String = priced.iter().map(|(name, total)| format!("; tab {name} has prices, {}: read it with --tab \"{name}\"", view::money(*total))).collect();
        format!("{other}: {why}{others}")
    })?;
    let mut said = brought.said;
    if figures || !priced.is_empty() {
        said.push(format!("  read from tab \"{}\"", sheet.name));
        if picked.is_some() {
            said.extend(priced.iter().map(|(name, total)| format!("  tab {name} has prices too, {}: not read", view::money(*total))));
            said.extend(theirs.iter().map(|w| format!("  {w}")));
        }
    }
    said.extend(lost.iter().map(|l| if l.ends_with(" are not read") { format!("  {l}") } else { format!("  not read: {l}") }));
    Ok(Done { said: format!("{}\n", said.join("\n")), changed: true })
}

/// The total of the bid on another tab of his workbook, and what else it says, read on a copy of the job, which is thrown
/// away.
fn on_a_copy(job: &mut buildos_world::Job, tab: &buildos_sheets::Sheet, shown: &buildos_world::bids::Shown, from: &str, other: &str) -> Result<(Option<f64>, Vec<String>), String> {
    let (mut copy, _) = file::load(&file::save(job)).map_err(|e| e.to_string())?;
    let brought = buildos_world::bids::bring_with(&mut copy, &tab.rows, &tab.numbers, &tab.unsaved, &Default::default(), shown, from, other)?;
    let bid = copy.find(&brought.path).and_then(|e| copy.world.get::<buildos_world::components::Bid>(e));
    let words = bid.map(|b| [b.excludes.clone()].into_iter().filter(|w| !w.is_empty()).map(|w| format!("excludes {w}")).chain(b.unread.clone()).collect()).unwrap_or_default();
    Ok((bid.and_then(|b| b.total.as_ref()).and_then(|t| t.value), words))
}
