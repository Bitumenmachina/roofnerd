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
