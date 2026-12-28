//! What is joined and what is not (contract 538F): the connections a thing leaves behind when it is moved off its pipes, a fitting
//! made for another size than the run it is on, and the places where a run meets another with no fitting drawn, with their sizes.
//! Read off the job's network, as `takeoff` reads it.
//!
//! Ours.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::building::network::{self, Joint};
use crate::building::{Connector, Connectors, Domain, Segment, SegmentType, P3};
use crate::export::trade_words;
use crate::{Job, Kind, Node};

/// What a fitting's row says where the run it is on is another size now, and what is said of it beside its name.
pub(crate) const KEEPS: &str = "keeps the size it was made: check it";

/// Which connections meet something, and which fittings do not fit.
#[derive(Default)]
pub(crate) struct Joined {
    /// Of each fixture and piece of equipment, by path: each connection as it is said, and whether anything meets it.
    at: HashMap<String, Vec<(Option<String>, bool)>>,
    /// Each fitting that does not fit a run it is on: its path, its name and the runs.
    off: BTreeMap<String, (String, HashSet<String>)>,
}

/// A connection by what it carries, or by its own name: "cold", "waste", "supply".
fn called(c: &Connector) -> Option<String> {
    let by = c.domain.map(|d| match d {
        Domain::Cold => "cold",
        Domain::Hot => "hot",
        Domain::Waste => "waste",
        Domain::Vent => "vent",
        Domain::Storm => "storm drain",
        Domain::Gas => "gas",
    });
    by.map(str::to_string).or_else(|| Some(c.name.trim().to_lowercase()).filter(|n| !n.is_empty() && !n.contains(',')))
}

/// "its cold, hot and waste connections are open: 3 open ends".
fn said(which: &[&Option<String>], one: &str, many: &str) -> Option<String> {
    let names: Option<Vec<&str>> = which.iter().map(|n| n.as_deref()).collect();
    if which.is_empty() {
        return None;
    }
    let names = match names.as_deref() {
        Some([one]) => one.to_string(),
        Some([init @ .., last]) if init.len() < 5 => format!("{} and {last}", init.join(", ")),
        _ => which.len().to_string(),
    };
    Some(if which.len() == 1 { format!("its {} connection {one}: 1 open end", if names == "1" { "one" } else { &names }) } else { format!("its {names} connections {many}: {} open ends", which.len()) })
}

/// Whether a part of a request's Note is one the program writes of how its thing is joined.
pub(crate) fn is_of_the_joints(part: &str) -> bool {
    part == KEEPS || (part.starts_with("its ") && (part.contains(" connection is open: ") || part.contains(" connections are open: ")) && (part.ends_with(" open end") || part.ends_with(" open ends")))
}

impl Joined {
    pub(crate) fn of(job: &mut Job) -> Joined {
        let Ok(net) = network::network(job, None, None, network::TOLERANCE_FT) else { return Joined::default() };
        let mut met: HashSet<(&str, usize)> = HashSet::new();
        for node in net.nodes.iter().filter(|n| n.joints.len() > 1) {
            met.extend(node.joints.iter().filter_map(|j| match j {
                Joint::Connector { element, index, .. } => Some((element.as_str(), *index)),
                _ => None,
            }));
        }
        let mut q = job.world.query::<(&Node, &Kind, &Connectors)>();
        let at = q
            .iter(&job.world)
            .filter(|(_, k, _)| matches!(k, Kind::Fixture | Kind::Equipment))
            .map(|(n, _, c)| (n.path.clone(), c.0.iter().enumerate().map(|(i, c)| (called(c), met.contains(&(n.path.as_str(), i)))).collect()))
            .collect();
        Joined { at, off: crate::editing::fittings_that_do_not_fit(job, &net) }
    }

    /// A thing's connections that meet nothing, as its row says it; None where each meets something, or it has none.
    pub(crate) fn open(&self, path: &str) -> Option<String> {
        said(&self.at.get(path)?.iter().filter(|c| !c.1).map(|c| &c.0).collect::<Vec<_>>(), "is open", "are open")
    }

    /// Whether a fitting does not fit the run it is on.
    pub(crate) fn is_off(&self, path: &str) -> bool {
        self.off.contains_key(path)
    }

    /// What a thing's connections met before and do not now.
    pub(crate) fn left_behind(&self, now: &Joined, path: &str) -> Option<String> {
        let (was, now) = (self.at.get(path)?, now.at.get(path)?);
        said(&was.iter().zip(now).filter(|(a, b)| a.1 && !b.1).map(|(_, b)| &b.0).collect::<Vec<_>>(), "stayed behind", "stayed behind")
    }

    /// What a change to a thing did to what it is joined to, a line each: the connections it left behind, and the fittings that fitted
    /// before and do not now.
    pub(crate) fn since(&self, now: &Joined, path: &str) -> Vec<String> {
        let off: Vec<String> = now.off.iter().filter(|(fitting, (_, runs))| runs.contains(path) && !self.is_off(fitting)).map(|(_, (name, _))| name.clone()).collect();
        self.left_behind(now, path).into_iter().chain(crate::editing::fittings_keep_said(&off)).collect()
    }
}

/// Each place in `places` by its sizes, the run's that goes on and then what ends on it, and how many are so, the largest first:
/// `1 of 1" x 1/2"`; of ducts, `2 of 16" x 8" with 6" round`. A place where nothing is found is "size unknown".
pub(crate) fn sizes_at(job: &mut Job, places: &[P3]) -> String {
    let nodes = network::network(job, None, None, network::TOLERANCE_FT).map(|n| n.nodes).unwrap_or_default();
    let size = |job: &mut Job, run: &str| -> (f64, String) {
        let of = job.find(run).and_then(|e| job.world.get::<Segment>(e)?.type_name.value.clone());
        let t = of.and_then(|t| job.find(&t)).and_then(|t| job.world.get::<SegmentType>(t).cloned());
        let across = t.as_ref().and_then(|t| t.round_ft().or_else(|| t.rect_ft().map(|r| r.0))).unwrap_or(0.0);
        // A pipe's and a conduit's size is its diameter, and is said without "round".
        let said = t.map(|t| if t.category == Kind::Duct { t.said() } else { t.said().replace(" round", "") });
        (across, said.map_or_else(|| "size unknown".into(), |s| trade_words::inches(&s)))
    };
    let mut all: Vec<(Vec<(f64, String)>, usize)> = Vec::new();
    for at in places {
        let node = nodes.iter().find(|n| n.at == *at && n.joints.iter().any(|j| matches!(j, Joint::RunSide { .. })));
        let (mut on, mut ends) = (Vec::new(), Vec::new());
        for j in node.iter().flat_map(|n| &n.joints) {
            match j {
                Joint::RunSide { run } => on.push(size(job, run)),
                Joint::RunEnd { run, .. } => ends.push(size(job, run)),
                Joint::Connector { .. } => {}
            }
        }
        for sizes in [&mut on, &mut ends] {
            sizes.sort_by(|a, b| b.0.total_cmp(&a.0));
        }
        on.extend(ends);
        match all.iter_mut().find(|x| x.0 == on) {
            Some(x) => x.1 += 1,
            None => all.push((on, 1)),
        }
    }
    all.sort_by(|a, b| b.0.iter().map(|s| s.0).partial_cmp(a.0.iter().map(|s| s.0)).unwrap_or(std::cmp::Ordering::Equal));
    let one = |sizes: &[(f64, String)]| {
        let by = if sizes.iter().any(|s| s.1.contains(" x ")) { " with " } else { " x " };
        if sizes.is_empty() { "size unknown".to_string() } else { sizes.iter().map(|s| s.1.as_str()).collect::<Vec<_>>().join(by) }
    };
    all.iter().map(|(sizes, n)| format!("{n} of {}", one(sizes))).collect::<Vec<_>>().join(", ")
}
