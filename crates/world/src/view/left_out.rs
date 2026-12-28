//! What the price leaves out, said at its head, and what a hole cut in a wall takes out of it unsaid (call 533, contract 533A).

use super::*;
use bevy_ecs::entity::Entity;

impl Estimate {
    /// The lines in the work that come to a figure and have no cost type, so that they are in no price.
    pub fn no_type_lines(&self) -> impl Iterator<Item = &SheetLine> {
        self.lines.iter().filter(|l| l.counts() && l.class.is_none() && l.amount.value.is_some_and(|x| x != 0.0))
    }

    /// What those come to together. None where there is none.
    pub fn no_type_left_out(&self) -> Option<MoneyTotal> {
        let parts: Vec<Part> = self.no_type_lines().map(|l| (format!("{}: {:?}", l.path, l.description), &l.amount)).collect();
        (!parts.is_empty()).then(|| total_of(&parts))
    }

    /// The same in the one sentence every view says it with: "leaves out 1 priced line with no cost type, ~$1,500.00".
    pub fn no_type_left_out_said(&self) -> Option<String> {
        let t = self.no_type_left_out()?;
        Some(format!("leaves out {} with no cost type, {}", so_many(t.members, "priced line"), marked(t.value?, t.status)))
    }

    /// The line of a thing, where it is in no price for want of a cost type. `line` as it was typed; None is the thing's one line.
    pub fn wants_a_cost_type(&self, path: &str, line: Option<&str>) -> Option<&SheetLine> {
        self.lines.iter().find(|l| l.path == path && line.is_none_or(|d| crate::check::same_name(&l.description, d))).filter(|l| l.class.is_none() && !l.off)
    }
}

impl Pricing {
    /// The doors and the windows drawn with nothing priced on them. The wall is cut out of the price for each, so they are said with what
    /// it leaves out: "leaves out 2 doors and 1 window drawn, no price". None where there is none.
    pub fn openings_left_out_said(&self) -> Option<String> {
        let each: Vec<String> = self.not_priced.iter().filter(|(k, _)| matches!(k, Kind::Door | Kind::Window)).map(|(k, n)| k.so_many(*n)).collect();
        (!each.is_empty()).then(|| format!("leaves out {} drawn, no price", listed(&each)))
    }

    /// Each allowance in the price at a rate of $0.00 as entered, marked as a line at a price of $0.00 is.
    pub fn allowances_at_nothing_said(&self) -> Vec<String> {
        let at_nothing = |e: &&PricedElement| e.allowance_in_the_price() && e.rate.as_ref().is_some_and(|r| r.value == Some(0.0));
        self.elements.iter().filter(at_nothing).map(|e| format!("{}'s allowance is $0.00 as entered: nothing is charged for it", e.name)).collect()
    }
}

/// How the source of an opening's type begins where it was made another type and kept its price: `in place of "Window 4 ft x 5 ft": tape`.
const IN_PLACE_OF: &str = "in place of \"";
/// And the source of a price of its own that was entered for the type it had, Assumed since: the second where it was Known.
const PRICE_OF: &str = "the price of \"";
const KNOWN_PRICE_OF: &str = "Known as the price of \"";

/// A source marked as one of those three: the type named, and the source without the mark.
fn marked_with<'a>(mark: &str, source: &'a str) -> Option<(&'a str, &'a str)> {
    source.strip_prefix(mark)?.split_once("\": ")
}

/// Whether the type an opening has is what prices it: the type is priced as the assembly that is on it.
fn priced_by_its_type(job: &mut Job, e: Entity) -> bool {
    let of = job.world.get::<crate::Opening>(e).and_then(|o| o.type_name.value.clone());
    let rule = of.and_then(|t| job.find(&t)).and_then(|t| job.world.get::<crate::OpeningType>(t)?.priced_as.clone());
    let on_it = job.world.get::<Condition>(e).and_then(|c| c.0.value.clone());
    rule.zip(on_it).is_some_and(|(rule, on_it)| crate::check::same_name(&rule, &on_it))
}

/// An opening that was the type `was` (its name; `was_source` is where that came from) was made another, and no price was given with it: what it is priced at is marked as the price of
/// what it was, in the sources, and a price of its own that was Known is Assumed (contract 538I point 1). `priced` names the lines that
/// were given a price with the change. Put back to the type it had, the marks come off. No figure moves.
pub fn mark_price_kept(job: &mut Job, path: &str, was: &str, was_source: &str, priced: &[String]) {
    let Some(e) = job.find(path) else { return };
    let Some(mut opening) = job.world.get::<crate::Opening>(e).cloned() else { return };
    let Some(now) = opening.type_name.value.clone().and_then(|t| job.find(&t)).and_then(|t| job.world.get::<Node>(t)).map(|n| n.name.clone()) else { return };
    let by_its_type = priced_by_its_type(job, e);
    // The type it was priced as first, through every change since; a copy's mark is read and written again.
    let first = marked_with(IN_PLACE_OF, was_source).map_or(was, |(first, _)| first);
    let source = marked_with(IN_PLACE_OF, &opening.type_name.source).map_or(opening.type_name.source.as_str(), |(_, s)| s).to_string();
    opening.type_name.source = if by_its_type || first == now { source } else { format!("{IN_PLACE_OF}{first}\": {source}") };
    if was == now {
        job.world.entity_mut(e).insert(opening);
        return;
    }
    // What the type's own assembly prices a line at is the type's price.
    let of_the_type: Vec<(String, Option<f64>)> = if by_its_type {
        let on_it = job.world.get::<Condition>(e).and_then(|c| c.0.value.clone()).unwrap_or_default();
        let mut q = job.world.query::<(&Node, &Recipe)>();
        q.iter(&job.world).find(|(n, _)| n.name == on_it).map(|(_, r)| r.cost.lines.iter().map(|l| (l.description.clone(), l.unit_cost.value)).collect()).unwrap_or_default()
    } else {
        Vec::new()
    };
    if let Some(mut cost) = job.world.get::<Cost>(e).cloned() {
        for l in cost.lines.iter_mut().filter(|l| l.unit_cost.value.is_some() && l.unit_cost.unit == "$/EA" && !priced.contains(&l.description)) {
            let v = &mut l.unit_cost;
            let marked = marked_with(KNOWN_PRICE_OF, &v.source).map(|m| (m, true)).or_else(|| marked_with(PRICE_OF, &v.source).map(|m| (m, false)));
            match marked.map(|((of, source), known)| (of == now, source.to_string(), known)) {
                Some((true, source, known)) => (v.source, v.status) = (source, if known { Status::Known } else { v.status }),
                Some(_) => {}
                None if of_the_type.iter().any(|(d, x)| *d == l.description && *x == v.value) => {}
                None => {
                    v.source = format!("{}{was}\": {}", if v.status == Status::Known { KNOWN_PRICE_OF } else { PRICE_OF }, v.source);
                    v.status = Status::Assumed;
                }
            }
        }
        job.world.entity_mut(e).insert(cost);
    }
    job.world.entity_mut(e).insert(opening);
    job.derive();
}

/// The doors, windows and openings that were made another type and are in the price at what they were, by name (contract 538I point 1): the
/// dearest thing priced by the each on it is at the price of the type it had. One given a price of its own since is not here, and neither
/// is one whose type has a price.
pub fn at_the_old_price(job: &mut Job, est: &Estimate) -> Vec<String> {
    let mut out = Vec::new();
    for e in job.order.clone() {
        let Some(opening) = job.world.get::<crate::Opening>(e).cloned() else { continue };
        let Some(Node { path, name, .. }) = job.world.get::<Node>(e).cloned() else { continue };
        let each = est.lines.iter().filter(|l| l.path == path && l.in_the_price() && l.priced.unit == "EA" && l.amount.value.is_some_and(|x| x > 0.0));
        let Some(dearest) = each.max_by(|a, b| a.amount.value.unwrap_or(0.0).total_cmp(&b.amount.value.unwrap_or(0.0))) else { continue };
        let own = dearest.unit_cost.as_ref().filter(|_| dearest.material.is_none()).map(|v| v.source.clone());
        let old = match own {
            Some(source) => source.starts_with(PRICE_OF) || source.starts_with(KNOWN_PRICE_OF),
            None if priced_by_its_type(job, e) => false,
            None => {
                // A job saved before the mark was: its assembly is by the rule of a type it no longer is.
                let now = opening.type_name.value.as_deref().and_then(|t| job.find(t)).and_then(|t| job.world.get::<Node>(t)).map(|n| n.name.clone());
                let rule = job.world.get::<Condition>(e).and_then(|c| c.0.source.strip_prefix("the type ")?.split_once(": priced as ").map(|(of, _)| of.to_string()));
                opening.type_name.source.starts_with(IN_PLACE_OF) || rule.zip(now).is_some_and(|(of, now)| of != now)
            }
        };
        if old {
            out.push(name);
        }
    }
    out
}

/// It in the one sentence every page and reply has: "1 thing is at the price of what it replaced: front window". Three are named, and the
/// rest counted. None where there is none.
pub fn at_the_old_price_said(names: &[String]) -> Option<String> {
    const NAMED: usize = 3;
    let more = names.len().saturating_sub(NAMED);
    let (are, they) = if names.len() == 1 { ("is", "it") } else { ("are", "they") };
    let named = format!("{}{}", names[..names.len() - more].join(", "), if more > 0 { format!(", and {more} more") } else { String::new() });
    (!names.is_empty()).then(|| format!("{} {are} at the price of what {they} replaced: {named}", so_many(names.len(), "thing")))
}

/// The job before a door or a window is added or changed: what it came to, and how large each of them was.
pub struct BeforeCut {
    est: Estimate,
    sizes: BTreeMap<String, f64>,
}

/// Each door and window of the job, with the hole it is, in SF. One whose size is not known is not here.
fn holes(job: &Job) -> BTreeMap<String, f64> {
    let w = &job.world;
    let hole = |e: Entity| {
        w.get::<Kind>(e).filter(|k| matches!(k, Kind::Door | Kind::Window))?;
        let of = w.get::<crate::Opening>(e)?.type_name.value.clone()?;
        let its = job.order.iter().find(|&&t| w.get::<Node>(t).is_some_and(|n| n.path == of)).and_then(|&t| w.get::<crate::OpeningType>(t))?;
        Some((w.get::<Node>(e)?.path.clone(), its.width.feet()? * its.height.feet()?))
    };
    job.order.iter().filter_map(|&e| hole(e)).collect()
}

impl BeforeCut {
    pub fn of(job: &mut Job) -> BeforeCut {
        BeforeCut { est: estimate(job), sizes: holes(job) }
    }

    /// Where a door or a window was added or made larger, and the job cost fell by the wall it cut out: how much of the wall went, and
    /// that the thing has no price, or is at its old one. "$210.00 of wall is cut out of the job cost, and door 1 has no price". None where
    /// what was drawn is priced, or nothing fell.
    pub fn cut_out_said(&self, job: &mut Job) -> Option<String> {
        let now = holes(job);
        let grown: Vec<&String> = now.iter().filter(|(path, size)| self.sizes.get(*path).is_none_or(|was| **size > was + 1e-9)).map(|(path, _)| path).collect();
        if grown.is_empty() {
            return None;
        }
        let after = estimate(job);
        if after.job_cost.value.unwrap_or(0.0) >= self.est.job_cost.value.unwrap_or(0.0) {
            return None;
        }
        // What the walls, and the rooms priced by their walls, are in the job cost at: by their lines and by their allowances.
        let mut on_walls = |est: &Estimate| -> (f64, Status) {
            let of_lines = est.lines.iter().filter(|l| matches!(l.kind, Kind::Wall | Kind::Room) && l.in_the_price()).map(|l| &l.amount);
            let of_allowances = est.allowance_on.iter().filter(|(path, _, _)| matches!(job.kind(path), Some(Kind::Wall | Kind::Room))).map(|(_, _, d)| d);
            let all: Vec<&Derived> = of_lines.chain(of_allowances).filter(|d| d.value.is_some()).collect();
            (all.iter().filter_map(|d| d.value).sum(), all.iter().map(|d| d.status).max().unwrap_or(Status::Known))
        };
        let ((was, sure_was), (is, sure_is)) = (on_walls(&self.est), on_walls(&after));
        let cut = crate::lines::cents(was - is);
        if cut <= 0.0 {
            return None;
        }
        let mut name = |path: &str| after.lines.iter().find(|l| l.path == path).map(|l| l.element.clone()).or_else(|| job.find(path).and_then(|e| job.world.get::<Node>(e)).map(|n| n.name.clone())).unwrap_or_else(|| path.to_string());
        let (mut none, mut old): (Vec<String>, Vec<String>) = Default::default();
        for path in grown {
            let its = |est: &Estimate| -> Vec<(String, Option<f64>, bool)> { est.lines.iter().filter(|l| l.path == *path && l.in_the_price()).map(|l| (l.description.clone(), l.amount.value, l.priced.unit == "EA")).collect() };
            let (before, now) = (its(&self.est), its(&after));
            if now.is_empty() && !after.allowance_on.iter().any(|a| a.0 == *path) {
                none.push(name(path));
            } else if self.sizes.contains_key(path) && now.iter().any(|l| l.2 && before.contains(l)) {
                old.push(name(path));
            }
        }
        let of = |names: &[String], one: &str, many: &str| match names {
            [] => None,
            [only] => Some(format!("{only} {one}")),
            some if some.len() <= 3 => Some(format!("{} {many}", listed(some))),
            some => Some(format!("{} doors and windows {many}", some.len())),
        };
        let said: Vec<String> = [of(&none, "has no price", "have no price"), of(&old, "is at its old price", "are at their old price")].into_iter().flatten().collect();
        (!said.is_empty()).then(|| format!("{} of wall is cut out of the job cost, and {}", marked(cut, sure_was.max(sure_is)), said.join("; ")))
    }
}
