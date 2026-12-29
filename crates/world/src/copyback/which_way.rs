//! Which of two files is the job (contract 544T point 1). A copy says in its own heading which job it was made from; the job is
//! never taken into its own copy, which would write the builder's costs and markup into a file sent without them, and neither is
//! one party's copy into another's. A copy of a copy is that copy's own: a contractor sends its copy on and takes what comes back.

use super::*;

/// The first of the two is a copy that was sent out, and the second was not made from it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WrongWay {
    /// Whose copy the first is, and the day it was made.
    pub party: String,
    pub on: String,
    /// The second is the job the first was made from; else it is another copy of that job.
    pub job_second: bool,
}

impl WrongWay {
    /// "the copy sent to Aerotech on 2026-12-28".
    pub fn whose(&self) -> String {
        format!("the copy sent to {} on {}", self.party, self.on)
    }
}

/// Whether the two are the wrong way round. None where the first is the job, or a copy the second was made from; and where the
/// second is of another job altogether, which `pair` refuses in its own words.
pub fn wrong_way(job: &Job, copy: &Job) -> Result<Option<WrongWay>, String> {
    let Some(first) = copied_from(job).ok().flatten() else { return Ok(None) };
    let wrong = |job_second: bool| Some(WrongWay { party: first.party.clone(), on: day_of(&first.made).to_string(), job_second });
    Ok(match copied_from(copy) {
        Err(_) => None,
        Ok(None) if (&copy.header.id, &copy.header.timestamp) == (&first.job, &first.started) => wrong(true),
        // A copy made from a copy names it; one that names none, or another, was not made from this one.
        Ok(Some(second)) if (&second.job, &second.started) == (&first.job, &first.started) && second.through != Some(first.as_through()) => wrong(false),
        _ => None,
    })
}

/// The day of a time: "2026-12-28".
pub(super) fn day_of(time: &str) -> &str {
    time.split('T').next().unwrap_or(time)
}
