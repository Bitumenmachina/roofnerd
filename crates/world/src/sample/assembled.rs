//! The sample whole house made the way a job is made (call 399, contract 399D): the starter's assemblies brought in, each
//! type, kind or thing priced as the starter assembly that fits it, and a made-up price list behind the lines. Nothing here
//! is from a real job, a real yard or a real price sheet: every name and figure is invented and says so.
//!
//! It is `house()` with the foundation `house_priced()` draws, and nothing else drawn. Every step is a verb a person uses at
//! the command line: `import assemblies <job> starter`, `apply`, `set ... priced_as`, `material`, `set ... made_of`, `set
//! ... order|unit_cost --line`, `set <material> price`, `import prices --supplier`. No arithmetic is done here: the model
//! works out every quantity and every amount.

use super::{house, OK};
use crate::components::*;
use crate::editing::{self as ed, Entered, Top};
use crate::job::Job;
use crate::value::Status;

/// Where the estimator's own made-up prices and rates come from (call 399: Assumed).
pub const BOOK: &str = "made-up price book";
/// Where overhead and profit come from (Known, as `house_priced` has them).
const KEPT: &str = "made-up price";

/// The three made-up yards, in the order their lists are brought in: the first a material is quoted by gives the job its
/// price where it has none (call 108).
pub const YARDS: [&str; 3] = ["Cedar Flats Lumber (made up)", "Harlow Building Supply (made up)", "North Fork Millwork (made up)"];

/// What the three yards quote: the framing lumber, the sheathing and the gypsum board. Material, bought by, and each
/// yard's price in the order of `YARDS`.
pub const QUOTED_BY_ALL: [(&str, &str, [f64; 3]); 14] = [
    ("Stud, 2x6", "EA", [6.85, 7.10, 7.25]),
    ("Stud, 2x4", "EA", [4.15, 4.30, 4.45]),
    ("Plate, 2x6", "piece", [13.60, 14.05, 14.40]),
    ("Plate, 2x4", "piece", [8.90, 9.20, 9.45]),
    ("Header", "LF", [3.95, 4.10, 4.20]),
    ("Sill, 2x6", "LF", [0.86, 0.90, 0.92]),
    ("Sill, 2x4", "LF", [0.56, 0.58, 0.60]),
    ("Joist, 2x10", "EA", [24.80, 25.60, 26.10]),
    ("Rim joist", "LF", [2.95, 3.05, 3.10]),
    ("Wall sheathing", "sheet", [21.40, 22.10, 22.75]),
    ("Roof sheathing", "sheet", [23.60, 24.25, 24.90]),
    ("Subfloor", "sheet", [36.50, 37.40, 38.20]),
    ("Gypsum board", "sheet", [14.20, 13.85, 14.60]),
    // The roof's rafters are framing lumber too (call 402).
    ("Rafter, 2x8", "EA", [18.40, 18.95, 19.30]),
];

/// What the millwork yard (the third) alone quotes: the siding and the trim.
pub const QUOTED_BY_MILLWORK: [(&str, &str, f64); 6] = [("Lap siding", "SF", 4.35), ("Corner board", "LF", 2.85), ("Exterior casing", "LF", 2.40), ("Fascia", "LF", 3.10), ("Soffit", "SF", 3.65), ("Base and trim", "LF", 3.20)];

/// The estimator's own price for each other material the starter's lines are made of (Assumed, `BOOK`). Paint is bought by
/// the gallon and the weather barrier, the underlayment and the vapor barrier by the roll, as the starter orders them (call
/// 402, contract 402L). The ridge's and the hips' wood, what a finisher buys beside the board, tile's setting materials
/// and the paper under hardwood are the starter's rows of contract 410C, each priced here by the unit it is ordered by.
pub const OWN_PRICES: [(&str, &str); 27] = [
    ("Gravel base, 4 in", "$38/CY"),
    ("Vapor barrier", "$340/roll"),
    ("Welded wire reinforcing", "$0.28/SF"),
    ("Concrete, 4 in slab", "$165/CY"),
    ("Weather barrier", "$175/roll"),
    ("Batt insulation", "$0.95/SF"),
    ("Paint", "$46/gal"),
    ("Hardwood flooring", "$7.80/SF"),
    ("Tile flooring", "$6.40/SF"),
    ("Underlayment", "$95/roll"),
    ("Steel ridge beam", "$38/LF"),
    ("Downspout", "$64/EA"),
    ("Door hardware", "$145/EA"),
    ("Entry door, prehung", "$2,150/EA"),
    ("Interior door, prehung", "$310/EA"),
    ("Concrete", "$158/CY"),
    ("Bar, #4", "$0.78/lb"),
    ("Anchor bolt, 1/2 in, with nut and washer", "$2.40/EA"),
    // Contract 410C.
    ("Ridge board, 2x10", "$2.50/LF"),
    ("Hip rafter, 2x10", "$2.50/LF"),
    // By the pail of 4.5 gal and the roll of 250 ft, as the starter orders them (contract 411D).
    ("Joint compound", "$21.75/pail"),
    ("Joint tape", "$4.80/roll"),
    ("Board screws", "$6/lb"),
    ("Primer", "$32/gal"),
    ("Thinset mortar", "$24/bag"),
    ("Grout", "$22/bag"),
    // By the roll of 500 SF, as the starter orders it (contract 411D).
    ("Underlayment paper", "$58/roll"),
];

/// A Material line of the starter that names no material: the material it is made of here (added by the `material` verb,
/// named as the line is, but where an assembly of the starter has that name: a material and an assembly cannot share
/// one), the unit it is bought by and the estimator's price for it (empty: a yard's).
pub const MADE_HERE: [(&str, &str, &str, &str); 15] = [
    ("Toilet and bath accessories", "Toilet and bath accessories", "EA", "$420/EA"),
    ("Kitchen appliances", "Kitchen appliances", "EA", "$8,200/EA"),
    ("Cabinets", "Cabinets", "EA", "$14,800/EA"),
    ("Countertops", "Countertops", "EA", "$4,600/EA"),
    ("Closet shelving", "Closet shelving", "EA", "$620/EA"),
    ("Laundry appliances", "Laundry appliances", "EA", "$2,300/EA"),
    ("Ridge cap and vent", "Ridge cap and vent", "LF", "$14.50/LF"),
    ("Hip cap", "Hip cap, metal", "LF", "$12.80/LF"),
    ("Gutter", "Gutter, aluminum", "LF", "$8.75/LF"),
    ("Window unit", "Window unit", "EA", "$1,080/EA"),
    ("Flashing and sealant at the window", "Flashing and sealant at the window", "EA", "$42/EA"),
    ("Casing and trim at the window", "Casing and trim at the window", "EA", "$95/EA"),
    ("Window treatment", "Window treatment", "EA", "$340/EA"),
    ("Casing and trim at the door", "Casing and trim at the door", "EA", "$88/EA"),
    // "Base and trim" names no material in the starter either; it is the millwork yard's (above).
    ("Base and trim", "Base and trim", "LF", ""),
];

/// Each labor line of the starter's assemblies used here: its production rate and the wage (Assumed, `BOOK`). The finish
/// trades' wages are each a multiple of $4, so that no line of the house lands on a half cent (contract 410B).
pub const LABOR: [(&str, &str, &str); 18] = [
    ("Frame the floor and lay the subfloor", "45 SF/hr", "$58/hr"),
    ("Frame and sheathe the wall", "40 SF/hr", "$58/hr"),
    ("Hang the siding", "30 SF/hr", "$54/hr"),
    ("Frame the partition", "60 SF/hr", "$58/hr"),
    ("Install base and trim", "25 LF/hr", "$52/hr"),
    ("Sheathe the roof", "55 SF/hr", "$58/hr"),
    ("Set the window", "2.5 hr/EA", "$56/hr"),
    ("Hang the door", "1.5 hr/EA", "$56/hr"),
    ("Place the footing concrete", "1.5 CY/hr", "$50/hr"),
    ("Place the wall concrete", "1.5 CY/hr", "$50/hr"),
    // The finish trades (call 410 point 5 (b), contract 410B).
    ("Insulate the wall", "150 SF/hr", "$48/hr"),
    ("Hang and finish the board", "30 SF/hr", "$56/hr"),
    ("Paint the inside face", "100 SF/hr", "$52/hr"),
    ("Paint the partition", "100 SF/hr", "$52/hr"),
    ("Hang and finish the ceiling", "25 SF/hr", "$56/hr"),
    ("Paint the ceiling", "80 SF/hr", "$52/hr"),
    ("Lay the flooring", "25 SF/hr", "$56/hr"),
    ("Set the cabinets and tops", "16 hr/EA", "$56/hr"),
];

/// The entry door takes longer to hang than an inside one.
const ENTRY_DOOR_HOURS: &str = "3 hr/EA";
/// A tile floor is laid slower than a hardwood one.
const TILE_FLOOR_RATE: &str = "12 SF/hr";

/// Each subcontract or general line of the starter's assemblies used here, priced on the line (Assumed, `BOOK`). A line
/// whose price is the thing's is priced by `by_thing`.
pub const ON_THE_LINE: [(&str, &str); 16] = [
    ("Building permit", "$4,200"),
    ("Temporary power and toilets", "$1,800"),
    ("Dumpsters", "$2,600"),
    ("Final cleaning", "$1,250"),
    ("Excavation and grading", "$1.85/SF"),
    ("Place and finish concrete", "$2.40/SF"),
    ("Stone veneer wainscot, 3 ft", "$95/LF"),
    ("Standing seam roofing", "$11.50/SF"),
    ("Ductwork, installed", "$18/LF"),
    ("Piping, installed", "$9.50/LF"),
    ("Conduit, installed", "$7.25/LF"),
    ("Cable, pulled", "$2.25/LF"),
    ("Fixture, set and connected", "$640"),
    ("Trench for the footing", "$6.50/LF"),
    ("Footing forms, both sides", "$4.20/SF"),
    ("Wall forms, both faces", "$3.80/SF"),
];

/// Dampproofing is priced on the line too, once the wall says how far it goes below grade.
const DAMPPROOFING: (&str, &str) = ("Dampproofing, outside face", "$2.10/SF");

/// A piece of equipment or a device, by the word its name starts with: what setting and connecting it costs.
fn by_thing(name: &str) -> Option<&'static str> {
    Some(match name {
        "water heater" => "$2,100",
        "heat pump" => "$7,800",
        "air handler" => "$4,300",
        "panel" => "$2,900",
        "meter" => "$650",
        n if n.starts_with("receptacle") => "$145",
        n if n.starts_with("light") => "$185",
        _ => return None,
    })
}

/// The starter's assembly for a thing that is priced one by one (a run, a fixture, a piece of equipment), or a room or a
/// wall that has an assembly of its own. None where it takes its type's or its kind's, or where the starter has none.
fn own_assembly(name: &str, kind: Kind, on_ground: bool) -> Option<&'static str> {
    let plumbing = ["lavatory", "water closet", "tub", "kitchen sink"];
    Some(match kind {
        Kind::Wall if on_ground && name.ends_with(" wall") && name != "wet wall" => "Exterior wall, 2x6, lap siding over a stone wainscot",
        Kind::Room if name == "bath" => "Bath, tile floor",
        Kind::Room if name == "kitchen" => "Kitchen",
        Kind::Room if name == "utility" => "Laundry or utility room",
        Kind::Duct => "Duct run",
        Kind::Pipe => "Pipe run",
        Kind::Conduit => "Conduit run",
        Kind::Cable => "Cable run",
        Kind::Fixture if plumbing.iter().any(|p| name.starts_with(p)) => "Plumbing fixture",
        Kind::Fixture if name.starts_with("receptacle") || name.starts_with("light") => "Electrical device",
        Kind::Equipment if ["water heater", "heat pump", "air handler"].contains(&name) => "Mechanical equipment",
        Kind::Equipment if ["meter", "panel"].contains(&name) => "Electrical equipment",
        _ => return None,
    })
}

/// The made-up whole house priced from the starter's assemblies and a made-up price list (`buildos sixteen <file>
/// --assembled`). The same house as `house_priced()`: what the starter has no assembly for keeps the line `house_priced`
/// gives it.
pub fn house_assembled() -> Job {
    let mut job = house();
    let root = job.world.get::<Node>(job.root()).map(|n| n.path.clone()).expect(OK);
    let book = || Entered { status: Status::Assumed, source: BOOK };
    let on_line = |job: &mut Job, path: &str, field: &str, line: &str, value: &str| {
        job.set_on_line(path, field, Some(line), Some(value), Status::Assumed, BOOK).expect(OK);
    };
    // A line `house_priced` gives that the starter has no assembly for, as it gives it.
    let kept = |job: &mut Job, path: &str, line: &str, quantity: &str, class: Class, division: u8, price: &str| {
        job.add_line(path, line, quantity, Some(class), false).expect(OK);
        // The estimator's own made-up price, as every other is (call 402): Assumed.
        job.set_on_line(path, "unit_cost", Some(line), Some(price), Status::Assumed, BOOK).expect(OK);
        job.set_division(path, Some(line), Division::of_number(division).expect(OK)).expect(OK);
    };

    // ---- The foundation, drawn as `house_priced` draws it ----
    let (footing_type, foundation_type) = {
        let how = || Entered { status: Status::Known, source: "sample plan S-101" };
        let level = ed::storey(&mut job, "foundation", "-4 ft", "4 ft", how()).expect(OK);
        let strip = ed::footing_type(&mut job, "footing 24 in x 12 in", "24 in", how()).expect(OK);
        let wall = ed::wall_type(&mut job, "foundation wall, 8 in concrete", "8 in", how()).expect(OK);
        let round = [[0.0, 0.0], [40.0, 0.0], [40.0, 28.0], [0.0, 28.0]];
        ed::footings(&mut job, &level, &strip, &round, true, "12 in", how()).expect(OK);
        ed::walls(&mut job, &level, &wall, &round, true, Top::Height("4 ft"), how()).expect(OK);
        (strip, wall)
    };

    // The house's slab type is called "Slab on grade, 4 in", which is also the name of a starter assembly, and a type and
    // an assembly are both the job's own and cannot share a name: `import assemblies <job> starter` refuses the whole
    // library on it. No verb renames a type, so the type is called "Slab, 4 in" here, on its name alone (the floor holds
    // it by its path, so nothing else changes). Not right yet: the lead's (notes of contract 399D).
    {
        let slab = job.world.query::<(&mut Node, &Kind)>().iter_mut(&mut job.world).find(|(n, k)| **k == Kind::Type && n.name == "Slab on grade, 4 in").map(|(n, _)| n.path.clone()).expect(OK);
        let e = job.find(&slab).expect(OK);
        job.world.get_mut::<Node>(e).expect(OK).name = "Slab, 4 in".into();
    }

    // ---- import assemblies <job> starter ----
    crate::tables::assemblies_in(&mut job, &crate::building::shape::csv_rows(crate::tables::STARTER_LIBRARY), None).expect(OK);

    // Everything in the house, in the order it was drawn: path, name, kind, parent.
    let things: Vec<(String, String, Kind, Option<String>)> = {
        let mut q = job.world.query::<(&Node, &Kind)>();
        let all: Vec<(String, String, Kind, Option<String>)> = q.iter(&job.world).map(|(n, k)| (n.path.clone(), n.name.clone(), *k, n.parent.clone())).collect();
        job.order.clone().iter().filter_map(|e| job.world.get::<Node>(*e).map(|n| n.path.clone())).filter_map(|p| all.iter().find(|t| t.0 == p).cloned()).collect()
    };
    let first_floor = things.iter().find(|t| t.2 == Kind::Storey && t.1 == "first floor").map(|t| t.0.clone()).expect(OK);
    let named_type = |name: &str| things.iter().find(|t| t.2 == Kind::Type && t.1 == name).map(|t| t.0.clone()).expect(OK);

    // ---- apply: the things priced one by one, and the walls and rooms that have an assembly of their own ----
    job.apply(&root, "General conditions", BOOK).expect(OK);
    for (path, name, kind, parent) in &things {
        let on_ground = parent.as_deref() == Some(first_floor.as_str());
        if let Some(assembly) = own_assembly(name, *kind, on_ground) {
            job.apply(path, assembly, BOOK).expect(OK);
        }
    }

    // ---- set <type> priced_as, set <kind> priced_as ----
    let mut doors_and_windows: Vec<(String, &str)> = Vec::new();
    for (path, name, kind, _) in &things {
        if *kind != Kind::Type {
            continue;
        }
        if name.starts_with("Door 3 ft") {
            doors_and_windows.push((path.clone(), "Entry door"));
        } else if name.starts_with("Door ") {
            doors_and_windows.push((path.clone(), "Interior door"));
        } else if name.starts_with("Window ") {
            doors_and_windows.push((path.clone(), "Window"));
        }
    }
    for (typed, assembly) in [
        (named_type("Slab, 4 in"), "Slab on grade, 4 in"),
        (named_type("Framed floor, 12 in"), "Framed floor"),
        (named_type("Outside wall, 6 in"), "Exterior wall, 2x6, lap siding"),
        (named_type("Partition, 4 1/2 in"), "Interior partition, 2x4"),
        (named_type("Wet wall, 6 in"), "Interior partition, 2x6"),
        (footing_type.clone(), "Strip footing, formed, two #4 bars"),
        (foundation_type.clone(), "Foundation wall, poured concrete"),
    ]
    .into_iter()
    .chain(doors_and_windows.into_iter().map(|(p, a)| (p, a)))
    {
        ed::type_priced_as(&mut job, &typed, Some(assembly)).expect(OK);
    }
    // A 12 ft ridge on a hip roof of 2x8 rafters carries no steel beam: it is a ridge board, and the hips are framed
    // (contract 410C).
    for (kind, assembly) in [(Kind::Room, "Room, hardwood floor"), (Kind::RoofPlane, "Standing seam roof"), (Kind::Eave, "Gutter"), (Kind::Ridge, "Ridge, board and cap"), (Kind::Hip, "Hip, rafter and cap")] {
        ed::kind_priced_as(&mut job, kind, Some(assembly)).expect(OK);
    }

    // ---- material <job> "<name>" <unit>, for the lines that name none ----
    for (_, name, unit, _) in MADE_HERE {
        job.add_material(name, unit).expect(OK);
    }
    // The hall closet has shelving, as `house_priced` gives it: a line of its own, made of that material.
    if let Some((closet, ..)) = things.iter().find(|t| t.2 == Kind::Room && t.1 == "hall closet") {
        job.add_line(closet, "Closet shelving", "1", Some(Class::Material), false).expect(OK);
        job.set_division(closet, Some("Closet shelving"), Division::of_number(10).expect(OK)).expect(OK);
    }

    // ---- each line: made_of, a production rate and a wage, a price on the line, a figure the plan does not give ----
    let priced: Vec<(String, String, Vec<CostLine>)> = job
        .order
        .clone()
        .into_iter()
        .filter_map(|e| Some((job.world.get::<Node>(e)?.path.clone(), job.world.get::<Node>(e)?.name.clone(), job.world.get::<Cost>(e)?.lines.clone())))
        .collect();
    for (path, name, lines) in &priced {
        for l in lines {
            let line = l.description.as_str();
            if l.class == Some(Class::Material) && l.made_of.is_none() {
                if let Some((_, material, ..)) = MADE_HERE.iter().find(|m| m.0 == line) {
                    job.set_made_of(path, Some(line), material).expect(OK);
                }
            }
            if let Some((_, rate, wage)) = LABOR.iter().find(|x| x.0 == line) {
                let e = job.find(path).expect(OK);
                let entry = line == "Hang the door" && job.world.get::<Condition>(e).and_then(|c| c.0.value.clone()).as_deref() == Some("Entry door");
                let tile = line == "Lay the flooring" && lines.iter().any(|x| x.description == "Tile flooring");
                on_line(&mut job, path, "order", line, if entry { ENTRY_DOOR_HOURS } else if tile { TILE_FLOOR_RATE } else { rate });
                on_line(&mut job, path, "unit_cost", line, wage);
            }
            if let Some((_, price)) = ON_THE_LINE.iter().find(|x| x.0 == line) {
                on_line(&mut job, path, "unit_cost", line, price);
            }
            if matches!(line, "Equipment, set and connected" | "Device, set and connected" | "Electrical equipment, set and connected") {
                on_line(&mut job, path, "unit_cost", line, by_thing(name).expect(OK));
            }
            if line == "Downspouts" {
                // One downspout at each eave's run: the plan shows none (made up).
                on_line(&mut job, path, "downspouts", line, "1 EA");
            }
            if line == DAMPPROOFING.0 {
                on_line(&mut job, path, "below_grade", line, "3 ft");
                on_line(&mut job, path, "unit_cost", line, DAMPPROOFING.1);
            }
        }
    }

    // ---- remove-line: no partition of the house has a window, so no rough sill is bought for one ----
    // The model says what each comes to; a line that comes to nothing is taken off, as a person takes it off, so that the
    // yard is not asked to quote 0 LF of a sill: 2x4 on the partitions, 2x6 on the wet walls (every outside wall has a
    // window). The starter's framed floor no longer has a "Floor framing" line beside its joists, rim and subfloor (call
    // 402), so nothing is taken off a floor.
    job.derive();
    let nothing: Vec<(String, String)> = crate::view::estimate(&mut job).lines.iter().filter(|l| matches!(l.description.as_str(), "Rough sills, 2x4" | "Rough sills, 2x6") && l.quantity.value == Some(0.0)).map(|l| (l.path.clone(), l.description.clone())).collect();
    for (path, line) in &nothing {
        job.remove_line(path, line).expect(OK);
    }

    // ---- line, made_of, set ... order|unit_cost: the roof's framing, which no assembly used here prices (call 402) ----
    // On each roof plane, on its own figures: lines on the roof and on its planes at once would be counted twice (the
    // program's guard says so). The line naming the rafters and their spacing is what has the plane count them.
    for (plane, ..) in things.iter().filter(|t| t.2 == Kind::RoofPlane) {
        let rafters = "Rafters, 2x8 at 24 in";
        job.add_line(plane, rafters, "rafters", Some(Class::Material), false).expect(OK);
        job.set_made_of(plane, Some(rafters), "Rafter, 2x8").expect(OK);
        job.set_division(plane, Some(rafters), Division::of_number(6).expect(OK)).expect(OK);
        let frame = "Frame the roof";
        job.add_line(plane, frame, "surface_area", None, false).expect(OK);
        on_line(&mut job, plane, "order", frame, "35 SF/hr");
        on_line(&mut job, plane, "unit_cost", frame, "$58/hr");
        job.set_class(plane, Some(frame), Class::Labor).expect(OK);
        job.set_division(plane, Some(frame), Division::of_number(6).expect(OK)).expect(OK);
    }

    // ---- what the starter has no assembly for keeps the line `house_priced` gives it ----
    for (path, name, kind, _) in &things {
        match kind {
            Kind::Fitting => {
                let division = super::fitting_division(&mut job, path);
                kept(&mut job, path, "Fitting, installed", "1", Class::Subcontract, division, "$38");
            }
            Kind::Fixture if name.starts_with("register") || name.starts_with("return grille") => kept(&mut job, path, "Set and connected", "1", Class::Subcontract, 15, "$85"),
            _ => {}
        }
    }
    // The superintendent is in-house and in hours, sixty days of eight, as `house_priced` has him: his hours go on first.
    {
        let line = "Superintendent, days on site";
        job.add_line(&root, line, "60", None, false).expect(OK);
        job.set_on_line(&root, "order", Some(line), Some("8 hr/EA"), Status::Assumed, BOOK).expect(OK);
        job.set_on_line(&root, "unit_cost", Some(line), Some("$85/hr"), Status::Assumed, BOOK).expect(OK);
        job.set_class(&root, Some(line), Class::Supervision).expect(OK);
        job.set_division(&root, Some(line), Division::of_number(1).expect(OK)).expect(OK);
    }
    kept(&mut job, &root, "Site clearing and grading", "1", Class::Subcontract, 2, "$6,500");
    kept(&mut job, &root, "Driveway and walks", "1", Class::Subcontract, 2, "$9,800");
    kept(&mut job, &root, "Sauna, prefabricated", "1", Class::Subcontract, 13, "$9,200");
    kept(&mut job, &root, "Residential elevator, two stops", "1", Class::Subcontract, 14, "$38,000");

    // ---- import prices <job> <yard's list> --supplier "<yard>": Known, the yard's own list ----
    job.derive();
    let asked = crate::export::by_size::asked(&mut job);
    for (i, yard) in YARDS.iter().enumerate() {
        let mut rows: Vec<Vec<String>> = vec![vec!["Material".into(), "Bought by".into(), "Price".into(), "Note".into()]];
        // A row for each size the job asks, where it asks more than one (call 538): the one price on each.
        let mut quote = |material: &str, by: &str, price: f64| {
            let sizes: Vec<&String> = asked.iter().filter(|a| a.what == material && a.says_a_size() && !a.opening).map(|a| &a.size).collect();
            let row = |size: &str| vec![material.to_string(), by.to_string(), format!("{price:.2}"), size.to_string()];
            if sizes.len() > 1 {
                rows.extend(sizes.into_iter().map(|size| row(size)));
            } else {
                rows.push(row(""));
            }
        };
        for (material, by, prices) in QUOTED_BY_ALL {
            quote(material, by, prices[i]);
        }
        if i == 2 {
            for (material, by, price) in QUOTED_BY_MILLWORK {
                quote(material, by, price);
            }
        }
        let source = "made-up price list";
        let brought = crate::tables::prices_in(&mut job, &rows, None, Some(yard), false, Some(Entered { status: Status::Known, source })).expect(OK);
        assert!(brought.not_used.is_empty(), "every row of {yard}'s made-up list is a material of the house: {:?}", brought.not_used);
    }

    // ---- set <material> price: the estimator's own, Assumed ----
    for (material, price) in OWN_PRICES.iter().copied().chain(MADE_HERE.iter().filter(|m| !m.3.is_empty()).map(|m| (m.1, m.3))) {
        crate::pricelist::set_price(&mut job, material, None, Some(price), book()).expect(OK);
    }

    job.set(&root, "overhead", Some("10"), Status::Known, KEPT).expect(OK);
    job.set(&root, "profit", Some("8"), Status::Known, KEPT).expect(OK);
    job.derive();
    job
}
