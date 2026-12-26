//! Call 384 (M5a of call 357): a cost line says what it is made of, and the price list prices it. The figures are those of
//! `demos/madeof.md`, worked by hand there. A made-up job; every name, price and figure is invented.

#[allow(dead_code)]
mod common;

use common::{wall, walled};
use buildos_world::editing::Entered;
use buildos_world::file::save;
use buildos_world::pricelist::{price_list, set_price};
use buildos_world::tables;
use buildos_world::value::Status;
use buildos_world::view;
use buildos_world::*;

const LAP: &str = "Exterior wall, 2x6, lap siding";
const BRICK: &str = "Exterior wall, 2x6, brick veneer";

fn rows(text: &str) -> Vec<Vec<String>> {
    buildos_world::building::shape::csv_rows(text)
}

fn made_up() -> Entered<'static> {
    Entered { status: Status::Assumed, source: "made-up" }
}

fn starter() -> Job {
    let mut job = Job::new("A made-up job (not a real job)", "test", "2026-12-17");
    let brought = tables::assemblies_in(&mut job, &rows(tables::STARTER_LIBRARY), None).unwrap();
    assert!(brought.not_used.is_empty(), "{:?}", brought.not_used);
    job
}

/// The starter, one storey, and two walls 20 ft long and 9 ft high with no opening: the first priced as the lap siding
/// assembly, the second as the brick veneer one. (job, wall 1, wall 2)
fn two_walls() -> (Job, String, String) {
    let (mut job, storey, t) = walled();
    tables::assemblies_in(&mut job, &rows(tables::STARTER_LIBRARY), None).unwrap();
    let one = wall(&mut job, &storey, &t, "wall 1", [0.0, 0.0], [20.0, 0.0], 9.0);
    let two = wall(&mut job, &storey, &t, "wall 2", [0.0, 30.0], [20.0, 30.0], 9.0);
    job.apply(&one, LAP, "made-up").unwrap();
    job.apply(&two, BRICK, "made-up").unwrap();
    job.derive();
    (job, one, two)
}

fn line<'a>(est: &'a view::Estimate, path: &str, description: &str) -> &'a view::SheetLine {
    est.lines.iter().find(|l| l.path == path && l.description == description).unwrap_or_else(|| panic!("{path} has no line {description:?}"))
}

/// The lines of every assembly of the job, with the assembly's name.
fn recipe_lines(job: &mut Job) -> Vec<(String, CostLine)> {
    let mut q = job.world.query::<(&Node, &Recipe)>();
    q.iter(&job.world).flat_map(|(n, r)| r.cost.lines.iter().map(|l| (n.name.clone(), l.clone()))).collect()
}

#[test]
fn m0_the_starter_names_its_materials_once_each_and_prices_none() {
    let mut job = starter();
    let lines = recipe_lines(&mut job);
    // Every Material line names what it is made of, but the one made of the thing's own material and those call 385
    // keeps priced on the line; no other line does.
    const OWN: [&str; 21] = ["Floor framing", "Brick ties and flashing", "Base and trim", "Ceiling, gypsum board and paint", "Toilet and bath accessories", "Kitchen appliances", "Cabinets", "Countertops", "Closet shelving", "Laundry appliances", "Window unit", "Flashing and sealant at the window", "Casing and trim at the window", "Casing and trim at the door", "Window treatment", "Hangers and bearing hardware", "Ridge cap and vent", "Hip cap", "Gutter", "Post", "Beam, engineered lumber"];
    for (assembly, l) in &lines {
        match (l.class, l.of_material) {
            (Some(Class::Material), false) if OWN.contains(&l.description.as_str()) => assert!(l.made_of.is_none() && !CostLine::is_no_price_of_its_own(&l.unit_cost), "{assembly}: {:?} names a material", l.description),
            (Some(Class::Material), false) => assert!(l.made_of.is_some(), "{assembly}: {:?} names no material", l.description),
            _ => assert!(l.made_of.is_none(), "{assembly}: {:?} is {:?} and names a material", l.description, l.class),
        }
        if l.made_of.is_some() {
            assert!(CostLine::is_no_price_of_its_own(&l.unit_cost) && l.order.is_none(), "{assembly}: {:?} carries a price or an order of its own", l.description);
        }
    }
    let mut names: Vec<String> = lines.iter().filter_map(|(_, l)| l.made_of.as_ref().map(|m| m.to_lowercase())).collect();
    names.sort();
    names.dedup();
    let list = price_list(&mut job);
    assert_eq!(list.rows.len(), names.len(), "{:?}", list.rows.iter().map(|r| &r.name).collect::<Vec<_>>());
    // 63 with contract 410C's nine; 65 with contract 410D's two.
    assert_eq!(names.len(), 65);
    assert!(!names.iter().any(|n| n.contains("stock") || n == "engineered lumber beam"), "{names:?}");
    assert!(list.rows.iter().all(|r| r.price.value.is_none() && r.what == "Material"), "a priced row");
    let sheathing: Vec<_> = list.rows.iter().filter(|r| r.name == "Wall sheathing").collect();
    assert_eq!(sheathing.len(), 1);
    assert_eq!(sheathing[0].unit, "sheet");
    assert!(lines.iter().filter(|(_, l)| l.made_of.as_deref() == Some("Wall sheathing")).count() >= 4);
    assert!(list.not_found.is_empty(), "{:?}", list.not_found);
}

#[test]
fn m1_a_line_reads_what_it_is_made_of_and_has_no_price_yet() {
    let (mut job, one, _) = two_walls();
    let est = view::estimate(&mut job);
    let lap = line(&est, &one, "Lap siding");
    assert_eq!(lap.material.as_deref(), Some("Lap siding"));
    assert_eq!((lap.quantity.value, lap.quantity.unit.as_str()), (Some(180.0), "SF"));
    assert!(lap.amount.value.is_none() && lap.amount.note.contains("no price entered"), "{}", lap.amount.note);
    assert_eq!(lap.unit_cost.as_ref().map(|v| v.status), Some(Status::Unknown));
}

#[test]
fn m2_m3_one_price_prices_every_line_made_of_it_with_the_lines_waste_and_the_materials_sheet() {
    let (mut job, one, two) = two_walls();
    let set = set_price(&mut job, "Wall sheathing", None, Some("$18.40/sheet"), made_up()).unwrap();
    assert_eq!((set.lines, set.things, set.waiting), (2, 2, 0), "{:?}", set.said());
    let set = set_price(&mut job, "Lap siding", None, Some("$4.25/SF"), made_up()).unwrap();
    assert_eq!((set.lines, set.things), (1, 1));
    set_price(&mut job, "Gypsum board", None, Some("$14.75/sheet"), made_up()).unwrap();
    let est = view::estimate(&mut job);
    for w in [&one, &two] {
        let s = line(&est, w, "Wall sheathing");
        // Worked exact on the line (call 423 point 3), with the 5 % waste of contract 452B2: 180 x 1.05 / 32 = 5.9063 sheet,
        // x $18.40 = $108.68 (5.625 and $103.50 before it).
        assert_eq!((s.priced.value, s.priced.unit.as_str(), s.amount.value), (Some(5.9063), "sheet", Some(108.68)));
        assert_eq!(s.amount.status, Status::Assumed);
        let g = line(&est, w, "Gypsum board, inside face");
        // 180 SF x 1.10 / 32 = 6.1875 sheet, x $14.75 = $91.265625, $91.27.
        assert_eq!((g.priced.value, g.amount.value), (Some(6.1875), Some(91.27)));
    }
    // 180 SF x 1.10 = 198 SF, x $4.25 = $841.50 (contract 452B2; $765.00 with no waste).
    assert_eq!(line(&est, &one, "Lap siding").amount.value, Some(841.5));
}

#[test]
fn m4_a_suppliers_list_lands_on_every_line_made_of_what_it_names() {
    let (mut job, one, two) = two_walls();
    let list = "Material,Bought by,Price\nWall sheathing,sheet,17.90\nLap siding,SF,4.10\nGypsum board,sheet,13.95\nWeather barrier,roll,0.32\nCedar shakes,SQ,310\n";
    let brought = tables::prices_in(&mut job, &rows(list), None, Some("North Yard"), false, Some(made_up())).unwrap();
    assert_eq!(brought.done.len(), 4, "{:?}", brought.done);
    assert_eq!(brought.not_used.len(), 1);
    assert!(brought.not_used[0].1.contains("Cedar shakes"), "{:?}", brought.not_used);
    job.derive();
    let est = view::estimate(&mut job);
    // 5.9063 sheet x $17.90 = $105.72 (with its 5 % waste, contract 452B2; $100.69 before); 6.1875 sheet x $13.95 = $86.315625, $86.32 (call 423 point 3).
    assert_eq!(line(&est, &one, "Wall sheathing").quotes.get("North Yard").and_then(|d| d.value), Some(105.72));
    assert_eq!(line(&est, &two, "Gypsum board, inside face").quotes.get("North Yard").and_then(|d| d.value), Some(86.32));
    assert!(est.suppliers.contains(&"North Yard".to_string()));
    let rows = price_list(&mut job);
    let r = rows.rows.iter().find(|r| r.name == "Lap siding").unwrap();
    assert_eq!(r.suppliers[0].as_ref().and_then(|c| c.value), Some(4.10));
    assert_eq!(r.lines, 1);
}

#[test]
fn m5_a_price_typed_on_a_line_made_of_a_material_is_the_lines_own_and_made_of_ties_it_back() {
    let (mut job, one, two) = two_walls();
    set_price(&mut job, "Lap siding", None, Some("$4.25/SF"), made_up()).unwrap();
    set_price(&mut job, "Wall sheathing", None, Some("$18.40/sheet"), made_up()).unwrap();
    assert_eq!(job.line_made_of(&one, Some("Lap siding")).as_deref(), Some("Lap siding"));
    job.set_on_line(&one, "unit_cost", Some("Lap siding"), Some("$5"), Status::Assumed, "made-up").unwrap();
    job.derive();
    assert_eq!(job.line_made_of(&one, Some("Lap siding")), None);
    let est = view::estimate(&mut job);
    let lap = line(&est, &one, "Lap siding");
    assert_eq!((lap.material.as_deref(), lap.amount.value), (None, Some(990.0)));
    // 198 SF x $5.00 is the siding's; 5.9063 sheet x $18.40 the sheathing's (call 423 point 3, contract 452B2).
    assert_eq!(line(&est, &two, "Wall sheathing").amount.value, Some(108.68));
    // An "ordered at" typed on a made-of line: the line first takes the material's price and "ordered at" as its own.
    job.set_on_line(&one, "order", Some("Wall sheathing"), Some("30 SF/sheet"), Status::Assumed, "made-up").unwrap();
    job.derive();
    let est = view::estimate(&mut job);
    let s = line(&est, &one, "Wall sheathing");
    // 189 SF / 30 = 6.3 sheet x $18.40 = $115.92.
    assert_eq!((s.material.as_deref(), s.priced.value, s.amount.value), (None, Some(6.3), Some(115.92)));
    assert_eq!(s.unit_cost.as_ref().map(|v| (v.value, v.source.as_str())), Some((Some(18.40), "made-up")));
    assert_eq!(line(&est, &two, "Wall sheathing").material.as_deref(), Some("Wall sheathing"));
    // Tied back: the line's own price is dropped and said.
    let dropped = job.set_made_of(&one, Some("Lap siding"), "lap siding").unwrap();
    assert_eq!(dropped, vec!["$5.00/SF".to_string()]);
    job.derive();
    let est = view::estimate(&mut job);
    let lap = line(&est, &one, "Lap siding");
    assert_eq!((lap.material.as_deref(), lap.amount.value), (Some("Lap siding"), Some(841.5)));
    // A name the price list does not have is refused, and the job is as it was.
    let before = save(&mut job);
    let err = job.set_made_of(&one, Some("Lap siding"), "Cedar shakes").unwrap_err();
    assert!(err.contains("price list") && err.contains("Cedar shakes"), "{err}");
    assert_eq!(save(&mut job), before);
}

#[test]
fn a_row_that_says_a_material_otherwise_than_the_job_has_it_leaves_the_jobs_and_is_named() {
    let mut job = Job::new("A made-up job (not a real job)", "test", "2026-12-17");
    tables::assemblies_in(&mut job, &rows(&table_of_two("$10/sheet", "$10/sheet")), None).unwrap();
    set_price(&mut job, "Test board", None, Some("$11/sheet"), made_up()).unwrap();
    // The same assembly under another name, its rows at $10/sheet: the job's $11/sheet stands, and both rows are named.
    let text = table_of_two("$10/sheet", "$10/sheet").replace("Test wall,", "Other wall,");
    let brought = tables::assemblies_in(&mut job, &rows(&text), None).unwrap();
    assert!(brought.not_used.is_empty(), "{:?}", brought.not_used);
    let note = brought.notes.iter().find(|n| n.contains("the job's price list stands")).unwrap_or_else(|| panic!("{:?}", brought.notes));
    assert!(note.starts_with("2 rows") && note.contains("row 2 (Test board") && note.contains("row 3 (Test board") && note.contains("$11/sheet"), "{note}");
    let r = price_list(&mut job).rows.into_iter().find(|r| r.name == "Test board").unwrap();
    assert_eq!(r.price.value, Some(11.0));
    // Rows that say it as the job has it are not named.
    let text = table_of_two("$11/sheet", "$11/sheet").replace("Test wall,", "Third wall,");
    let brought = tables::assemblies_in(&mut job, &rows(&text), None).unwrap();
    assert!(!brought.notes.iter().any(|n| n.contains("stands")), "{:?}", brought.notes);
}

/// A made-up assembly table of the form this program writes, with the "Made of" column: two lines of one assembly made
/// of one material, at the prices given.
fn table_of_two(first: &str, second: &str) -> String {
    let head = "Assembly,Goes on,Cost code,Code title,Code scheme,Code: how sure,Code: where from,Line,Cost type,Quantity,Stretch-out,Stretch-out: how sure,Stretch-out: where from,Waste %,Waste: how sure,Waste: where from,Ordered by,Ordered at,Whole ones only,Ordered at: how sure,Ordered at: where from,Unit cost,Unit cost: how sure,Unit cost: where from,Made of the element's material,Off,Division,Made of";
    let row = |line: &str, price: &str| format!("Test wall,Wall,,,,Unknown,not coded,{line},Material,face_area,,,,,,,sheet,32 SF/sheet,yes,Assumed,made-up,{price},Assumed,made-up,,,6,Test board");
    format!("{head}\n{}\n{}\n", row("Outside board", first), row("Inside board", second))
}

#[test]
fn m6_one_material_at_two_prices_in_one_table_is_refused_both_rows_named() {
    let mut job = Job::new("A made-up job (not a real job)", "test", "2026-12-17");
    let before = save(&mut job);
    let brought = tables::assemblies_in(&mut job, &rows(&table_of_two("$10/sheet", "$12/sheet")), None);
    let not_used = match brought {
        Ok(b) => b.not_used,
        Err(why) => panic!("{why}"),
    };
    let rows_named: Vec<usize> = not_used.iter().map(|(n, _)| *n).collect();
    assert!(rows_named.contains(&2) && rows_named.contains(&3), "{not_used:?}");
    assert!(not_used.iter().all(|(_, why)| why.contains("Test board")), "{not_used:?}");
    assert_eq!(save(&mut job), before, "something was brought in");
    // At one price the two are one material.
    let brought = tables::assemblies_in(&mut job, &rows(&table_of_two("$10/sheet", "$10/sheet")), None).unwrap();
    assert!(brought.not_used.is_empty(), "{:?}", brought.not_used);
    let list = price_list(&mut job);
    assert_eq!(list.rows.iter().filter(|r| r.name == "Test board").count(), 1);
    let r = list.rows.iter().find(|r| r.name == "Test board").unwrap();
    assert_eq!((r.unit.as_str(), r.price.value, r.price.status, r.price.source.as_str()), ("sheet", Some(10.0), Status::Assumed, "made-up"));
}

#[test]
fn m7_the_table_alone_brings_it_back() {
    let (mut job, _, _) = two_walls();
    set_price(&mut job, "Wall sheathing", None, Some("$18.40/sheet"), made_up()).unwrap();
    let out = tables::assemblies_out(&mut job);
    let mut back = Job::new("Another made-up job (not a real job)", "test", "2026-12-17");
    let brought = tables::assemblies_in(&mut back, &out, None).unwrap();
    assert!(brought.not_used.is_empty(), "{:?}", brought.not_used);
    assert_eq!(tables::assemblies_out(&mut back), out);
    let a = price_list(&mut job);
    let b = price_list(&mut back);
    let said = |l: &buildos_world::pricelist::PriceList| l.rows.iter().map(|r| (r.name.clone(), r.unit.clone(), r.price.value.map(f64::to_bits))).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(said(&a), said(&b));
}

#[test]
fn a_table_without_the_column_reads_as_before() {
    // The headings as this program wrote them before call 384: the line keeps its own price.
    let text = "Assembly,Goes on,Cost code,Code title,Code scheme,Code: how sure,Code: where from,Line,Cost type,Quantity,Stretch-out,Stretch-out: how sure,Stretch-out: where from,Waste %,Waste: how sure,Waste: where from,Ordered by,Ordered at,Whole ones only,Ordered at: how sure,Ordered at: where from,Unit cost,Unit cost: how sure,Unit cost: where from,Made of the element's material,Off,Division,Figure 1,Figure 1: how sure,Figure 1: where from\nTest wall,Wall,,,,Unknown,not coded,Board,Material,face_area * k,,,,,,,,,,,,$2/SF,Assumed,made-up,,,6,k = 2,Assumed,made-up\n";
    let mut job = Job::new("A made-up job (not a real job)", "test", "2026-12-17");
    let brought = tables::assemblies_in(&mut job, &rows(text), None).unwrap();
    assert!(brought.not_used.is_empty(), "{:?}", brought.not_used);
    let lines = recipe_lines(&mut job);
    assert_eq!(lines.len(), 1);
    let l = &lines[0].1;
    assert!(l.made_of.is_none() && l.unit_cost.value == Some(2.0) && l.inputs.contains_key("k"), "{l:?}");
}

#[test]
fn a_line_made_of_what_the_job_does_not_have_has_no_figure_and_says_why() {
    let (mut job, one, _) = two_walls();
    let e = job.find(&one).unwrap();
    let mut cost = job.world.get::<Cost>(e).cloned().unwrap();
    let l = cost.lines.iter_mut().find(|l| l.description == "Lap siding").unwrap();
    l.made_of = Some("Cedar shakes".into());
    job.put(&one, cost).unwrap();
    job.derive();
    let est = view::estimate(&mut job);
    let lap = line(&est, &one, "Lap siding");
    assert!(lap.amount.value.is_none() && lap.amount.note.contains("Cedar shakes"), "{}", lap.amount.note);
    assert_eq!(lap.material.as_deref(), Some("Cedar shakes"));
    let list = price_list(&mut job);
    assert!(list.not_found.iter().any(|(n, k)| n == "Cedar shakes" && *k == 1), "{:?}", list.not_found);
}

#[test]
fn a_line_is_made_of_its_things_material_or_of_a_named_one_never_both() {
    let (mut job, one, _) = two_walls();
    let e = job.find(&one).unwrap();
    let mut cost = job.world.get::<Cost>(e).cloned().unwrap();
    cost.lines.iter_mut().find(|l| l.description == "Lap siding").unwrap().of_material = true;
    let err = buildos_world::check::cost(&one, Kind::Wall, &cost).unwrap_err();
    assert!(err.contains("Lap siding"), "{err}");
}

#[test]
fn a_line_made_of_a_material_is_saved_with_it_and_read_back() {
    let (mut job, one, _) = two_walls();
    let text = save(&mut job);
    assert!(text.contains("\"made_of\": \"Lap siding\""), "the saved job does not say what the line is made of");
    let (mut back, _) = buildos_world::file::load(&text).unwrap();
    assert_eq!(save(&mut back), text);
    let est = view::estimate(&mut back);
    assert_eq!(line(&est, &one, "Lap siding").material.as_deref(), Some("Lap siding"));
}

#[test]
fn what_was_entered_names_a_line_made_of_another_material() {
    let mut l = CostLine::of("Board", "face_area", CostLine::no_price_of_its_own());
    l.class = Some(Class::Material);
    l.made_of = Some("Test board".into());
    let mut theirs = l.clone();
    theirs.made_of = Some("Other board".into());
    let said = buildos_world::entered::entered_on(&l, Some(&theirs), None);
    assert!(said.iter().any(|s| s.contains("Test board")), "{said:?}");
    assert!(buildos_world::entered::entered_on(&theirs, Some(&theirs), None).is_empty());
}

/// Call 386 (the window): a line made of a named material carries the name on the sheet's line, so a window can offer
/// its price to type; one made of its thing's own material carries none, and a line with its own price none.
#[test]
fn the_sheets_line_says_which_named_material_it_is_made_of() {
    let (mut job, one, _) = two_walls();
    let est = view::estimate(&mut job);
    let lap = line(&est, &one, "Lap siding");
    assert_eq!((lap.made_of.as_deref(), lap.material.as_deref()), (Some("Lap siding"), Some("Lap siding")));
    assert_eq!(line(&est, &one, "Frame and sheathe the wall").made_of, None);
    // Priced on the line where the material has no price, it prices the material and still names it (call 392 rule 1).
    job.set_on_line(&one, "unit_cost", Some("Lap siding"), Some("$5"), Status::Assumed, "made-up").unwrap();
    job.derive();
    let est = view::estimate(&mut job);
    assert_eq!(line(&est, &one, "Lap siding").made_of.as_deref(), Some("Lap siding"));
    assert_eq!(price_list(&mut job).rows.iter().find(|r| r.name == "Lap siding").and_then(|r| r.price.value), Some(5.0));
    // Priced on the line again, it is the line's own, and names none (call 392 rule 2).
    job.set_on_line(&one, "unit_cost", Some("Lap siding"), Some("$5.50"), Status::Assumed, "made-up").unwrap();
    job.derive();
    let est = view::estimate(&mut job);
    assert_eq!(line(&est, &one, "Lap siding").made_of, None);
    assert_eq!(view::left_material_said("Lap siding"), "the line has its own price and \"ordered at\" now; it no longer follows \"Lap siding\" in the price list");
    // A thing set down from an item: its line made of the item's own material names no material of its own.
    let mut sample = buildos_world::sample::house_priced();
    let est = view::estimate(&mut sample);
    assert!(est.lines.iter().filter(|l| l.material.is_some()).all(|l| l.made_of.is_none()));
}
