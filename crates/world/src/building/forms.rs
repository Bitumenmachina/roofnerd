//! What a placed thing is drawn as: a vanity as a cabinet on its plinth under a
//! worktop, a water closet as a cistern and a bowl, a table as a top on four legs. Not
//! a box of its sizes.
//!
//! Eleven of them are ported from BIMCraft's library of families: ten from
//! `crates/core/src/family.rs` (`library`, line 1975) and the ceiling light from
//! `crates/core/src/fixtures.rs` (`electrical`, line 276, its Ceiling Luminaire; `library`
//! takes that file in at `family.rs:2191`), at commit f202abd85d1cf165325e2f7b250da0b5e51f5b71 (2026-11-10), under
//! its MIT licence (NOTICE). A family there is a list of blocks, each a box (or a round) between
//! formulas in millimetres of the family's Width, Depth and Height. Here are the same
//! blocks in the same order, worked for the thing's own width, depth and height. Where
//! BIMCraft's family has sizes of its own (a WC is 400 by 650 by 800 there and takes no
//! parameters) its blocks are scaled to the thing's sizes, so the form always fills
//! the box the thing is, and never leaves it: the box is what is tested for clashes,
//! and what is drawn must be inside what is tested.
//!
//! There are twenty-seven: the eleven above and sixteen of ours. All are rows of
//! `library/shapes.csv` (`shape.rs`, call 198), one row a block, each figure a formula in the
//! thing's width, depth and height; `blocks` below works them and nothing else does. The rows of
//! the first thirteen are held, block for block at three sizes, to the code they replaced, and the
//! ceiling light's to BIMCraft's figures (`tests/shapes.rs`). What is not ported: a family's
//! parameters, types, formulas, connectors and symbols. A thing here has no parameters: it has its
//! sizes, each with where it came from.
//!
//! The sixteen of ours. For ten BIMCraft has no family: the tank, the outdoor unit, the range,
//! the refrigerator, the dishwasher, the laundry machine, the air handler, the smoke alarm, the
//! thermostat and the register. For six it has one and ours is kept (contract 493F; the reasons
//! are in PORTMAP.md): the sink, the panelboard, the receptacle, the switch, the recessed light
//! and the shower base. They follow the same rule: inside the thing's box, and reaching each of
//! its sides.
//!
//! A form stands in the thing's own frame, in feet: x along its width, from the middle;
//! y from its front (less) to its back (more), from the middle; z up from its
//! underside. BIMCraft's y runs from 0 at the wall to minus the depth at the front, so
//! a thing's back is its +y side: the side that goes against a wall.

use serde::{Deserialize, Serialize};

use super::P3;

/// What a block is made of, for whoever draws it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Made {
    Timber,
    Worktop,
    Porcelain,
    Fabric,
    /// Bare metal: a stainless sink, a fan guard.
    Steel,
    /// Painted sheet metal: a water heater's jacket, an outdoor unit's cabinet.
    Enamel,
}

impl Made {
    pub const ALL: [Made; 6] = [Made::Timber, Made::Worktop, Made::Porcelain, Made::Fabric, Made::Steel, Made::Enamel];

    /// The word a shape's table and every screen say it by. A saved job keeps the words it was first written in.
    pub fn word(self) -> &'static str {
        match self {
            Made::Timber => "lumber",
            Made::Worktop => "countertop",
            Made::Porcelain => "porcelain",
            Made::Fabric => "fabric",
            Made::Steel => "steel",
            Made::Enamel => "enamel",
        }
    }

    /// The material of that word, however it is capitalised; the words a table was written in before contract 488F2 too.
    pub fn named(word: &str) -> Option<Made> {
        let word = match word.trim().to_lowercase().as_str() {
            "timber" => "lumber".to_string(),
            "worktop" => "countertop".to_string(),
            w => w.to_string(),
        };
        Made::ALL.into_iter().find(|m| m.word() == word)
    }
}

/// One block of a form: a box from `lo` to `hi`, or, `round`, an upright round that
/// fills that box (a pedestal, the front of a bowl).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub lo: P3,
    pub hi: P3,
    pub round: bool,
    pub made: Made,
}

/// What a thing is drawn as: BIMCraft's families first, then ours, but for the ceiling light, which is BIMCraft's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    BaseCabinet,
    Wardrobe,
    Wc,
    Washbasin,
    Bathtub,
    Table,
    Chair,
    Bed,
    Sofa,
    Desk,
    /// Ours: a sink's bowl, or two.
    Sink,
    /// Ours: an upright round tank (a water heater).
    Tank,
    /// Ours: a heat pump's or a condenser's outdoor unit.
    OutdoorUnit,
    /// Ours (call 233): range.
    Range,
    /// Ours (call 233): refrigerator.
    Refrigerator,
    /// Ours (call 233): dishwasher.
    Dishwasher,
    /// Ours (call 233): laundry machine.
    LaundryMachine,
    /// Ours (call 233): air handler.
    AirHandler,
    /// Ours (call 233): panelboard.
    Panelboard,
    /// Ours (call 233): receptacle.
    Receptacle,
    /// Ours (call 233): switch.
    Switch,
    /// BIMCraft's Ceiling Luminaire (contract 493F): a body against the ceiling and its lens under it.
    CeilingLight,
    /// Ours (call 233): recessed light.
    RecessedLight,
    /// Ours (call 233): smoke alarm.
    SmokeAlarm,
    /// Ours (call 233): thermostat.
    Thermostat,
    /// Ours (call 233): register.
    Register,
    /// Ours (call 233): shower base.
    ShowerBase,
}

impl Form {
    pub const ALL: [Form; 27] = [Form::BaseCabinet, Form::Wardrobe, Form::Wc, Form::Washbasin, Form::Bathtub, Form::Table, Form::Chair, Form::Bed, Form::Sofa, Form::Desk, Form::Sink, Form::Tank, Form::OutdoorUnit, Form::Range, Form::Refrigerator, Form::Dishwasher, Form::LaundryMachine, Form::AirHandler, Form::Panelboard, Form::Receptacle, Form::Switch, Form::CeilingLight, Form::RecessedLight, Form::SmokeAlarm, Form::Thermostat, Form::Register, Form::ShowerBase];

    /// What it is called where a person picks what an item is drawn as, and in an item
    /// library's "Drawn as" column.
    pub fn name(self) -> &'static str {
        match self {
            Form::BaseCabinet => "base cabinet",
            Form::Wardrobe => "wardrobe",
            Form::Wc => "water closet",
            Form::Washbasin => "lavatory",
            Form::Bathtub => "bathtub",
            Form::Table => "table",
            Form::Chair => "chair",
            Form::Bed => "bed",
            Form::Sofa => "sofa",
            Form::Desk => "desk",
            Form::Sink => "sink",
            Form::Tank => "tank",
            Form::OutdoorUnit => "outdoor unit",
            Form::Range => "range",
            Form::Refrigerator => "refrigerator",
            Form::Dishwasher => "dishwasher",
            Form::LaundryMachine => "laundry machine",
            Form::AirHandler => "air handler",
            Form::Panelboard => "panelboard",
            Form::Receptacle => "receptacle",
            Form::Switch => "switch",
            Form::CeilingLight => "ceiling light",
            Form::RecessedLight => "recessed light",
            Form::SmokeAlarm => "smoke alarm",
            Form::Thermostat => "thermostat",
            Form::Register => "register",
            Form::ShowerBase => "shower base",
        }
    }

    /// The form of that name, however it is capitalised. None for any other word.
    pub fn named(name: &str) -> Option<Form> {
        let name = name.trim();
        Form::ALL.into_iter().find(|f| f.name().eq_ignore_ascii_case(name))
    }
}

/// What an item says it is drawn as, read: a form by its name; "box", the box of its
/// sizes and nothing else. Anything else is an error that names what there is.
pub const BOX: &str = "box";
pub fn drawn_as(said: &str) -> Result<Option<Form>, String> {
    let said = said.trim();
    if said.eq_ignore_ascii_case(BOX) {
        return Ok(None);
    }
    Form::named(said).map(Some).ok_or_else(|| format!("{said:?} is not something a thing can be drawn as. There are: {BOX}, {}", Form::ALL.map(Form::name).join(", ")))
}

/// The form a thing's name says it has: the earliest word in the name that names one
/// ("Harbor Vanity 36" is a base cabinet, "Water closet" a WC). None when the name
/// names none; the thing is then drawn as the box it is.
pub fn form_of(name: &str) -> Option<Form> {
    const WORDS: [(&str, Form); 34] = [
        ("sink", Form::Sink),
        ("water heater", Form::Tank),
        ("tank", Form::Tank),
        ("heat pump", Form::OutdoorUnit),
        ("condenser", Form::OutdoorUnit),
        ("condensing unit", Form::OutdoorUnit),
        ("outdoor unit", Form::OutdoorUnit),
        ("vanity", Form::BaseCabinet),
        ("base cabinet", Form::BaseCabinet),
        ("cabinet", Form::BaseCabinet),
        ("casework", Form::BaseCabinet),
        ("counter", Form::BaseCabinet),
        ("wardrobe", Form::Wardrobe),
        ("bookcase", Form::Wardrobe),
        ("locker", Form::Wardrobe),
        ("shelving", Form::Wardrobe),
        ("closet", Form::Wardrobe),
        ("water closet", Form::Wc),
        ("toilet", Form::Wc),
        ("wc", Form::Wc),
        ("lavatory", Form::Washbasin),
        ("washbasin", Form::Washbasin),
        ("basin", Form::Washbasin),
        ("bathtub", Form::Bathtub),
        ("tub", Form::Bathtub),
        ("bath", Form::Bathtub),
        ("table", Form::Table),
        ("chair", Form::Chair),
        ("bed", Form::Bed),
        ("sofa", Form::Sofa),
        ("couch", Form::Sofa),
        ("desk", Form::Desk),
        ("credenza", Form::BaseCabinet),
        ("dresser", Form::Wardrobe),
    ];
    let lower = name.to_ascii_lowercase();
    let words: Vec<&str> = lower.split(|c: char| !c.is_ascii_alphabetic()).filter(|w| !w.is_empty()).collect();
    // The earliest place in the name wins, and at one place the longer phrase: a
    // "water closet" is a WC, not a closet.
    let mut best: Option<(usize, usize, Form)> = None;
    for (phrase, form) in WORDS {
        let parts: Vec<&str> = phrase.split(' ').collect();
        if let Some(at) = words.windows(parts.len()).position(|w| w == parts.as_slice()) {
            // "water closet" begins a word before "closet" and so is found first.
            if best.is_none_or(|(was, long, _)| at < was || (at == was && parts.len() > long)) {
                best = Some((at, parts.len(), form));
            }
        }
    }
    best.map(|(_, _, form)| form)
}

/// The blocks of a form for a thing `size` feet wide, deep and high. Each is inside the
/// thing's box, and together they reach every side of it. Worked from the form's rows in
/// `library/shapes.csv` (`shape.rs`); this is what the window calls with the form and the
/// size it has.
pub fn blocks(form: Form, size: P3) -> Vec<Block> {
    super::shape::starter_blocks(form.name(), size).unwrap_or_else(|| panic!("the starter shapes have no rows for {}", form.name()))
}

// ---- What a thing is drawn with beside its shape (contract 472T, call 472 point 2) ----
//
// The shape is what `blocks` works from its rows; these are the parts a person knows the thing by at a glance: a cabinet's
// doors and drawer fronts, a sink's bowl and tap, an oven's window. They go by the thing's form and its name, which says
// what the form alone does not (a sink base and a drawer base are one shape). A drawing and nothing else: every part is
// inside the thing's own sizes (but the faucet over a counter, which stands on it: `faucet`), and no size, quantity, price
// or clash rests on one. Ours; BIMCraft's families have no
// part for any of them (see PORTMAP.md).

/// What a part is painted: one of a shape's materials, or a paint a shape's table has no word for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paint {
    Made(Made),
    /// A door or drawer front.
    Front,
    /// A gap, a toe kick, an opening: in shadow.
    Shade,
    /// A pull or a handle.
    Pull,
    /// A tap.
    Tap,
    /// A window or a control panel.
    Glass,
    /// A countertop: a grey stone, its own colour over the boxes.
    Stone,
    /// Copper pipe.
    Copper,
}

/// A block of a thing's drawing and its paint. `plan` says whether it is lined on a plan (a door front is not).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub block: Block,
    pub paint: Paint,
    pub plan: bool,
}

/// An opening in a top, in the thing's own frame: its middle across and back, its width and depth.
pub type Opening = [f64; 4];

const INCH: f64 = 1.0 / 12.0;

/// The parts being made for a thing of `size`, placed across from its middle, from its front face back, and up.
struct Parts {
    size: P3,
    out: Vec<Part>,
}

impl Parts {
    fn new(size: P3) -> Self {
        Parts { size, out: Vec::new() }
    }

    /// A box: across `x`, from `f` feet behind the front face, up `z`. Nothing is put that has no thickness.
    fn put(&mut self, paint: Paint, x: [f64; 2], f: [f64; 2], z: [f64; 2], round: bool, plan: bool) {
        if x[1] - x[0] <= 1e-6 || f[1] - f[0] <= 1e-6 || z[1] - z[0] <= 1e-6 {
            return;
        }
        let front = -self.size[1] / 2.0;
        let made = match paint {
            Paint::Made(m) => m,
            Paint::Front => Made::Timber,
            Paint::Stone => Made::Worktop,
            _ => Made::Steel,
        };
        let block = Block { lo: [x[0], front + f[0], z[0]], hi: [x[1], front + f[1], z[1]], round, made };
        self.out.push(Part { block, paint, plan });
    }

    fn solid(&mut self, paint: Paint, x: [f64; 2], f: [f64; 2], z: [f64; 2]) {
        self.put(paint, x, f, z, false, true);
    }

    fn face(&mut self, paint: Paint, x: [f64; 2], f: [f64; 2], z: [f64; 2]) {
        self.put(paint, x, f, z, false, false);
    }

    /// A faucet standing at `at` (across, back from the front face), upright from `z[0]` to `z[1]`: its foot, its post, and a
    /// spout that reaches forward no farther than `reach` and turns down at its end; its lever at one side.
    fn faucet(&mut self, at: [f64; 2], z: [f64; 2], r: f64, reach: f64) {
        let [x, seat] = at;
        let rise = z[1] - z[0];
        let (post, bar) = (0.55 * r, 0.5 * r);
        let tip = seat - reach.min(rise - r);
        self.put(Paint::Tap, [x - r, x + r], [seat - r, seat + r], [z[0], z[0] + 0.08 * rise], true, true);
        self.put(Paint::Tap, [x - post, x + post], [seat - post, seat + post], [z[0], z[1]], true, false);
        self.put(Paint::Tap, [x - bar, x + bar], [tip, seat], [z[1] - 1.6 * bar, z[1]], false, true);
        self.put(Paint::Tap, [x - bar, x + bar], [tip, tip + 2.0 * bar], [z[1] - 0.3 * rise, z[1]], false, false);
        let side = (x + 3.0 * r).min(self.size[0] / 2.0);
        self.put(Paint::Tap, [x, side], [seat - 0.3 * r, seat + 0.3 * r], [z[0] + 0.2 * rise, z[0] + 0.2 * rise + 0.6 * r], false, false);
    }

    /// The four strips of a box round an opening `[x0, x1, f0, f1]`.
    fn ring(&mut self, paint: Paint, x: [f64; 2], f: [f64; 2], z: [f64; 2], hole: [f64; 4], plan: bool) {
        let [hx0, hx1, hf0, hf1] = hole;
        self.put(paint, [x[0], hx0], f, z, false, plan);
        self.put(paint, [hx1, x[1]], f, z, false, plan);
        self.put(paint, [hx0, hx1], [f[0], hf0], z, false, plan);
        self.put(paint, [hx0, hx1], [hf1, f[1]], z, false, plan);
    }
}

/// The letters of a cabinet's code ("SB36" is "SB"): a first word of capitals then figures.
fn code_of(name: &str) -> Option<&str> {
    let word = name.split_whitespace().next()?.trim_end_matches(',');
    let letters = word.find(|c: char| c.is_ascii_digit())?;
    (letters > 0 && word[..letters].chars().all(|c| c.is_ascii_uppercase()) && word[letters..].chars().all(|c| c.is_ascii_digit())).then(|| &word[..letters])
}

/// Which box a cabinet's name says it is.
#[derive(Clone, Copy, PartialEq)]
enum Cabinet {
    Base,
    Drawers,
    Sink,
    Vanity,
    Blind,
    Susan,
}

fn cabinet_of(name: &str) -> Option<Cabinet> {
    let lower = name.to_ascii_lowercase();
    if lower.contains("vanity") {
        return Some(Cabinet::Vanity);
    }
    if lower.contains("sink base") {
        return Some(Cabinet::Sink);
    }
    match code_of(name) {
        Some("B") => Some(Cabinet::Base),
        Some("DB") => Some(Cabinet::Drawers),
        Some("SB") => Some(Cabinet::Sink),
        Some("BLB") => Some(Cabinet::Blind),
        Some("LS") => Some(Cabinet::Susan),
        _ => lower.contains("cabinet").then_some(Cabinet::Base),
    }
}

/// How high a vanity's tap stands above its counter. The vanity's height is its own, so the counter is that much lower.
fn tap_rise(size: P3) -> f64 {
    (4.0 * INCH).min(0.12 * size[2])
}

/// The opening a sink base's bowl takes in the top over it, in the box's own frame. None for any other box.
pub fn sink_opening(form: Option<Form>, name: &str, size: P3) -> Option<Opening> {
    if form != Some(Form::BaseCabinet) || cabinet_of(name) != Some(Cabinet::Sink) {
        return None;
    }
    let [w, d, _] = size;
    let across = (0.75 * w).min(30.0 * INCH);
    // From 3 in behind the front face to 6 in ahead of the wall, where the tap stands.
    let (f0, f1) = (0.13 * d, 0.73 * d);
    Some([0.0, (f0 + f1) / 2.0 - d / 2.0, across, f1 - f0])
}

/// One door or drawer front in its cell, with its pull: `drawer` pulls across, a door pulls up and down at `side`
/// (-1 its left, +1 its right).
fn front(p: &mut Parts, x: [f64; 2], z: [f64; 2], slot: f64, gap: f64, pull: Option<f64>, drawer: bool) {
    let x = [x[0] + gap / 2.0, x[1] - gap / 2.0];
    let z = [z[0] + gap / 2.0, z[1] - gap / 2.0];
    p.face(Paint::Front, x, [slot * 0.3, slot * 0.8], z);
    let Some(side) = pull else { return };
    let (mid_x, mid_z) = ((x[0] + x[1]) / 2.0, (z[0] + z[1]) / 2.0);
    if drawer {
        let half = (2.5 * INCH).min(0.3 * (x[1] - x[0]));
        p.face(Paint::Pull, [mid_x - half, mid_x + half], [0.0, slot * 0.3], [mid_z - 0.4 * INCH, mid_z + 0.4 * INCH]);
    } else {
        let at = mid_x + side * ((x[1] - x[0]) / 2.0 - 1.6 * INCH);
        let top = z[1] - 2.0 * INCH;
        p.face(Paint::Pull, [at - 0.4 * INCH, at + 0.4 * INCH], [0.0, slot * 0.3], [top - (6.0 * INCH).min(0.3 * (z[1] - z[0])), top]);
    }
}

/// Doors side by side over `z`: two where the box is 24 in or wider.
fn doors(p: &mut Parts, x: [f64; 2], z: [f64; 2], slot: f64, gap: f64) {
    if x[1] - x[0] >= 23.9 * INCH {
        let mid = (x[0] + x[1]) / 2.0;
        front(p, [x[0], mid], z, slot, gap, Some(1.0), false);
        front(p, [mid, x[1]], z, slot, gap, Some(-1.0), false);
    } else {
        front(p, x, z, slot, gap, Some(1.0), false);
    }
}

fn cabinet(which: Cabinet, size: P3) -> Vec<Part> {
    let [w, d, h] = size;
    let mm = |v: f64| v / 304.8;
    // As the shape's rows have it: the plinth, its setback, the doors' slot ahead of the carcass, the top's thickness.
    let toe = mm(100.0).min(0.14 * h);
    let set = mm(60.0).min(0.14 * d);
    let slot = mm(20.0).min(0.05 * d);
    let thick = mm(40.0).min(0.06 * h);
    let counter = if which == Cabinet::Vanity { h - tap_rise(size) } else { h };
    let top = counter - thick;
    let gap = (0.75 * INCH).min(0.04 * w);
    let sheet = (0.1 * INCH).min(0.2 * slot);
    let across = [-w / 2.0, w / 2.0];
    let hole: Option<[f64; 4]> = match which {
        Cabinet::Sink => sink_opening(Some(Form::BaseCabinet), "SB1", size).map(|[x, y, ow, od]| [x - ow / 2.0, x + ow / 2.0, y + d / 2.0 - od / 2.0, y + d / 2.0 + od / 2.0]),
        Cabinet::Vanity => {
            let ow = (0.55 * w).min(20.0 * INCH);
            Some([-ow / 2.0, ow / 2.0, 0.14 * d, 0.68 * d])
        }
        _ => None,
    };
    let mut p = Parts::new(size);
    p.solid(Paint::Made(Made::Timber), across, [set, d], [0.0, toe]);
    p.face(Paint::Shade, across, [set - sheet, set], [0.0, toe]);
    let floor = top - (6.0 * INCH).min(0.3 * h);
    match hole {
        None => {
            p.solid(Paint::Made(Made::Timber), across, [slot, d], [toe, top]);
            p.solid(Paint::Made(Made::Worktop), across, [0.0, d], [top, h]);
        }
        Some(hole) => {
            let bowl = if which == Cabinet::Vanity { Made::Porcelain } else { Made::Steel };
            p.solid(Paint::Made(Made::Timber), across, [slot, d], [toe, floor - 0.5 * INCH]);
            p.ring(Paint::Made(Made::Timber), across, [slot, d], [floor - 0.5 * INCH, top], hole, false);
            // The top is lined on a plan by its bowl alone: its strips are one top.
            p.ring(Paint::Made(Made::Worktop), across, [0.0, d], [top, counter - sheet], hole, false);
            p.solid(Paint::Made(bowl), [hole[0], hole[1]], [hole[2], hole[3]], [floor - 0.5 * INCH, floor]);
            let lip = (0.5 * INCH).min(0.1 * (hole[1] - hole[0]));
            p.ring(Paint::Made(bowl), [hole[0], hole[1]], [hole[2], hole[3]], [floor, counter - sheet], [hole[0] + lip, hole[1] - lip, hole[2] + lip, hole[3] - lip], true);
        }
    }
    // The tap, behind the bowl.
    if let Some(hole) = hole {
        let r = (1.0 * INCH).min(0.3 * (d - hole[3]));
        if which == Cabinet::Vanity {
            let seat = hole[3] + 0.3 * (d - hole[3]);
            p.faucet([0.0, seat], [counter - sheet, h], r, seat - hole[3] + 0.45 * (hole[3] - hole[2]));
            // A splash along the back.
            p.solid(Paint::Made(Made::Worktop), across, [d - 0.75 * INCH, d], [counter - sheet, (counter + 3.0 * INCH).min(h)]);
        } else {
            // The foot alone: the faucet stands over the top (`faucet`).
            let seat = hole[3] + 0.4 * (d - hole[3]);
            p.put(Paint::Tap, [-r, r], [seat - r, seat + r], [counter - sheet, h], true, true);
        }
    }
    // The gap behind the fronts, then the fronts.
    p.face(Paint::Shade, across, [slot - sheet, slot], [toe, top]);
    let rail = (6.0 * INCH).min(0.25 * (top - toe));
    match which {
        Cabinet::Drawers => {
            let below = (top - rail - toe) / 2.0;
            for z in [[toe, toe + below], [toe + below, toe + 2.0 * below], [top - rail, top]] {
                front(&mut p, across, z, slot, gap, Some(0.0), true);
            }
        }
        Cabinet::Vanity => doors(&mut p, across, [toe, top], slot, gap),
        Cabinet::Susan => {
            front(&mut p, [across[0], 0.0], [toe, top], slot, gap, Some(1.0), false);
            front(&mut p, [0.0, across[1]], [toe, top], slot, gap, None, false);
        }
        Cabinet::Blind => {
            front(&mut p, [across[0], 0.0], [toe, top - rail], slot, gap, Some(1.0), false);
            front(&mut p, [across[0], 0.0], [top - rail, top], slot, gap, Some(0.0), true);
            front(&mut p, [0.0, across[1]], [toe, top], slot, gap, None, false);
        }
        Cabinet::Base | Cabinet::Sink => {
            front(&mut p, across, [top - rail, top], slot, gap, (which == Cabinet::Base).then_some(0.0), true);
            doors(&mut p, across, [toe, top - rail], slot, gap);
        }
    }
    p.out
}

/// Where a wall oven stands in a tall cabinet, in the cabinet's own frame: across from its middle, up from its foot, and
/// how far behind the cabinet's front face its back is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Niche {
    pub x: [f64; 2],
    pub z: [f64; 2],
    pub back: f64,
}

/// Whether a thing set down is a wall oven, by its name.
pub fn is_wall_oven(name: &str) -> bool {
    name.to_ascii_lowercase().contains("wall oven")
}

/// Whether a thing is a tall cabinet: a stock one by its code (T2484), or one its name says is tall, an oven's or a pantry.
pub fn is_tall_cabinet(form: Option<Form>, name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    match form {
        Some(Form::Wardrobe) => code_of(name) == Some("T"),
        Some(Form::BaseCabinet) => ["tall cabinet", "oven cabinet", "pantry cabinet"].iter().any(|w| lower.contains(w)),
        _ => false,
    }
}

/// Where a wall oven at `oven` (its place, its turn, its size) stands in a tall cabinet at `cabinet`. None where it is not in
/// it: beside it, turned another way, on the floor under its toe, or out of its top.
pub fn niche_in(cabinet: (P3, f64, P3), oven: (P3, f64, P3)) -> Option<Niche> {
    let ((at, turn, size), (its_at, its_turn, its)) = (cabinet, oven);
    if ((its_turn - turn + 180.0).rem_euclid(360.0) - 180.0).abs() > 1.0 {
        return None;
    }
    let (s, c) = (-turn).to_radians().sin_cos();
    let (dx, dy) = (its_at[0] - at[0], its_at[1] - at[1]);
    let (x, y) = (dx * c - dy * s, dx * s + dy * c);
    let (front, back) = (y - its[1] / 2.0 + size[1] / 2.0, y + its[1] / 2.0 + size[1] / 2.0);
    let foot = its_at[2] - at[2];
    // Its door may stand a little proud of the cabinet's face, and never behind it by more.
    let slack = 2.0 * INCH;
    let within = x.abs() + its[0] / 2.0 <= size[0] / 2.0 + 1e-6 && front.abs() <= slack && back <= size[1] + 1e-6;
    let up = foot > 0.05 * size[2] && foot + its[2] <= size[2] + 1e-6;
    (within && up).then_some(Niche { x: [x - its[0] / 2.0, x + its[0] / 2.0], z: [foot, foot + its[2]], back })
}

/// Whether a built-in appliance is set into the cabinet that houses it (contract 490D1b), each by its name and form, its place,
/// its turn and its size: a wall oven in a tall cabinet (`niche_in`), a sink or a cooktop in the top of a base cabinet. A base of
/// drawers houses no sink. Anywhere else than where it is housed the two are in each other as any two things are.
pub fn housed_in(cabinet: (Option<Form>, &str, (P3, f64, P3)), thing: (Option<Form>, &str, (P3, f64, P3))) -> bool {
    let ((form, name, (at, turn, size)), (its_form, its_name, (its_at, its_turn, its))) = (cabinet, thing);
    if is_wall_oven(its_name) {
        return is_tall_cabinet(form, name) && niche_in((at, turn, size), (its_at, its_turn, its)).is_some();
    }
    let sink = its_form == Some(Form::Sink);
    if !(sink || its_name.to_ascii_lowercase().contains("cooktop")) || form != Some(Form::BaseCabinet) || is_tall_cabinet(form, name) {
        return false;
    }
    if sink && matches!(cabinet_of(name), Some(Cabinet::Drawers)) {
        return false;
    }
    // In its top: its own top no farther under the cabinet's than an undermount rim, its foot over the cabinet's.
    let (top, its_top) = (at[2] + size[2], its_at[2] + its[2]);
    let in_the_top = its_top >= top - 2.0 * INCH && its_at[2] < top && its_at[2] > at[2];
    in_the_top && opening_in([at[0], at[1]], turn, size, [its_at[0], its_at[1]], its_turn, [0.0, 0.0, its[0], its[1]]).is_some()
}

/// A tall cabinet: a door over a door.
fn tall(size: P3) -> Vec<Part> {
    tall_cabinet(size, &[])
}

/// A tall cabinet open round each oven that stands in it: doors under it and over it, and the cabinet's own face each side.
pub fn tall_cabinet(size: P3, niches: &[Niche]) -> Vec<Part> {
    let [w, d, h] = size;
    let toe = (80.0 / 304.8_f64).min(0.06 * h);
    let slot = (20.0 / 304.8_f64).min(0.05 * d);
    let gap = (0.75 * INCH).min(0.04 * w);
    let mut p = Parts::new(size);
    let across = [-w / 2.0, w / 2.0];
    let timber = Paint::Made(Made::Timber);
    p.solid(timber, [across[0] + 0.1 * w, across[1] - 0.1 * w], [2.0 * slot, d], [0.0, toe]);
    let closed = |p: &mut Parts, z: [f64; 2]| {
        p.solid(timber, across, [slot, d], z);
        p.face(Paint::Shade, across, [slot - 0.1 * slot, slot], z);
    };
    if niches.is_empty() {
        closed(&mut p, [toe, h]);
        let split = toe + 0.6 * (h - toe);
        doors(&mut p, across, [toe, split], slot, gap);
        doors(&mut p, across, [split, h], slot, gap);
        return p.out;
    }
    let mut niches = niches.to_vec();
    niches.sort_by(|a, b| a.z[0].total_cmp(&b.z[0]));
    // A door or a pair where there is room for one, else a plain front.
    let fronted = |p: &mut Parts, z: [f64; 2]| {
        if z[1] - z[0] <= 1e-6 {
            return;
        }
        closed(p, z);
        if z[1] - z[0] > 9.0 * INCH {
            doors(p, across, z, slot, gap);
        } else if z[1] - z[0] > 2.0 * gap {
            front(p, across, z, slot, gap, None, false);
        }
    };
    let mut from = toe;
    for n in &niches {
        fronted(&mut p, [from, n.z[0].max(from)]);
        let z = [n.z[0].max(from), n.z[1]];
        for x in [[across[0], n.x[0]], [n.x[1], across[1]]] {
            p.solid(timber, x, [slot, d], z);
            p.face(Paint::Front, x, [slot * 0.3, slot], z);
        }
        p.face(timber, [n.x[0], n.x[1]], [n.back, d], z);
        from = z[1].max(from);
    }
    fronted(&mut p, [from, h]);
    p.out
}

/// A wall oven: a door with its window and handle, and the controls over it.
fn oven(size: P3) -> Vec<Part> {
    let [w, d, h] = size;
    let face = (1.5 * INCH).min(0.1 * d);
    let mut p = Parts::new(size);
    let across = [-w / 2.0, w / 2.0];
    p.solid(Paint::Made(Made::Enamel), across, [face, d], [0.0, h]);
    p.face(Paint::Shade, across, [0.9 * face, face], [0.0, h]);
    p.face(Paint::Made(Made::Steel), [across[0] + 0.01 * w, across[1] - 0.01 * w], [0.5 * face, 0.9 * face], [0.03 * h, 0.74 * h]);
    p.face(Paint::Glass, [-0.34 * w, 0.34 * w], [0.4 * face, 0.5 * face], [0.14 * h, 0.54 * h]);
    p.face(Paint::Pull, [-0.4 * w, 0.4 * w], [0.0, 0.5 * face], [0.63 * h, 0.68 * h]);
    p.face(Paint::Glass, [across[0] + 0.04 * w, across[1] - 0.04 * w], [0.5 * face, 0.9 * face], [0.79 * h, 0.96 * h]);
    p.out
}

fn dishwasher(size: P3) -> Vec<Part> {
    let [w, d, h] = size;
    let mm = |v: f64| v / 304.8;
    let mut p = Parts::new(size);
    // The shape's rows, the handle in a pull's paint.
    for (n, block) in blocks(Form::Dishwasher, size).into_iter().enumerate() {
        let paint = if n == 2 { Paint::Pull } else { Paint::Made(block.made) };
        p.out.push(Part { block, paint, plan: true });
    }
    let (face, sheet) = (mm(10.0).min(0.015 * d), mm(1.5).min(0.002 * d));
    let across = [-0.46 * w, 0.46 * w];
    p.face(Paint::Glass, across, [face - sheet, face], [h - mm(55.0).min(0.06 * h), h - mm(8.0).min(0.01 * h)]);
    let kick = mm(80.0).min(0.08 * h);
    p.face(Paint::Shade, [-w / 2.0, w / 2.0], [mm(20.0).min(0.03 * d) - sheet, mm(20.0).min(0.03 * d)], [0.0, kick]);
    p.out
}

/// A water heater: the jacket, its two connections on top, and the relief line down its side. No flue: whether it burns
/// anything is not said.
fn water_heater(size: P3) -> Vec<Part> {
    let [w, d, h] = size;
    let pipe = (1.5 * INCH).min(0.1 * w.min(d));
    let mut p = Parts::new(size);
    let body = 0.9 * h;
    p.put(Paint::Made(Made::Enamel), [-w / 2.0 + pipe, w / 2.0 - pipe], [pipe, d - pipe], [0.0, body], true, true);
    for side in [-1.0, 1.0] {
        let x = side * 0.2 * w;
        p.put(Paint::Copper, [x - pipe / 2.0, x + pipe / 2.0], [d / 2.0 - pipe / 2.0, d / 2.0 + pipe / 2.0], [body, h], true, true);
    }
    // Down the front, to one side, where it is seen; the valve it starts at.
    let at = 0.22 * w;
    p.put(Paint::Copper, [at - pipe / 2.0, at + pipe / 2.0], [0.0, pipe], [0.08 * h, 0.82 * h], true, true);
    p.put(Paint::Tap, [at - pipe, at + pipe], [0.0, 2.0 * pipe], [0.8 * h, 0.85 * h], false, false);
    p.out
}

/// An air handler: its cabinet, a supply collar on top and a return opening low on its left side.
fn air_handler(size: P3) -> Vec<Part> {
    let [w, d, h] = size;
    let lip = (1.5 * INCH).min(0.08 * w);
    let face = (15.0 / 304.8_f64).min(0.02 * d);
    let top = 0.82 * h;
    let mut p = Parts::new(size);
    p.solid(Paint::Made(Made::Enamel), [-w / 2.0 + lip, w / 2.0], [face, d], [0.0, top]);
    // The door for the filter and the fan, a seam round each.
    for z in [[0.03 * h, 0.36 * h], [0.38 * h, top - 0.03 * h]] {
        p.face(Paint::Shade, [-w / 2.0 + lip + 0.04 * w, w / 2.0 - 0.04 * w], [0.6 * face, face], z);
        p.face(Paint::Made(Made::Steel), [-w / 2.0 + lip + 0.06 * w, w / 2.0 - 0.06 * w], [0.0, 0.6 * face], [z[0] + 0.012 * h, z[1] - 0.012 * h]);
    }
    let r = 0.36 * w.min(d);
    let sheet = (0.3 * INCH).min(0.01 * h);
    p.put(Paint::Made(Made::Steel), [-r, r], [d / 2.0 - r, d / 2.0 + r], [top, h - sheet], true, true);
    p.put(Paint::Shade, [-0.82 * r, 0.82 * r], [d / 2.0 - 0.82 * r, d / 2.0 + 0.82 * r], [h - 2.0 * sheet, h], true, true);
    // The return: a flange and its opening.
    p.face(Paint::Made(Made::Steel), [-w / 2.0 + 0.3 * lip, -w / 2.0 + lip], [0.12 * d, 0.88 * d], [0.06 * h, 0.34 * h]);
    p.face(Paint::Shade, [-w / 2.0, -w / 2.0 + 0.3 * lip], [0.18 * d, 0.82 * d], [0.08 * h, 0.32 * h]);
    p.out
}

/// A panel: its can, and a door with a gap round it, a latch and its label.
fn panel(size: P3) -> Vec<Part> {
    let [w, d, h] = size;
    let edge = (0.6 * INCH).min(0.05 * w);
    let inset = (1.4 * INCH).min(0.1 * w);
    let can = 0.3 * d;
    let mut p = Parts::new(size);
    p.solid(Paint::Made(Made::Enamel), [-w / 2.0, w / 2.0], [can, d], [0.0, h]);
    p.face(Paint::Shade, [-w / 2.0 + edge, w / 2.0 - edge], [0.9 * can, can], [edge, h - edge]);
    p.face(Paint::Made(Made::Steel), [-w / 2.0 + inset, w / 2.0 - inset], [0.35 * can, 0.9 * can], [inset, h - inset]);
    p.face(Paint::Made(Made::Porcelain), [-0.24 * w, 0.24 * w], [0.2 * can, 0.35 * can], [0.66 * h, 0.8 * h]);
    let latch = w / 2.0 - inset;
    p.face(Paint::Pull, [latch - 1.6 * INCH, latch - 0.5 * INCH], [0.0, 0.35 * can], [0.42 * h, 0.52 * h]);
    p.out
}

/// A receptacle: its plate with the two outlets, on both faces, for which of them is against the wall is not said.
fn receptacle(size: P3) -> Vec<Part> {
    let [w, d, h] = size;
    // As good as flush: the wheel dives at what is drawn, and a plate set back in its box would slide from under the pointer.
    let proud = 0.004 * d;
    let mut p = Parts::new(size);
    p.solid(Paint::Made(Made::Porcelain), [-w / 2.0, w / 2.0], [proud, d - proud], [0.0, h]);
    for f in [[0.0, proud], [d - proud, d]] {
        for foot in [0.1 * h, 0.55 * h] {
            let up = |a: f64, b: f64| [foot + a * h, foot + b * h];
            for x in [[-0.24 * w, -0.12 * w], [0.12 * w, 0.24 * w]] {
                p.face(Paint::Glass, x, f, up(0.16, 0.3));
            }
            p.face(Paint::Glass, [-0.08 * w, 0.08 * w], f, up(0.05, 0.11));
        }
    }
    p.out
}

/// A sink: the bowl (two where it is 30 in wide or more), the rim round it and the tap at the back. The tap stands inside
/// the sink's own height, so the rim is that much lower.
fn sink(size: P3) -> Vec<Part> {
    let [w, d, h] = size;
    let top = h - (5.0 * INCH).min(0.5 * h);
    let lip = (1.25 * INCH).min(0.08 * w.min(d));
    let wall = 0.4 * lip;
    let thick = (0.6 * INCH).min(0.15 * top);
    let steel = Paint::Made(Made::Steel);
    // The deck behind the bowl, where the tap stands.
    let deck = (3.5 * INCH).min(0.2 * d);
    let mut p = Parts::new(size);
    let across = [-w / 2.0, w / 2.0];
    let hole = [-w / 2.0 + lip, w / 2.0 - lip, lip, d - deck];
    p.ring(steel, across, [0.0, d], [top - thick, top], hole, true);
    let bowl = [hole[0] - wall, hole[1] + wall];
    p.solid(steel, bowl, [hole[2] - wall, hole[3] + wall], [0.0, thick]);
    p.ring(steel, bowl, [hole[2] - wall, hole[3] + wall], [thick, top - thick], hole, false);
    if w >= 30.0 * INCH {
        p.solid(steel, [-wall, wall], [hole[2], hole[3]], [thick, top - thick]);
    }
    let seat = d - deck / 2.0;
    let r = (1.0 * INCH).min(deck / 3.0);
    p.faucet([0.0, seat], [top, h], r, seat - 0.45 * d);
    p.out
}

/// A water closet: its tank on the shelf at the back of its bowl, and the bowl from the front to the tank (contract 496D). The
/// proportions are those of its rows in `library/shapes.csv`, whose tank stands clear of the bowl; what is ours is the shelf,
/// and the bowl carried back to the tank.
fn water_closet(size: P3) -> Vec<Part> {
    let [w, d, h] = size;
    let china = Paint::Made(Made::Porcelain);
    let rim = h * 400.0 / 800.0;
    let tank = d - d * 180.0 / 650.0;
    let middle = tank / 2.0;
    let neck = [-w * 160.0 / 400.0, w * 160.0 / 400.0];
    let mut p = Parts::new(size);
    p.solid(china, [-w / 2.0, w / 2.0], [tank, d], [rim, h]);
    // The shelf the tank stands on, forward to the bowl's middle, and the foot under it, clear of the wall.
    p.face(china, neck, [middle, d], [0.8 * rim, rim]);
    p.face(china, neck, [middle, d - d * 150.0 / 650.0], [0.0, 0.8 * rim]);
    p.put(china, [-w * 180.0 / 400.0, w * 180.0 / 400.0], [0.0, tank], [0.0, rim], true, true);
    p.out
}

/// A condenser or a heat pump's unit outdoors: the cabinet with its louvres, and the fan's grille on top.
fn outdoor(size: P3) -> Vec<Part> {
    let [w, d, h] = size;
    let cap = (2.5 * INCH).min(0.1 * h);
    let skin = (0.3 * INCH).min(0.02 * w.min(d));
    let steel = Paint::Made(Made::Steel);
    let mut p = Parts::new(size);
    p.solid(Paint::Made(Made::Enamel), [-w / 2.0 + skin, w / 2.0 - skin], [skin, d - skin], [0.0, h - cap]);
    // Louvres on the front and both sides.
    for n in 0..6 {
        let z = [(0.12 + 0.12 * n as f64) * h, (0.17 + 0.12 * n as f64) * h];
        p.face(Paint::Shade, [-0.4 * w, 0.4 * w], [0.0, skin], z);
        for x in [[-w / 2.0, -w / 2.0 + skin], [w / 2.0 - skin, w / 2.0]] {
            p.face(Paint::Shade, x, [0.1 * d, 0.9 * d], z);
        }
    }
    let r = 0.42 * w.min(d);
    let mid = d / 2.0;
    p.put(Paint::Made(Made::Enamel), [-w / 2.0 + skin, w / 2.0 - skin], [skin, d - skin], [h - cap, h - 0.6 * cap], false, true);
    p.put(Paint::Shade, [-r, r], [mid - r, mid + r], [h - 0.6 * cap, h - 0.3 * cap], true, true);
    let bar = 0.025 * r;
    for at in [-0.5 * r, 0.0, 0.5 * r] {
        p.face(steel, [-0.84 * r, 0.84 * r], [mid + at - bar, mid + at + bar], [h - 0.3 * cap, h - 0.15 * cap]);
        p.face(steel, [at - bar, at + bar], [mid - 0.84 * r, mid + 0.84 * r], [h - 0.3 * cap, h - 0.15 * cap]);
    }
    p.put(steel, [-0.2 * r, 0.2 * r], [mid - 0.2 * r, mid + 0.2 * r], [h - 0.3 * cap, h], true, true);
    p.out
}

/// The parts a thing is drawn with, where its form and name say what it is beyond its shape. None: it is drawn as its
/// shape, or as its box, as it was. `form` is what it is drawn as (None for a box, or for a name that names no form).
pub fn dressed(form: Option<Form>, name: &str, size: P3) -> Option<Vec<Part>> {
    let lower = name.to_ascii_lowercase();
    match form {
        Some(Form::BaseCabinet | Form::Wardrobe) if is_tall_cabinet(form, name) => Some(tall(size)),
        Some(Form::BaseCabinet) => cabinet_of(name).map(|c| cabinet(c, size)),
        Some(Form::Dishwasher) => Some(dishwasher(size)),
        Some(Form::Tank) => lower.contains("water heater").then(|| water_heater(size)),
        Some(Form::AirHandler) => Some(air_handler(size)),
        Some(Form::Panelboard) => Some(panel(size)),
        Some(Form::Sink) => Some(sink(size)),
        Some(Form::Wc) => Some(water_closet(size)),
        Some(Form::OutdoorUnit) => Some(outdoor(size)),
        Some(Form::Receptacle) => Some(receptacle(size)),
        None if lower.contains("receptacle") => Some(receptacle(size)),
        None => is_wall_oven(name).then(|| oven(size)),
        _ => None,
    }
}

/// What a shape of the job's own is drawn with when it still holds a starter's rows, word for word and first, as "Keep as a
/// new shape" leaves them (contract 472T3): what that starter is dressed with for a thing of this name, then any block added
/// after them. None where a starter's row was changed or taken out, or the starter is drawn with nothing: the rows alone.
pub fn dressed_kept(own: &super::shape::Shape, name: &str, size: P3) -> Option<Vec<Part>> {
    let (mut parts, rows) = Form::ALL.into_iter().find_map(|form| {
        let starter = super::shape::starter_named(form.name())?;
        let parts = own.blocks.starts_with(&starter.blocks).then(|| dressed(Some(form), name, size))??;
        Some((parts, starter.blocks.len()))
    })?;
    let added = (rows..own.blocks.len()).filter_map(|n| own.worked_block(n, size).ok().flatten());
    parts.extend(added.map(|block| Part { block, paint: Paint::Made(block.made), plan: true }));
    Some(parts)
}

/// Whether a thing set down is a countertop, by its name.
pub fn is_countertop(name: &str) -> bool {
    name.split_whitespace().next().is_some_and(|w| w.eq_ignore_ascii_case("countertop"))
}

/// Where the opening of a sink base under a countertop falls in the countertop's own frame: the top's middle on the plan,
/// its turn in degrees and its size, then the box's middle and turn and its opening. None where the box is not under this
/// top, or stands across it.
pub fn opening_in(top_at: [f64; 2], top_angle: f64, top_size: P3, box_at: [f64; 2], box_angle: f64, open: Opening) -> Option<Opening> {
    let turned = |v: [f64; 2], degrees: f64| {
        let (s, c) = degrees.to_radians().sin_cos();
        [v[0] * c - v[1] * s, v[0] * s + v[1] * c]
    };
    if ((box_angle - top_angle + 180.0).rem_euclid(360.0) - 180.0).abs() > 1.0 {
        return None;
    }
    let from = turned([box_at[0] - top_at[0], box_at[1] - top_at[1]], -top_angle);
    let [x, y, w, d] = [from[0] + open[0], from[1] + open[1], open[2], open[3]];
    (x.abs() + w / 2.0 <= top_size[0] / 2.0 + 1e-6 && y.abs() + d / 2.0 <= top_size[1] / 2.0 + 1e-6).then_some([x, y, w, d])
}

/// A countertop's parts: its slab in its own colour, open over each sink, with the faucet's foot behind the bowl.
pub fn countertop(size: P3, openings: &[Opening]) -> Vec<Part> {
    let [w, d, h] = size;
    let mut p = Parts::new(size);
    let stone = Paint::Stone;
    // A hair under its thickness where there is a tap, so that the tap shows on it.
    let sheet = if openings.is_empty() { 0.0 } else { (0.12 * INCH).min(0.2 * h) };
    let mut holes: Vec<[f64; 4]> = openings.iter().map(|&[x, y, ow, od]| [x - ow / 2.0, x + ow / 2.0, y + d / 2.0 - od / 2.0, y + d / 2.0 + od / 2.0]).collect();
    holes.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut from = -w / 2.0;
    for hole in &holes {
        let [x0, x1, f0, f1] = *hole;
        p.face(stone, [from, x0], [0.0, d], [0.0, h - sheet]);
        p.face(stone, [x0, x1], [0.0, f0], [0.0, h - sheet]);
        p.face(stone, [x0, x1], [f1, d], [0.0, h - sheet]);
        from = x1;
        let mid = (x0 + x1) / 2.0;
        let seat = f1 + 0.4 * (d - f1);
        let r = (1.0 * INCH).min(0.3 * (d - f1));
        // The faucet's foot: the faucet itself stands over the top (`faucet`).
        p.put(Paint::Tap, [mid - r, mid + r], [seat - r, seat + r], [h - sheet, h], true, true);
    }
    p.face(stone, [from, w / 2.0], [0.0, d], [0.0, h - sheet]);
    p.out
}

/// How high a faucet stands over the counter it is set on.
pub const FAUCET_RISE: f64 = 9.0 * INCH;

/// The faucet over a sink's opening in the top of a thing of `size` (a countertop, or a sink base with none over it), upright on
/// that top. A drawing over the thing and not of it: it is the one drawing that stands outside the thing's own sizes, for a
/// counter 1 1/2 in thick has no room for a faucet; it is no thing of the job, in no quantity, and tested for no clash.
pub fn faucet(size: P3, open: Opening) -> Vec<Part> {
    let [_, d, h] = size;
    let [x, y, _, od] = open;
    let (f0, f1) = (y + d / 2.0 - od / 2.0, y + d / 2.0 + od / 2.0);
    let seat = f1 + 0.4 * (d - f1);
    let mut p = Parts::new(size);
    p.faucet([x, seat], [h, h + FAUCET_RISE], (1.0 * INCH).min(0.3 * (d - f1)), seat - f1 + 0.45 * (f1 - f0));
    p.out
}

/// How far a receptacle or a switch stands out of the wall it is on: the starter items' own depth for one (`library/items.csv`), an
/// assumption there and here.
const DEVICE_PROUD: f64 = 0.5 * INCH;

/// The parts of a receptacle or a switch on a wall's face, drawn on that face: no deeper than a device stands out of a wall, from its
/// back (`back`) or its front, whichever is on the face. The box it is tested for clashes by is deeper, and is left empty there. A
/// drawing: the thing's own size is what it was.
pub fn flush(parts: &mut [Part], deep: f64, back: bool) {
    let by = (DEVICE_PROUD / deep.max(1e-9)).min(1.0);
    let wall = if back { deep / 2.0 } else { -deep / 2.0 };
    for y in parts.iter_mut().flat_map(|p| [&mut p.block.lo[1], &mut p.block.hi[1]]) {
        *y = wall + (*y - wall) * by;
    }
}

/// Whether a thing hangs on a wall's face, by what it is drawn as or its name: looked at alone, it is shown against one.
pub fn hangs_on_wall(form: Option<Form>, name: &str) -> bool {
    matches!(form, Some(Form::Panelboard | Form::Receptacle | Form::Switch | Form::Thermostat)) || (form.is_none() && ["receptacle", "panelboard", "thermostat"].iter().any(|w| name.to_ascii_lowercase().contains(w)))
}

#[cfg(test)]
mod tests {
    use super::*;

    // call 233: the starter chest grew
    const ALL: [Form; 27] = Form::ALL;

    /// What is drawn is inside what is tested for clashes, and fills it: every block of
    /// every form is inside the thing's box, and together they reach each of its six
    /// sides. At the sizes BIMCraft gives each family, at a made-up vanity's, and at a
    /// thing a few inches each way.
    #[test]
    fn every_form_is_inside_the_things_box_and_fills_it() {
        for form in ALL {
            for size in [[3.0, 1.75, 2.875], [5.0, 2.5, 3.0], [1.5, 2.25, 2.5], [0.4, 0.3, 0.5], [6.5, 3.0, 2.6]] {
                let made = blocks(form, size);
                assert!(!made.is_empty(), "{form:?}");
                let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
                for b in &made {
                    for i in 0..3 {
                        assert!(b.lo[i] < b.hi[i] + 1.0e-12, "{form:?} at {size:?}: a block inside out: {b:?}");
                        (lo[i], hi[i]) = (lo[i].min(b.lo[i]), hi[i].max(b.hi[i]));
                    }
                }
                let want = [[-size[0] / 2.0, size[0] / 2.0], [-size[1] / 2.0, size[1] / 2.0], [0.0, size[2]]];
                for i in 0..3 {
                    assert!(lo[i] >= want[i][0] - 1.0e-9 && hi[i] <= want[i][1] + 1.0e-9, "{form:?} at {size:?}: outside the box on axis {i}: {lo:?} to {hi:?}");
                    assert!((lo[i] - want[i][0]).abs() < 1.0e-9 && (hi[i] - want[i][1]).abs() < 1.0e-9, "{form:?} at {size:?}: does not reach the box's sides on axis {i}: {lo:?} to {hi:?}");
                }
            }
        }
    }

    /// The base cabinet at BIMCraft's own size, 1800 by 600 by 900 mm, block for block
    /// against `family.rs:2113`: a plinth 100 high set 60 back from the front; a
    /// carcass from 100 to 860, 20 back; a worktop 40 thick over the whole.
    #[test]
    fn the_base_cabinet_is_bimcrafts_block_for_block() {
        let mm = |b: &Block| ([b.lo, b.hi].map(|p| p.map(|v| (v * 304.8 * 1000.0).round() / 1000.0)), b.made);
        let made = blocks(Form::BaseCabinet, [1800.0 / 304.8, 600.0 / 304.8, 900.0 / 304.8]);
        // y here runs from the front (-300) to the back (+300): BIMCraft's -600 to 0.
        assert_eq!(mm(&made[0]), ([[-900.0, -240.0, 0.0], [900.0, 300.0, 100.0]], Made::Timber));
        assert_eq!(mm(&made[1]), ([[-900.0, -280.0, 100.0], [900.0, 300.0, 860.0]], Made::Timber));
        assert_eq!(mm(&made[2]), ([[-900.0, -300.0, 860.0], [900.0, 300.0, 900.0]], Made::Worktop));
        assert_eq!(made.len(), 3);
    }

    #[test]
    fn a_name_says_what_form_a_thing_has_or_none() {
        assert_eq!(form_of("Harbor Vanity 36"), Some(Form::BaseCabinet));
        assert_eq!(form_of("Water closet"), Some(Form::Wc));
        assert_eq!(form_of("Water closet 2"), Some(Form::Wc));
        assert_eq!(form_of("Bookcase BK-30"), Some(Form::Wardrobe));
        assert_eq!(form_of("Lavatory"), Some(Form::Washbasin));
        assert_eq!(form_of("Bathtub, 5 ft"), Some(Form::Bathtub));
        // The three that are ours.
        assert_eq!(form_of("Kitchen sink, double bowl"), Some(Form::Sink));
        assert_eq!(form_of("Water heater, 50 gal"), Some(Form::Tank));
        assert_eq!(form_of("Heat pump, outdoor unit"), Some(Form::OutdoorUnit));
        // A double bowl has a wall between its bowls; a bar sink has one bowl.
        assert_eq!(blocks(Form::Sink, [33.0 / 12.0, 21.625 / 12.0, 8.375 / 12.0]).len(), 6);
        assert_eq!(blocks(Form::Sink, [15.0 / 12.0, 15.0 / 12.0, 6.0 / 12.0]).len(), 5);
        // Each form has a name of its own, read back however it is capitalised; an
        // item is drawn as one of them, or as its box.
        for form in Form::ALL {
            assert_eq!(Form::named(&form.name().to_uppercase()), Some(form));
            assert_eq!(drawn_as(form.name()), Ok(Some(form)));
        }
        assert_eq!(drawn_as("Box"), Ok(None));
        assert!(drawn_as("gazebo").unwrap_err().contains("\"gazebo\" is not something a thing can be drawn as. There are: box, base cabinet"));
        // A thing whose name names none of them is the box it is.
        assert_eq!(form_of("AH-24 Air Handler"), None);
        assert_eq!(form_of("Ceiling register, 4 x 10"), None);
        assert_eq!(form_of("Stable door"), None);
    }
}
