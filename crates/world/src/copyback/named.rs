//! What a copy changed since it was sent, by name, and the priced work a change took off a thing with nothing of its kind in its place
//! (contract 542H points 6 and 2).

use super::*;
use crate::owner::names_apart;
use crate::view::{Estimate, SheetLine};

/// What a copy has added, taken out or changed since it was sent, by name, each with how many things it is: the things that are bought, or
/// where none of them changed, what they go by. What was taken out left its number behind and not its name: "1 window taken out".
pub fn what_changed_since(job: &mut Job) -> Result<Vec<(String, usize)>, String> {
    let Some(from) = copied_from(job)? else { return Ok(Vec::new()) };
    let now = things_of(job)?;
    // The job itself has one mark more, which says what the copy was sent with.
    let as_sent = |t: &Thing| from.as_it_was.get(&t.path).is_some_and(|was| {
        let is = marks_of(&Value::Object(t.body.clone()));
        *was == is || t.kind == Kind::Job && was.starts_with(&is) && was.len() == is.len() + 20
    });
    let changed: Vec<&Thing> = now.list.iter().filter(|t| !as_sent(t)).collect();
    let mut gone: Vec<(String, usize)> = Vec::new();
    for path in from.as_it_was.keys().filter(|p| !p.starts_with(SHAPE) && !p.starts_with(RULE) && now.get(p).is_none()) {
        let word = path.rsplit_once('-').map_or(path.as_str(), |(word, _)| word).to_string();
        match gone.iter_mut().find(|g| g.0 == word) {
            Some(g) => g.1 += 1,
            None => gone.push((word, 1)),
        }
    }
    if changed.is_empty() && gone.is_empty() {
        return Ok(Vec::new());
    }
    let names = names_apart(job);
    let named = |t: &&Thing| (if t.kind == Kind::Job { "the job".to_string() } else { names.get(&t.path).unwrap_or(&t.name).clone() }, 1);
    let mut out: Vec<(String, usize)> = changed.iter().filter(|t| said::is_bought(t.kind)).map(named).collect();
    out.extend(gone.into_iter().map(|(word, n)| {
        let said = crate::editing::kind_said(&word.replace('_', " ")).map_or_else(|| view::so_many(n, "thing"), |k| k.so_many(n));
        (format!("{said} taken out"), n)
    }));
    Ok(if out.is_empty() { changed.iter().map(named).collect() } else { out })
}

/// How much less, or more, the price is with so much of the job cost gone: the overhead and the profit worked again on what is left, to the
/// cent, as the estimate works them.
fn price_less(est: &Estimate, less: f64) -> Option<f64> {
    let cents = crate::lines::cents;
    let (cost, m) = (est.job_cost.value?, est.markup.as_ref()?);
    let (overhead, profit) = (m.overhead.value?, m.profit.value?);
    let price = |cost: f64| {
        let with_overhead = cost + cents(cost * overhead / 100.0);
        with_overhead + cents(with_overhead * profit / 100.0)
    };
    Some(cents(price(cost) - price(cost - less)))
}

fn small(name: &str) -> String {
    let mut c = name.chars();
    match (c.next(), c.next()) {
        // A name that begins with letters of a kind ("LVL beam") is left.
        (Some(a), Some(b)) if b.is_lowercase() => format!("{}{}", a.to_lowercase(), &name[a.len_utf8()..]),
        _ => name.to_string(),
    }
}

/// The priced work that is on no thing it was on, where nothing of its kind (its division) came on in its place: "Kitchen: cabinets,
/// countertops and kitchen appliances are no longer in the price: $34,013.34 less". The dollars are of all that came off that thing and
/// all that came on it. A thing that is itself gone is said as that, and is not here.
pub fn work_gone(before: &Estimate, after: &Estimate, job: &mut Job) -> Vec<String> {
    let bought = |l: &&SheetLine| matches!(l.class, Some(Class::Material | Class::Subcontract));
    let mut on: Vec<(&str, Vec<&SheetLine>)> = Vec::new();
    for l in before.lines.iter().filter(|l| l.in_the_price() && l.amount.value.is_some_and(|x| x > 0.0)) {
        match on.iter_mut().find(|o| o.0 == l.path) {
            Some(o) => o.1.push(l),
            None => on.push((&l.path, vec![l])),
        }
    }
    let mut out = Vec::new();
    let mut names = None;
    for (path, was) in on {
        let now: Vec<&SheetLine> = after.lines.iter().filter(|l| l.path == path).collect();
        let had = |l: &SheetLine| before.lines.iter().any(|b| b.path == path && b.description == l.description);
        let came: Vec<&&SheetLine> = now.iter().filter(|l| !had(l)).collect();
        let off: Vec<&&SheetLine> = was.iter().filter(|l| !now.iter().any(|n| n.description == l.description)).collect();
        let in_its_place = |l: &SheetLine| came.iter().any(|c| bought(c) && (c.division == l.division || c.made_of.is_some() && c.made_of == l.made_of));
        let mut what: Vec<String> = off.iter().filter(|l| bought(l) && !in_its_place(l)).map(|l| small(&l.description)).collect();
        if what.is_empty() || job.find(path).is_none() {
            continue;
        }
        what.sort();
        what.dedup();
        let sum = |all: &[&&SheetLine]| all.iter().filter(|l| l.in_the_price()).filter_map(|l| l.amount.value).sum::<f64>();
        let less = crate::lines::cents(sum(&off) - sum(&came));
        let words: Vec<&str> = what.iter().map(String::as_str).collect();
        let name = names.get_or_insert_with(|| names_apart(job)).get(path).cloned().unwrap_or_else(|| was[0].element.clone());
        let dollars = price_less(before, less).map_or_else(|| (less, " of the job cost"), |x| (x, ""));
        let are = if words.len() == 1 && !words[0].ends_with('s') { "is" } else { "are" };
        out.push(format!("{}: {} {are} no longer in the price: {}{} {}", crate::owner::capital(&name), crate::owner::listed(&words), view::money(dollars.0.abs()), dollars.1, if dollars.0 < 0.0 { "more" } else { "less" }));
    }
    out
}
