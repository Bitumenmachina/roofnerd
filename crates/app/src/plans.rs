//! Plans under the tracing, in the window: a drawing's page read off its file, shown
//! flat under the storey it is a plan of, and its own lines handed to the snapping.
//!
//! A page is read on its own thread: a scanned sheet takes seconds, and the window keeps
//! drawing while it is read. What the file could not give is said when it arrives.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Mutex;

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use buildos_world::editing as ed;
use buildos_world::plans::{self as world_plans, Drawing};
use buildos_world::value::Status;
use buildos_world::Node as Element;

use crate::model::{Doc, Tone};

/// How big one unit of a page with no scale is shown, in feet, so there is something to
/// pick the two ends of a dimension on. It says nothing about the building. A tenth of a
/// foot, so a pick, which is kept to a ten-thousandth of a foot, is a place on the page
/// to a thousandth of a unit: a line's end picked is that end.
pub const SHOWN_UNSCALED_FT: f64 = 0.1;

/// What is said of a drawing with no scale until it has one.
const NO_SCALE_YET: &str = "It has no scale yet: click Set scale, then the two ends of one dimension on it.";

/// A drawing in the job, as the window needs it.
#[derive(Clone, Debug, PartialEq)]
pub struct Laid {
    pub path: String,
    pub name: String,
    pub storey: String,
    pub drawing: Drawing,
}

impl Laid {
    /// Feet to one unit of the page as it is shown, and where the page's lower-left
    /// corner is shown, on the plan. With no scale each unit is shown a fixed size.
    pub fn shown(&self) -> (f64, [f64; 2]) {
        match (self.drawing.feet_per_unit(), self.drawing.to_plan([0.0, 0.0])) {
            (Some(k), Some(corner)) => (k, corner),
            // With no scale the page's lower-left corner is the plan's (0, 0).
            _ => (SHOWN_UNSCALED_FT, [0.0, 0.0]),
        }
    }
    /// A place on the plan as a place on the page, as shown.
    /// To a millionth of a unit: the division leaves a last digit that is not on the
    /// page (126 comes back as 125.99999999999999).
    pub fn on_page(&self, plan: [f64; 2]) -> [f64; 2] {
        let (k, corner) = self.shown();
        let tidy = |x: f64| (x * 1.0e6).round() / 1.0e6 + 0.0;
        [tidy((plan[0] - corner[0]) / k), tidy((plan[1] - corner[1]) / k)]
    }
    pub fn on_plan(&self, page: [f64; 2]) -> [f64; 2] {
        let (k, corner) = self.shown();
        [corner[0] + page[0] * k, corner[1] + page[1] * k]
    }
    /// The drawing's scale as the model says it (`Drawing::scale_said`).
    pub fn scale_said(&self) -> Option<String> {
        self.drawing.scale_said()
    }
    /// Whether a place on the plan lies on the page as shown.
    pub fn holds(&self, plan: [f64; 2]) -> bool {
        let p = self.on_page(plan);
        p[0] >= 0.0 && p[1] >= 0.0 && p[0] <= self.drawing.size[0] && p[1] <= self.drawing.size[1]
    }
}

/// Every drawing in the job, in the job's order.
pub fn laid(job: &mut buildos_world::Job) -> Vec<Laid> {
    let order = job.order.clone();
    order
        .iter()
        .filter_map(|e| {
            let node = job.world.get::<Element>(*e)?;
            let drawing = job.world.get::<Drawing>(*e)?;
            Some(Laid { path: node.path.clone(), name: node.name.clone(), storey: node.parent.clone().unwrap_or_default(), drawing: drawing.clone() })
        })
        .collect()
}

/// Where a drawing lies on the plan: its two opposite corners, in feet.
pub fn corners_of(job: &mut buildos_world::Job, path: &str) -> Option<[[f64; 2]; 2]> {
    laid(job).into_iter().find(|l| l.path == path).map(|l| [l.on_plan([0.0, 0.0]), l.on_plan(l.drawing.size)])
}

/// A drawing's page as read.
pub struct Read {
    /// The file and page it was read from: a drawing pointed at another is read again.
    key: (String, usize),
    pub image: Handle<Image>,
    /// The straight lines on the page, in the page's units from its lower-left corner.
    pub lines: Vec<[[f64; 2]; 2]>,
    pub lost: Vec<String>,
    /// The file is not the one the drawing was made from.
    pub changed: bool,
    /// Where a scan's sheet shows a wall's face (call 190): the straight lines its points make,
    /// 2 ft long or more, in the page's units from its lower-left corner. None for a sheet that is
    /// not a scan's.
    pub faces: Vec<buildos_plans::faces::Face>,
}

type Arrived = Result<(buildos_plans::Page, bool, Vec<buildos_plans::faces::Face>), String>;

/// The faces a scan's sheet shows, in the page's own units. The picture the page reader hands over
/// may be smaller than the page (a sheet over 4,096 dots a side is shrunk), so the dots to the foot the
/// faces are read at are the picture's own, and what is read is carried back to the page's units
/// (call 190). `feet_per_unit` is the drawing's scale.
pub fn scan_faces(page: &buildos_plans::Page, feet_per_unit: f64) -> Vec<buildos_plans::faces::Face> {
    let (pw, ph) = (f64::from(page.picture.width), f64::from(page.picture.height));
    if !(feet_per_unit > 0.0) || pw < 1.0 || ph < 1.0 || page.size[0] <= 0.0 || page.size[1] <= 0.0 {
        return Vec::new();
    }
    // Picture dots to the foot, along the page's width.
    let (kx, ky) = (page.size[0] / pw, page.size[1] / ph);
    let dots_per_foot = 1.0 / (feet_per_unit * kx);
    let mut faces = buildos_plans::faces::faces_rgba(&page.picture.rgba, page.picture.width, page.picture.height, dots_per_foot);
    for f in &mut faces {
        for end in &mut f.line {
            *end = [end[0] * kx, end[1] * ky];
        }
        if let Some((_, gap)) = f.pair.as_mut() {
            // How far apart two faces lie, in page units, along the sheet's width.
            *gap *= kx;
        }
    }
    faces
}

#[derive(Resource, Default)]
pub struct Plans {
    pub read: HashMap<String, Read>,
    /// Why a drawing's page could not be read, by the drawing's path.
    pub faults: HashMap<String, ((String, usize), String)>,
    reading: HashMap<String, ((String, usize), Mutex<Receiver<Arrived>>)>,
    /// The faces of the walls found on each drawn plan, by its path, with the drawing as it was when they were looked for
    /// (its scale and where it lies are in it): what Face lays a wall by over a plan (contract 452C).
    walls: HashMap<String, (Drawing, Vec<SheetFace>)>,
    looking: HashMap<String, (Drawing, Mutex<Receiver<Vec<SheetFace>>>)>,
    /// How many times a plan's walls have come in.
    looked: usize,
    /// The sheets of the plan set last picked in the list, as they are read.
    set: Option<SheetSet>,
}

impl Plans {
    pub fn is_reading(&self, drawing: &str) -> bool {
        self.reading.contains_key(drawing)
    }
    /// Counts what has come in, so that what is made from it is made again when more has.
    pub fn come_in(&self) -> usize {
        self.read.len() + self.looked
    }
    /// A drawn plan's walls by their faces, once they have been looked for on the drawing as it now is.
    pub fn walls_of(&self, l: &Laid) -> Option<SheetFaces> {
        self.walls.get(&l.path).filter(|(d, _)| *d == l.drawing).map(|(_, faces)| SheetFaces { path: l.path.clone(), name: l.name.clone(), faces: faces.clone() })
    }
    /// Take in the walls that have been found, and look for those of each drawn plan of the job that has a scale and has not
    /// been looked at as it now is. The looking is done on a thread, by the finder `buildos find-walls` uses.
    fn look_for_walls(&mut self, job: &Path, all: &[Laid]) {
        use std::sync::mpsc::TryRecvError;
        let mut came = Vec::new();
        for (path, (drawing, waiting)) in &self.looking {
            match waiting.lock().map(|r| r.try_recv()) {
                Ok(Ok(faces)) => came.push((path.clone(), drawing.clone(), faces)),
                Ok(Err(TryRecvError::Empty)) => {}
                // A finder that stopped part way found nothing to lay by.
                Ok(Err(TryRecvError::Disconnected)) | Err(_) => came.push((path.clone(), drawing.clone(), Vec::new())),
            }
        }
        for (path, drawing, faces) in came {
            self.looking.remove(&path);
            self.walls.insert(path, (drawing, faces));
            self.looked += 1;
        }
        for l in all.iter().filter(|l| !is_scan(l) && l.drawing.feet_per_unit().is_some()) {
            if self.looking.contains_key(&l.path) || self.walls.get(&l.path).is_some_and(|(d, _)| *d == l.drawing) {
                continue;
            }
            let (send, receive) = channel();
            let (job, path, name, drawing) = (job.to_string_lossy().into_owned(), l.path.clone(), l.name.clone(), l.drawing.clone());
            std::thread::spawn(move || {
                let found = buildos_files::walls::find(&job, &path, &drawing, &name, &buildos_files::walls::Ask::default());
                let _ = send.send(match found {
                    Ok(buildos_files::walls::Looked::Seen(seen)) => drawn_faces(&seen.found.walls),
                    _ => Vec::new(),
                });
            });
            self.looking.insert(l.path.clone(), (l.drawing.clone(), Mutex::new(receive)));
        }
    }
}

/// From this light up, in each of its three colors, a point of a picture is white paper.
const WHITE_PAPER: u8 = 240;

/// A picture's smaller copies, each half the one before down to one pixel, one after the
/// other, and how many pictures that makes with the first. Each pixel of a copy is the
/// mean of the four (or two) it is made of; where one of them is white paper it stands half
/// way from that mean to the darkest: by the mean alone a line one point wide kept half its
/// ink in each copy, and a page seen across the ground was a blank card (contract 500W, B8).
/// An aerial photo has no paper in it and keeps its own light.
pub(crate) fn smaller_copies(rgba: &[u8], width: u32, height: u32) -> (Vec<u8>, u32) {
    let (mut w, mut h) = (width as usize, height as usize);
    let mut last: Vec<u8> = Vec::new();
    let mut out = Vec::new();
    let mut levels = 1;
    while w > 1 || h > 1 {
        let from: &[u8] = if levels == 1 { rgba } else { &last };
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let mut next = vec![0u8; nw * nh * 4];
        for y in 0..nh {
            let (y0, y1) = ((2 * y).min(h - 1), (2 * y + 1).min(h - 1));
            for x in 0..nw {
                let (x0, x1) = ((2 * x).min(w - 1), (2 * x + 1).min(w - 1));
                let paper = [(y0, x0), (y0, x1), (y1, x0), (y1, x1)].iter().any(|(y, x)| from[(y * w + x) * 4..][..3].iter().all(|v| *v >= WHITE_PAPER));
                for c in 0..4 {
                    let four = [(y0, x0), (y0, x1), (y1, x0), (y1, x1)].map(|(y, x)| u32::from(from[(y * w + x) * 4 + c]));
                    let sum: u32 = four.iter().sum();
                    let darkest = four.into_iter().min().unwrap_or(0);
                    next[(y * nw + x) * 4 + c] = if paper { ((sum + 4 * darkest + 4) / 8) as u8 } else { ((sum + 2) / 4) as u8 };
                }
            }
        }
        out.extend_from_slice(&next);
        last = next;
        (w, h) = (nw, nh);
        levels += 1;
    }
    (out, levels)
}

/// A sheet's picture with its smaller copies after it, so a whole page seen small keeps its thin lines.
fn sheet_image(rgba: Vec<u8>, width: u32, height: u32) -> Image {
    let (smaller, levels) = smaller_copies(&rgba, width, height);
    let mut image = Image::new(Extent3d { width, height, depth_or_array_layers: 1 }, TextureDimension::D2, rgba, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    if let Some(data) = image.data.as_mut() {
        data.extend_from_slice(&smaller);
        image.texture_descriptor.mip_level_count = levels;
    }
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor { mag_filter: ImageFilterMode::Linear, min_filter: ImageFilterMode::Linear, mipmap_filter: ImageFilterMode::Linear, ..default() });
    image
}

/// The folder a job's plan files are found from.
pub fn folder_of(job: &Path) -> PathBuf {
    job.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new(".")).to_path_buf()
}

/// Start reading the page of each drawing that has not been read, and take in each page
/// that has arrived.
pub fn read(mut commands: Commands, mut doc: ResMut<Doc>, mut plans: ResMut<Plans>, mut images: ResMut<Assets<Image>>, mut seen: Local<u64>) {
    // The sheets of a plan set are read while its list is open, and no longer.
    if matches!(doc.entry, Some((crate::model::Entry::Drawing, _))) {
        commands.run_system_cached(list_sheets);
    } else if let Some(set) = plans.bypass_change_detection().set.as_mut() {
        set.waiting = None;
    }
    // A drawn plan's walls are looked for once the Wall tool is taken up, which opens on Face (call 487), and not before; with
    // Centerline chosen they are not needed.
    let wall = doc.draw.tool == Some(crate::tools::Tool::Wall) || matches!(doc.entry, Some((crate::model::Entry::Settings(crate::tools::Tool::Wall), _)));
    if doc.draw.face_choice != Some(false) && wall || !plans.looking.is_empty() {
        let doc = doc.bypass_change_detection();
        let all = laid(&mut doc.job);
        plans.bypass_change_detection().look_for_walls(&doc.path, &all);
    }
    // Pages that have arrived.
    let mut arrived: Vec<(String, (String, usize), Arrived)> = Vec::new();
    for (path, (key, waiting)) in &plans.reading {
        // Not yet is not the same as never: a reader that stopped without sending its
        // page (a file that broke it) is a fault to be said, or the drawing would read
        // "reading its page" for the rest of the day (R21-20).
        use std::sync::mpsc::TryRecvError;
        let stopped = || Err("the page could not be read: reading it stopped part way. The file may be damaged; print it to a new PDF, or save the picture again, and add it again".to_string());
        match waiting.lock().map(|r| r.try_recv()) {
            Ok(Ok(result)) => arrived.push((path.clone(), key.clone(), result)),
            Ok(Err(TryRecvError::Empty)) => {}
            Ok(Err(TryRecvError::Disconnected)) | Err(_) => arrived.push((path.clone(), key.clone(), stopped())),
        }
    }
    for (path, key, result) in arrived {
        plans.reading.remove(&path);
        match result {
            Ok((page, changed, faces)) => {
                let (width, height) = (page.picture.width, page.picture.height);
                // A scan of a big house is a few points to a square foot of a sheet that is
                // hundreds of feet across: each point is thickened with the sheet's size, so
                // that what was brought in is seen and not an empty sheet (call 178).
                let mut rgba = page.picture.rgba;
                let size_ft = laid(&mut doc.job).iter().find(|l| l.path == path && l.drawing.file.source.starts_with("scan ")).map(|l| l.drawing.size[0].max(l.drawing.size[1]));
                if let Some(ft) = size_ft {
                    thicken(&mut rgba, width as usize, height as usize, ((ft / 12.0).floor() as usize).min(16));
                }
                let image = sheet_image(rgba, width, height);
                // "The drawing" first: a drawing is named for its file, and a sentence that
                // began with the name gave it a capital it does not have ("Usda-7213").
                let mut said = format!("The drawing {path}: its page is read. {}.", if page.lines.is_empty() { "It is a scan: there are no drawn lines on it to snap to".to_string() } else { format!("It has {} drawn lines to snap to", page.lines.len()) });
                if !page.lost.is_empty() {
                    said.push_str(&format!(" Not read from it: {}. Select the drawing to see what.", if page.lost.len() == 1 { "1 thing".to_string() } else { format!("{} things", page.lost.len()) }));
                }
                if changed {
                    said = format!("The file of {path} has changed since the drawing was made from it. {said}");
                }
                // What to do next is not covered by this: the line that says to set the scale is said again (contract 452E).
                if laid(&mut doc.job).iter().any(|l| l.path == path && l.drawing.feet_per_unit().is_none()) {
                    said.push_str(&format!(" {NO_SCALE_YET}"));
                }
                // A scan's sheet read says nothing of its own: what the scan came to was
                // said when it was brought in, and is not to be covered by this (call 161).
                let from_scan = laid(&mut doc.job).iter().any(|l| l.path == path && l.drawing.file.source.starts_with("scan "));
                if changed || !from_scan {
                    doc.say(if changed { Tone::Refused } else { Tone::Done }, said);
                }
                // What the scan's sheet shows to trace over, said once, on the card that brought it in
                // if that is still up (call 190): it is the card a person is reading just then.
                if from_scan {
                    let name = laid(&mut doc.job).iter().find(|l| l.path == path).map(|l| l.name.clone()).unwrap_or_default();
                    let head = format!("Imported the scan {name:?}");
                    if doc.message.starts_with(&head) {
                        let line = match faces.len() {
                            0 => "No straight line 2 ft long or more shows on its sheet: trace it by eye.".to_string(),
                            1 => "Its sheet shows 1 straight line 2 ft long or more, for the Wall tool to land on.".to_string(),
                            n => format!("Its sheet shows {n} straight lines 2 ft long or more, for the Wall tool to land on."),
                        };
                        if !doc.message.contains(&line) {
                            doc.message.push('\n');
                            doc.message.push_str(&line);
                        }
                    }
                }
                plans.read.insert(path, Read { key, image: images.add(image), lines: page.lines, lost: page.lost, changed, faces });
            }
            Err(why) => {
                doc.say(Tone::Refused, format!("{path}: its page cannot be shown: {why}"));
                plans.faults.insert(path, (key, why));
            }
        }
        doc.redraw();
    }
    // Drawings not yet read, looked for whenever the job has changed.
    if *seen == doc.revision {
        return;
    }
    *seen = doc.revision;
    let folder = folder_of(&doc.path);
    let all = laid(&mut doc.job);
    plans.read.retain(|path, r| all.iter().any(|l| l.path == *path && r.key == (l.drawing.file.value.clone().unwrap_or_default(), l.drawing.page)));
    plans.faults.retain(|path, (key, _)| all.iter().any(|l| l.path == *path && *key == (l.drawing.file.value.clone().unwrap_or_default(), l.drawing.page)));
    for l in all {
        let key = (l.drawing.file.value.clone().unwrap_or_default(), l.drawing.page);
        if plans.read.contains_key(&l.path) || plans.faults.contains_key(&l.path) || plans.reading.contains_key(&l.path) {
            continue;
        }
        let (file, page, bytes, checksum, size) = (folder.join(&key.0), key.1, l.drawing.bytes, l.drawing.checksum.clone(), l.drawing.size);
        // A scan's sheet has its faces read on this thread too (call 190).
        let scan_scale = if l.drawing.file.source.starts_with("scan ") { l.drawing.feet_per_unit() } else { None };
        let (send, receive) = channel::<Arrived>();
        std::thread::spawn(move || {
            let result = std::fs::read(&file).map_err(|e| format!("{} {}. Put it back beside the job, or take this drawing out and lay the file again from where it is now", file.file_name().and_then(|n| n.to_str()).unwrap_or("the file"), why_not_opened(&e))).and_then(|data| {
                let changed = data.len() as u64 != bytes || buildos_plans::checksum(&data) != checksum;
                buildos_plans::read(&data, page).and_then(|p| {
                    // A drawing made at one size and a page of another do not fit: the
                    // sheet would lie wrong under what was traced over it.
                    if (p.size[0] - size[0]).abs() > 0.01 || (p.size[1] - size[1]).abs() > 0.01 {
                        return Err(format!("its page is {} by {} in the file, and the drawing was made at {} by {}", p.size[0], p.size[1], size[0], size[1]));
                    }
                    let faces = scan_scale.map(|k| scan_faces(&p, k)).unwrap_or_default();
                    Ok((p, changed, faces))
                })
            });
            let _ = send.send(result);
        });
        plans.reading.insert(l.path, (key, Mutex::new(receive)));
    }
}

/// Why a file could not be opened, in words: the machine's own are not shown.
pub fn why_not_opened(e: &std::io::Error) -> &'static str {
    match e.kind() {
        std::io::ErrorKind::NotFound => "is not there",
        std::io::ErrorKind::PermissionDenied => "is there, and this program is not allowed to open it",
        _ => "could not be opened",
    }
}

/// A plan file named in the window ("plans/a-1.pdf" or "plans/a-1.pdf, 2"), or dropped
/// on it: laid under the storey on show as a drawing with no scale yet. The file is read
/// here once, for its page's size; its picture arrives a moment later.
pub fn add(doc: &mut Doc, text: &str) {
    // With the whole building on show, the drawing goes under its lowest level.
    if doc.show.storey.is_none() {
        doc.show.storey = buildos_world::building::storey_totals(&mut doc.job).into_iter().min_by(|a, b| a.elevation.unwrap_or(f64::MAX).total_cmp(&b.elevation.unwrap_or(f64::MAX))).map(|s| s.path);
    }
    let Some(storey) = doc.show.storey.clone() else {
        crate::tools::cant(doc, "add the drawing", "this job has no level for it to be a plan of. Add a level first.");
        doc.touch();
        return;
    };
    if !doc.plan {
        doc.go = Some((true, false));
    }
    let (file, page) = match text.rsplit_once(',') {
        Some((file, page)) if page.trim().parse::<usize>().is_ok() => (file.trim(), page.trim().parse::<usize>().unwrap_or(1)),
        _ => (text.trim(), 1),
    };
    let made = (|| -> Result<String, String> {
        if file.is_empty() {
            return Err("name the plan's file: a PDF, a PNG or a JPEG".into());
        }
        // A name that is not a whole path is looked for from the job's own folder, where
        // a plan is kept beside its job; then from where the program was started.
        let beside = folder_of(&doc.path).join(file);
        let found = if Path::new(file).is_absolute() || !beside.exists() { Path::new(file).to_path_buf() } else { beside };
        let bytes = std::fs::read(&found).map_err(|e| format!("{file} {}. Name it as it lies from the job's folder, like plans/a-1.pdf", why_not_opened(&e)))?;
        let file = found.to_str().ok_or("the file's name has letters this cannot use")?;
        // Only what the drawing needs to be made: the page's size. Its picture is read
        // on a thread of its own, so the window keeps drawing.
        let (_, pages, size) = buildos_plans::size_of(&bytes, page).map_err(|why| format!("{file}: {why}"))?;
        let kept = from_folder(&folder_of(&doc.path), Path::new(file))?;
        let name = Path::new(file).file_stem().and_then(|s| s.to_str()).unwrap_or("drawing").to_string();
        let name = if pages > 1 { format!("{name}, page {page}") } else { name };
        // Which file it is is a fact, read off the disk here; where it lies and its
        // scale are not, and say so themselves.
        let how = ed::Entered { status: Status::Known, source: "the file laid under the plan on screen" };
        let path = world_plans::add(&mut doc.job, &storey, &name, world_plans::Read { file: &kept, page, bytes: bytes.len() as u64, checksum: &buildos_plans::checksum(&bytes), size }, how)?;
        let twice = laid(&mut doc.job).iter().filter(|l| l.storey == storey && l.drawing.file.value.as_deref() == Some(kept.as_str()) && l.drawing.page == page).count() > 1;
        let _ = path;
        Ok(format!("Added drawing {name:?}. {NO_SCALE_YET}{}", if twice { " This page of this file was already under this level: there are two of it now." } else { "" }))
    })();
    match made {
        Ok(said) => {
            doc.edit("added a drawing");
            doc.framed = false;
            doc.frame_on = laid(&mut doc.job).last().map(|l| l.path.clone()).and_then(|path| corners_of(&mut doc.job, &path));
            doc.say(Tone::Done, said);
        }
        Err(why) => crate::tools::cant(doc, "add the drawing", why),
    }
    doc.redraw();
}

// ---------------------------------------------------------------- the sheets of a plan set, to pick from

/// The box a sheet's small picture stands in, in the panels' own units: the picture is fitted into it whole.
const SMALL_BOX: [f32; 2] = [84.0, 60.0];

/// The least a small picture's longer side is kept at, in dots: twice its box and more, for larger lettering.
const SMALL_SIDE: u32 = 200;

/// The sheets of one plan file, as they are read for the list they are picked from.
struct SheetSet {
    file: PathBuf,
    /// When the file was last written: a file saved again is read again.
    wrote: Option<std::time::SystemTime>,
    sheets: HashMap<usize, Sheet>,
    waiting: Option<Mutex<Receiver<(usize, SheetPart)>>>,
}

/// One sheet of a set: each part is there once it has been read.
#[derive(Default)]
struct Sheet {
    /// The title read from it; inside, None where none could be read.
    title: Option<Option<String>>,
    /// Its small picture and how wide and tall that is; inside, None where the page could not be read.
    small: Option<Option<(Handle<Image>, [u32; 2])>>,
}

/// What the reader of a set sends, a part at a time.
enum SheetPart {
    Title(Option<String>),
    Small(Option<SmallPicture>),
}

/// A sheet's picture made small: its dots, and how many across and down.
struct SmallPicture {
    rgba: Vec<u8>,
    size: [u32; 2],
}

/// What stands on a row of the list, so that it is written again only when more of its sheet has been read.
#[derive(Component)]
pub struct SheetRow {
    parts: [Entity; 2],
    read: (bool, bool),
}

/// What is said where a sheet has no title that could be read.
const NO_TITLE: &str = "no title read";

/// The title in one string of a sheet, if it is one: a few words with what kind of drawing it is among them, as they are lettered. A sentence that
/// speaks of another sheet ("SEE FOUNDATION PLAN"), a plan's number and a code's section are not titles. With it, whether the
/// kind is one a sheet is drawn for (a plan, an elevation, a section) before a schedule, a detail or the notes that stand on it.
fn title_in(text: &str) -> Option<(String, bool)> {
    const WHOLE: [&str; 6] = ["PLAN", "PLANS", "ELEVATION", "ELEVATIONS", "SECTION", "SECTIONS"];
    const BESIDE: [&str; 12] = ["DETAIL", "DETAILS", "SCHEDULE", "SCHEDULES", "NOTES", "DIAGRAM", "DIAGRAMS", "ISOMETRIC", "ISOMETRICS", "LAYOUT", "COVER", "INDEX"];
    const ABOUT: [&str; 13] = ["SEE", "REFER", "REF", "PER", "TYP", "TYPICAL", "SHALL", "NOT", "VERIFY", "FROM", "THIS", "THESE", "SHOWN"];
    const COUNTED: [&str; 8] = ["NO", "NUMBER", "NUM", "NORTH", "CHECK", "CHECKED", "REVIEW", "DATE"];
    let mut said = text.split_whitespace().collect::<Vec<_>>().join(" ");
    // (Its letters are compared in capitals; only plain ones are changed, so a place in one is the same place in the other.)
    for label in ["SHEET TITLE:", "DRAWING TITLE:", "TITLE:"] {
        if said.to_ascii_uppercase().starts_with(label) {
            said = said[label.len()..].trim().to_string();
        }
    }
    if let Some(at) = said.to_ascii_uppercase().find("SCALE") {
        said.truncate(at);
    }
    let said = said.trim().trim_end_matches([':', '-', ',', '(']).trim();
    let upper = said.to_ascii_uppercase();
    let words: Vec<&str> = upper.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    if said.ends_with('.') || said.contains(':') || words.len() > 7 || words.iter().any(|w| ABOUT.contains(w)) {
        return None;
    }
    let at = words.iter().position(|w| WHOLE.contains(w)).or_else(|| words.iter().position(|w| BESIDE.contains(w)))?;
    let numbered = words.get(at + 1).is_some_and(|w| COUNTED.contains(w) || w.chars().all(|c| c.is_ascii_digit()) && (words[at] == "PLAN" || w.len() > 2));
    // "PLAN" alone is a word on the sheet, not which plan it is; "ELEVATIONS" alone is a title.
    let bare = words.len() == 1 && !words[0].ends_with('S');
    (!numbered && !bare).then(|| (said.to_string(), WHOLE.contains(&words[at])))
}

/// The title of a sheet, from the words lettered on it. The largest is the sheet's; of those within a fifth of the largest, a
/// plan, an elevation or a section comes before what stands beside one, and then the one nearest the lower right, where the title block is.
pub fn sheet_title(words: &[buildos_plans::Text], size: [f64; 2]) -> Option<String> {
    let found: Vec<(String, bool, &buildos_plans::Text)> = words.iter().filter_map(|t| title_in(&t.text).map(|(said, whole)| (said, whole, t))).collect();
    let largest = found.iter().map(|(_, _, t)| t.tall).fold(0.0, f64::max);
    let corner = |t: &buildos_plans::Text| t.at[0] / size[0].max(1.0) - t.at[1] / size[1].max(1.0);
    found.into_iter().filter(|(_, _, t)| t.tall >= 0.8 * largest).max_by(|a, b| a.1.cmp(&b.1).then(corner(a.2).total_cmp(&corner(b.2)))).map(|(said, _, _)| said)
}

/// A page's picture halved until another halving would leave its longer side under `SMALL_SIDE`.
fn small_picture(picture: &buildos_plans::Picture) -> SmallPicture {
    let mut size = [picture.width, picture.height];
    let (copies, _) = smaller_copies(&picture.rgba, size[0], size[1]);
    let mut at: Option<usize> = None;
    let mut next = 0;
    while size[0].max(size[1]) / 2 >= SMALL_SIDE {
        size = size.map(|v| (v / 2).max(1));
        at = Some(next);
        next += (size[0] * size[1] * 4) as usize;
    }
    SmallPicture { rgba: at.map(|from| copies[from..next].to_vec()).unwrap_or_else(|| picture.rgba.clone()), size }
}

/// Read these pages of a file one after another, each one's title and then its picture, until they are done or nobody waits for them.
fn read_sheets(file: &Path, pages: &[usize], send: &std::sync::mpsc::Sender<(usize, SheetPart)>) {
    let bytes = std::fs::read(file).unwrap_or_default();
    for page in pages {
        let title = buildos_plans::strings(&bytes, *page).ok().and_then(|words| {
            let (_, _, size) = buildos_plans::size_of(&bytes, *page).ok()?;
            sheet_title(&words, size)
        });
        if send.send((*page, SheetPart::Title(title))).is_err() {
            return;
        }
        let small = buildos_plans::read(&bytes, *page).ok().map(|p| small_picture(&p.picture));
        if send.send((*page, SheetPart::Small(small))).is_err() {
            return;
        }
    }
}

/// The page a row of the list is for: "Page 3" is 3.
fn page_of_row(name: &str) -> Option<usize> {
    name.strip_prefix("Page ")?.parse().ok()
}

/// While a plan set's pages are listed (`panels::picker` lists them): each row is given its sheet's small picture and the
/// title read from it, as they are read.
pub fn list_sheets(mut commands: Commands, doc: Res<Doc>, mut plans: ResMut<Plans>, mut images: ResMut<Assets<Image>>, fonts: Res<crate::theme::Fonts>, rows: Query<(Entity, &crate::theme::Named, Option<&SheetRow>)>) {
    let Some((crate::model::Entry::Drawing, typed)) = &doc.entry else { return };
    let Some((file, _)) = typed.rsplit_once(',') else { return };
    let file = folder_of(&doc.path).join(file.trim());
    let mut listed: Vec<usize> = rows.iter().filter_map(|(_, named, _)| page_of_row(&named.name)).collect();
    if listed.is_empty() {
        return;
    }
    listed.sort_unstable();
    let wrote = std::fs::metadata(&file).and_then(|m| m.modified()).ok();
    let held = &mut plans.bypass_change_detection().set;
    if !held.as_ref().is_some_and(|s| s.file == file && s.wrote == wrote) {
        *held = None;
    }
    let set = held.get_or_insert_with(|| SheetSet { file, wrote, sheets: HashMap::new(), waiting: None });
    let first_owed = |sheets: &HashMap<usize, Sheet>| listed.iter().copied().find(|p| !sheets.get(p).is_some_and(|s| s.small.is_some()));
    // What has come in since the last frame.
    use std::sync::mpsc::TryRecvError;
    while let Some(came) = set.waiting.as_ref().map(|w| w.lock().map_err(|_| TryRecvError::Disconnected).and_then(|r| r.try_recv())) {
        match came {
            Ok((page, SheetPart::Title(title))) => set.sheets.entry(page).or_default().title = Some(title),
            Ok((page, SheetPart::Small(small))) => {
                let shown = small.map(|s| (images.add(sheet_image(s.rgba, s.size[0], s.size[1])), s.size));
                set.sheets.entry(page).or_default().small = Some(shown);
            }
            Err(TryRecvError::Empty) => break,
            // The reader has ended. A page it did not get to the end of is the one that stopped it: it is said to be
            // unread, and the rest are read without it.
            Err(TryRecvError::Disconnected) => {
                set.waiting = None;
                if let Some(page) = first_owed(&set.sheets) {
                    let sheet = set.sheets.entry(page).or_default();
                    sheet.title.get_or_insert(None);
                    sheet.small = Some(None);
                }
            }
        }
    }
    if set.waiting.is_none() && first_owed(&set.sheets).is_some() {
        let owed: Vec<usize> = listed.iter().copied().filter(|p| !set.sheets.get(p).is_some_and(|s| s.small.is_some())).collect();
        let (send, receive) = channel();
        let file = set.file.clone();
        std::thread::spawn(move || read_sheets(&file, &owed, &send));
        set.waiting = Some(Mutex::new(receive));
    }
    // The rows, each as far as its sheet has been read.
    let blank = Sheet::default();
    for (row, named, was) in &rows {
        let Some(page) = page_of_row(&named.name) else { continue };
        let sheet = set.sheets.get(&page).unwrap_or(&blank);
        let read = (sheet.title.is_some(), sheet.small.is_some());
        if was.is_some_and(|w| w.read == read) {
            continue;
        }
        for part in was.into_iter().flat_map(|w| w.parts) {
            commands.entity(part).despawn();
        }
        let parts = [small_box(&mut commands, &fonts, sheet), title_words(&mut commands, &fonts, sheet)];
        commands.entity(row).insert(SheetRow { parts, read }).insert_children(0, &parts[..1]).add_child(parts[1]);
    }
}

/// A sheet's small picture, whole in its box, on paper with a line round it; before it is read, the box alone.
fn small_box(commands: &mut Commands, fonts: &crate::theme::Fonts, sheet: &Sheet) -> Entity {
    use crate::theme;
    let holder = Node { width: px(SMALL_BOX[0]), height: px(SMALL_BOX[1]), align_items: AlignItems::Center, justify_content: JustifyContent::Center, flex_shrink: 0.0, ..default() };
    let line = || (BackgroundColor(Color::WHITE), BorderColor::all(theme::control_edge()), Pickable::IGNORE);
    let mut e = commands.spawn((holder, Pickable::IGNORE));
    match &sheet.small {
        Some(Some((image, size))) => {
            let k = (SMALL_BOX[0] / size[0] as f32).min(SMALL_BOX[1] / size[1] as f32);
            e.with_child((Node { width: px(size[0] as f32 * k), height: px(size[1] as f32 * k), border: UiRect::all(px(1.0)), ..default() }, ImageNode::new(image.clone()), line()));
        }
        Some(None) => {
            e.with_child((theme::text(fonts, "not read", 11.0, theme::Weight::Regular, theme::ink_faint()), Pickable::IGNORE));
        }
        None => {
            e.with_child((Node { width: percent(100.0), height: percent(100.0), border: UiRect::all(px(1.0)), ..default() }, line()));
        }
    }
    e.id()
}

/// The title read from a sheet, or that none was; while it is being read, that.
fn title_words(commands: &mut Commands, fonts: &crate::theme::Fonts, sheet: &Sheet) -> Entity {
    use crate::theme;
    let (said, ink) = match &sheet.title {
        Some(Some(title)) => (title.as_str(), theme::ink()),
        Some(None) => (NO_TITLE, theme::ink_faint()),
        None => ("reading", theme::ink_faint()),
    };
    commands.spawn((Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }, Pickable::IGNORE)).with_child((theme::text(fonts, said, 12.0, theme::Weight::Regular, ink), Pickable::IGNORE)).id()
}

/// A file's path from a folder, with `..` where it has to climb.
pub fn from_folder(folder: &Path, file: &Path) -> Result<String, String> {
    use std::path::Component;
    let folder = folder.canonicalize().map_err(|e| format!("cannot find the job's folder: {e}"))?;
    let file = file.canonicalize().map_err(|e| format!("cannot find {}: {e}", file.display()))?;
    let (a, b): (Vec<Component>, Vec<Component>) = (folder.components().collect(), file.components().collect());
    let shared = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let mut out = PathBuf::new();
    for _ in shared..a.len() {
        out.push("..");
    }
    for part in &b[shared..] {
        out.push(part);
    }
    out.to_str().map(str::to_string).ok_or_else(|| "the plan file's path is not text this program can keep".to_string())
}

/// A file dropped on the window is a plan to lay under the storey on show.
pub fn dropped(mut doc: ResMut<Doc>, mut drops: MessageReader<FileDragAndDrop>) {
    for drop in drops.read() {
        if let FileDragAndDrop::DroppedFile { path_buf, .. } = drop {
            if let Some(file) = path_buf.to_str() {
                crate::bring::dropped(&mut doc, file);
            }
        }
    }
}

/// The drawing a pick on the plan is on: the last one laid under the storey whose page,
/// as shown, holds the point.
pub fn under(doc: &mut Doc, storey: &str, at: [f64; 2]) -> Option<Laid> {
    laid(&mut doc.job).into_iter().rfind(|l| l.storey == storey && l.holds(at))
}

/// How something drawn at a place on a storey is entered. On a drawing it is traced:
/// Assumed, and saying which drawing, the one the place is on (the last laid, where two
/// lie over one another). Off every sheet it is drawn in the window. While any drawing
/// under the storey has no scale, nothing is drawn on the storey at all.
pub fn source_for(doc: &mut Doc, storey: &str, at: [f64; 2]) -> Result<String, String> {
    let here: Vec<Laid> = laid(&mut doc.job).into_iter().filter(|l| l.storey == storey).collect();
    if let Some(l) = here.iter().find(|l| l.drawing.feet_per_unit().is_none()) {
        return Err(format!("{} has no scale: set it from one dimension before tracing over it", l.name));
    }
    match here.iter().rev().find(|l| l.holds(at)) {
        Some(l) => world_plans::traced_from(&mut doc.job, &l.path),
        None => Ok(crate::model::SOURCE.to_string()),
    }
}

/// Each dark point of a picture made `r` dots thicker each way.
fn thicken(rgba: &mut [u8], width: usize, height: usize, r: usize) {
    if r == 0 {
        return;
    }
    // One stamp for each dot: at its upper left corner.
    let is_dark = |rgba: &[u8], x: usize, y: usize| rgba[(y * width + x) * 4] < 128;
    let dark: Vec<(usize, usize)> = (0..height).flat_map(|y| (0..width).map(move |x| (x, y))).filter(|(x, y)| is_dark(rgba, *x, *y) && (*x == 0 || !is_dark(rgba, x - 1, *y)) && (*y == 0 || !is_dark(rgba, *x, y - 1))).collect();
    for (x, y) in dark {
        for yy in y.saturating_sub(r)..=(y + r).min(height - 1) {
            for xx in x.saturating_sub(r)..=(x + r).min(width - 1) {
                let at = (yy * width + xx) * 4;
                rgba[at..at + 3].copy_from_slice(&[40, 40, 40]);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// A wall traced over a scan, set by its face (DECISIONS.md call 190)
//
// A scan shows the face of a wall, not its centre. The clicks of a wall are carried to the faces the
// scan's sheet shows (`SheetFace`, from `Read::faces`), and the wall is laid with its centre half its
// thickness to the side away from the room, or, where the sheet shows both faces of it, between them.
// What a line of clicks becomes when carried out is `buildos_world::editing::carry::carried_out`; what
// is here is which face each stretch of the clicks is on, and where two faces meet.
// ---------------------------------------------------------------------------------------------

type P2 = [f64; 2];

/// A click is on a face when it lies within this many feet of the face's line. Assumed (the lead's call
/// 190 reads a face to 1/16 in on a made-up scan and a real phone scan is out by a few inches).
pub const ON_FACE_FT: f64 = 0.25;
/// Two faces that cross within this many feet of the click that joins them are one corner, and the click
/// is carried to where they cross. Assumed.
pub const CORNER_REACH_FT: f64 = 1.5;
/// Two stretches whose faces run nearer parallel than this (the sine of the angle between them) are not a
/// corner. About 10 degrees. Assumed.
pub const NOT_PARALLEL: f64 = 0.17;

/// A face of a scan's sheet, laid on the plan in feet.
#[derive(Clone, Debug, PartialEq)]
pub struct SheetFace {
    /// From its west end to its east, or from its south end to its north.
    pub line: [P2; 2],
    /// Some(true): the room is to the left of `line[0]` to `line[1]`; Some(false): to its right; None: the
    /// sheet cannot tell.
    pub room: Option<bool>,
    /// The other face of the same wall: its place in the list of faces and how far apart the two are, in feet.
    pub pair: Option<(usize, f64)>,
}

/// The faces of one scan's sheet, on the plan.
#[derive(Clone, Debug, PartialEq)]
pub struct SheetFaces {
    /// The drawing's path and its name.
    pub path: String,
    pub name: String,
    pub faces: Vec<SheetFace>,
}

/// A drawing's faces laid on the plan, if it is a scan's.
pub fn sheet_faces(l: &Laid, read: &Read) -> Option<SheetFaces> {
    if !l.drawing.file.source.starts_with("scan ") {
        return None;
    }
    let (k, _) = l.shown();
    let faces = read.faces.iter().map(|f| SheetFace { line: [l.on_plan(f.line[0]), l.on_plan(f.line[1])], room: f.room, pair: f.pair.map(|(j, gap)| (j, gap * k)) }).collect();
    Some(SheetFaces { path: l.path.clone(), name: l.name.clone(), faces })
}

/// How near a wall's center line the end of another comes, past half that wall, and still meets it, in feet. The finder
/// runs a wall's center line to the center line of the wall it meets. Assumed.
const MEETS_FT: f64 = 0.05;

/// The faces of the walls found on a drawn plan, on the plan in feet: two to a wall, each as long as it is drawn. At a
/// corner the outside face runs on to the outside of the wall it meets and the inside one stops at its inside; where a wall
/// ends on another, both stop at that wall. A face's `room` is the side its wall's body is not on.
pub fn drawn_faces(walls: &[buildos_plans::drawn::Wall]) -> Vec<SheetFace> {
    let mut out = Vec::new();
    for (i, w) in walls.iter().enumerate() {
        let u = unit(w.from, w.to);
        let left = [-u[1], u[0]];
        for side in [1.0, -1.0] {
            let half = w.thickness / 2.0;
            let mut line = [w.from, w.to].map(|p| [p[0] + left[0] * half * side, p[1] + left[1] * half * side]);
            for (end, node, way) in [(0, w.from, -1.0), (1, w.to, 1.0)] {
                let met = walls.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, o)| o).find(|o| {
                    let (v, long) = (unit(o.from, o.to), o.length());
                    let (along, across) = (dot(sub(node, o.from), v), cross(v, sub(node, o.from)).abs());
                    cross(u, v).abs() >= NOT_PARALLEL && across <= o.thickness / 2.0 + MEETS_FT && along >= -half - MEETS_FT && along <= long + half + MEETS_FT
                });
                let Some(o) = met else { continue };
                // The wall met goes on past this one on this face's side: the face stops at it. It does not: this is the outside
                // of a corner, and the face runs on to the far side of it.
                let goes_on = [o.from, o.to].iter().any(|p| dot(sub(*p, node), left) * side > half + MEETS_FT);
                let v = unit(o.from, o.to);
                let (n, off) = ([-v[1], v[0]], o.thickness / 2.0 * if goes_on { -1.0 } else { 1.0 });
                // Which of the wall's two faces is the far one, going the way this wall runs out at this end.
                let far = if dot(n, u) * way >= 0.0 { off } else { -off };
                let theirs = [o.from, o.to].map(|p| [p[0] + n[0] * far, p[1] + n[1] * far]);
                if let Some(x) = meet(line, theirs) {
                    line[end] = x;
                }
            }
            // The body is to the right of the left-hand face, and to the left of the other.
            out.push(SheetFace { line, room: Some(side > 0.0), pair: None });
        }
    }
    out
}

/// Whether a drawing is a scan's sheet.
pub fn is_scan(l: &Laid) -> bool {
    l.drawing.file.source.starts_with("scan ")
}

fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn dot(a: P2, b: P2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
fn cross(a: P2, b: P2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn len(a: P2) -> f64 {
    a[0].hypot(a[1])
}
fn unit(a: P2, b: P2) -> P2 {
    let d = sub(b, a);
    let n = len(d);
    if n == 0.0 {
        [1.0, 0.0]
    } else {
        [d[0] / n, d[1] / n]
    }
}

impl SheetFace {
    fn dir(&self) -> P2 {
        unit(self.line[0], self.line[1])
    }
    /// How far a point lies to the left of the face's line (minus: to its right).
    fn left_of(&self, p: P2) -> f64 {
        cross(self.dir(), sub(p, self.line[0]))
    }
    /// A point carried square onto the face's line.
    fn onto(&self, p: P2) -> P2 {
        let d = self.dir();
        let t = dot(sub(p, self.line[0]), d);
        [self.line[0][0] + d[0] * t, self.line[0][1] + d[1] * t]
    }
    /// How far along the face's line, from its first end, a point lies.
    fn along(&self, p: P2) -> f64 {
        dot(sub(p, self.line[0]), self.dir())
    }
    fn length(&self) -> f64 {
        len(sub(self.line[1], self.line[0]))
    }
    /// How far a point is from the face itself (its ends count), in feet.
    pub fn distance(&self, p: P2) -> f64 {
        let t = self.along(p).clamp(0.0, self.length());
        let d = self.dir();
        len(sub(p, [self.line[0][0] + d[0] * t, self.line[0][1] + d[1] * t]))
    }
}

/// The free ends of a line of walls laid over a drawn plan carried on to the walls that stand (`walls`: each its line and
/// its thickness): where a wall was laid thinner than the plan draws it, a partition clicked to the line drawn stops short
/// of it, and is run on to its face. No farther than `TEE_REACH_FT`.
pub fn run_on_to_the_walls(lines: &mut [[P2; 2]], walls: &[([P2; 2], f64)]) {
    let last = lines.len().saturating_sub(1);
    for (i, end) in [(0, 0), (last, 1)] {
        let Some(line) = lines.get(i).copied() else { return };
        let (e, d) = (line[end], unit(line[1 - end], line[end]));
        let gap = walls
            .iter()
            .filter_map(|(o, thick)| {
                let v = unit(o[0], o[1]);
                let s = cross(d, v);
                if s.abs() < NOT_PARALLEL {
                    return None;
                }
                let on = cross(sub(o[0], e), v) / s;
                let along = dot(sub([e[0] + d[0] * on, e[1] + d[1] * on], o[0]), v);
                let short = on - thick / 2.0 / s.abs();
                (short > 1.0e-6 && short <= TEE_REACH_FT && along >= -thick / 2.0 && along <= len(sub(o[1], o[0])) + thick / 2.0).then_some(short)
            })
            .min_by(f64::total_cmp);
        if let Some(short) = gap {
            lines[i][end] = [e[0] + d[0] * short, e[1] + d[1] * short];
        }
    }
}

/// The ends of a line of walls that were clicked past the middle of a wall that stands, on its far face say, brought back to
/// its middle: a partition clicked from a plan's outside line to the other stops in the walls and does not stand through
/// them (call 487).
pub fn stop_in_the_walls(lines: &mut [[P2; 2]], walls: &[([P2; 2], f64)]) {
    let last = lines.len().saturating_sub(1);
    for (i, end) in [(0, 0), (last, 1)] {
        let Some(line) = lines.get(i).copied() else { return };
        let (e, d) = (line[end], unit(line[1 - end], line[end]));
        let past = walls
            .iter()
            .filter_map(|(o, thick)| {
                let v = unit(o[0], o[1]);
                let s = cross(d, v);
                if s.abs() < NOT_PARALLEL {
                    return None;
                }
                let back = -cross(sub(o[0], e), v) / s;
                let along = dot(sub([e[0] - d[0] * back, e[1] - d[1] * back], o[0]), v);
                (back > 1.0e-6 && back <= thick / 2.0 / s.abs() + MEETS_FT && along >= -thick / 2.0 && along <= len(sub(o[1], o[0])) + thick / 2.0).then_some(back)
            })
            .max_by(f64::total_cmp);
        if let Some(back) = past.filter(|back| *back < len(sub(line[1], line[0]))) {
            lines[i][end] = [e[0] - d[0] * back, e[1] - d[1] * back];
        }
    }
}

/// Whether a click lies on a face of the sheet.
pub fn on_a_face(faces: &[SheetFace], p: P2) -> bool {
    faces.iter().any(|f| f.distance(p) <= ON_FACE_FT)
}

/// The face the stretch from `p` to `q` runs along: both its ends lie within `ON_FACE_FT` of the face's
/// line and one of them over the face itself. Of those, the nearest, then the longer.
fn face_of_stretch(faces: &[SheetFace], p: P2, q: P2) -> Option<usize> {
    let mut best: Option<(usize, f64, f64)> = None;
    for (i, f) in faces.iter().enumerate() {
        // Where the sheet shows both faces of a wall, a click on either is on the wall.
        let other = f.pair.and_then(|(j, _)| faces.get(j));
        let off = |x: P2| other.map_or(f.left_of(x).abs(), |o| f.left_of(x).abs().min(o.left_of(x).abs()));
        let (dp, dq) = (off(p), off(q));
        if dp > ON_FACE_FT || dq > ON_FACE_FT {
            continue;
        }
        let over = |t: f64| t >= -ON_FACE_FT && t <= f.length() + ON_FACE_FT;
        if !(over(f.along(p)) || over(f.along(q))) {
            continue;
        }
        let (near, long) = (dp + dq, f.length());
        // Nearer by more than a half inch; then the longer.
        let better = match best {
            None => true,
            Some((_, n, l)) => near < n - 0.04 || (near <= n + 0.04 && long > l),
        };
        if better {
            best = Some((i, near, long));
        }
    }
    best.map(|b| b.0)
}

/// How much of the stretch from `p` to `q` has no face of the sheet beside it, in feet: its length less what the
/// faces it runs along cover of it. A face is one the stretch runs along as `face_of_stretch` takes it (both ends within
/// `ON_FACE_FT` of its line, or of its pair's); what it covers is where it lies along the stretch. A doorway in a
/// partition is such a gap, and so is a stretch the scanner did not see (call 193, F).
pub fn bare_length(faces: &[SheetFace], p: P2, q: P2) -> f64 {
    let total = len(sub(q, p));
    if total < 1e-9 {
        return 0.0;
    }
    let mut spans: Vec<[f64; 2]> = Vec::new();
    for f in faces {
        let other = f.pair.and_then(|(j, _)| faces.get(j));
        let off = |x: P2| other.map_or(f.left_of(x).abs(), |o| f.left_of(x).abs().min(o.left_of(x).abs()));
        if off(p) > ON_FACE_FT || off(q) > ON_FACE_FT {
            continue;
        }
        // The face's two ends along the stretch, as fractions of it.
        let (ap, aq) = (f.along(p), f.along(q));
        if (aq - ap).abs() < 1e-9 {
            continue;
        }
        let (u0, u1) = ((0.0 - ap) / (aq - ap), (f.length() - ap) / (aq - ap));
        let (lo, hi) = (u0.min(u1).max(0.0), u0.max(u1).min(1.0));
        if hi > lo {
            spans.push([lo, hi]);
        }
    }
    spans.sort_by(|x, y| x[0].total_cmp(&y[0]));
    let (mut covered, mut reach) = (0.0, 0.0_f64);
    for [lo, hi] in spans {
        let lo = lo.max(reach);
        if hi > lo {
            covered += hi - lo;
            reach = hi;
        }
    }
    (total * (1.0 - covered)).max(0.0)
}

/// Where two faces' lines cross, if they are not parallel.
fn crossing(a: &SheetFace, b: &SheetFace) -> Option<P2> {
    let (da, db) = (a.dir(), b.dir());
    let s = cross(da, db);
    if s.abs() < NOT_PARALLEL {
        return None;
    }
    let t = cross(sub(b.line[0], a.line[0]), db) / s;
    Some([a.line[0][0] + da[0] * t, a.line[0][1] + da[1] * t])
}

/// How far, in feet, a line's free end may be carried to meet another face (a partition's end that the scan
/// stops short of the wall it meets). Assumed.
pub const TEE_REACH_FT: f64 = 0.6;

/// Where the end of a stretch on face `f`, at `p`, meets another face that crosses it: the crossing of
/// `f`'s line with the nearest face that is not parallel to it (nor its own pair), if that crossing lies on
/// that face and within `TEE_REACH_FT` of `p`.
fn tee(faces: &[SheetFace], f: usize, own: SheetFace, p: P2) -> Option<P2> {
    let own = &own;
    let mut best: Option<(f64, P2)> = None;
    for (g, other) in faces.iter().enumerate() {
        if g == f || own.pair.is_some_and(|(j, _)| j == g) {
            continue;
        }
        let Some(x) = crossing(own, other) else { continue };
        let reach = len(sub(x, p));
        // On the other face itself, to a few inches past its ends.
        let on_it = other.along(x) >= -ON_FACE_FT && other.along(x) <= other.length() + ON_FACE_FT;
        if on_it && reach <= TEE_REACH_FT && best.is_none_or(|b| reach < b.0) {
            best = Some((reach, x));
        }
    }
    best.map(|b| b.1)
}

/// Where two lines (each by its two points) meet, if they are not parallel.
fn meet(a: [P2; 2], b: [P2; 2]) -> Option<P2> {
    let (da, db) = (unit(a[0], a[1]), unit(b[0], b[1]));
    let s = cross(da, db);
    if s.abs() < NOT_PARALLEL {
        return None;
    }
    let t = cross(sub(b[0], a[0]), db) / s;
    Some([a[0][0] + da[0] * t, a[0][1] + da[1] * t])
}

/// What the sheet showed for one stretch of the clicks.
#[derive(Clone, Debug, PartialEq)]
pub enum Seen {
    /// The stretch is on one face. `room`: which side the room is on, as seen running along the
    /// stretch (Some(true): to its left); None where the sheet cannot tell.
    Face { room: Option<bool> },
    /// No face is near, and the line clicked is itself the face the wall is laid by (call 487).
    Line,
    /// The stretch is on a face and the sheet shows the wall's other face too, this far apart in feet.
    Both { gap: f64 },
    /// No face is near: the stretch stays where the hand put it.
    Nothing,
}

/// A line of clicks laid by the faces under it.
#[derive(Clone, Debug, PartialEq)]
pub struct ByFace {
    /// The centre line of the wall of each stretch of the clicks (a ring's last runs back to its first).
    pub lines: Vec<[P2; 2]>,
    pub seen: Vec<Seen>,
    /// The side the bodies lie on, for each stretch that has one: true is the left of the way it runs.
    pub body_left: Vec<Option<bool>>,
}

/// `clicks` (a line of them, or with `closed` a ring) laid by the faces: each stretch carried onto the
/// face it runs along, each corner where two faces cross, and then out by half the `thickness` to the
/// side away from the room (to the other side with `flip`), or, where both faces of a wall are shown,
/// to between them. A stretch with no face under it is as clicked. One line of stretches carried the
/// same way is carried out together, so that each corner is where the two walls' faces meet.
#[cfg(test)]
pub fn by_face(clicks: &[P2], closed: bool, faces: &[SheetFace], thickness: f64, flip: bool) -> ByFace {
    by_face_or_line(clicks, closed, faces, thickness, flip, None)
}

/// The same, and with `body_left` a stretch with no face under it is laid by the line clicked, as its face (call 487): the
/// wall's body to the left of the way it runs, or to its right (to the other side with `flip`).
pub fn by_face_or_line(clicks: &[P2], closed: bool, faces: &[SheetFace], thickness: f64, flip: bool, body_left: Option<bool>) -> ByFace {
    let n = clicks.len();
    if n < 2 {
        return ByFace { lines: Vec::new(), seen: Vec::new(), body_left: Vec::new() };
    }
    let closed = closed && n >= 3;
    let stretches = if closed { n } else { n.saturating_sub(1) };
    let at = |i: usize| clicks[i % n];
    let mut on: Vec<Option<usize>> = (0..stretches).map(|i| face_of_stretch(faces, at(i), at(i + 1))).collect();
    // The line clicked, where it is the face, is one more face beside the sheet's, its body on the side said.
    let shown = faces.len();
    let mut faces = faces.to_vec();
    if let Some(left) = body_left {
        for (i, found) in on.iter_mut().enumerate().filter(|(_, f)| f.is_none()) {
            faces.push(SheetFace { line: [at(i), at(i + 1)], room: Some(!left), pair: None });
            *found = Some(faces.len() - 1);
        }
    }
    let faces = &faces[..];
    // Where each stretch starts and ends: carried onto its face's line, and at a corner where the face
    // before and the face after cross near the click.
    let mut start: Vec<P2> = (0..stretches).map(|i| on[i].map_or(at(i), |f| faces[f].onto(at(i)))).collect();
    let mut end: Vec<P2> = (0..stretches).map(|i| on[i].map_or(at(i + 1), |f| faces[f].onto(at(i + 1)))).collect();
    let mut joined = vec![false; stretches];
    for j in 0..n {
        // The corner at click j: between stretch j-1 and stretch j.
        let (before, after) = if j == 0 { (if closed { Some(stretches - 1) } else { None }, 0) } else if j == n - 1 && !closed { (Some(j - 1), usize::MAX) } else { (Some(j - 1), j) };
        let (Some(b), true) = (before, after != usize::MAX) else { continue };
        let (Some(fb), Some(fa)) = (on[b], on[after]) else { continue };
        if fb == fa {
            // One face all the way: the stretches meet on its line.
            let m = faces[fb].onto(at(j));
            end[b] = m;
            start[after] = m;
            joined[b] = true;
            continue;
        }
        if let Some(x) = crossing(&faces[fb], &faces[fa]) {
            if len(sub(x, at(j))) <= CORNER_REACH_FT {
                end[b] = x;
                start[after] = x;
                joined[b] = true;
                continue;
            }
        }
        // Faces that do not cross near the click: the two ends are as near as they are; where they are
        // within a few inches of one another (a face cut by a doorway), they are one point.
        if len(sub(end[b], start[after])) <= 0.05 {
            let m = [(end[b][0] + start[after][0]) / 2.0, (end[b][1] + start[after][1]) / 2.0];
            end[b] = m;
            start[after] = m;
            joined[b] = true;
        }
    }
    // The free ends of a line of clicks that run to a wall the scan stops short of are carried to it.
    if !closed {
        if let Some(f) = on[0] {
            if let Some(x) = tee(&faces[..shown], f, faces[f].clone(), start[0]) {
                start[0] = x;
            }
        }
        if let Some(f) = on[stretches - 1] {
            if let Some(x) = tee(&faces[..shown], f, faces[f].clone(), end[stretches - 1]) {
                end[stretches - 1] = x;
            }
        }
    }
    // The way each stretch is carried: by how much, and to which side.
    let mut seen = Vec::with_capacity(stretches);
    let mut carry: Vec<(f64, bool)> = Vec::with_capacity(stretches);
    let mut body_left = Vec::with_capacity(stretches);
    for i in 0..stretches {
        let Some(f) = on[i] else {
            seen.push(Seen::Nothing);
            carry.push((0.0, true));
            body_left.push(None);
            continue;
        };
        let face = &faces[f];
        let run = unit(start[i], end[i]);
        // Whether the face's own way of running is this stretch's.
        let same = dot(face.dir(), run) >= 0.0;
        if let Some((g, gap)) = face.pair.filter(|(g, _)| *g < faces.len()) {
            // The centre goes between the two faces: half the distance toward the other.
            let middle = [(faces[g].line[0][0] + faces[g].line[1][0]) / 2.0, (faces[g].line[0][1] + faces[g].line[1][1]) / 2.0];
            let toward_left = face.left_of(middle) > 0.0;
            let left = if same { toward_left } else { !toward_left };
            seen.push(Seen::Both { gap });
            carry.push((gap / 2.0, left));
            body_left.push(None);
        } else {
            let room_left = face.room.map(|r| if same { r } else { !r });
            // The body is on the side away from the room; where the sheet cannot tell, to the right of the
            // way the stretch runs (outward of a ring clicked counter-clockwise).
            let left = !room_left.unwrap_or(true) != flip;
            seen.push(if f < shown { Seen::Face { room: room_left } } else { Seen::Line });
            carry.push((thickness / 2.0, left));
            body_left.push(Some(left));
        }
    }
    // One line of stretches that meet end to end and are carried the same way is carried out together.
    let together = stretches >= 2 && (0..if closed { stretches } else { stretches - 1 }).all(|i| joined[i]) && carry.iter().all(|c| (c.0 - carry[0].0).abs() < 1e-9 && c.1 == carry[0].1) && carry[0].0 > 0.0;
    if together {
        let mut ring: Vec<P2> = (0..stretches).map(|i| start[i]).collect();
        if !closed {
            ring.push(end[stretches - 1]);
        }
        let out = buildos_world::editing::carry::carried_out(&ring, carry[0].0, carry[0].1, closed);
        let wanted = if closed { stretches } else { stretches + 1 };
        if out.len() == wanted {
            let lines = (0..stretches).map(|i| [out[i], out[(i + 1) % out.len()]]).collect();
            return ByFace { lines, seen, body_left };
        }
    }
    let mut lines: Vec<[P2; 2]> = (0..stretches)
        .map(|i| {
            let (by, left) = carry[i];
            let two = buildos_world::editing::carry::carried_out(&[start[i], end[i]], by, left, false);
            if two.len() == 2 { [two[0], two[1]] } else { [start[i], end[i]] }
        })
        .collect();
    // Stretches carried by different amounts, or to different sides, or beside one the sheet shows no face of:
    // each corner is still where the two walls' own lines meet.
    let reach = 4.0 * carry.iter().fold(0.0_f64, |m, c| m.max(c.0)) + 0.3;
    let corners = if closed { stretches } else { stretches - 1 };
    for b in 0..corners {
        let a = (b + 1) % stretches;
        match (on[b].is_some(), on[a].is_some()) {
            (true, true) if joined[b] => {
                if let Some(x) = meet(lines[b], lines[a]) {
                    if len(sub(x, lines[b][1])) <= reach && len(sub(x, lines[a][0])) <= reach {
                        lines[b][1] = x;
                        lines[a][0] = x;
                    }
                }
            }
            // A stretch with no face beside one that has: it runs to where that wall's line ends.
            (true, false) if len(sub(lines[b][1], lines[a][0])) <= reach => lines[a][0] = lines[b][1],
            (false, true) if len(sub(lines[b][1], lines[a][0])) <= reach => lines[b][1] = lines[a][0],
            _ => {}
        }
    }
    ByFace { lines, seen, body_left }
}

#[cfg(test)]
mod by_face_tests {
    use super::*;

    /// A plan 40 ft by 26 ft outside, 6 in walls, a partition whose lines are 15.5 and 16 ft east, as its twelve lines at 18
    /// points to the foot: the finder's five walls have ten faces, and they are the lines drawn. The outside ones run corner
    /// to corner, and the two walls the partition ends on have one inside face each, 0.5 to 39.5, across its end.
    #[test]
    fn the_walls_found_on_a_drawn_plan_have_the_faces_it_draws() {
        let l = [[0.0, 0.0, 40.0, 0.0], [40.0, 0.0, 40.0, 26.0], [40.0, 26.0, 0.0, 26.0], [0.0, 26.0, 0.0, 0.0], [0.5, 0.5, 15.5, 0.5], [15.5, 0.5, 15.5, 25.5], [15.5, 25.5, 0.5, 25.5], [0.5, 25.5, 0.5, 0.5], [16.0, 0.5, 39.5, 0.5], [39.5, 0.5, 39.5, 25.5], [39.5, 25.5, 16.0, 25.5], [16.0, 25.5, 16.0, 0.5]];
        let page: Vec<[P2; 2]> = l.iter().map(|v| [[180.0 + 18.0 * v[0], 180.0 + 18.0 * v[1]], [180.0 + 18.0 * v[2], 180.0 + 18.0 * v[3]]]).collect();
        let found = buildos_plans::drawn::find(&page, Some(1.0 / 18.0), [1224.0, 792.0], [-10.0, -10.0]);
        let mut got: Vec<[i64; 4]> = drawn_faces(&found.walls)
            .iter()
            .map(|f| {
                let mut ends = f.line.map(|p| [(p[0] * 100.0).round() as i64, (p[1] * 100.0).round() as i64]);
                ends.sort();
                [ends[0][0], ends[0][1], ends[1][0], ends[1][1]]
            })
            .collect();
        got.sort();
        let mut want = vec![[0, 0, 4000, 0], [0, 2600, 4000, 2600], [0, 0, 0, 2600], [4000, 0, 4000, 2600], [50, 50, 3950, 50], [50, 2550, 3950, 2550], [50, 50, 50, 2550], [3950, 50, 3950, 2550], [1550, 50, 1550, 2550], [1600, 50, 1600, 2550]];
        want.sort();
        assert_eq!(got, want);
        // The side away from each wall's body: the outside of the south wall is south of its line.
        let south = drawn_faces(&found.walls).into_iter().find(|f| f.line.iter().all(|p| p[1].abs() < 0.01)).expect("the south wall's outside");
        let south_is_left = south.dir()[0] < 0.0;
        assert_eq!(south.room, Some(south_is_left));
    }

    /// A partition's ends 2 in short of the walls that stand are run on to their faces; one 1 ft short is left.
    #[test]
    fn a_free_end_runs_on_to_a_wall_a_little_past_it() {
        let walls = [([[0.0, 0.0], [40.0, 0.0]], 1.0 / 3.0), ([[0.0, 27.0], [40.0, 27.0]], 1.0 / 3.0)];
        let mut lines = vec![[[15.0, 1.0 / 3.0], [15.0, 25.5]]];
        run_on_to_the_walls(&mut lines, &walls);
        assert!((lines[0][0][1] - 1.0 / 6.0).abs() < 1e-9 && (lines[0][1][1] - 25.5).abs() < 1e-9, "{lines:?}");
    }

    fn face(a: P2, b: P2, room: Option<bool>) -> SheetFace {
        SheetFace { line: [a, b], room, pair: None }
    }

    /// The house of demos/tracew.sh as a scan's sheet shows it: 30 by 16 ft inside, the four outside
    /// walls one face each (seen from indoors), a partition with both faces, 4 1/2 in apart, 18 ft in.
    fn house() -> Vec<SheetFace> {
        let mut f = vec![
            face([0.0, 0.0], [30.0, 0.0], Some(true)),
            face([30.0, 0.0], [30.0, 16.0], Some(true)),
            face([0.0, 16.0], [30.0, 16.0], Some(false)),
            face([0.0, 0.0], [0.0, 16.0], Some(false)),
            // The partition's faces stop 2 in short of the walls they meet: the scan sees nothing in the corner.
            face([17.8125, 0.2], [17.8125, 15.8], Some(false)),
            face([18.1875, 0.2], [18.1875, 15.8], Some(true)),
        ];
        f[4].pair = Some((5, 0.375));
        f[5].pair = Some((4, 0.375));
        f
    }

    fn close(a: P2, b: P2) -> bool {
        (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6
    }

    #[test]
    fn the_outside_walls_are_carried_out_by_half_the_type() {
        // Four clicks a few inches off the faces' ends, then back to the first.
        let clicks = [[0.0, 0.1], [29.9, 0.0], [30.0, 15.9], [0.1, 16.0]];
        let laid = by_face(&clicks, true, &house(), 0.5, false);
        assert_eq!(laid.lines.len(), 4);
        let corners = [[-0.25, -0.25], [30.25, -0.25], [30.25, 16.25], [-0.25, 16.25]];
        for (i, line) in laid.lines.iter().enumerate() {
            assert!(close(line[0], corners[i]) && close(line[1], corners[(i + 1) % 4]), "wall {i}: {line:?}");
        }
        assert!(laid.seen.iter().all(|s| matches!(s, Seen::Face { room: Some(true) })), "{:?}", laid.seen);
        // 30.5 + 16.5 + 30.5 + 16.5
        let length: f64 = laid.lines.iter().map(|l| (l[1][0] - l[0][0]).hypot(l[1][1] - l[0][1])).sum();
        assert!((length - 94.0).abs() < 1e-9, "{length}");
    }

    #[test]
    fn the_other_side_puts_the_bodies_inside() {
        let clicks = [[0.0, 0.0], [30.0, 0.0], [30.0, 16.0], [0.0, 16.0]];
        let laid = by_face(&clicks, true, &house(), 0.5, true);
        let corners = [[0.25, 0.25], [29.75, 0.25], [29.75, 15.75], [0.25, 15.75]];
        for (i, line) in laid.lines.iter().enumerate() {
            assert!(close(line[0], corners[i]) && close(line[1], corners[(i + 1) % 4]), "wall {i}: {line:?}");
        }
    }

    #[test]
    fn the_same_ring_clicked_clockwise_is_carried_out_too() {
        // The body is away from the room whichever way the hand goes round.
        let clicks = [[0.0, 0.0], [0.0, 16.0], [30.0, 16.0], [30.0, 0.0]];
        let laid = by_face(&clicks, true, &house(), 0.5, false);
        let corners = [[-0.25, -0.25], [-0.25, 16.25], [30.25, 16.25], [30.25, -0.25]];
        for (i, line) in laid.lines.iter().enumerate() {
            assert!(close(line[0], corners[i]) && close(line[1], corners[(i + 1) % 4]), "wall {i}: {line:?}");
        }
    }

    #[test]
    fn a_partition_goes_between_its_two_faces_from_either_face() {
        for x in [17.8125, 18.1875] {
            for flip in [false, true] {
                // Clicked south to north, and north to south.
                let up = by_face(&[[x, 0.2], [x, 15.8]], false, &house(), 0.375, flip);
                assert!(close(up.lines[0][0], [18.0, 0.0]) && close(up.lines[0][1], [18.0, 16.0]), "{:?}", up.lines);
                assert_eq!(up.seen, vec![Seen::Both { gap: 0.375 }]);
                let down = by_face(&[[x, 15.8], [x, 0.2]], false, &house(), 0.375, flip);
                assert!(close(down.lines[0][0], [18.0, 16.0]) && close(down.lines[0][1], [18.0, 0.0]), "{:?}", down.lines);
            }
        }
    }

    #[test]
    fn a_partition_clicked_on_one_face_at_one_end_and_the_other_at_the_other() {
        let laid = by_face(&[[17.8125, 0.2], [18.1875, 15.8]], false, &house(), 0.375, false);
        assert!(close(laid.lines[0][0], [18.0, 0.0]) && close(laid.lines[0][1], [18.0, 16.0]), "{:?}", laid.lines);
    }

    #[test]
    fn a_ring_with_one_side_the_sheet_shows_no_face_of_still_meets_at_its_corners() {
        // The west wall's face is not seen (a wardrobe stands in front of it).
        let mut faces = house();
        faces.remove(3);
        let clicks = [[0.0, 0.0], [30.0, 0.0], [30.0, 16.0], [0.0, 16.0]];
        let laid = by_face(&clicks, true, &faces, 0.5, false);
        assert_eq!(laid.seen[3], Seen::Nothing, "{:?}", laid.seen);
        for i in 0..4 {
            assert!(close(laid.lines[i][1], laid.lines[(i + 1) % 4][0]), "wall {i} meets wall {}: {:?}", (i + 1) % 4, laid.lines);
        }
        // The three seen sides are carried out 3 in and their corners are where their lines meet.
        assert!(close(laid.lines[0][1], [30.25, -0.25]) && close(laid.lines[1][1], [30.25, 16.25]), "{:?}", laid.lines);
        // The unseen side stays on the line clicked, from end to end of its neighbours.
        assert!((laid.lines[3][0][0] - 0.0).abs() < 1e-6 && (laid.lines[3][1][0] - 0.0).abs() < 1e-6, "{:?}", laid.lines);
    }

    #[test]
    fn a_click_with_no_face_near_stays_where_it_was_put() {
        let clicks = [[9.0, 3.0], [12.0, 3.0]];
        let laid = by_face(&clicks, false, &house(), 0.5, false);
        assert_eq!(laid.seen, vec![Seen::Nothing]);
        assert!(close(laid.lines[0][0], [9.0, 3.0]) && close(laid.lines[0][1], [12.0, 3.0]));
        assert!(!on_a_face(&house(), [9.0, 3.0]));
        assert!(on_a_face(&house(), [9.0, 0.05]));
    }

    #[test]
    fn a_sheet_that_cannot_tell_the_room_is_laid_to_the_right_and_says_so() {
        let faces = vec![face([0.0, 0.0], [30.0, 0.0], None)];
        let laid = by_face(&[[0.0, 0.0], [30.0, 0.0]], false, &faces, 0.5, false);
        assert_eq!(laid.seen, vec![Seen::Face { room: None }]);
        assert!(close(laid.lines[0][0], [0.0, -0.25]), "{:?}", laid.lines);
    }

    #[test]
    fn one_face_cut_by_a_doorway_is_still_one_wall() {
        // A south wall seen in two pieces with a 3 ft doorway between, traced across it in two clicks.
        let faces = vec![face([0.0, 0.0], [10.0, 0.0], Some(true)), face([13.0, 0.0], [30.0, 0.0], Some(true))];
        let laid = by_face(&[[0.0, 0.0], [30.0, 0.0]], false, &faces, 0.5, false);
        assert!(close(laid.lines[0][0], [0.0, -0.25]) && close(laid.lines[0][1], [30.0, -0.25]), "{:?}", laid.lines);
    }

    /// A sheet the page reader shrank: the dots to the foot are the picture's own, and what is read comes back
    /// in the page's units (call 190).
    #[test]
    fn a_sheet_that_was_shrunk_gives_its_faces_in_the_pages_units() {
        // The page is 8192 by 2048 dots at 48 to the foot; the picture the reader made of it is half that.
        let (pw, ph) = (4096u32, 1024u32);
        let mut rgba = vec![255u8; (pw * ph * 4) as usize];
        // A band of points 8 rows deep, rows 500 to 507 from the top, from dot 100 to dot 2100.
        for y in 500..508 {
            for x in 100..2100 {
                let at = ((y * pw + x) * 4) as usize;
                rgba[at..at + 4].copy_from_slice(&[100, 100, 100, 255]);
            }
        }
        let page = buildos_plans::Page { sort: buildos_plans::Sort::Png, pages: 1, size: [8192.0, 2048.0], picture: buildos_plans::Picture { width: pw, height: ph, rgba }, lines: Vec::new(), dashed: Vec::new(), cuts: Vec::new(), pictures: 0, lost: Vec::new(), fills: Vec::new() };
        let faces = scan_faces(&page, 1.0 / 48.0);
        assert_eq!(faces.len(), 1, "{faces:?}");
        let [a, b] = faces[0].line;
        // The band's middle is 3.5 dots below row 500, so row 503.5 from the top: 1024 - 503.5 = 520.5 from
        // the bottom in picture dots, twice that in page units (the half dot's own correction is a dot).
        assert!((a[1] - 2.0 * 520.5).abs() < 6.0 && (b[1] - 2.0 * 520.5).abs() < 6.0, "{faces:?}");
        assert!((a[0] - 2.0 * 100.0).abs() < 12.0 && (b[0] - 2.0 * 2100.0).abs() < 12.0, "{faces:?}");
        // Read as if its dots were the page's, it would be half as far across.
        assert!(b[0] - a[0] > 3900.0, "{faces:?}");
    }

    #[test]
    fn a_doorway_in_a_face_is_a_stretch_with_no_face() {
        // The west face of a partition 16 ft long with a 3 ft doorway 6 ft along it.
        let faces = vec![face([10.0, 0.0], [10.0, 6.0], Some(true)), face([10.0, 9.0], [10.0, 16.0], Some(true))];
        assert!((bare_length(&faces, [10.0, 0.0], [10.0, 16.0]) - 3.0).abs() < 1e-9);
        // Walked the other way, the same.
        assert!((bare_length(&faces, [10.1, 16.0], [9.9, 0.0]) - 3.0).abs() < 1e-2);
        // Nothing missing along a whole face, and a stretch with no face near it at all is all bare.
        assert!(bare_length(&house(), [0.0, 0.0], [30.0, 0.0]) < 1e-9);
        assert!((bare_length(&house(), [5.0, 5.0], [9.0, 5.0]) - 4.0).abs() < 1e-9);
    }

    #[test]
    fn a_stretch_clicked_across_a_partition_from_one_face_to_the_other_is_covered_by_both() {
        // The partition of the made-up house, clicked from near its west face at the south to near its east face at the
        // north, the stretch lying slantwise across it: no gap, and with a 3 ft doorway cut in both faces, 3 ft of gap.
        assert!(bare_length(&house(), [17.8125, 0.2], [18.1875, 15.8]) < 1e-9);
        let mut f = house();
        f[4] = face([17.8125, 0.2], [17.8125, 9.0], Some(false));
        let mut g = face([17.8125, 12.0], [17.8125, 15.8], Some(false));
        g.pair = Some((5, 0.375));
        f.push(g);
        f[4].pair = Some((5, 0.375));
        f[5] = face([18.1875, 0.2], [18.1875, 9.0], Some(true));
        f[5].pair = Some((4, 0.375));
        let mut h = face([18.1875, 12.0], [18.1875, 15.8], Some(true));
        h.pair = Some((4, 0.375));
        f.push(h);
        let bare = bare_length(&f, [17.8125, 0.2], [18.1875, 15.8]);
        assert!((bare - 3.0).abs() < 0.05, "{bare}");
    }
}

#[cfg(test)]
mod sheet_tests {
    use super::*;
    use crate::theme::{Fonts, Named};
    use buildos_plans::Text as Lettered;

    /// A page of a made-up set: its size, and its words, each with where it starts and how tall it is.
    type Drawn<'a> = ([u32; 2], &'a [(&'a str, u32, u32, u32)]);

    /// A made-up set of plans as a PDF. Each page has a square drawn on it.
    fn set(pages: &[Drawn]) -> Vec<u8> {
        let kids: String = (0..pages.len()).map(|i| format!("{} 0 R ", 4 + 2 * i)).collect();
        let mut bodies = vec!["<< /Type /Catalog /Pages 2 0 R >>".to_string(), format!("<< /Type /Pages /Kids [{kids}] /Count {} >>", pages.len()), "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string()];
        for (i, (size, words)) in pages.iter().enumerate() {
            let mut ink = "4 w 100 100 200 200 re S\n".to_string();
            for (said, x, y, tall) in *words {
                ink.push_str(&format!("BT /F1 {tall} Tf {x} {y} Td ({said}) Tj ET\n"));
            }
            bodies.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>", size[0], size[1], 5 + 2 * i));
            bodies.push(format!("<< /Length {} >>\nstream\n{ink}endstream", ink.len()));
        }
        let mut pdf = "%PDF-1.4\n".to_string();
        let mut at = Vec::new();
        for (i, body) in bodies.iter().enumerate() {
            at.push(pdf.len());
            pdf.push_str(&format!("{} 0 obj\n{body}\nendobj\n", i + 1));
        }
        let xref = pdf.len();
        pdf.push_str(&format!("xref\n0 {}\n0000000000 65535 f \n", at.len() + 1));
        for o in &at {
            pdf.push_str(&format!("{o:010} 00000 n \n"));
        }
        pdf.push_str(&format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", at.len() + 1));
        pdf.into_bytes()
    }

    fn lettered(words: &[(&str, f64, f64, f64)]) -> Vec<Lettered> {
        words.iter().map(|(said, x, y, tall)| Lettered { text: said.to_string(), at: [*x, *y], tall: *tall, dir: [1.0, 0.0] }).collect()
    }

    #[test]
    fn a_title_is_a_few_words_with_the_kind_of_drawing_among_them() {
        let title = |t: &str| title_in(t).map(|(said, _)| said);
        for whole in ["FIRST FLOOR PLAN", "Foundation Plan", "ELEVATIONS", "WALL SECTIONS", "SECTION A-A", "DOOR AND WINDOW SCHEDULES", "GENERAL NOTES"] {
            assert_eq!(title(whole).as_deref(), Some(whole));
        }
        assert_eq!(title("SHEET TITLE: ROOF PLAN").as_deref(), Some("ROOF PLAN"));
        assert_eq!(title("ROOF PLAN   SCALE: 1/4\" = 1'-0\"").as_deref(), Some("ROOF PLAN"));
        for not in ["PLAN", "SECTION", "PLAN NO. 12", "PLAN NORTH", "PLAN 7213", "SECTION 1104", "SEE FOUNDATION PLAN", "FOOTINGS PER FOUNDATION PLAN", "Plans are not to be copied.", "KITCHEN", "", "MADE-UP HOUSE"] {
            assert_eq!(title(not), None, "{not:?}");
        }
    }

    /// Two elevations lettered 20 and the title block's own 18: 18 is within a fifth of 20 (16 and more), and is the nearest the lower right. A
    /// note lettered 8 is not looked at, wherever it stands; a schedule beside a plan gives way to the plan.
    #[test]
    fn of_the_largest_the_one_in_the_title_block_is_the_sheets() {
        let size = [1728.0, 1296.0];
        let words = lettered(&[("NORTH ELEVATION", 200.0, 700.0, 20.0), ("SOUTH ELEVATION", 200.0, 100.0, 20.0), ("ELEVATIONS", 1400.0, 90.0, 18.0), ("ROOF PLAN", 1600.0, 20.0, 8.0)]);
        assert_eq!(sheet_title(&words, size).as_deref(), Some("ELEVATIONS"));
        let words = lettered(&[("FIRST FLOOR PLAN", 200.0, 100.0, 20.0), ("DOOR SCHEDULE", 1400.0, 90.0, 20.0)]);
        assert_eq!(sheet_title(&words, size).as_deref(), Some("FIRST FLOOR PLAN"));
        assert_eq!(sheet_title(&lettered(&[("MADE-UP HOUSE", 1400.0, 90.0, 30.0)]), size), None);
        assert_eq!(sheet_title(&[], size), None);
    }

    /// 1000 by 600 halves to 500 by 300 and 250 by 150; another halving is 125, under 200. A picture already small is kept as it is.
    #[test]
    fn a_small_picture_is_the_page_halved_and_keeps_its_shape() {
        let picture = |width: u32, height: u32| buildos_plans::Picture { width, height, rgba: [200, 100, 50, 255].repeat((width * height) as usize) };
        let small = small_picture(&picture(1000, 600));
        assert_eq!((small.size, small.rgba.len()), ([250, 150], 250 * 150 * 4));
        assert_eq!(small.rgba[..4], [200, 100, 50, 255]);
        assert_eq!(small_picture(&picture(300, 90)).size, [300, 90]);
    }

    /// The words on each row and the size of its picture, from the row's name.
    fn on_rows(world: &mut World) -> Vec<(String, Vec<String>, Vec<Node>)> {
        let mut rows: Vec<(Entity, String)> = world.query::<(Entity, &Named)>().iter(world).filter(|(_, n)| page_of_row(&n.name).is_some()).map(|(e, n)| (e, n.name.clone())).collect();
        rows.sort_by(|a, b| a.1.cmp(&b.1));
        rows.into_iter()
            .map(|(row, name)| {
                let mut all = vec![row];
                let mut i = 0;
                while i < all.len() {
                    all.extend(world.get::<Children>(all[i]).into_iter().flat_map(|c| c.iter()));
                    i += 1;
                }
                let words = all.iter().filter_map(|e| world.get::<Text>(*e).map(|t| t.0.clone())).collect();
                let pictures = all.iter().filter(|e| world.get::<ImageNode>(**e).is_some()).filter_map(|e| world.get::<Node>(*e).cloned()).collect();
                (name, words, pictures)
            })
            .collect()
    }

    /// The list as it is drawn in the window, for a made-up set of three sheets: 1728 by 1296, titled; 1296 by 1728, with no words; 1728 by 864, with
    /// words and no title. In a box 84 by 60 the first is 80 by 60, the second 45 by 60, the third 84 by 42.
    #[test]
    fn each_page_in_the_list_has_its_picture_and_the_title_read_from_it() {
        let folder = std::env::temp_dir().join(format!("{}-464w2-{}", buildos_world::name::WORD, std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder");
        let file = set(&[([1728, 1296], &[("FIRST FLOOR PLAN", 1300, 90, 24), ("KITCHEN", 600, 600, 12)]), ([1296, 1728], &[]), ([1728, 864], &[("PLAN NO. 12", 1300, 90, 24)])]);
        std::fs::write(folder.join("made-up set.pdf"), file).expect("the set");
        let mut doc = crate::build_doc(folder.join("job.json").to_string_lossy().to_string(), None).expect("a new job");
        doc.entry = Some((crate::model::Entry::Drawing, "made-up set.pdf, 1".to_string()));
        let mut world = World::new();
        let list = world.spawn(Node::default()).id();
        let fonts = Fonts { regular: Handle::default(), medium: Handle::default(), semibold: Handle::default() };
        {
            let mut commands = world.commands();
            commands.entity(list).with_children(|c| crate::panels::picker(c, &fonts, &doc));
        }
        world.flush();
        world.insert_resource(doc);
        world.insert_resource(fonts);
        world.init_resource::<Plans>();
        world.init_resource::<Assets<Image>>();
        world.run_system_cached(list_sheets).expect("the first look");
        let first = on_rows(&mut world);
        assert_eq!(first.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), ["Page 1", "Page 2", "Page 3"]);
        assert!(first.iter().all(|r| r.1.len() == 2), "a page's number, and what is so of its title: {first:?}");
        for _ in 0..1200 {
            world.run_system_cached(list_sheets).expect("a look");
            if on_rows(&mut world).iter().all(|r| !r.2.is_empty()) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let rows = on_rows(&mut world);
        assert_eq!(rows[0].1, ["Page 1", "FIRST FLOOR PLAN"]);
        assert_eq!(rows[1].1, ["Page 2", "no title read"]);
        assert_eq!(rows[2].1, ["Page 3", "no title read"]);
        for (row, want) in rows.iter().zip([[80.0, 60.0], [45.0, 60.0], [84.0, 42.0]]) {
            assert_eq!(row.2.len(), 1, "one picture: {row:?}");
            let got = [row.2[0].width, row.2[0].height].map(|v| if let Val::Px(v) = v { v } else { f32::NAN });
            assert!((got[0] - want[0]).abs() < 0.5 && (got[1] - want[1]).abs() < 0.5, "{}: {got:?}, not {want:?}", row.0);
        }
        let _ = std::fs::remove_dir_all(folder);
    }

    /// A file that is not there, or is no drawing, stops nothing: its page is said to have no title and not to be read.
    #[test]
    fn a_page_that_cannot_be_read_is_said_to_be_unread() {
        let (send, receive) = channel();
        read_sheets(Path::new("/nonexistent/set.pdf"), &[1], &send);
        assert!(matches!(receive.try_recv(), Ok((1, SheetPart::Title(None)))));
        assert!(matches!(receive.try_recv(), Ok((1, SheetPart::Small(None)))));
    }
}
