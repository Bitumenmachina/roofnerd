//! The open job, and one reading of it that every window draws from.
//!
//! `Doc` holds the job world and what the estimator is doing to it. `Snapshot` is read
//! from the world once after each change; the 3D scene, the panels and the sheet all
//! draw the same snapshot, so they cannot disagree. Nothing here works out a quantity.

use std::path::PathBuf;

use bevy::prelude::*;
use buildos_world::building::{self, Placement, StoreyTotals, SystemTakeoff};
use buildos_world::value::Status;
use buildos_world::{roof, view, Condition, Discipline, Job, JobInfo, Kind, Measure, Pitch, Run, Solved};

/// The source written on a value set in the window, on the plan or in 3D.
/// ("Set in the window" it read, on a house full of windows: J24B-51.)
pub const SOURCE: &str = "entered on screen; not yet checked against a drawing";
/// Where a price, a rate, a wage or a markup typed in the window came from. None of
/// them is on a drawing, so none is "not yet checked against" one (J26A-1: overhead
/// read "entered on screen; not yet checked against a drawing").
pub const PRICED: &str = "entered on screen";

/// What a file brought into the job is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bring {
    /// A price list: a supplier's, or the job's own.
    Prices,
    /// An assembly library this program wrote.
    Assemblies,
    /// An estimate made before, kept beside the job to be set against it.
    Prior,
    /// A model from another trade or a designer (IFC).
    Model,
    /// A maker's sheet (a cut sheet): made into an item that can be placed.
    Sheet,
    /// An item library: the things that can be placed, by trade, as a table.
    Items,
    /// A scan of the house as it stands (a point cloud): laid as a sheet to trace over.
    Scan,
    /// Any file: what it is is said by `buildos_files::kind`.
    Any,
    /// The measured markups of a drawing.
    Markups,
    /// The ducts, pipes, conduit and cable of a model, and none of its building.
    Systems,
    /// A maker's model of one thing.
    Product,
    /// A copy of this job, sent out and come back.
    Copy,
    /// The field sheet, filled in on site.
    FieldSheet,
    /// A bid request, priced and come back.
    Bid,
    /// The whole database, a tab a table.
    Database,
    Shapes,
    Connections,
    CabinetCodes,
    CrewRates,
    MountingHeights,
}

/// What is written out of the job, from the window.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WriteOut {
    /// The building as a BIM file: an IFC4 model.
    Model,
    /// The estimate as a workbook whose figures are formulas.
    Workbook,
    /// The estimate's lines as rows of values.
    Rows,
    Supplier,
    Subcontractor,
    Pm,
    /// The job's items as a table, to open, change and bring back in.
    Items,
    /// What is to verify in the field, as a sheet to print and take to the job.
    Field,
}

impl WriteOut {
    pub fn name(self) -> &'static str {
        match self {
            WriteOut::Model => "IFC",
            WriteOut::Workbook => "Estimate (Excel)",
            WriteOut::Rows => "Estimate (CSV)",
            WriteOut::Supplier => "Supplier report",
            WriteOut::Subcontractor => "Subcontractor report",
            WriteOut::Pm => "PM report",
            WriteOut::Items => "Catalog (CSV)",
            WriteOut::Field => "VIF list",
        }
    }
    /// What it is called in the middle of a sentence (J19-40: the button's name put
    /// in lower case read "the bim model (ifc)").
    pub fn said(self) -> &'static str {
        match self {
            WriteOut::Model => "BIM model",
            WriteOut::Workbook => "estimate (Excel)",
            WriteOut::Rows => "estimate (CSV)",
            WriteOut::Supplier => "supplier report",
            WriteOut::Subcontractor => "subcontractor report",
            WriteOut::Pm => "PM report",
            WriteOut::Items => "catalog",
            WriteOut::Field => "VIF list",
        }
    }
    /// What is added to the job's name to name the file.
    pub fn ending(self) -> &'static str {
        match self {
            WriteOut::Model => ".ifc",
            WriteOut::Workbook => " estimate.xlsx",
            WriteOut::Rows => " estimate.csv",
            WriteOut::Supplier => " supplier report.xlsx",
            WriteOut::Subcontractor => " subcontractor report.xlsx",
            WriteOut::Pm => " PM report.xlsx",
            WriteOut::Items => " items.csv",
            WriteOut::Field => " field list.xlsx",
        }
    }
}

impl Bring {
    /// What a file in the list of this kind is, in a builder's word (call 161).
    pub fn file_is(self) -> &'static str {
        match self {
            Bring::Prices => "price list",
            Bring::Assemblies => "assemblies",
            Bring::Prior => "estimate",
            Bring::Model => "model",
            Bring::Sheet => "spec sheet",
            Bring::Items => "catalog",
            Bring::Scan => "scan",
            Bring::Any => "file",
            Bring::Markups => "marked-up drawing",
            Bring::Systems => "model",
            Bring::Product => "product model",
            Bring::Copy => "job copy",
            Bring::FieldSheet => "field sheet",
            Bring::Bid => "bid",
            Bring::Database => "database",
            Bring::Shapes => "shapes",
            Bring::Connections => "connections",
            Bring::CabinetCodes => "cabinet codes",
            Bring::CrewRates => "crew rates",
            Bring::MountingHeights => "mounting heights",
        }
    }
    pub const ALL: [Bring; 20] = [Bring::Prices, Bring::Assemblies, Bring::Prior, Bring::Model, Bring::Sheet, Bring::Items, Bring::Scan, Bring::Any, Bring::Markups, Bring::Systems, Bring::Product, Bring::Copy, Bring::FieldSheet, Bring::Bid, Bring::Database, Bring::Shapes, Bring::Connections, Bring::CabinetCodes, Bring::CrewRates, Bring::MountingHeights];
    pub fn name(self) -> &'static str {
        match self {
            Bring::Prices => "Price list",
            Bring::Assemblies => "Assemblies",
            Bring::Prior => "Estimate",
            Bring::Model => "IFC model",
            Bring::Sheet => "Spec sheet",
            Bring::Items => "Catalog",
            Bring::Scan => "3D scan",
            Bring::Any => "Any file",
            Bring::Markups => "Markups",
            Bring::Systems => "IFC model, MEP only",
            Bring::Product => "Product model",
            Bring::Copy => "Job copy back",
            Bring::FieldSheet => "Field sheet",
            Bring::Bid => "Bid",
            Bring::Database => "Database",
            Bring::Shapes => "Shapes",
            Bring::Connections => "Connections",
            Bring::CabinetCodes => "Cabinet codes",
            Bring::CrewRates => "Crew rates",
            Bring::MountingHeights => "Mounting heights",
        }
    }
    /// What it is called in the middle of a sentence.
    pub fn said(self) -> &'static str {
        match self {
            Bring::Prices => "price list",
            Bring::Assemblies => "assemblies",
            Bring::Prior => "estimate",
            Bring::Model => "IFC model",
            Bring::Sheet => "spec sheet",
            Bring::Items => "catalog",
            Bring::Scan => "scan",
            Bring::Any => "file",
            Bring::Markups => "markups",
            Bring::Systems => "IFC model, MEP only",
            Bring::Product => "product model",
            Bring::Copy => "job copy",
            Bring::FieldSheet => "field sheet",
            Bring::Bid => "bid",
            Bring::Database => "database",
            Bring::Shapes => "shapes",
            Bring::Connections => "connections",
            Bring::CabinetCodes => "cabinet codes",
            Bring::CrewRates => "crew rates",
            Bring::MountingHeights => "mounting heights",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Entry {
    Pitch,
    Move,
    /// A design-phase rate on the selected element, in dollars per SF or LF.
    Allowance,
    /// The price of the selected element's cost line.
    UnitCost,
    /// The price of an item of the estimate, typed once for every line of it (call 464, C).
    ItemCost,
    /// What a cost line is priced by: its quantity, as a figure of the thing or a
    /// formula on them (call 125).
    Quantity,
    /// The stretch-out of the selected element's cost line.
    StretchOut,
    /// How fast the in-house work of the selected element's cost line goes: "40 SF/hr".
    Rate,
    /// Which of the sixteen divisions the selected element's cost line is in.
    Division,
    /// A file to bring in, of the kind said: its name, as typed.
    BringIn(Bring),
    /// What the selected element is made of: a material's name.
    Material,
    /// The job's overhead, a percentage.
    Overhead,
    /// The job's profit, a percentage.
    Profit,
    /// What a drawing tool draws with (a wall's thickness and height), typed once.
    Settings(crate::tools::Tool),
    /// A length typed while a wall or a run is being drawn.
    Length,
    /// A new storey: its name, its floor's height, and how far up to the next.
    Storey,
    /// A new item for the job's library: its name, what kind of thing it is, and its
    /// width, depth and height.
    NewItem,
    /// What the item that is open is called, typed over.
    RenameItem,
    /// The builder's name, on the job's menu (call 505).
    Builder,
    /// A cost line to add to the selected thing: what it is, what it is priced by, and
    /// its cost type (material, labor, subcontract...).
    Line,
    /// A plan to lay under the storey on show: its file, and its page.
    Drawing,
    /// The distance between the two points picked on a drawing: its scale.
    Distance,
    /// What was measured on site for the value picked in the panel on the right.
    Measure,
    /// The name of the room whose point was just picked.
    Room,
    /// A run of cabinet boxes (call 156): where along the wall it starts, and the boxes'
    /// codes, typed as two fields that go together.
    Cabinets,
    /// The title a layout is kept under (call 161), typed on the sheet's Layouts tab.
    LayoutName,
    /// What runs inside the selected wall, in words (call 160).
    InTheWall,
    /// One value of a block of the job's own shape, typed on the bench (call 205).
    ShapeBlock,
    /// The name a shape is kept under, typed on the bench (call 205).
    KeepShape,
}

/// How the last action went. Said by what happened, not read back out of the words.
#[derive(Clone, Copy, PartialEq)]
pub enum Tone {
    Done,
    /// Done, with something the estimator has to know about.
    Warned,
    /// A question the program needs answered, or the next thing to type (call 178):
    /// said in the window's own blue, as a refusal is said in red and nothing else is.
    Ask,
    Refused,
}

/// Which table the sheet window is on.
#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Roof,
    Building,
    Of(Discipline),
    /// The job priced from its allowances and from its cost lines, and the two compared.
    Money,
    /// The estimate sheet: every cost line in its column, the recap, and the suppliers.
    Estimate,
    /// What is in the same space as what, and what passes through a wall or a floor.
    Clashes,
    /// What is still to be verified in the field, and the dollars riding on each.
    Verify,
    /// This job set beside one or two other layouts of it (call 154).
    Layouts,
}

/// A layout set beside this job (call 154): the file it was read from, as a person names
/// it, and the job read from it. Nothing is ever written back to it.
pub struct Beside {
    pub file: String,
    pub job: Job,
}

/// Where the sun is, for a sun study: a time of day (a whole hour, 6 in the morning to 6
/// in the evening) and a month. A way of looking, like the switches: it changes the
/// light and nothing else, no figure moves and nothing of it is saved in the job (call
/// 184, step 2). The default is a mid-morning in spring.
#[derive(Clone, Copy, PartialEq)]
pub struct SunStudy {
    /// The card with its two settings is open.
    pub open: bool,
    /// The hour, 6 to 18, on the clock as it is on the site (sun time).
    pub hour: u32,
    /// The month, 1 to 12.
    pub month: u32,
}

impl Default for SunStudy {
    fn default() -> SunStudy {
        SunStudy { open: false, hour: 10, month: 4 }
    }
}

/// What of the building is on show.
#[derive(Clone, PartialEq)]
pub struct Show {
    pub architecture: bool,
    pub roof: bool,
    pub mechanical: bool,
    pub electrical: bool,
    pub plumbing: bool,
    /// The building drawn as glass, so what runs inside it can be seen.
    pub ghost: bool,
    /// One storey alone, by path, with everything above it lifted off.
    pub storey: Option<String>,
    /// Everything drawn in the colour of how sure it is, in place of what it is made of.
    pub certainty: bool,
    /// Each clash marked on the model, whatever tab the sheet is on.
    pub clashes: bool,
    /// Whether the house was seen through before Clashes was switched on, while it is on (call 490): what See through goes back to.
    pub clash_glass: Option<bool>,
    /// The ground the building stands on. Off, what is under it (the footings, the
    /// foundation walls) is seen.
    pub ground: bool,
    /// Each wall whose framing is priced drawn as its frame: plates, studs, headers.
    pub framing: bool,
    /// The outside trim the estimate prices (fascia, soffit, corner boards, casing), each piece a board
    /// where `trim::lay` puts it (call 184). Off, the house is drawn as it was without trim.
    pub trim: bool,
    /// What the outside is finished in. Off, the finish is taken off the walls and
    /// what is under it is seen: the weather barrier where one is priced, and the
    /// flashing at each opening that has it.
    pub finishes: bool,
    /// What the work takes down, drawn as a faint red ghost where it stood (call 149).
    /// Off, the house is shown as the work leaves it.
    pub demolition: bool,
    /// Existing work drawn pale, in halftone (call 178). Off, it is drawn as new work is.
    pub existing: bool,
    /// The levels switched off, by path: what stands on one is not drawn. (A level
    /// "on show" alone is `storey`; this is each level's own switch.)
    pub off_levels: std::collections::BTreeSet<String>,
    /// The systems switched off, by path: their runs, fittings and fixtures are not drawn.
    pub off_systems: std::collections::BTreeSet<String>,
    /// The panels put away: the job's lists down the left, what is selected down the
    /// right, the tools along the foot. Each has a switch at the lower right (the fixed
    /// rule: every panel has a switch that reads on or off at a glance).
    pub away: [bool; 3],
    /// Each run, footing, beam and post of a trade that is shown wears a small tag of its
    /// size and what it carries (call 177).
    pub sizes: bool,
}

impl Show {
    pub fn discipline(&self, d: Discipline) -> bool {
        match d {
            Discipline::Architecture => self.architecture,
            Discipline::Mechanical => self.mechanical,
            Discipline::Electrical => self.electrical,
            Discipline::Plumbing => self.plumbing,
        }
    }
    pub fn toggle(&mut self, d: Discipline) {
        match d {
            Discipline::Architecture => self.architecture = !self.architecture,
            Discipline::Mechanical => self.mechanical = !self.mechanical,
            Discipline::Electrical => self.electrical = !self.electrical,
            Discipline::Plumbing => self.plumbing = !self.plumbing,
        }
    }
}

#[derive(Resource)]
pub struct Doc {
    /// Where the sun is (call 184, step 2); a way of looking, never saved.
    pub sun: SunStudy,
    /// "Tilt as I dive" (call 218, point 3): the view leans over as the wheel brings it down. A way of looking, never saved.
    pub tilt_dive: bool,
    /// The trade whose button was pressed last and the switches as it set them
    /// (call 177): its button reads on while they are still so.
    pub trade: Option<(&'static str, Show)>,
    /// The switches as they were before the first trade was pressed: what "All" puts back.
    pub before_trade: Option<Show>,
    pub job: Job,
    pub path: PathBuf,
    /// The roof on show.
    pub roof: Option<String>,
    /// The selected element, by path.
    pub selected: Option<String>,
    /// The others picked with it (Shift and a click): `selected` is the last one picked
    /// and the panel is its panel (call 169). Empty when one thing is picked.
    pub together: Vec<String>,
    /// The message card has been put away (its mark, or Esc): it comes back with the next
    /// thing said.
    pub card_away: bool,
    /// The rest of a long card is open (its "More"): a card is four lines, and says the
    /// rest only when asked (call 178).
    pub card_more: bool,
    /// The message is a tool's own instruction, which its strip of fields says: no card says it again (call 248, point 4).
    pub hint_only: bool,
    /// The element the pointer is over.
    pub hover: Option<String>,
    /// What the last action did, or why it was refused.
    pub message: String,
    /// What did not happen because a half-filled entry was let go: said with the next
    /// thing said.
    pub lost: Option<String>,
    pub tone: Tone,
    /// Goes up on every change, so the panels know to draw again.
    pub revision: u64,
    /// Goes up when what is drawn in space changes: an edit, or what is on show.
    pub geometry: u64,
    /// A value being typed: which field, and the text so far.
    pub entry: Option<(Entry, String)>,
    /// When what is being typed is one of several fields that go together (a wall's
    /// thickness and its height): every field's value, and which one is being typed in.
    /// `entry` holds that one's text as it is typed.
    pub form: Vec<String>,
    pub form_at: usize,
    /// The field being typed in still holds what it opened with: the first key typed
    /// replaces it, as typing over a filled field does in any program.
    pub fresh: bool,
    /// Keys pressed by a button on screen: each does exactly what the key does.
    pub pressed: Vec<KeyCode>,
    /// A change of view asked for by a tool or a button: plan, on foot.
    pub go: Option<(bool, bool)>,
    /// The list of next steps is open.
    pub steps_open: bool,
    /// A thing the view is to go to: asked for by a row of the verify-in-field list.
    pub look_at: Option<String>,
    /// The window is on the bench, one item looked at alone (call 195, step A): a way of
    /// looking, never saved.
    pub bench: Option<crate::bench::Bench>,
    /// What a button or a key asked of the bench, answered where the camera is held.
    pub bench_ask: Option<crate::bench::Ask>,
    /// The block of the shape picked on the bench, from 1 (call 205): outlined on the bench, its figures under the list.
    pub shape_block: Option<usize>,
    /// A block's value being typed: the shape's name, the block (from 1), and which value (0 to 5 the six figures, 6 its
    /// form, 7 what it is made of, 8 when it is there).
    pub shaping: Option<(String, usize, usize)>,
    /// A file dropped on the window that could be more than one thing (a CSV or a
    /// workbook): kept until what it is has been said.
    pub dropped: Option<String>,
    /// The list of assemblies that go on what is selected is open, to pick one from.
    pub choosing: bool,
    /// The list of assemblies an item can be priced as is open on this item (call 196; the window's half, call 197 point 18).
    pub pricing_item: Option<String>,
    /// The estimate's list of what nothing is priced on is open (call 374), and the group of it opened to pick an assembly for:
    /// its kind and its type's path.
    pub pricing_groups: bool,
    pub pricing_group: Option<(Kind, Option<String>)>,
    /// The Estimate tab shows what is not priced alone, as the price opens it (call 464, C).
    pub not_priced_list: bool,
    /// The line a price list just priced, by its thing and its words, until the sheet has it in view (contract 490E, call 490 point 10).
    pub show_line: Option<(String, String)>,
    /// The estimate's list of the pages under its "More" tab is open (call 487, point 5).
    pub sheet_more: bool,
    /// The lines of Open items that are open, each by its reason (call 487, point 4).
    pub open_folds: std::collections::BTreeSet<String>,
    /// When an item's unit cost is being typed: which item.
    pub item_typed: Option<crate::sheet::ItemKey>,
    /// The assembly picked from that list, until it has been put on.
    pub give: Option<String>,
    /// An item in hand, by path: the next click on the model sets one down there.
    pub placing: Option<String>,
    /// The folder whose files are listed to pick from while a file is being asked for.
    /// None: the job's own folder.
    pub browse: Option<PathBuf>,
    /// When a unit cost is being typed: the cost line it is for, by its description.
    pub entry_line: Option<String>,
    /// When a measurement is being typed: the element, the value's name as the panel
    /// shows it, and whether it is one length.
    pub measuring: Option<(String, String, bool)>,
    /// The plan point the model's origin is drawn at, in feet. The view is drawn relative
    /// to it in 32-bit numbers; the model itself stays 64-bit.
    pub origin: [f64; 3],
    pub framed: bool,
    /// A sheet just brought in (its two corners on the plan, in feet): the view is eased
    /// onto it when it next frames (call 153), instead of onto the whole job.
    pub frame_on: Option<[[f64; 2]; 2]>,
    /// Where the pointer is on the model, in plan feet and height.
    pub pointer: Option<[f64; 3]>,
    pub shots: u32,
    /// Changed since it was last saved.
    pub edited: bool,
    /// Looking straight down, as a plan is drawn.
    pub plan: bool,
    /// The level the plan put on show by itself when it was asked for with every level
    /// on show (a plan is of one level). Leaving the plan with that level still the
    /// one on show puts every level back.
    pub plan_level: Option<String>,
    /// What was carried as an allowance at the last change, and what is to be said
    /// with the next message because one of them no longer is (call 126).
    pub carried: Vec<(String, String, Option<f64>)>,
    pub also: Option<String>,
    /// What the job's price counted twice, or may have, when it was last read: a step is answered with what it added (call 480 point 6).
    pub twice: Vec<String>,
    /// On foot inside the model, at eye height.
    pub walk: bool,
    pub show: Show,
    pub tab: Tab,
    /// The drawing in hand, and the undo history.
    pub draw: crate::tools::Draw,
    /// A mark refused because the thing carries cost lines: the thing and what it was
    /// to be marked, kept while the two buttons ask what is to become of its lines
    /// (call 149).
    pub marking: Option<(String, buildos_world::WorkStatus)>,
    /// The layouts set beside this job, up to two (call 154).
    pub beside: Vec<Beside>,
    /// The list of job files to set beside this one is open, on the sheet's Layouts tab.
    pub choosing_layout: bool,
    /// The name for a layout being kept as another job is being typed, on the Layouts tab (call 161).
    pub keeping_layout: Option<String>,
    /// The list of jobs in this job's folder, to open one in this window, is open (call 161).
    pub opening_layout: bool,
    /// The jobs kept in this job's folder, each its file's name and its title (only files
    /// that are jobs), read when a list of them is opened.
    pub jobs_here: Vec<(String, String)>,
    /// The scan list's two choices: true when the scan is measured in feet; meters to begin with.
    pub scan_feet: bool,
    /// A scan just brought in whose up may be wrong: the file as it was picked, which way up
    /// it was taken (true: z), and the step it was brought in as. The button "It is lying on
    /// its side" is there while that step is the last (call 161).
    pub scan_side: Option<(String, bool, u64)>,
    /// How the main window is at the moment: its width, the panels folded by it, the lettering (call 222). Never saved in the job.
    pub fit: crate::screen::Fit,
    /// What the second window shows and how each plan in it is looked at: a way of looking, never saved with the job (call 222, point 12).
    pub second: crate::second::Second,
    /// Work found beside the job that was never saved, offered on opening (call 222, point 6).
    pub recovered: crate::screen::Offer,
    /// Which menu or sheet of the window's clusters is open, and what has been put away or has come (contract 240B1): ways of looking, never saved.
    pub glass: crate::clusters::Glass,
}

impl Doc {
    /// The window changed the job: it is no longer what was saved, and what was done is
    /// a step that can be taken back.
    pub fn edit(&mut self, what: &str) {
        self.edited = true;
        self.draw.edits += 1;
        self.draw.label = what.to_string();
        // An allowance that this change stopped carrying is said with what is said
        // next: the price fell by it (J27A-28).
        if let Some(dropped) = view::allowance_dropped_said(&self.carried, &mut self.job) {
            self.also = Some(dropped);
        }
        self.carried = view::carried_now(&mut self.job);
        // What this change put in the price twice, or may have, is said by the step that made it (call 480 point 6).
        let twice = view::pricing(&mut self.job).counted_twice_said();
        for said in view::newly_twice(&self.twice, &twice) {
            let said = format!("{}.", crate::theme::capital(&said));
            self.also = Some(self.also.take().map_or(said.clone(), |also| format!("{also}\n{said}")));
        }
        self.twice = twice;
    }
    /// What a thing is carried in the price by, its lines or its allowance (call 462 point 2), answered as the command line
    /// answers `set <thing> carry lines`: what carries it, the job cost before and after, and the two set against each other.
    pub fn carry_by(&mut self, path: &str, by: buildos_world::components::Carry) {
        use buildos_world::{components::Carry, pricelist};
        let word = if by == Carry::Lines { "lines" } else { "allowance" };
        self.job.derive();
        let before = pricelist::job_cost_now(&mut self.job);
        if let Err(why) = self.job.set(path, "carry", Some(word), Status::Known, "") {
            crate::tools::cant(self, &format!("carry {word}"), why);
            return self.touch();
        }
        self.job.derive();
        // Said here in full, so not again as an allowance that is no longer carried.
        self.carried = view::carried_now(&mut self.job);
        self.edit(&format!("carry {word}"));
        let after = pricelist::job_cost_now(&mut self.job);
        let cost = pricelist::job_cost_said(before, after);
        let its = view::pricing(&mut self.job).elements.into_iter().find(|e| e.path == path);
        let name = its.as_ref().map_or(path.to_string(), |e| e.name.clone());
        // One line: what changed, the new job cost and by how much (contract 490S point 11). A cost that leaves lines out is "so far".
        let moved = match (before.0, after.0) {
            (Some(was), Some(is)) if (was - is).abs() >= 0.005 => {
                let is_said = if after.1 > 0 { format!("{} so far", view::money(is)) } else { format!("is now {}", view::money(is)) };
                format!(". Job cost {is_said}, {} {}", if is < was { "down" } else { "up" }, view::money((is - was).abs()))
            }
            _ => String::new(),
        };
        let mut said = vec![format!("{name}: carried by its {word}{moved}"), cost];
        said.extend(its.and_then(|e| e.carry_said()));
        // The allowance, what is chosen and the difference with overhead and profit, as the command line and the owner's page say them
        // (contract 542H point 4: one place).
        said.extend(buildos_world::owner::against_on(&mut self.job, path).map(|a| a.said()).unwrap_or_default());
        self.say(Tone::Done, said.iter().map(|s| format!("{}.", crate::theme::capital(s))).collect::<Vec<_>>().join("\n"));
        self.redraw();
    }
    /// The job has changed under the window (a thing deleted, a step taken back): let
    /// go of whatever the window was holding that is no longer in the job. What is
    /// selected, the level on show alone, the roof on show, each level's and system's
    /// own switch, and a thing in hand to be set down. One place for it (R21-22: a
    /// level deleted while it was on show alone left the window showing a level that
    /// was gone, and so nothing at all).
    pub fn let_go_of_what_is_gone(&mut self) {
        let gone = |job: &mut Job, held: &Option<String>| held.as_ref().is_some_and(|p| job.find(p).is_none());
        if gone(&mut self.job, &self.selected) {
            self.selected = self.together.pop();
        }
        let job = &mut self.job;
        self.together.retain(|p| job.find(p).is_some());
        if gone(&mut self.job, &self.hover) {
            self.hover = None;
        }
        if gone(&mut self.job, &self.show.storey) {
            self.show.storey = None;
            self.draw.tool = None;
            self.draw.picked.clear();
        }
        if gone(&mut self.job, &self.roof) {
            self.roof = None;
        }
        if gone(&mut self.job, &self.placing) {
            self.placing = None;
        }
        let job = &mut self.job;
        self.show.off_levels.retain(|p| job.find(p).is_some());
        self.show.off_systems.retain(|p| job.find(p).is_some());
    }
    /// The level on show alone is the one worked on: a tool taken up from All levels goes back to it (contract 490S point 1).
    fn keep_level(&mut self) {
        if self.show.storey.is_some() && self.glass.last_level != self.show.storey {
            self.glass.last_level = self.show.storey.clone();
        }
    }
    /// The panels have something new to show.
    pub fn touch(&mut self) {
        self.keep_level();
        self.revision += 1;
    }
    /// What is drawn in space has changed too.
    pub fn redraw(&mut self) {
        self.keep_level();
        self.revision += 1;
        self.geometry += 1;
    }
    /// The Cabinets tool is in hand and no field is open: a letter or a number struck is a box being typed, and is not a
    /// key of the window or of the view (call 305).
    pub fn boxes_in_hand(&self) -> bool {
        self.draw.tool == Some(crate::tools::Tool::Cabinets) && self.entry.is_none()
    }

    pub fn say(&mut self, tone: Tone, message: impl Into<String>) {
        let message = message.into();
        crate::panels::giving_way(self, &message);
        self.card_away = false;
        self.card_more = false;
        self.glass.foot_open = false;
        self.hint_only = false;
        // Something half typed that was let go is said first, once (J18-6).
        match self.lost.take() {
            Some(lost) => {
                self.tone = if tone == Tone::Refused { Tone::Refused } else { Tone::Warned };
                self.message = format!("{lost} {message}");
            }
            None => {
                self.tone = tone;
                self.message = message;
            }
        }
        // What the change before this message took out of the price is said with it.
        if tone != Tone::Refused {
            if let Some(also) = self.also.take() {
                self.message = format!("{}\n{also}", self.message);
                self.tone = Tone::Warned;
            }
        }
        let said = self.message.clone();
        self.glass.keep(&said);
        // A refusal is not a step: only what was done is what a step is remembered by.
        if tone != Tone::Refused || self.draw.edits != self.draw.seen {
            self.draw.said = Some(self.message.clone());
        }
    }
    /// What is being typed is about to be let go for something else: if anything had
    /// been typed, what did not happen is kept to be said with whatever is said next.
    /// A half-filled form never just vanishes.
    /// A click meant to pick something while a value is still being typed: nothing is
    /// picked, and that is said (R21-8, R21-14: such a click was dropped without a
    /// word). True when a field is in the way. A tool's sizes and a typed length have
    /// their own words for a click on the model, said where the click is taken.
    pub fn field_in_the_way(&mut self) -> bool {
        match &self.entry {
            None => false,
            Some((Entry::Settings(_) | Entry::Length, _)) => true,
            Some(_) => {
                self.say(Tone::Ask, "Nothing was picked: a value is still being typed. Press Enter to set it or Esc to let it go, then click.");
                self.touch();
                true
            }
        }
    }
    pub fn letting_go(&mut self, for_what: Option<Entry>) {
        let Some((field, text)) = &self.entry else { return };
        if for_what == Some(*field) {
            return;
        }
        let typed = !text.trim().is_empty() || self.form.iter().enumerate().any(|(i, v)| i != self.form_at && !v.trim().is_empty());
        if !typed {
            return;
        }
        self.lost = Some(
            match field {
                Entry::Storey => "The level was not added: its fields were let go.",
                Entry::NewItem => "The item was not added: its fields were let go.",
                Entry::RenameItem => "The item keeps its name: the new one was let go.",
                Entry::Builder => "The builder is as it was: what was typed was let go.",
                Entry::ShapeBlock => "The shape is as it was: what was typed was let go.",
                Entry::KeepShape => "The shape was not kept: its name was let go.",
                Entry::Line => "The line item was not added: its fields were let go.",
                Entry::Drawing => "The drawing was not added: its file was let go.",
                Entry::BringIn(_) => "Nothing was imported: the file's name was let go.",
                // A tool's sizes are kept as they were last taken in hand; a value half
                // typed elsewhere is said to be let go.
                Entry::Settings(_) => return,
                _ => "What was being typed was let go, and nothing was changed.",
            }
            .to_string(),
        );
    }
    /// With the item on the bench nothing else is there to pick: said, and nothing is picked.
    fn bench_refuses(&mut self, path: &str) -> bool {
        if self.bench.as_ref().is_none_or(|b| b.item == path) {
            return false;
        }
        self.say(Tone::Refused, "Only the item is on the bench. Back to the house (Esc) to pick anything else.");
        self.touch();
        true
    }
    /// A mark asked for and then left, its question unanswered (call 197, point 13): nothing was marked, and it is said.
    pub fn left_unmarked(&mut self) -> Option<String> {
        let (path, status) = self.marking.take()?;
        let called = self.job.find(&path).and_then(|e| self.job.world.get::<buildos_world::Node>(e)).map(|n| n.name.clone()).unwrap_or_else(|| path.clone());
        Some(format!("{called} was not marked {}: its question was left unanswered, and nothing was changed.", status.said()))
    }
    pub fn select(&mut self, path: &str) {
        if self.bench_refuses(path) {
            return;
        }
        // The list of assemblies was for what was selected before.
        self.choosing = false;
        self.pricing_item = None;
        let unmarked = self.left_unmarked();
        self.together.clear();
        self.selected = Some(path.to_string());
        self.say(Tone::Done, format!("Selected {path}.{}", unmarked.map(|u| format!("\n{u}")).unwrap_or_default()));
        self.touch();
    }
    /// Shift and a click (call 169): the thing is added to what is selected, or taken
    /// out of it if it is already in. The one picked last has the panel.
    pub fn select_also(&mut self, path: &str) {
        if self.bench_refuses(path) {
            return;
        }
        self.choosing = false;
        let Some(current) = self.selected.clone() else { return self.select(path) };
        let unmarked = self.left_unmarked();
        if current == path {
            self.selected = self.together.pop();
            self.say(Tone::Done, format!("Took {path} out of what is selected. {}", self.how_many_selected()));
        } else if let Some(at) = self.together.iter().position(|p| p == path) {
            self.together.remove(at);
            self.say(Tone::Done, format!("Took {path} out of what is selected. {}", self.how_many_selected()));
        } else {
            self.together.push(current);
            self.selected = Some(path.to_string());
            self.say(Tone::Done, format!("Added {path}. {}", self.how_many_selected()));
        }
        if let Some(unmarked) = unmarked {
            let said = self.message.clone();
            self.say(Tone::Done, format!("{said}\n{unmarked}"));
        }
        self.touch();
    }
    /// Every path that is selected, the last picked first.
    pub fn all_selected(&self) -> Vec<String> {
        self.selected.iter().chain(self.together.iter().rev()).cloned().collect()
    }
    pub fn is_selected(&self, path: &str) -> bool {
        self.selected.as_deref() == Some(path) || self.together.iter().any(|p| p == path)
    }
    fn how_many_selected(&self) -> String {
        match self.together.len() + usize::from(self.selected.is_some()) {
            0 => "Nothing is selected.".to_string(),
            1 => "1 thing is selected.".to_string(),
            n => format!("{n} things are selected."),
        }
    }
    /// Start typing one value. Whatever was being typed before is let go.
    pub fn open(&mut self, field: Entry, text: impl Into<String>) {
        self.letting_go(Some(field));
        self.form.clear();
        self.form_at = 0;
        self.entry_line = None;
        // A field that takes the keyboard puts the list of assemblies away: left open,
        // a click on one of them did nothing until the field closed, and then put the
        // assembly on a frame later, by surprise (R21-31).
        self.choosing = false;
        self.give = None;
        // What is typed next goes after what the field opens with. ("Typing replaces"
        // is for a field of a set that opens already filled; left on from a tool's
        // sizes accepted with Enter, it threw away the first digit of the first
        // length typed after: 41' 3" was placed as 1' 3", without a word.)
        self.fresh = false;
        self.entry = Some((field, text.into()));
        self.touch();
    }
    /// Start typing fields that go together, in the one numbered `at`.
    pub fn open_form(&mut self, field: Entry, values: Vec<String>, at: usize) {
        self.entry_line = None;
        self.form_at = at.min(values.len().saturating_sub(1));
        self.fresh = values.get(self.form_at).is_some_and(|v| !v.is_empty());
        self.entry = Some((field, values.get(self.form_at).cloned().unwrap_or_default()));
        self.form = values;
        self.touch();
    }
    /// A form opened again after what was typed in it was refused: the field the refusal
    /// is about holds what was typed, and the next key adds to it. (Opened as a fresh
    /// form is, the next key replaced it: told "type the unit with it", a person typed
    /// " ft" after the 9 and lost the 9: J24B-45.)
    pub fn reopen_form(&mut self, field: Entry, values: Vec<String>, at: usize) {
        self.open_form(field, values, at);
        self.fresh = false;
    }
    /// What a button does: the key it stands for. A value half typed is let go first, as
    /// a click elsewhere lets go of a field in any program.
    pub fn press(&mut self, key: KeyCode) {
        self.letting_go(None);
        if self.entry.take().is_some() {
            self.form.clear();
            self.measuring = None;
        }
        self.pressed.push(key);
        self.touch();
    }
}

pub struct PlaneInfo {
    pub path: String,
    pub name: String,
    pub pitch: Option<f64>,
    pub pitch_status: Status,
    pub area: Option<f64>,
    pub area_status: Status,
    pub condition: Option<String>,
    /// The plane placed in space, when it has everything that takes.
    pub solid: Option<roof::SolidPlane>,
}

impl PlaneInfo {
    pub fn worst(&self) -> Status {
        self.pitch_status.max(self.area_status)
    }
    /// "plane 3" is facet 3; a plane with a name of its own keeps it.
    pub fn short(&self) -> String {
        self.name.strip_prefix("plane ").unwrap_or(&self.name).to_string()
    }
    /// What the plane is called on its tag (call 279): the model's own name, "plane 4", with
    /// its word and a capital, "Plane 4", so its number is never read into the area beside
    /// it; a plane with a name of its own keeps it.
    pub fn tag_name(&self) -> String {
        if self.name.starts_with("plane ") { format!("Plane {}", self.short()) } else { self.name.clone() }
    }
}

pub struct LineInfo {
    pub path: String,
    pub name: String,
    pub kind: Kind,
    pub length: Option<f64>,
    pub status: Status,
    /// Its two ends as plan east, plan north, height, when a plane it lies on is placed.
    pub ends: Option<[[f64; 3]; 2]>,
    pub planes: Vec<String>,
}

/// A system as the windows list it.
pub struct SystemInfoRow {
    pub takeoff: SystemTakeoff,
    /// How many of its elements are drawn.
    pub drawn: usize,
}

#[derive(Resource, Default)]
pub struct Snapshot {
    /// Each wall as the takeoff reads it, by path, and each room's clear size or why it has none (call 505).
    pub wall_reads: std::collections::HashMap<String, buildos_world::building::WallRead>,
    pub clear_sizes: std::collections::BTreeMap<String, Result<buildos_world::building::ClearSize, &'static str>>,
    pub revision: u64,
    /// The item on the bench, laid out: its floor, its dimensions, its framing (call 195).
    pub bench: Option<crate::bench::Layout>,
    /// What the item on the bench is drawn as: its blocks, each worked by the model at its sizes (call 205).
    pub bench_shape: Option<crate::bench::DrawnShape>,
    /// The blocks of each thing set down that is drawn as a shape of the job's own, by its path, and of the item on the bench
    /// by the item's path (`bench::own_blocks`): the scene draws what is here.
    pub shaped: std::collections::HashMap<String, Vec<buildos_world::building::forms::Block>>,
    /// Of those, the ones whose shape was kept from a starter, with everything that starter is drawn with (`bench::own_parts`).
    pub kept: std::collections::HashMap<String, Vec<buildos_world::building::forms::Part>>,
    pub title: String,
    pub file: String,
    pub roof_path: String,
    pub roof_name: String,
    /// Values of the job at each status: Known, Assumed, Unknown.
    pub tally: (usize, usize, usize),
    /// The same of the rows of the tables nothing of the job uses (call 473 point 5): said where the tables are shown.
    pub tables_tally: (usize, usize, usize),
    /// What the job comes to both ways (`view::pricing`).
    pub pricing: Option<view::Pricing>,
    /// What nothing is priced on, by type and by kind (`view::not_priced_groups`, call 374).
    pub not_priced_groups: Vec<view::NotPricedGroup>,
    /// Each thing nothing is priced on, by path (`view::not_priced_paths`, call 381): a list of things marks them.
    pub not_priced_paths: Vec<String>,
    /// The estimate sheet and its recap (`view::estimate`).
    pub estimate: Option<view::Estimate>,
    /// The drawings laid under the storeys.
    pub drawings: Vec<crate::plans::Laid>,
    /// What clashes (`building::clash::clashes`), or why that could not be worked out.
    pub clashes: Option<Result<buildos_world::building::clash::Clashes, String>>,
    /// Where each of `clashes.found` is, then each of its holes: the level, the room and the place (`clash::places_of`, call 490).
    pub clash_at: (Vec<buildos_world::building::clash::Whereabouts>, Vec<buildos_world::building::clash::Whereabouts>),
    /// The two things of each of `clashes.found` by what they are and their size (`clash::pairs_said`, call 490).
    pub clash_pairs: Vec<String>,
    /// What is still to be verified in the field (`vif::vif`).
    pub verify: buildos_world::vif::Vif,
    /// What each wall, roof plane, window and door is finished with, read from what is
    /// priced on it.
    pub dress: buildos_world::finish::Dress,
    /// The job's assemblies: each one's name, what it goes on, and how many lines it has.
    pub assemblies: Vec<(String, Vec<Kind>, usize)>,
    /// What the card of the tool in hand says what it draws is priced as (call 378): Some(None) "Not priced", Some(Some(name))
    /// an assembly; None where the tool's card has no such field or its sizes are not yet a size (`tools::card_reads`).
    pub card_priced: Option<Option<String>>,
    /// The job's materials, by name, in the job's order: what Material picks from.
    pub materials: Vec<String>,
    /// The job's items (things to place, made from makers' sheets): each one's path,
    /// its name, what kind of thing it is, and its size as said, or what is missing.
    pub items: Vec<(String, String, Kind, String, u8)>,
    /// The codes of the cabinet boxes the job's items have (`editing::box_codes`), in the
    /// order the item library has them: what the Cabinets tool's boxes are typed from.
    pub boxes: Vec<String>,
    /// This job set beside the layouts that were picked (`view::options`).
    pub layouts: Option<view::Options>,
    pub totals: Option<view::RoofTotals>,
    pub planes: Vec<PlaneInfo>,
    pub lines: Vec<LineInfo>,
    /// What is not yet Known, grouped by what it rests on: status, what, why.
    pub notes: Vec<(Status, String, String)>,
    /// The selected element with every value on it.
    pub selected: Option<view::ElementRows>,
    /// Which of the selected element's entered values a measurement can be put on: each
    /// by its name, and whether it is one length.
    pub takes: Vec<(String, bool)>,
    /// How a selected door opens, in the words said at it (`building::hand::at_door`, contract 500W).
    pub door: Option<buildos_world::building::hand::AtDoor>,
    /// For a selected plane solved from a footprint: the roof and the edge it rises from.
    pub rises_from: Option<(String, usize)>,
    /// A selected plane's corners as plan east, plan north and height, in feet.
    pub corners: Vec<[f64; 3]>,
    /// Everything in the job on plan, low corner and high corner, and its highest point.
    pub extent: Option<([f64; 2], [f64; 2], f64)>,
    /// The same reach before a drawing's corners are added to it: what is built, and None while nothing is
    /// (call 349: "Whole job" frames this where a drawing is laid in the job).
    pub built: Option<([f64; 2], [f64; 2], f64)>,
    /// The rest of the building, placed in space.
    pub drawn: Vec<Placement>,
    /// The joists of each floor and the rafters of each roof plane that a priced line names,
    /// laid as lines on the plan (`building::frames`, call 177).
    pub frames: Vec<buildos_world::building::frames::Frame>,
    /// Each piece of outside trim the job's lines price, where it lies, and what is left out and why
    /// (`trim::lay`, call 184): the window draws these and works nothing out.
    pub trim: buildos_world::trim::Laid,
    /// The level each thing a piece of trim is on stands on, by the thing's path (an eave is on none).
    pub trim_on: std::collections::HashMap<String, String>,
    /// Each wall's gable, by its path: the wall's top as points (feet along its line, feet above the datum) and the area
    /// (`gable::figures`, call 192). The window draws the wall to the top and works nothing out.
    pub gables: std::collections::HashMap<String, buildos_world::gable::Gable>,
    /// The levels whose floors were laid out to the walls' center lines (the Floor tool's way): their
    /// floor area is not the rooms' (call 193, F).
    pub floors_to_centres: std::collections::HashSet<String>,
    /// Levels whose floor is a slab laid to the outside face of its walls (call 455).
    pub floors_to_outside: std::collections::HashSet<String>,
    /// The windows and doors a line prices casing on by the each (the starter's "Casing and trim at the window"): the
    /// window draws its own standard casing on these, a drawing and in no quantity (call 193, A).
    pub cased: std::collections::HashSet<String>,
    /// What has no shape to draw, and why.
    pub not_drawn: Vec<(String, String)>,
    pub storeys: Vec<StoreyTotals>,
    pub systems: Vec<SystemInfoRow>,
    /// How many elements of each discipline are drawn.
    pub counts: Vec<(Discipline, usize)>,
    /// Every wall, floor and room as the sheet lists it: storey path, then the element's rows.
    pub fabric: Vec<(String, view::ElementRows)>,
    /// Where each room was named, by its path, in feet on the plan: where its name is
    /// written on the plan.
    pub room_points: std::collections::HashMap<String, [f64; 2]>,
    /// Each room line (call 153): its path, its storey, and its two ends in feet on the
    /// plan. Drawn dashed on plan; it has no shape in 3D.
    pub room_lines: Vec<(String, String, [[f64; 2]; 2])>,
    /// What the work does to each thing that is marked, by path (call 148). A thing not
    /// here is new.
    pub work: std::collections::HashMap<String, buildos_world::WorkStatus>,
}

impl Snapshot {
    pub fn system(&self, path: &str) -> Option<&SystemTakeoff> {
        self.systems.iter().map(|s| &s.takeoff).find(|s| s.path == path)
    }
    /// The colour an element of the building is drawn in, by the system it is on.
    pub fn classification(&self, system: Option<&String>) -> &str {
        system.and_then(|p| self.system(p)).map(|s| s.classification.as_str()).unwrap_or("")
    }
}

/// Read the world again whenever it has changed.
pub fn refresh(mut doc: ResMut<Doc>, mut snap: ResMut<Snapshot>) {
    if snap.revision == doc.revision {
        return;
    }
    let doc = &mut *doc;
    let mut s = Snapshot { revision: doc.revision, ..default() };
    s.title = doc.job.world.get::<JobInfo>(doc.job.root()).map(|j| j.title.clone()).unwrap_or_default();
    s.file = doc.path.file_name().and_then(|f| f.to_str()).unwrap_or("").to_string();
    let elements = view::elements(&mut doc.job);
    // What each thing is called, for everything written on screen (`theme::spoken`).
    // The job itself has no name but its path in the file: it is "the job".
    crate::theme::name_these(elements.iter().map(|e| (e.path.clone(), if e.name == e.path && e.kind == Kind::Job { "the job".to_string() } else { e.name.clone() })).collect());
    let pricing = view::pricing(&mut doc.job);
    doc.twice = pricing.counted_twice_said();
    s.pricing = Some(pricing);
    s.not_priced_groups = view::not_priced_groups(&mut doc.job);
    s.not_priced_paths = view::not_priced_paths(&mut doc.job);
    s.estimate = Some(view::estimate(&mut doc.job));
    // The heading, Open items and the next step are of the job (call 473 point 5): a row of the tables that nothing of the job
    // uses is counted where the tables are shown. The model says which (`view::of_the_tables`).
    let tables = view::of_the_tables(&mut doc.job, &elements);
    // Counted as the list has them (call 511): an item's size, and the size of what was set down from it, are one (call 505).
    let once = view::sizes_once(&mut doc.job, &elements);
    let apart = view::split(&once, &tables);
    s.wall_reads = elements.iter().filter(|el| el.kind == Kind::Wall).filter_map(|el| {
        let e = doc.job.find(&el.path)?;
        Some((el.path.clone(), buildos_world::building::wall_read(&doc.job.world, e)?))
    }).collect();
    s.clear_sizes = buildos_world::building::clear_sizes(&mut doc.job);
    s.tally = apart.building;
    s.tables_tally = apart.chest;
    s.clashes = Some(buildos_world::building::clash::clashes(&mut doc.job, None));
    // Where each clash and each hole is, to the room (calls 177 and 490): the model's own.
    if let Some(Ok(found)) = &s.clashes {
        s.clash_at = buildos_world::building::clash::places_of(&mut doc.job, found);
        s.clash_pairs = buildos_world::building::clash::pairs_said(&mut doc.job, found);
    }
    s.verify = buildos_world::vif::vif(&mut doc.job);
    s.dress = buildos_world::finish::dress(&mut doc.job);
    s.assemblies = {
        let mut q = doc.job.world.query::<(&buildos_world::Node, &buildos_world::Recipe)>();
        let by_path: std::collections::HashMap<String, (String, Vec<Kind>, usize)> = q.iter(&doc.job.world).map(|(n, r)| (n.path.clone(), (n.name.clone(), r.applies_to.clone(), r.cost.lines.len()))).collect();
        // In the job's own order, which is the library's.
        doc.job.order.iter().filter_map(|e| doc.job.world.get::<buildos_world::Node>(*e)).filter_map(|n| by_path.get(&n.path).cloned()).collect()
    };
    // What the card of the tool in hand reads, from its sizes as they stand: as typed so far while they are being typed.
    s.card_priced = {
        let typing = match &doc.entry {
            Some((Entry::Settings(tool), typed)) => Some((*tool, typed.clone())),
            _ => None,
        };
        match typing.as_ref().map(|t| t.0).or(doc.draw.tool).filter(|t| t.priced_on_card()) {
            Some(tool) => {
                let sizes = match &typing {
                    Some((_, typed)) => {
                        let mut v = doc.form.clone();
                        v.resize(tool.takes(), String::new());
                        if let Some(at) = v.get_mut(doc.form_at) {
                            *at = typed.clone();
                        }
                        v
                    }
                    None => doc.draw.settings.get(tool.name()).cloned().unwrap_or_default(),
                };
                crate::tools::card_reads(doc, tool, &sizes)
            }
            None => None,
        }
    };
    s.materials = doc.job.order.iter().filter(|e| doc.job.world.get::<Kind>(**e) == Some(&Kind::Material)).filter_map(|e| doc.job.world.get::<buildos_world::Node>(*e)).map(|n| n.name.clone()).collect();
    s.items = {
        let mut q = doc.job.world.query::<(&buildos_world::Node, &buildos_world::Item)>();
        let mut all: Vec<(String, String, Kind, String, u8)> = q
            .iter(&doc.job.world)
            .map(|(n, it)| {
                let size = match it.size_ft() {
                    Ok((sides, ..)) => buildos_world::units::size_said(sides),
                    Err(why) => why,
                };
                (n.path.clone(), n.name.clone(), it.category, size, it.division.map(|d| d.number()).unwrap_or(0))
            })
            .collect();
        // Trade by trade, and by name within a trade; what says no trade comes last.
        all.sort_by(|a, b| (a.4 == 0).cmp(&(b.4 == 0)).then(a.4.cmp(&b.4)).then(a.1.cmp(&b.1)).then(a.0.cmp(&b.0)));
        all
    };
    // The bench (call 195): where the item's floor and dimensions stand, the model's own sizes in its own words.
    s.bench = doc.bench.as_ref().and_then(|b| crate::bench::layout(&mut doc.job, &b.item).ok());
    s.bench_shape = doc.bench.as_ref().and_then(|b| crate::bench::drawn_shape(&mut doc.job, &b.item));
    s.boxes = buildos_world::editing::box_codes(&mut doc.job).into_iter().map(|(_, name)| name).collect();
    doc.glass.no_boxes = s.boxes.is_empty();
    s.layouts = if doc.beside.is_empty() {
        None
    } else {
        let mut jobs: Vec<&mut Job> = vec![&mut doc.job];
        jobs.extend(doc.beside.iter_mut().map(|b| &mut b.job));
        Some(view::options(&mut jobs))
    };
    if doc.selected.as_ref().is_some_and(|sel| doc.job.find(sel).is_none()) {
        doc.selected = None;
    }
    if doc.selected.is_none() {
        doc.together.clear();
    }
    if doc.placing.as_ref().is_some_and(|item| doc.job.find(item).is_none()) {
        doc.placing = None;
    }
    let mut lo = [f64::MAX; 2];
    let mut hi = [f64::MIN; 2];
    let mut top = f64::MIN;
    let mut reach = |p: [f64; 3]| {
        lo = [lo[0].min(p[0]), lo[1].min(p[1])];
        hi = [hi[0].max(p[0]), hi[1].max(p[1])];
        top = top.max(p[2]);
    };

    // The roof on show.
    let mut solved: Vec<String> = Vec::new();
    if let Some(roof_path) = doc.roof.clone() {
        s.roof_name = elements.iter().find(|e| e.path == roof_path).map(|e| e.name.clone()).unwrap_or_default();
        let under: Vec<String> = doc.job.children().get(&roof_path).map(|c| c.values().cloned().collect()).unwrap_or_default();
        let (solid, _) = roof::solid_planes(&mut doc.job);
        let w = &doc.job.world;
        let index: std::collections::HashMap<String, Entity> = doc.job.order.iter().filter_map(|e| w.get::<buildos_world::Node>(*e).map(|n| (n.path.clone(), *e))).collect();
        let measure = |e: Entity, name: &str| w.get::<Measure>(e).and_then(|m| m.0.get(name)).map(|d| (d.value, d.status)).unwrap_or((None, Status::Unknown));
        for el in elements.iter().filter(|e| under.contains(&e.path)) {
            let Some(&e) = index.get(&el.path) else { continue };
            if w.get::<Solved>(e).is_some() {
                solved.push(el.path.clone());
            }
            if el.kind.is_area() {
                let (area, area_status) = measure(e, "surface_area");
                let pitch = w.get::<Pitch>(e).map(|p| (p.0.value, p.0.status)).unwrap_or((None, Status::Unknown));
                s.planes.push(PlaneInfo {
                    path: el.path.clone(),
                    name: el.name.clone(),
                    pitch: pitch.0,
                    pitch_status: pitch.1,
                    area,
                    area_status,
                    condition: w.get::<Condition>(e).and_then(|c| c.0.value.clone()),
                    solid: solid.iter().find(|p| p.path == el.path).cloned(),
                });
            } else if el.kind.is_run() {
                // A parapet stands on the plan; every other line is measured on the slope.
                let (length, status) = measure(e, if el.kind == Kind::Parapet { "plan_length" } else { "true_length" });
                let run = w.get::<Run>(e);
                let planes: Vec<String> = run.map(|r| r.planes.clone()).unwrap_or_default();
                // A line's height comes from a plane it lies on.
                let on = planes.iter().find_map(|p| solid.iter().find(|x| x.path == *p));
                let ends = run.and_then(|r| r.ends_ft()).zip(on).map(|([a, b], plane)| [[a[0], a[1], plane.height_at(a)], [b[0], b[1], plane.height_at(b)]]);
                s.lines.push(LineInfo { path: el.path.clone(), name: el.name.clone(), kind: el.kind, length, status, ends, planes });
            }
        }
        for plane in s.planes.iter().filter_map(|p| p.solid.as_ref()) {
            for p in &plane.points {
                reach([p[0], p[1], plane.height_at(*p)]);
            }
        }
        s.totals = Some(view::roof_totals(&mut doc.job, &roof_path));
        s.roof_path = roof_path;
    }

    // The rest of the building.
    let (drawn, not_drawn) = building::placements(&mut doc.job);
    for p in &drawn {
        match &p.shape {
            building::Shape::Wall { a, b, base, height, .. } => {
                reach([a[0], a[1], base + height]);
                reach([b[0], b[1], base + height]);
            }
            building::Shape::Floor { boundary, top, .. } => boundary.iter().for_each(|q| reach([q[0], q[1], *top])),
            // What runs out of the building (a service, a drain) does not set the frame.
            _ => {}
        }
    }
    for d in [Discipline::Architecture, Discipline::Mechanical, Discipline::Electrical, Discipline::Plumbing] {
        s.counts.push((d, drawn.iter().filter(|p| p.discipline == d).count()));
    }
    s.systems = building::takeoff(&mut doc.job).into_iter().map(|t| SystemInfoRow { drawn: drawn.iter().filter(|p| p.system.as_deref() == Some(t.path.as_str())).count(), takeoff: t }).collect();
    s.storeys = building::storey_totals(&mut doc.job);
    // By the storey each is under in the job, whether or not it can be drawn: a wall with
    // no height is still a row of its storey's table.
    let on = building::storeys_of(&mut doc.job);
    for el in elements.iter().filter(|e| matches!(e.kind, Kind::Wall | Kind::Floor | Kind::Room)) {
        s.fabric.push((on.get(&el.path).cloned().unwrap_or_default(), el.clone()));
        if el.kind == Kind::Room {
            if let Some(point) = doc.job.find(&el.path).and_then(|e| doc.job.world.get::<buildos_world::Room>(e)).and_then(|r| r.point_ft()) {
                s.room_points.insert(el.path.clone(), point);
            }
        }
    }
    for el in elements.iter().filter(|e| e.kind == Kind::Floor) {
        // Which line of its walls it is measured to: the floor's own value (call 460), read and not worked here.
        let said = doc.job.find(&el.path).and_then(|e| Some((doc.job.world.get::<buildos_world::Floor>(e)?, doc.job.world.get::<buildos_world::building::FloorEdge>(e))));
        let edge = said.and_then(|(floor, said)| floor.edge(said)).and_then(|e| e.value);
        if let (Some(edge), Some(storey)) = (edge, on.get(&el.path)) {
            let to = if edge == buildos_world::building::OUTSIDE_FACE { &mut s.floors_to_outside } else { &mut s.floors_to_centres };
            to.insert(storey.clone());
        }
    }
    for el in elements.iter().filter(|e| e.kind == Kind::RoomLine) {
        if let Some(ends) = doc.job.find(&el.path).and_then(|e| doc.job.world.get::<buildos_world::RoomLine>(e)).and_then(|r| r.line_ft()) {
            s.room_lines.push((el.path.clone(), on.get(&el.path).cloned().unwrap_or_default(), ends));
        }
    }
    s.shaped = crate::bench::own_blocks(&mut doc.job, &drawn, doc.bench.as_ref().map(|b| b.item.as_str()));
    s.kept = crate::bench::own_parts(&mut doc.job, &drawn, doc.bench.as_ref().map(|b| b.item.as_str()));
    s.drawn = drawn;
    s.not_drawn = not_drawn;
    s.frames = buildos_world::building::frames::frames(&mut doc.job);
    s.trim = buildos_world::trim::lay(&mut doc.job);
    s.cased = casing_by_the_each(&mut doc.job);
    s.gables = buildos_world::gable::figures(&mut doc.job).into_iter().filter(|g| !g.top.is_empty() || g.area.value.is_none()).map(|g| (g.path.clone(), g)).collect();
    s.trim_on = s.trim.pieces.iter().filter_map(|p| on.get(&p.of).map(|st| (p.of.clone(), st.clone()))).collect();
    s.work = {
        let mut q = doc.job.world.query::<(&buildos_world::Node, &buildos_world::Work)>();
        q.iter(&doc.job.world).filter_map(|(n, w)| w.status.value.map(|v| (n.path.clone(), v))).collect()
    };
    s.built = (lo[0] <= hi[0]).then_some((lo, hi, top));
    // A drawing laid under a storey is part of what there is to look at.
    s.drawings = crate::plans::laid(&mut doc.job);
    for l in &s.drawings {
        let (a, b) = (l.on_plan([0.0, 0.0]), l.on_plan(l.drawing.size));
        for p in [a, b] {
            lo = [lo[0].min(p[0]), lo[1].min(p[1])];
            hi = [hi[0].max(p[0]), hi[1].max(p[1])];
            top = top.max(0.0);
        }
    }

    if lo[0] <= hi[0] {
        s.extent = Some((lo, hi, top));
        // The view's origin: the middle of the building on plan, at the datum. Set once,
        // so the picture does not jump when an edit moves something.
        if !doc.framed {
            doc.origin = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, 0.0];
        }
    }

    // What is not yet Known. Solved planes and lines rest on their roof's footprint, which
    // is listed itself; a condition's recipe is a blank form, not this job's unknowns.
    let mut groups: Vec<(Status, String, Vec<String>)> = Vec::new();
    let mut same: Vec<(String, Status, String, String, Vec<String>)> = Vec::new();
    // A line the price leaves out is listed once, by the model's own count (`sheet::open_items`): not again by its unit cost and its extension.
    let left_out: std::collections::HashSet<(String, String)> = s.estimate.iter().flat_map(|e| e.lines_left_out()).map(|(l, _)| (l.path.clone(), l.description.clone())).collect();
    let listed = |path: &str, label: &str| label.strip_prefix("unit cost: ").or(label.strip_prefix("extension: ")).is_some_and(|what| left_out.contains(&(path.to_string(), what.to_string())));
    for el in &once {
        if el.kind == Kind::Condition || solved.contains(&el.path) || tables.contains(&el.path) {
            continue;
        }
        for r in el.rows.iter().filter(|r| r.status != Status::Known && !listed(&el.path, &r.label)) {
            if r.label == "solved roof" {
                s.notes.push((r.status, if r.text == "not solved" { format!("{}: its planes could not be worked out", el.name) } else { format!("{}: worked out, with a note", el.name) }, r.note.clone()));
                continue;
            }
            if r.derived {
                // A figure refused for a reason of its own (an opening that does not fit,
                // a line that does not fit its planes) is said with the reason. One that
                // is only flagged because an input is, is covered by that input's entry.
                // What an element comes to follows from its lines' extensions, and a line
                // with no price is already listed by its unit cost: saying each of those
                // again would bury the one thing there is to settle. An extension refused
                // for a reason of its own (less than a cent) is still said.
                let follows = r.label.starts_with("comes to,") || (r.label.starts_with("extension:") && (r.note.starts_with("the line has no price") || r.note.starts_with("the line has no quantity")));
                if !r.note.is_empty() && !follows {
                    // A figure that is there and flagged is said with its figure; only
                    // one that is not there "has no figure".
                    let said = match r.number {
                        Some(_) => format!("{} of {}: {}", crate::panels::pretty(&r.label), el.name, crate::panels::shown(r)),
                        None => format!("{} of {} is Unknown", crate::panels::pretty(&r.label), el.name),
                    };
                    // Figures of one thing with one reason are one row, with a count (call 178).
                    match same.iter_mut().find(|g| g.0 == el.path && g.1 == r.status && g.2 == r.note) {
                        Some(g) => g.4.push(said),
                        None => same.push((el.path.clone(), r.status, r.note.clone(), el.name.clone(), vec![said])),
                    }
                }
                continue;
            }
            // The thing first, then what about it, then what is known of it: "Hot to
            // the kitchen sink, elbow 1, what it is: unknown". (J19-19: it read "What it
            // is of hot to the kitchen sink, elbow 1: unknown", which nobody says.)
            let mut thing = el.name.clone();
            if let Some(first) = thing.get_mut(0..1) {
                first.make_ascii_uppercase();
            }
            // A place is written as the panel writes it, E and N in feet and inches,
            // never as a bracketed pair of decimal feet.
            let said = if r.label == "file" {
                // What a drawing was taken from, said as a person says it, with no file
                // word and no ending (call 178): a scan by its name and where it is cut,
                // any other by its title.
                let (from, page) = r.text.rsplit_once(", page ").map(|(a, b)| (crate::bring::titled(a), Some(b.to_string()))).unwrap_or((crate::bring::titled(&r.text), None));
                match from.split_once(" cut at ") {
                    Some((scan, height)) => format!("Scan {scan}, cut {} above the floor: {}", height.trim_end_matches(" 0 in"), status_word(r.status)),
                    None => format!("{thing}, taken from {}{}: {}", crate::panels::plain_stem(&from), page.filter(|p| p != "1").map(|p| format!(", page {p}")).unwrap_or_default(), status_word(r.status)),
                }
            } else {
                format!("{thing}, {}: {}", r.label, crate::panels::places(&crate::theme::trade(&r.text)))
            };
            // Each drawing is its own row: three scans are three, not "and 2 more".
            if r.label == "file" {
                s.notes.push((r.status, said, r.basis.clone()));
                continue;
            }
            match groups.iter_mut().find(|g| g.0 == r.status && g.1 == r.basis) {
                Some(g) => g.2.push(said),
                None => groups.push((r.status, r.basis.clone(), vec![said])),
            }
        }
    }
    for (_, status, note, name, said) in same {
        let mut name = name;
        if let Some(first) = name.get_mut(0..1) {
            first.make_ascii_uppercase();
        }
        let what = if said.len() == 1 { said[0].clone() } else { format!("{name}: {} figures are not worked out", said.len()) };
        s.notes.push((status, what, note));
    }
    for (path, why) in &s.not_drawn {
        // Said by its name, with its path after it: a person reads the name.
        let name = elements.iter().find(|e| e.path == *path).map(|e| e.name.as_str()).filter(|n| !n.is_empty());
        let called = name.map(|n| format!("{n} ({path})")).unwrap_or_else(|| path.clone());
        s.notes.push((Status::Unknown, format!("{called} is not drawn"), why.clone()));
    }
    for (status, why, said) in groups {
        let what = if said.len() == 1 { said[0].clone() } else { format!("{}, and {} more for the same reason", said[0], said.len() - 1) };
        s.notes.push((status, what, why));
    }
    s.notes.sort_by(|a, b| b.0.cmp(&a.0));

    if let Some(sel) = doc.selected.clone() {
        s.rises_from = doc.job.find(&sel).and_then(|e| doc.job.world.get::<Solved>(e)).and_then(|x| x.edge.map(|edge| (x.from.clone(), edge)));
        if let Some(solid) = s.planes.iter().find(|p| p.path == sel).and_then(|p| p.solid.as_ref()) {
            s.corners = solid.points.iter().map(|p| [p[0], p[1], solid.height_at(*p)]).collect();
        }
        s.selected = elements.into_iter().find(|e| e.path == sel);
        s.takes = buildos_world::editing::takes(&mut doc.job, &sel);
        s.door = s.selected.as_ref().filter(|e| e.kind == Kind::Door).and_then(|_| buildos_world::building::hand::at_door(&mut doc.job, &sel));
    }
    *snap = s;
}

/// A plan point and a height, as a point in the view: x east, y up, z south.
pub fn to_view(origin: [f64; 3], p: [f64; 3]) -> Vec3 {
    Vec3::new((p[0] - origin[0]) as f32, (p[2] - origin[2]) as f32, -((p[1] - origin[1]) as f32))
}

/// A value's certainty in a word.
fn status_word(s: Status) -> &'static str {
    match s {
        Status::Known => "Known",
        Status::Assumed => "Assumed",
        Status::Unknown => "Unknown",
    }
}

/// The windows and doors with a line that is about casing and is not priced by its length: casing "by the each". A line
/// that is taken out of the work, or is about the inside ("Interior casing"), does not count.
fn casing_by_the_each(job: &mut buildos_world::Job) -> std::collections::HashSet<String> {
    let mut out = std::collections::HashSet::new();
    for &e in &job.order.clone() {
        let (Some(node), Some(kind)) = (job.world.get::<buildos_world::Node>(e), job.world.get::<Kind>(e).copied()) else { continue };
        if !matches!(kind, Kind::Window | Kind::Door) {
            continue;
        }
        let Some(cost) = job.world.get::<buildos_world::Cost>(e) else { continue };
        let by_each = cost.lines.iter().any(|l| {
            let words: Vec<String> = l.description.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_string).collect();
            let about = words.iter().any(|w| w == "casing") && !words.iter().any(|w| matches!(w.as_str(), "interior" | "inside" | "inner"));
            let by_length = buildos_world::formula::parse(&l.quantity).is_ok_and(|x| buildos_world::formula::names(&x).iter().any(|n| n == buildos_world::trim::CASING_LENGTH));
            !l.off && about && !by_length && !buildos_world::finish::not_in_the_work(&l.description)
        });
        if by_each {
            out.insert(node.path.clone());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plane(name: &str) -> PlaneInfo {
        PlaneInfo { path: "plane-1".into(), name: name.into(), pitch: Some(8.0), pitch_status: Status::Known, area: Some(97.0), area_status: Status::Known, condition: None, solid: None }
    }

    /// Call 279: a plane's tag calls it by its word, so "4 97 SF" is never read as "497 SF".
    #[test]
    fn a_planes_tag_says_plane_and_its_number() {
        assert_eq!(plane("plane 4").tag_name(), "Plane 4");
        assert_eq!(plane("plane 12").tag_name(), "Plane 12");
        // A plane given a name of its own keeps it.
        assert_eq!(plane("Porch roof").tag_name(), "Porch roof");
    }
}
