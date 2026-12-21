//! A new job's start (call 400): the starter's assemblies brought in, every room and every roof priced by its kind, and the
//! first pick of each tool's card. One place holds it; the window calls it for a job that has no file yet. A job made at the
//! command line, and a job read from its file, never pass through here.

use crate::components::{Kind, Node, Recipe};
use crate::editing;
use crate::tables;
use crate::Job;

/// What every room of a new job is priced as.
pub const ROOM: &str = "Room, hardwood floor";
/// What every roof of a new job is priced as.
pub const ROOF: &str = "Asphalt shingle roof, whole roof";
/// The first pick of each card, by the tool's name, and the kind each goes on.
pub const PICKS: [(&str, Kind, &str); 4] = [
    ("Wall", Kind::Wall, "Exterior wall, 2x6, lap siding"),
    ("Door", Kind::Door, "Entry door"),
    ("Window", Kind::Window, "Window"),
    ("Floor", Kind::Floor, "Slab on grade, 4 in"),
];

/// What the start did: how many assemblies came in new, how many the job then has, the two rules, and the cards' picks.
#[derive(Debug, Clone, PartialEq)]
pub struct Start {
    /// Assemblies brought in now (none on a second call).
    pub brought: usize,
    /// Assemblies the job has after it.
    pub assemblies: usize,
    /// The kind and what every one of it is priced as.
    pub rules: Vec<(Kind, String)>,
    /// The tool's name and its card's first pick.
    pub picks: Vec<(&'static str, String)>,
}

/// Bring the starter's assemblies in, say every room and every roof is priced as the starter's, and give each card its
/// first pick, each checked against the job's own assemblies: a name the job does not have is an error said, never a card
/// that reads "Not priced" without a word. All or nothing. A second call brings nothing in twice and changes nothing.
pub fn start(job: &mut Job) -> Result<Start, String> {
    editing::all_or_nothing(job, |job| {
        let rows = crate::building::shape::csv_rows(tables::STARTER_LIBRARY);
        let b = tables::assemblies_in(job, &rows, None).map_err(|why| format!("the starter's assemblies: {why}"))?;
        let mut rules = Vec::new();
        for (kind, name) in [(Kind::Room, ROOM), (Kind::Roof, ROOF)] {
            editing::kind_priced_as(job, kind, Some(name)).map_err(|why| format!("every {} priced as {name:?}: {why}", kind.said()))?;
            rules.push((kind, name.to_string()));
        }
        let have: Vec<(String, Vec<Kind>)> = {
            let mut q = job.world.query::<(&Node, &Recipe)>();
            q.iter(&job.world).map(|(n, r)| (n.name.clone(), r.applies_to.clone())).collect()
        };
        let mut picks = Vec::new();
        for (tool, kind, name) in PICKS {
            match have.iter().find(|(n, _)| n == name) {
                None => return Err(format!("the {tool} card's first pick {name:?} is not an assembly of this job")),
                Some((_, on)) if !on.contains(&kind) => return Err(format!("the {tool} card's first pick {name:?} does not go on {}", kind.a())),
                Some(_) => picks.push((tool, name.to_string())),
            }
        }
        Ok(Start { brought: b.done.len(), assemblies: have.len(), rules, picks })
    })
}
