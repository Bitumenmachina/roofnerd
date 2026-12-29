use buildos_world::name::WORD;
use super::*;

use buildos_files::{bring, write, Flags, Kind, Out};

// What the verbs `import` and `export` do is in `buildos_files` (call 242): here the words after the verb are read, the job
// is read and saved, and what is said is written out.
pub(super) use buildos_files::said::count;

/// A table written out of the job, or brought into it: `export prices <file> <out.csv>`,
/// `import prices <file> <list.csv or .xlsx> [--sheet "<name>"] [--supplier "<name>"]
/// [--add] [--take-far] [--status <Known|Assumed> --source "<where from>"]`.
pub(super) fn tables(args: &[String]) -> Result<(), String> {
    let cmd = args[0].as_str();
    // A scan's level by its name (contract 533G).
    let args = &crate::drawing::scan_level_by_name(args)?;
    let (mut plain, mut flags): (Vec<&str>, Flags) = (Vec::new(), Flags::new(cmd, ""));
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--add" => flags.push("--add", None),
            "--take-far" => flags.push("--take-far", None),
            "--counts" => flags.push("--counts", None),
            "--holes" => flags.push("--holes", None),
            "--anyway" => flags.push("--anyway", None),
            "--take" => flags.push("--take", None),
            "--take-out" => flags.push("--take-out", None),
            "--change" => flags.push("--change", None),
            f @ ("--sheet" | "--supplier" | "--status" | "--source" | "--name" | "--page" | "--as" | "--model" | "--level" | "--units" | "--unit" | "--up" | "--cut" | "--division" | "--system" | "--only" | "--from" | "--tab") => {
                let v = args.get(i + 1).ok_or_else(|| format!("{f} needs a value after it"))?;
                if f == "--as" && v.starts_with("--") {
                    return Err("--as takes a word after it: fixture, equipment or furnishing".to_string());
                }
                if flags.has(f) {
                    return Err(format!("{f} is given twice"));
                }
                flags.push(f, Some(v.as_str()));
                i += 1;
            }
            f if f.starts_with("--") => return Err(format!("{cmd} does not take {f}\n{}", usage())),
            a => plain.push(a),
        }
        i += 1;
    }
    let [what, path, other] = plain.as_slice() else {
        return Err(format!("{cmd} takes what, the job's file and the table's file\n{}", usage()));
    };
    flags.what = what.to_string();
    // What is written out is never written over a job: not the job it is written from,
    // and not any other file that is a job, whatever its name ends in (J17C-1).
    if cmd == "export" {
        write::refuse_over_a_job(path, other)?;
    }
    let (mut job, _) = read(path)?;
    if cmd == "export" {
        match Out::from_word(what) {
            Some(kind) => {
                let said = write(&mut job, path, other, kind, &flags)?;
                let _ = std::io::stdout().write_all(said.as_bytes());
                Ok(())
            }
            None => {
                flags.how()?;
                Err(format!("export {what}: what is written out is prices, assemblies, items, estimate, supplier, subcontractor, pm, ifc, gltf or bcf\n{}", usage()))
            }
        }
    } else {
        match Kind::from_import_word(what) {
            Some(kind) => {
                let done = bring(&mut job, path, other, kind, &flags).map_err(crate::said::not_a_scan)?;
                if done.changed {
                    std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
                }
                let _ = std::io::stdout().write_all(done.said.as_bytes());
                Ok(())
            }
            None => {
                flags.how()?;
                Err(format!("import {what}: what is imported is prices, assemblies, items, prior (an estimate made before) or ifc (a model)\n{}", usage()))
            }
        }
    }
}

/// `export page <file> <out.html> --for <party> [--division <1 to 16>] [--system <name>]` (contract 396P): the job as one page that party opens
/// in a browser, the house in 3D and what it is given today (`buildos_world::page`). The job is read and is not changed.
pub(super) fn page_out(args: &[String]) -> Result<(), String> {
    use buildos_files::party as party_file;
    use buildos_world::page::{Party, PARTIES};
    let (args, date) = crate::money::with_good_until(args)?;
    let (mut plain, mut party, mut division, mut system): (Vec<&str>, Option<&str>, Option<&str>, Option<&str>) = (Vec::new(), None, None, None);
    let mut rest = args[2..].iter();
    while let Some(a) = rest.next() {
        let slot = match a.as_str() {
            "--for" => &mut party,
            "--division" => &mut division,
            "--system" => &mut system,
            f if f.starts_with("--") => return Err(format!("export page does not take {f}")),
            _ => {
                plain.push(a);
                continue;
            }
        };
        if slot.is_some() {
            return Err(format!("{a} is given twice"));
        }
        *slot = Some(rest.next().ok_or_else(|| format!("{a} needs a value after it"))?);
    }
    let [path, out] = plain.as_slice() else {
        return Err(format!("export page takes the job's file and the page to write: {WORD} export page <job> <page.html> --for owner"));
    };
    let party = Party::parse(party.ok_or_else(|| format!("export page wants who it is for: --for {PARTIES}"))?)?;
    party_file::page_refuse(path, out)?;
    let (mut job, _) = read(path)?;
    let said = party_file::page_on(&mut job, path, out, party, division, system, date.as_deref())?;
    let _ = std::io::stdout().write_all(said.as_bytes());
    Ok(())
}

/// `bids <file> [--division <1 to 16>]`: the bids on the job beside the Estimate (call 440).
pub(super) fn bids_verb(args: &[String]) -> Result<(), String> {
    let (path, division) = match args {
        [_, path] => (path, None),
        [_, path, flag, n] if flag == "--division" => (path, Some(buildos_world::Division::parse(n)?)),
        _ => return Err(format!("bids takes the job's file, and --division <1 to 16> for one division's: {WORD} bids job.json --division 9")),
    };
    let (mut job, _) = read(path)?;
    let _ = std::io::stdout().write_all(buildos_world::bids::listed(&mut job, division).as_bytes());
    Ok(())
}

/// `award <file> <bid> --status <Known|Assumed> --source "<where from>"` and `decline`, the words of the bidding programs
/// (`record/research/survey-subbid-1220.md`): what was decided of a bid, with how sure and where from (call 499). An award is carried in the price, or left `--beside` it (call 538).
pub(super) fn award_verb(args: &[String]) -> Result<(), String> {
    use buildos_world::components::BidStatus;
    let verb = args[0].as_str();
    let [_, path, bid, rest @ ..] = args else {
        return Err(format!("{verb} takes the job's file and the bid: {WORD} {verb} job.json bid-0006 --status Known --source \"<where from>\""));
    };
    let (mut status, mut source): (Option<&str>, Option<&str>) = (None, None);
    let mut beside = false;
    let mut rest = rest.iter();
    while let Some(flag) = rest.next() {
        let slot = match flag.as_str() {
            "--status" => &mut status,
            "--source" => &mut source,
            "--beside" if verb == "award" => {
                if beside {
                    return Err("--beside given twice".into());
                }
                beside = true;
                continue;
            }
            other => return Err(format!("{verb} takes a bid, --status and --source, not {other}")),
        };
        if slot.is_some() {
            return Err(format!("{flag} given twice"));
        }
        *slot = Some(rest.next().ok_or_else(|| format!("{flag} needs a value after it"))?);
    }
    let status = said::status(status, &said::SURE)?;
    let source = source.filter(|s| !s.trim().is_empty()).ok_or("--source is required: say where that is from, like \"signed letter\"")?;
    let (mut job, _) = read(path)?;
    let what = if verb == "award" { BidStatus::Awarded } else { BidStatus::Declined };
    let bid = &match buildos_world::bids::from_company(&mut job, bid)? {
        Some(path) => path,
        None => buildos_world::editing::thing_named(&mut job, bid, buildos_world::editing::Wanted::Of(&[buildos_world::Kind::Bid]))?,
    };
    let said = buildos_world::bids::decide_carried(&mut job, bid, what, status, source, !beside)?;
    std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
    say!("{}", said.join("\n"));
    Ok(())
}

/// Each prior estimate in the job set against the job's own lines.
/// Two or three layouts side by side, as `view::options` has them: a column for each, and the
/// last less the first. Every figure is the model's; this only sets them in columns.
pub(super) fn options_said(table: &view::Options, files: &[String]) -> String {
    let mut out = String::from("flags:  ~ Assumed    ? Unknown    (no mark) Known\n\n");
    let last = table.titles.len() - 1;
    // Where two layouts have one title, each column is headed by its title and its file's
    // name (call 157): two job costs are not set side by side under the same words.
    let one_title = table.titles.iter().enumerate().any(|(i, t)| table.titles[..i].contains(t));
    let heads: Vec<String> = table
        .titles
        .iter()
        .zip(files)
        .map(|(t, f)| if one_title { format!("{t} ({})", std::path::Path::new(f).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| f.clone())) } else { t.clone() })
        .collect();
    let diff_head = format!("{} less {}", heads[last], heads[0]);
    let label_w = table.rows.iter().map(|r| r.label.chars().count()).max().unwrap_or(0).max(8);
    let widths: Vec<usize> = (0..table.titles.len())
        .map(|i| table.rows.iter().map(|r| r.figures[i].said(r.unit).chars().count()).max().unwrap_or(0).max(heads[i].chars().count()))
        .collect();
    let diff_w = table.rows.iter().map(|r| r.difference_said().chars().count()).max().unwrap_or(0).max(diff_head.chars().count());
    let mut head = format!("{:<label_w$}", "");
    for (i, t) in heads.iter().enumerate() {
        let _ = write!(head, "  {:>w$}", t, w = widths[i]);
    }
    let _ = write!(head, "  {:>diff_w$}", diff_head);
    let _ = writeln!(out, "{head}");
    let mut group = None;
    for r in &table.rows {
        if group.is_some() && group != Some(r.group) {
            out.push('\n');
        }
        group = Some(r.group);
        let mut line = format!("{:<label_w$}", r.label);
        for (i, f) in r.figures.iter().enumerate() {
            let _ = write!(line, "  {:>w$}", f.said(r.unit), w = widths[i]);
        }
        let _ = write!(line, "  {:>diff_w$}", r.difference_said());
        let _ = writeln!(out, "{line}");
    }
    out
}

/// `buildos price-item <file> "<item>" '$180' --status <...> --source "<...>"`: one price on
/// the line named for an item, on every one of it set in the job (call 157).
pub(super) fn price_item(args: &[String]) -> Result<(), String> {
    use buildos_world::editing as ed;
    let [_, path, item, price, rest @ ..] = args else {
        return Err(format!("price-item takes a file, an item's name, a price and then --status and --source: {WORD} price-item <file> \"B18\" '$180' --status Assumed --source \"supplier quote\""));
    };
    let (mut status, mut source) = (None, None);
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--status" if status.is_none() => status = Some(it.next().cloned().ok_or("--status needs a value")?),
            "--source" if source.is_none() => source = Some(it.next().cloned().ok_or("--source needs a value")?),
            "--status" | "--source" => return Err(format!("{a} given twice")),
            other => return Err(format!("price-item does not take {other:?}: it takes --status and --source")),
        }
    }
    let status = said::status(status.as_deref(), &said::ANY)?;
    let source = source.ok_or("--source is required: say where the price came from")?;
    let (mut job, _) = read(path)?;
    let done = ed::price_item(&mut job, item, price, status, &source)?;
    if done.priced.is_empty() && done.without.is_empty() && !done.kept {
        say!("none of {} is set in the job yet, so nothing was priced: a price goes on each one set, and one set later takes none", done.item);
        return Ok(());
    }
    std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
    if done.priced.is_empty() && done.without.is_empty() {
        say!("{} is priced at {price} ({status:?}); none is placed yet, and each one placed takes it", done.item);
        return Ok(());
    }
    say!("priced {} {} at {price} ({status:?}): {}", done.priced.len(), done.item, done.priced.join(", "));
    if !done.bought.is_empty() {
        say!("  {}", ed::bought_said(&done.bought));
    }
    if !done.without.is_empty() {
        say!("  {} of {} {} no line of that name and took nothing: {}", done.without.len(), done.item, if done.without.len() == 1 { "has" } else { "have" }, done.without.join(", "));
    }
    if done.kept {
        say!("  each one of {} placed after takes it", done.item);
    } else {
        say!("  one of {} set later takes no price: run this again then", done.item);
    }
    Ok(())
}

/// The price list as the model gives its rows (call 207): a row for each material of the job (the starter's too, call 384) and each item
/// that a line is made of or that has a price; what a line waits on first, what no line is made of last; each with its lines, its things and the dollars riding. Nothing here is counted or summed.
pub(super) fn price_list_said(job: &mut buildos_world::Job) -> String {
    use buildos_world::pricelist::{price_list, PriceCell};
    let list = price_list(job);
    let mut out = String::from("flags:  ~ Assumed    ? Unknown    (no mark) Known\n");
    if list.rows.is_empty() {
        out.push_str("The price list is empty: no line of this job is made of a material or an item, and none has a price.\n");
    }
    let price_said = |c: &PriceCell, unit: &str| -> String {
        let at = match c.value {
            Some(x) => format!("${}/{unit}", view::rate(x)),
            None => "no price".to_string(),
        };
        format!("{} {at} ({}){}", c.status.flag(), c.source, if c.at_nothing { "  ! $0.00 entered: nothing is charged for it" } else { "" })
    };
    for r in &list.rows {
        let _ = writeln!(out, "\n{}  [{}]  ({})  bought by the {}", r.name, r.what, r.path, r.unit);
        let lines = if r.lines == 0 {
            "no line of the job is made of it".to_string()
        } else {
            format!("{} on {}{}", view::so_many(r.lines, "line"), view::so_many(r.things, "thing"), if r.waiting > 0 { format!("; {} Unknown", r.waiting) } else { String::new() })
        };
        let riding = |c: &PriceCell| match c.riding {
            Some(x) => format!("   {}{} cost impact{}", c.riding_status.flag().replace(' ', ""), view::money(x), if c.lines_at_it < r.lines { format!(" (on {} of {} lines)", c.lines_at_it, r.lines) } else { String::new() }),
            None => String::new(),
        };
        let _ = writeln!(out, "    estimator   {}{}", price_said(&r.price, &r.unit), riding(&r.price));
        for (who, c) in list.suppliers.iter().zip(&r.suppliers) {
            match c {
                Some(c) => {
                    let held = c.held.as_ref().map(|h| format!("; {h}")).unwrap_or_default();
                    let _ = writeln!(out, "    {who:<11} {}{held}{}", price_said(c, &r.unit), riding(c));
                }
                None => {
                    let _ = writeln!(out, "    {who:<11} has not quoted it");
                }
            }
        }
        let _ = writeln!(out, "    lines       {lines}{}", if r.lines_off > 0 { format!("; {} switched off", r.lines_off) } else { String::new() });
    }
    for (name, n) in &list.not_found {
        let _ = writeln!(out, "\n? {} made of {}, which the job has no material or item called: priced by none of the rows above", view::so_many(*n, "line"), if name.is_empty() { "something it does not say".to_string() } else { format!("{name:?}") });
    }
    out
}

pub(super) fn compared_said(job: &mut buildos_world::Job) -> String {
    use buildos_world::tables;
    let money = view::money;
    let signed = |x: f64| format!("{}${}", if x < 0.0 { "-" } else { "+" }, view::figure(x.abs(), 2));
    let est = view::estimate(job);
    let all = tables::compare(job);
    let mut out = String::from("flags:  ~ Assumed    ? Unknown    (no mark) Known\n");
    if all.is_empty() {
        out.push_str(&format!("No prior estimate has been imported into this job: {WORD} import prior <file> <estimate.csv> --status Assumed --source \"...\"\n"));
    }
    for c in all {
        let _ = writeln!(out, "\n{}{} [{}], set against this job  ({})", match c.status { Status::Known => "", Status::Assumed => "~ ", Status::Unknown => "? " }, c.name, c.path, c.source);
        let _ = writeln!(out, "  LINE BY LINE (each prior line beside every line of this job called the same)");
        for l in &c.lines {
            let p = &l.prior;
            let prior_qty = p.quantity.map(|q| format!("{} {}", view::figure(q, 2), p.unit).trim().to_string()).unwrap_or_else(|| "no quantity".into());
            // A rate to the places it is held to: $12.345 is not said as $12.35.
            let rate = |x: f64| {
                let places = (2..=4).find(|p| ((x * 10f64.powi(*p)).round() / 10f64.powi(*p) - x).abs() < 1e-9).unwrap_or(4);
                format!("${}", view::figure(x, places as usize))
            };
            let prior_rate = p.unit_cost.map(|x| format!(" at {}", rate(x))).unwrap_or_default();
            let prior_amount = l.prior_amount.map(|a| format!("{}{}", money(a), if l.worked { " (its quantity times its unit cost)" } else { "" })).unwrap_or_else(|| if p.in_price == Some(false) { "not in its price" } else { "no amount" }.into());
            let _ = writeln!(out, "  {}{}", p.description, match (l.of, l.not_added) {
                (0 | 1, _) => String::new(),
                (n, 0) => format!("  ({n} lines of the prior estimate go by this name; they are added together)"),
                (n, 1) => format!("  ({n} lines of the prior estimate go by this name; 1 was not in its price and is not added)"),
                (n, not) => format!("  ({n} lines of the prior estimate go by this name; {not} were not in its price and are not added)"),
            });
            let in_division = Some(tables::prior_division_said(p)).filter(|d| !d.is_empty()).map(|d| format!("; {d}")).unwrap_or_default();
            let _ = writeln!(out, "      prior:     {prior_qty}{prior_rate}: {prior_amount}{in_division}");
            match &l.job {
                None => {
                    let _ = writeln!(out, "      this job:  has no line called that");
                }
                Some(j) => {
                    let flag = match j.status { Status::Known => "", Status::Assumed => "~", Status::Unknown => "?" };
                    let qty = match j.quantity {
                        Some(q) => format!("{flag}{} {}", view::figure(q, 2), j.unit),
                        None if j.unit.is_empty() => "its lines are in more than one unit and do not add".to_string(),
                        None => "no quantity".to_string(),
                    };
                    let amount = j.amount.map(|a| format!("{flag}{}", money(a))).unwrap_or_else(|| format!("Unknown: {}", j.why));
                    let _ = writeln!(out, "      this job:  {qty}: {amount}  ({} on {})", count(j.on.len(), "line", "lines"), j.on.join(", "));
                    // A difference is as sure as the less sure of the two it is between.
                    let flag = match j.status.max(c.status) { Status::Known => "", Status::Assumed => "~", Status::Unknown => "?" };
                    let mut differs = Vec::new();
                    if let (Some(pq), Some(jq)) = (p.quantity, j.quantity) {
                        // One unit written two ways is one unit: SQFT is SF, LIN FT is LF.
                        let one = |a: &str, b: &str| units::same_unit_word(a, b) || (units::counted_by(a) && units::counted_by(b));
                        if one(&p.unit, &j.unit) {
                            differs.push(format!("quantity {flag}{}{} {}", if jq - pq < 0.0 { "-" } else { "+" }, view::figure((jq - pq).abs(), 2), j.unit));
                        } else {
                            differs.push(format!("the prior line is in {} and this job's in {}: the quantities are not compared", if p.unit.is_empty() { "no unit" } else { &p.unit }, j.unit));
                        }
                    }
                    if let (Some(pa), Some(ja)) = (l.prior_amount, j.amount) {
                        differs.push(format!("amount {flag}{}", signed(ja - pa)));
                    }
                    if !differs.is_empty() {
                        let _ = writeln!(out, "      this job less the prior: {}", differs.join("; "));
                    }
                }
            }
        }
        let _ = writeln!(out, "  IN THIS JOB AND NOT IN THE PRIOR ESTIMATE: {}", c.only_in_job.len());
        for (description, on, amount, status) in &c.only_in_job {
            let flag = match status { Status::Known => "", Status::Assumed => "~", Status::Unknown => "?" };
            let _ = writeln!(out, "    {description}: {}  ({})", amount.map(|a| format!("{flag}{}", money(a))).unwrap_or_else(|| "Unknown".into()), on.join(", "));
        }
        let unmatched: Vec<&tables::ComparedLine> = c.lines.iter().filter(|l| l.job.is_none()).collect();
        let _ = writeln!(out, "  IN THE PRIOR ESTIMATE AND NOT IN THIS JOB: {}", unmatched.len());
        for l in unmatched {
            let _ = writeln!(out, "    {}: {}", l.prior.description, l.prior_amount.map(money).unwrap_or_else(|| if l.prior.in_price == Some(false) { "not in its price" } else { "no amount" }.into()));
        }
        let _ = writeln!(out, "  the prior estimate's lines add to {}{}", money(c.prior_total), if c.prior_left_out > 0 { format!(", leaving out {} with no amount", count(c.prior_left_out, "line", "lines")) } else { String::new() });
        if let Some(said) = &c.prior_not_in_price {
            let _ = writeln!(out, "  {said}");
        }
        // Its own sheet's markups are no cost line this job lacks (call 543 point 9).
        if !c.markups.is_empty() {
            let _ = writeln!(out, "  MARKUPS OF THE PRIOR ESTIMATE, in no sum of its lines: {}, {}", c.markups.len(), money(tables::markups_come_to(&c.markups)));
            for m in &c.markups {
                let _ = writeln!(out, "    {}: {}", m.description, tables::markup_comes_to(m).map(money).unwrap_or_else(|| "no amount".into()));
            }
        }
        let job_cost = match est.job_cost.value {
            Some(x) => format!("{}{}", match est.job_cost.status { Status::Known => "", Status::Assumed => "~", Status::Unknown => "?" }, money(x)),
            None => "Unknown".to_string(),
        };
        let _ = writeln!(out, "  this job's cost is {job_cost}; nothing of the prior estimate is in it");
    }
    out
}

/// `buildos kind <file> [<file> ...]`: what each file is, one line to a file, by the one rule (call 242 point 1). Nothing is
/// brought in and nothing is changed.
pub(super) fn kind_verb(args: &[String]) -> Result<(), String> {
    if args.len() < 2 {
        return Err(format!("kind takes the files to be looked at: {WORD} kind <file> [<file> ...]"));
    }
    for f in &args[1..] {
        if f.starts_with("--") {
            return Err(format!("kind does not take {f}: {WORD} kind <file> [<file> ...]"));
        }
    }
    let mut out = String::new();
    for f in &args[1..] {
        let _ = writeln!(out, "{}", buildos_files::kind::line(f));
    }
    let _ = std::io::stdout().write_all(out.as_bytes());
    Ok(())
}
