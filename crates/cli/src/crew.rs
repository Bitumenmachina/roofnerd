//! `buildos crew`: what an hour of each trade costs (call 464 part B).

use super::*;
use buildos_world::name::WORD;

/// `buildos crew`: each trade with its labor lines, their hours, its rate and what they come to; or one trade's rate set
/// (call 464 part B).
pub(super) fn crew(args: &[String]) -> Result<(), String> {
    use buildos_world::crews;
    let takes = || format!("crew takes the trade, its rate, how sure and where from: {WORD} crew <file> \"Wood and Plastics\" '$55/hr' --status Assumed --source \"<where from>\"");
    let counted = |n: usize| if n == 0 { "no labor line".to_string() } else { count(n, "labor line", "labor lines") };
    // What else is so of a trade's lines, parted by commas.
    let also = |t: &crews::Trade| -> Vec<String> {
        [(t.own, "at its own rate", "at their own rates"), (t.no_hours, "with no hours yet", "with no hours yet"), (t.in_no_total, "in no total", "in no total")].iter().filter(|(n, ..)| *n > 0).map(|(n, one, many)| format!("{n} {}", if *n == 1 { one } else { many })).collect()
    };
    match args {
        [_, path] => {
            let (mut job, _) = super::read(path)?;
            job.derive();
            let (trades, none) = crews::trades(&mut job);
            let mut out = String::new();
            let _ = writeln!(out, "{:<40}{:>7}{:>15}{:>14}{:>15}", "Trade", "lines", "hours", "rate", "amount");
            for t in trades.iter().filter(|t| t.lines + t.in_no_total > 0 || t.rate.is_some()) {
                let rate = t.rate.as_ref().map(|v| format!("{}{}", v.status.flag().trim_end(), crews::said(v))).unwrap_or_else(|| "no rate".into());
                let hours = if t.lines > t.no_hours { format!("{} hr", view::figure(t.hours, 4)) } else { String::new() };
                let amount = t.total.value.map(|x| format!("{}{}", t.total.status.flag().trim_end(), view::money(x))).unwrap_or_default();
                let also = also(t);
                let _ = writeln!(out, "{:<40}{:>7}{hours:>15}{rate:>14}{amount:>15}{}", t.name, t.lines, if also.is_empty() { String::new() } else { format!("   {}", also.join(", ")) });
                // An amount that leaves lines out says how many.
                if t.total.value.is_some() && !t.total.left_out.is_empty() {
                    let _ = writeln!(out, "      ? {} left out of that amount: no figure yet", counted(t.total.left_out.len()));
                }
            }
            let quiet: Vec<&str> = trades.iter().filter(|t| t.lines + t.in_no_total == 0 && t.rate.is_none()).map(|t| t.name.as_str()).collect();
            if !quiet.is_empty() {
                let _ = writeln!(out, "no labor and no rate: {}", quiet.join(", "));
            }
            if none > 0 {
                let _ = writeln!(out, "? {} with no division and no trade: no crew's rate prices {}", counted(none), if none == 1 { "it" } else { "them" });
            }
            let _ = std::io::stdout().write_all(out.as_bytes());
            Ok(())
        }
        [_, path, trade, rate, rest @ ..] => {
            let (mut status, mut source) = (None, None);
            let mut at = rest;
            while let [flag, value, more @ ..] = at {
                match flag.as_str() {
                    "--status" => status = Some(match value.to_lowercase().as_str() { "known" => Status::Known, "assumed" => Status::Assumed, "unknown" => Status::Unknown, _ => return Err(format!("--status {value:?}: it is Known, Assumed or Unknown")) }),
                    "--source" => source = Some(value.as_str()),
                    _ => return Err(takes()),
                }
                at = more;
            }
            if !at.is_empty() {
                return Err(takes());
            }
            let unknown = rate.eq_ignore_ascii_case("unknown");
            let status = match (unknown, status) {
                (true, None | Some(Status::Unknown)) => Status::Unknown,
                (true, Some(_)) => return Err("a rate that is unknown is marked Unknown".into()),
                (false, None) => return Err("say how sure the rate is: --status Known or Assumed".into()),
                (false, Some(Status::Unknown)) => return Err(format!("a rate marked Unknown has no figure: {WORD} crew <file> <trade> unknown")),
                (false, Some(s)) => s,
            };
            let source = source.ok_or("say where the rate came from: --source")?;
            let (mut job, _) = super::read(path)?;
            let name = job.set_crew_rate(trade, (!unknown).then_some(rate.as_str()), status, source)?;
            job.derive();
            let its = crews::trades(&mut job).0.into_iter().find(|t| t.name == name).ok_or("the trade is not in the table")?;
            std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
            let also = also(&its);
            let tail = if also.is_empty() { String::new() } else { format!("; {}", also.join(", ")) };
            let held = its.rate.as_ref().map(|v| format!("{}{} ({}, {})", v.status.flag().trim_end(), crews::said(v), format!("{:?}", v.status), v.source)).unwrap_or_default();
            if unknown {
                say!("{name} crew: no rate ({source}); {} without a price{tail}", counted(its.by_crew()));
            } else {
                say!("{name} crew: {held}; prices {}{tail}", counted(its.by_crew()));
            }
            Ok(())
        }
        _ => Err(takes()),
    }
}
