//! The walls a job's drawing shows, found and laid: one road for the command line's `find-walls` on a drawing and the window
//! (DECISIONS.md call 366, M3a). Moved from `crates/cli/src/found.rs` and changed in nothing: the drawing is read as a sheet, the
//! finder (`plumbline_plans::drawn`) is asked, and the walls chosen are turned into `plumbline_world::plans::FoundWall` and laid
//! (`lay_found_as`). What a person is told is made by the caller from what is given back here; the only words made here are the
//! refusals that were in the command line's reading, moved as they were. Nothing here sends anything anywhere.

use plumbline_plans::drawn::{self, Drawn};
use plumbline_world::job::Job;
use plumbline_world::{file, plans, Status};

use crate::said::count;

/// A length to the nearest inch, in feet and inches as a tape reads it, for a sheet's measure.
pub fn feet_word(feet: f64) -> String {
    let inches = (feet * 12.0).round() as i64;
    if inches % 12 == 0 { format!("{} ft", inches / 12) } else { format!("{} ft {} in", inches / 12, inches % 12) }
}

/// What a thing is called, by its path.
pub fn name_of(job: &mut Job, path: &str) -> String {
    job.find(path).and_then(|e| job.world.get::<plumbline_world::Node>(e).map(|n| n.name.clone())).unwrap_or_else(|| path.to_string())
}

/// What the level says its height is, how sure that is and where it came from.
pub fn level_height(job: &mut Job, level: &str) -> Option<(f64, String, String)> {
    let e = job.find(level)?;
    let l = job.world.get::<plumbline_world::Level>(e)?;
    let feet = l.height.value.as_ref()?.feet(&l.height.unit).ok()?;
    Some((feet, format!("{:?}", l.height.status), l.height.source.clone()))
}

/// A drawing of the job: what it holds, what it is called and the level it is on.
pub struct Sheet {
    pub drawing: plans::Drawing,
    pub name: String,
    pub level: String,
}

/// The drawing of the job by its path.
pub fn sheet_of(job: &mut Job, drawing: &str) -> Result<Sheet, String> {
    let e = job.find(drawing).ok_or_else(|| format!("no element {drawing}"))?;
    let d = job.world.get::<plans::Drawing>(e).cloned().ok_or_else(|| format!("{drawing} is not a drawing"))?;
    let node = job.world.get::<plumbline_world::Node>(e).map(|n| (n.name.clone(), n.parent.clone().unwrap_or_default())).unwrap_or_default();
    Ok(Sheet { drawing: d, name: node.0, level: node.1 })
}

/// The sheet's file read from beside the job, and the page of it the drawing was made from, as the job has it.
pub fn load_sheet(path: &str, d: &plans::Drawing, name: &str) -> Result<(Vec<u8>, plumbline_plans::Page), String> {
    let file_name = d.file.value.clone().unwrap_or_default();
    let folder = std::path::Path::new(path).parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(std::path::Path::new(".")).to_path_buf();
    let bytes = std::fs::read(folder.join(&file_name)).map_err(|e| format!("cannot read the sheet's file for {name} ({e}): it is kept beside the job"))?;
    if bytes.len() as u64 != d.bytes || plumbline_plans::checksum(&bytes) != d.checksum {
        return Err(format!("the file of {name} HAS CHANGED since the drawing was made from it: what is found on it may no longer be what was scaled. Bring the sheet in again"));
    }
    let page = plumbline_plans::read_with(&bytes, d.page, Some(&d.layers_off)).map_err(|why| format!("{name}: {why}"))?;
    if (page.size[0] - d.size[0]).abs() > 0.01 || (page.size[1] - d.size[1]).abs() > 0.01 {
        return Err(format!("the page of {name} is not the size this drawing was made at: nothing is found on it"));
    }
    Ok((bytes, page))
}

/// The dimension strings in the order they are numbered: the longest dimension first, those of one length from the top of the sheet
/// down and then from the left.
pub fn dimension_order(dims: &drawn::Dimensions) -> Vec<usize> {
    let mut order: Vec<usize> = (0..dims.strings.len()).collect();
    order.sort_by(|&a, &b| {
        let (x, y) = (&dims.strings[a], &dims.strings[b]);
        y.feet.total_cmp(&x.feet).then(y.at[1].total_cmp(&x.at[1])).then(x.at[0].total_cmp(&y.at[0]))
    });
    order
}

/// The dimension strings a sheet holds as words, with the order they are numbered in and how many words the sheet had.
pub struct Strings {
    pub dims: drawn::Dimensions,
    pub order: Vec<usize>,
    pub words: usize,
}

/// What the sheet's own words give as dimension strings; they work on a sheet with no scale (call 188 item 9).
pub fn strings_of(path: &str, d: &plans::Drawing, name: &str) -> Result<Strings, String> {
    let (bytes, page) = load_sheet(path, d, name)?;
    let texts = plumbline_plans::strings_with(&bytes, d.page, Some(&d.layers_off)).map_err(|why| format!("{name}: {why}"))?;
    let dims = drawn::dimension_strings(&page.lines, &page.dashed, &texts);
    let order = dimension_order(&dims);
    Ok(Strings { dims, order, words: texts.len() })
}

/// The scale a drawing had when a string was asked to replace it.
pub struct Had {
    pub feet_per_unit: f64,
    pub status: Status,
    pub source: String,
}

/// What asking a string to scale the sheet came to.
pub enum Scaled {
    /// The scale the sheet had is Known and the person did not say `anyway`: nothing was changed.
    Kept(Had),
    /// The sheet was scaled by the string and the job written; the drawing as it now is, what it had before, and what the change left.
    Done { done: plans::Calibrated, drawing: plans::Drawing, had: Option<Had> },
}

/// Scale the sheet by one of its dimension strings, `n` being its number (1 to the count), as Assumed with the string its source. A
/// scale that is Known is not replaced by a string read off the sheet without the person's word (call 191 item 6). The job is written
/// to `path` when the sheet is scaled.
pub fn scale_by(path: &str, job: &mut Job, drawing: &str, d: &plans::Drawing, strings: &Strings, n: usize, anyway: bool) -> Result<Scaled, String> {
    let idx = strings.order[n - 1];
    let st = &strings.dims.strings[idx];
    let had = d.scale.as_ref().and_then(|sc| d.feet_per_unit().map(|k| Had { feet_per_unit: k, status: sc.distance.status, source: sc.distance.source.clone() }));
    if let Some(h) = had.as_ref().filter(|h| h.status == Status::Known) {
        if !anyway {
            return Ok(Scaled::Kept(Had { feet_per_unit: h.feet_per_unit, status: h.status, source: h.source.clone() }));
        }
    }
    let source = format!("the sheet's own dimension {} (string {n} of the {} read on it), by the line it stands by", st.text, strings.order.len());
    let how = plumbline_world::editing::Entered { status: Status::Assumed, source: &source };
    let done = plans::calibrate(job, drawing, st.from, st.to, &format!("{} ft", st.feet), how)?;
    std::fs::write(path, file::save(job)).map_err(|e| format!("cannot write {path}: {e}"))?;
    let now = job.find(drawing).and_then(|e| job.world.get::<plans::Drawing>(e)).cloned().ok_or_else(|| format!("no element {drawing}"))?;
    Ok(Scaled::Done { done, drawing: now, had })
}

/// What the person may say of where to look: which drawing of the sheet is the plan, and a box round it, in feet on the plan.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ask {
    pub plan: Option<usize>,
    pub within: Option<[[f64; 2]; 2]>,
}

/// What the finder was given and gave back, with what the caller needs to say it.
pub struct Seen {
    /// The sheet's file and its page, as the job has them.
    pub bytes: Vec<u8>,
    pub page: plumbline_plans::Page,
    /// Feet to a unit of the page.
    pub feet_per_unit: f64,
    /// Where the page's lower left corner stands on the plan, in feet.
    pub corner: [f64; 2],
    /// The sheet has been lined up with the job.
    pub lined_up: bool,
    /// What the finder found.
    pub found: Drawn,
    /// The box asked for runs off the sheet, said so.
    pub runs_off: Option<String>,
}

/// What looking at a scaled sheet came to.
pub enum Looked {
    /// The page has no lines of its own (a scan, a picture): nothing to find walls in; what the reader could not read of it.
    NoLines { lost: Vec<String> },
    Seen(Box<Seen>),
}

/// The walls a drawn sheet shows, asked of the finder: the drawing must be scaled (`drawing` is its path, for the refusal); a CAD
/// drawing is given a margin round it so that its own outermost walls are not taken for the edge of a sheet (a house drawn as one
/// rectangle is that rectangle's walls); a box wholly off the sheet is refused and one that runs off it says so (call 361).
pub fn find(path: &str, drawing: &str, d: &plans::Drawing, name: &str, ask: &Ask) -> Result<Looked, String> {
    let Some(k) = d.feet_per_unit() else {
        return Err(format!("{name} has no scale yet: nothing is found on a sheet that is not scaled. Scale it from one dimension first (plumbline calibrate <file> {drawing} --from \"x,y\" --to \"x,y\" --distance \"30 ft\"), or from the sheet's own dimension strings where it holds them as words (plumbline find-walls <file> {drawing} --dimensions, then --scale-by <n>)"));
    };
    let (bytes, page) = load_sheet(path, d, name)?;
    let corner = d.to_plan([0.0, 0.0]).unwrap_or([0.0, 0.0]);
    // Walls are laid where the sheet says they are. A sheet that has not been lined up with the job has only its own corner
    // to say it by: said, and why (call 186).
    let lined_up = d.lined_up.is_some();
    if !matches!(page.sort, plumbline_plans::Sort::Pdf | plumbline_plans::Sort::Dxf) || page.lines.is_empty() {
        return Ok(Looked::NoLines { lost: page.lost.clone() });
    }
    // A CAD drawing has no paper and no border: what is drawn is all there is, and it is given a margin round it.
    let (lines, size, origin) = if page.sort == plumbline_plans::Sort::Dxf {
        let pad = 0.2 * page.size[0].max(page.size[1]);
        let moved: Vec<[[f64; 2]; 2]> = page.lines.iter().map(|[a, b]| [[a[0] + pad, a[1] + pad], [b[0] + pad, b[1] + pad]]).collect();
        (moved, [page.size[0] + 2.0 * pad, page.size[1] + 2.0 * pad], [corner[0] - pad * k, corner[1] - pad * k])
    } else {
        (page.lines.clone(), page.size, corner)
    };
    // A CAD drawing's lines were moved by its margin; its page holds no filled shapes.
    let fills: &[plumbline_plans::Fill] = if page.sort == plumbline_plans::Sort::Dxf { &[] } else { &page.fills };
    // A box that lies wholly off the sheet is refused, and one that runs off it says so (call 361): "0 straight lines" reads as an empty sheet.
    let mut runs_off = None;
    if let Some([a, b]) = ask.within {
        let (lo, hi) = (origin, [origin[0] + size[0] * k, origin[1] + size[1] * k]);
        let (blo, bhi) = ([a[0].min(b[0]), a[1].min(b[1])], [a[0].max(b[0]), a[1].max(b[1])]);
        let sheet_is = format!("{} by {}", feet_word(hi[0] - lo[0]), feet_word(hi[1] - lo[1]));
        if bhi[0] <= lo[0] || blo[0] >= hi[0] || bhi[1] <= lo[1] || blo[1] >= hi[1] {
            return Err(format!("the box lies off the sheet, which is {sheet_is}: a corner is in feet on the plan, not in the sheet's points"));
        }
        if blo[0] < lo[0] - 1e-9 || blo[1] < lo[1] - 1e-9 || bhi[0] > hi[0] + 1e-9 || bhi[1] > hi[1] + 1e-9 {
            runs_off = Some(format!("the box runs off the sheet, which is {sheet_is}: only the part on it is looked at"));
        }
    }
    let found = drawn::find_in_filled(&lines, Some(k), size, origin, &drawn::Extra { dashed: &page.dashed, cuts: &page.cuts }, &drawn::Pick { plan: ask.plan, within: ask.within }, fills)?;
    Ok(Looked::Seen(Box::new(Seen { bytes, page, feet_per_unit: k, corner, lined_up, found, runs_off })))
}

/// How many dimension strings the sheet's words hold, as the page's reader does not read words (0 where they cannot be read).
pub fn strings_read(seen: &Seen, d: &plans::Drawing) -> usize {
    plumbline_plans::strings_with(&seen.bytes, d.page, Some(&d.layers_off)).map(|texts| drawn::dimension_strings(&seen.page.lines, &seen.page.dashed, &texts).strings.len()).unwrap_or(0)
}

/// What is laid of what was found: which walls in doubt are taken (by their numbers, 1 on), and the heights of a door's head and of a
/// window's sill and head; where they are not said, the walls are laid whole across their openings.
#[derive(Clone, Debug, Default)]
pub struct Pick {
    pub take: Vec<usize>,
    pub doors: Option<f64>,
    pub windows: Option<(f64, f64)>,
}

/// Why nothing was laid.
pub enum Stop {
    /// A refusal, said at once.
    Plain(String),
    /// A refusal said after what was found is: the caller says that first.
    AfterSaying(String),
}

/// What laying made, and what was left and why.
pub struct Laid {
    /// The walls laid and where each came from in what was found (by its place in it).
    pub walls: Vec<plans::FoundWall>,
    pub laid_index: Vec<usize>,
    /// What the model made of them; none when there was nothing to lay.
    pub made: Option<plans::FoundLaid>,
    /// The walls in doubt that were not taken, by their place in what was found.
    pub not_laid_doubt: Vec<usize>,
    /// Openings the walls stand across with no height said.
    pub solid_across: usize,
    /// What the walls and their openings were laid as found on.
    pub source: String,
    /// Where the heights of the openings came from, when they were said.
    pub said_source: Option<&'static str>,
}

/// Lay what was found on the drawing's level: the walls of the plan chosen, those in doubt only where taken, openings with the heights
/// said. The job is written to `path` when anything is laid. A sheet of more than one drawing lays none until the person says which
/// is the plan (call 188 item 6).
pub fn lay(path: &str, job: &mut Job, level: &str, name: &str, found: &Drawn, pick: &Pick) -> Result<Laid, Stop> {
    if found.drawings.len() >= 2 && found.chosen.is_none() {
        return Err(Stop::AfterSaying(format!("nothing is laid: {} drawings on this sheet, and a roof plan's lines are not walls. Say which is the plan: --plan <1 to {}> (they are listed above), or bound the plan with --within \"x,y\" \"x,y\"", found.drawings.len(), found.drawings.len())));
    }
    for t in &pick.take {
        if *t == 0 || *t > found.walls.len() {
            return Err(Stop::Plain(format!("--take {t}: {} found, numbered 1 to {}", count(found.walls.len(), "wall was", "walls were"), found.walls.len())));
        }
    }
    let level_name = name_of(job, level);
    let height = level_height(job, level).map(|h| h.0).ok_or_else(|| Stop::Plain(format!("{level_name} has no height: say how high it is before laying walls on it")))?;
    if let Some((sill, head)) = pick.windows {
        if head <= sill {
            return Err(Stop::Plain("--windows: the head is above the sill".into()));
        }
    }
    let mut laid_index: Vec<usize> = Vec::new();
    let mut walls: Vec<plans::FoundWall> = Vec::new();
    let mut not_laid_doubt: Vec<usize> = Vec::new();
    let mut solid_across = 0usize;
    for (i, w) in found.walls.iter().enumerate() {
        if w.doubt.is_some() && !pick.take.contains(&(i + 1)) {
            not_laid_doubt.push(i);
            continue;
        }
        let mut openings = Vec::new();
        for o in &w.openings {
            match (o.window, pick.doors, pick.windows) {
                (false, Some(head), _) => openings.push(plans::FoundOpening { window: false, from: o.from, to: o.to, sill: 0.0, head }),
                (true, _, Some((sill, head))) => openings.push(plans::FoundOpening { window: true, from: o.from, to: o.to, sill, head }),
                _ => solid_across += 1,
            }
        }
        walls.push(plans::FoundWall { from: w.from, to: w.to, thickness: w.thickness, measured: true, height: None, openings });
        laid_index.push(i);
    }
    let source = format!("found on sheet {name}");
    let said_source = if pick.doors.is_some() || pick.windows.is_some() { Some("said when the walls were found") } else { None };
    if walls.is_empty() {
        return Ok(Laid { walls, laid_index, made: None, not_laid_doubt, solid_across, source, said_source });
    }
    let made = plans::lay_found_as(job, level, &source, said_source, height, None, &walls).map_err(Stop::AfterSaying)?;
    std::fs::write(path, file::save(job)).map_err(|e| Stop::Plain(format!("cannot write {path}: {e}")))?;
    Ok(Laid { walls, laid_index, made: Some(made), not_laid_doubt, solid_across, source, said_source })
}
