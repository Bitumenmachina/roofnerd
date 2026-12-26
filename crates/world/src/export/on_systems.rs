//! The systems a line's thing is on (contract 499P): a run's own; for a plumbing fixture, those it is piped to, in the order cold,
//! hot, sanitary, vent. A tub on cold water alone sent the plumber a request for hot water with no tub on it. A plumbing fixture
//! joined to nothing reads Unknown, and is still on the list of the system it was put on, so that nothing is dropped.
//!
//! Ours. A connection's system by what it carries is `building::takeoffs`' reading.

use std::collections::HashMap;

use crate::building::{network, Connectors, Discipline, Domain, InSystem, SystemInfo, CLASSIFICATIONS};
use crate::components::Node;
use crate::export::system_said;
use crate::{Job, Kind};

const NOT_SAID: &str = "Unknown";

pub(crate) struct Systems {
    said: HashMap<String, String>,
    on: HashMap<String, Vec<String>>,
}

/// What a connection carries, where the job has no system for it.
fn carries(d: Domain) -> &'static str {
    match d {
        Domain::Cold => "cold water",
        Domain::Hot => "hot water",
        Domain::Waste => "sanitary",
        Domain::Vent => "vent",
        Domain::Storm => "storm drain",
        Domain::Gas => "gas",
    }
}

impl Systems {
    pub(crate) fn of(job: &mut Job) -> Systems {
        let mut q = job.world.query::<(&Node, &SystemInfo)>();
        let mut systems: Vec<(String, String, String)> = q.iter(&job.world).map(|(n, s)| (n.path.clone(), n.name.clone(), s.classification.clone())).collect();
        let rank = |class: &str| CLASSIFICATIONS.iter().position(|c| c.0 == class).unwrap_or(CLASSIFICATIONS.len());
        systems.sort_by(|a, b| (rank(&a.2), &a.1).cmp(&(rank(&b.2), &b.1)));
        let mut q = job.world.query::<(&Node, &Kind, Option<&InSystem>, Option<&Connectors>)>();
        let things: Vec<(String, Kind, bool, Option<Connectors>)> = q.iter(&job.world).filter(|(_, k, ..)| k.is_segment() || k.is_placed()).map(|(n, k, s, c)| (n.path.clone(), *k, s.is_some(), c.cloned())).collect();
        // Which run meets each connection.
        let mut meets: HashMap<(String, usize), Vec<String>> = HashMap::new();
        if things.iter().any(|t| t.3.is_some()) {
            for node in network::network(job, None, None, network::TOLERANCE_FT).map(|n| n.nodes).unwrap_or_default() {
                let runs: Vec<String> = node.joints.iter().filter(|j| !matches!(j, network::Joint::Connector { .. })).map(|j| j.element().to_string()).collect();
                for j in &node.joints {
                    if let network::Joint::Connector { element, index, .. } = j {
                        meets.insert((element.clone(), *index), runs.clone());
                    }
                }
            }
        }
        let mut out = Systems { said: HashMap::new(), on: HashMap::new() };
        for (path, kind, _, connectors) in things {
            let own = system_said(job, &path);
            let mut on: Vec<String> = Vec::new();
            let mut unmet: Vec<String> = Vec::new();
            let fixture = matches!(kind, Kind::Fixture | Kind::Equipment) && crate::page::discipline_of(job, &path) == Some(Discipline::Plumbing);
            if fixture {
                for (i, c) in connectors.iter().flat_map(|c| &c.0).enumerate() {
                    let mut its: Vec<String> = meets.get(&(path.clone(), i)).into_iter().flatten().map(|run| system_said(job, run)).filter(|s| !s.is_empty()).collect();
                    if let (true, Some(d)) = (its.is_empty(), c.domain) {
                        its = systems.iter().filter(|s| d.system_classification() == Some(s.2.as_str())).map(|s| s.1.clone()).collect();
                        // Of two that carry it nobody has said which: it is on the list of each, and says so.
                        if its.len() != 1 {
                            unmet.push(if its.is_empty() { format!("{}: not drawn", carries(d)) } else { its.join(" or ") });
                            out.on.entry(path.clone()).or_default().append(&mut its);
                        }
                    }
                    on.extend(its);
                }
            }
            let joined = !on.is_empty() || !unmet.is_empty();
            if !own.is_empty() {
                on.push(own.clone());
            }
            let mut listed: Vec<String> = systems.iter().filter(|s| on.contains(&s.1)).map(|s| s.1.clone()).collect();
            listed.dedup();
            let said = if fixture && !joined { NOT_SAID.to_string() } else { listed.iter().cloned().chain(unmet).collect::<Vec<_>>().join(", ") };
            out.said.insert(path.clone(), said);
            out.on.entry(path).or_default().extend(listed);
        }
        // Each once, in the job's own order, those of an unmet connection with them.
        for on in out.on.values_mut() {
            *on = systems.iter().map(|s| &s.1).filter(|s| on.contains(s)).cloned().collect();
            on.dedup();
        }
        out
    }

    /// As the System column says it; blank for a thing that goes on none, or a run nobody has put on one.
    pub(crate) fn said(&self, path: &str) -> String {
        self.said.get(path).cloned().unwrap_or_default()
    }

    /// Every system a thing is on, in the job's own order; none for a thing that goes on none.
    pub(crate) fn all_on(&self, path: &str) -> &[String] {
        self.on.get(path).map(Vec::as_slice).unwrap_or_default()
    }

    /// The system whose request a thing has its row to price on: the first of those it is on (contract 501F).
    pub(crate) fn first(&self, path: &str) -> Option<&str> {
        self.all_on(path).first().map(String::as_str)
    }

    pub(crate) fn on(&self, path: &str, system: &str) -> bool {
        self.on.get(path).is_some_and(|on| on.iter().any(|s| s == system))
    }
}
