//! How high a thing hangs when it is set down and nobody has said (contract 490D1b): rows of `library/mounting-heights.csv`, one
//! for each thing drawn as something that hangs on a wall. A row's figure is a starting place, as sure as the row says; a height
//! typed or measured always wins. The table is the program's own, as the starter shapes are, and is not saved in a job.

use super::*;
use crate::units::Len;
use crate::Item;

/// The mounting heights the program ships with (`library/mounting-heights.csv`).
pub const STARTER_MOUNTING: &str = include_str!("../../../../library/mounting-heights.csv");

/// One row: what is drawn as this hangs with its top so far above the floor.
#[derive(Clone, Debug, PartialEq)]
struct Mounting {
    drawn_as: String,
    top: f64,
    status: Status,
    source: String,
}

fn rows() -> Result<Vec<Mounting>, String> {
    let table = crate::building::shape::csv_rows(STARTER_MOUNTING);
    table
        .iter()
        .skip(1)
        .filter(|row| !row.is_empty())
        .map(|row| {
            let [drawn_as, hangs, status, source] = row.as_slice() else { return Err(format!("a mounting height has four cells, not {}", row.len())) };
            let typed = hangs.strip_prefix("top ").and_then(|s| s.strip_suffix(" up")).ok_or_else(|| format!("{hangs:?} is not a mounting height: write \"top 6 ft up\""))?;
            let (len, unit) = units::parse_length(typed)?;
            let top = len.feet(&unit)?;
            Ok(Mounting { drawn_as: drawn_as.clone(), top, status: status_read(status).ok_or_else(|| format!("{status:?} is not how sure a height is"))?, source: source.clone() })
        })
        .collect()
}

/// How far above its level's floor the foot of one of this item is when no height is said: by what the item is drawn as, or by
/// its name where it says nothing of that. None where no row is for it, where its height is not known, or where it is taller than
/// its top is up: it stands on the floor then.
pub(crate) fn hung(name: &str, item: &Item) -> Option<Val<Len>> {
    let drawn = item.form.as_deref().map(str::to_ascii_lowercase);
    let name = name.to_ascii_lowercase();
    let row = rows().ok()?.into_iter().find(|r| drawn.as_ref().map_or_else(|| name.contains(&r.drawn_as), |d| *d == r.drawn_as))?;
    let foot = row.top - item.height.feet()?;
    (foot >= 0.0).then(|| Val { value: Some(Len::One(foot)), unit: "ft".into(), status: row.status, source: row.source })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_reads_and_is_of_something_drawn() {
        let rows = rows().expect("the table reads");
        assert!(!rows.is_empty());
        for r in &rows {
            assert!(crate::building::forms::Form::ALL.iter().any(|f| f.name() == r.drawn_as), "{}", r.drawn_as);
            assert!(r.top > 0.0 && !r.source.is_empty() && r.status != Status::Known);
        }
    }
}
