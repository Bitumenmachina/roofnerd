//! The job's own database changed in a spreadsheet and brought back (call 461 point 3): the model's side of
//! `demos/owndb.md`, and the cases that demonstration does not walk. Everything is made up.

use buildos_world::database::{self, Given, Whole};
use buildos_world::editing::{self as ed, Entered};
use buildos_world::value::Status;
use buildos_world::*;

fn rows(text: &str) -> Vec<Vec<String>> {
    buildos_world::building::shape::csv_rows(text)
}

fn given_all(job: &mut Job) -> Vec<Given> {
    database::out(job).into_iter().map(|(name, rows)| Given { name: name.to_string(), numbers: (1..=rows.len()).collect(), rows, lost: Vec::new() }).collect()
}

/// The cell of the one row whose cells under these headings are these.
fn cell<'a>(g: &'a mut [Given], tab: &str, of: &[(&str, &str)], heading: &str) -> &'a mut String {
    let t = g.iter_mut().find(|t| t.name == tab).unwrap();
    let at = |h: &str| t.rows[0].iter().position(|c| c == h).unwrap_or_else(|| panic!("no column {h}"));
    let (keys, want): (Vec<(usize, &str)>, usize) = (of.iter().map(|(h, v)| (at(h), *v)).collect(), at(heading));
    let found: Vec<usize> = (1..t.rows.len()).filter(|&r| keys.iter().all(|(i, v)| t.rows[r].get(*i).map(String::as_str).unwrap_or("") == *v)).collect();
    assert_eq!(found.len(), 1, "{tab} {of:?}");
    let row = &mut t.rows[found[0]];
    if row.len() <= want {
        row.resize(want + 1, String::new());
    }
    &mut row[want]
}

fn tab<'a>(w: &'a Whole, name: &str) -> &'a tables::Brought {
    &w.tabs.iter().find(|t| t.name == name).unwrap().brought
}

fn set(w: &Whole) -> usize {
    w.tabs.iter().map(|t| t.brought.done.len()).sum()
}

fn price(job: &mut Job, name: &str) -> Vec<Vec<String>> {
    tables::prices_out(job).into_iter().filter(|r| r[0] == name).map(|r| r[..6].to_vec()).collect()
}

const LIBRARY: &str = "Assembly,Goes on,Cost code,Code title,Code scheme,Code: how sure,Code: where from,Line,Cost type,Quantity,Stretch-out,Stretch-out: how sure,Stretch-out: where from,Waste %,Waste: how sure,Waste: where from,Ordered by,Ordered at,Whole ones only,Ordered at: how sure,Ordered at: where from,Unit cost,Unit cost: how sure,Unit cost: where from,Made of the element's material,Off,Division,Made of
Tiled wall,Wall,,,,Unknown,not coded,Wall tile,Material,net_area,,,,,,,,,,,,$?/SF,Unknown,no price entered,,,9,Wall tile
Tiled wall,Wall,,,,Unknown,not coded,Backer board,Material,net_area,,,,10,Assumed,made up,,,,,,$1.50/SF,Assumed,a made-up rate,,,9,
Tiled wall,Wall,,,,Unknown,not coded,Set the tile,Subcontract,net_area,,,,,,,,,,,,$6.00/SF,Assumed,a made-up rate,,,9,";

/// One wall 25 ft by 8 ft (200 SF) in the tiled wall, its tile at Supplier A's $4.35.
fn job() -> (Job, String) {
    let mut job = Job::new("Own database (not a real job)", "test", "test");
    tables::assemblies_in(&mut job, &rows(LIBRARY), None).unwrap();
    tables::prices_in(&mut job, &rows("Material,Bought by,Price,Supplier,How sure,Where from\nWall tile,SF,4.35,Supplier A,Assumed,a made-up quote\nGrout,bag,,,Unknown,no price entered"), None, None, true, None).unwrap();
    let how = Entered { status: Status::Assumed, source: "made up" };
    let level = ed::storey(&mut job, "Main", "0 ft", "8 ft", how).unwrap();
    let kind = ed::wall_type(&mut job, "6 in", "6 in", how).unwrap();
    let wall = ed::walls(&mut job, &level, &kind, &[[0.0, 0.0], [25.0, 0.0]], false, ed::Top::Height("8 ft"), how).unwrap().remove(0);
    job.apply(&wall, "Tiled wall", "made up").unwrap();
    job.derive();
    (job, wall)
}

fn cost(job: &mut Job) -> f64 {
    let est = view::estimate(job);
    est.lines.iter().filter_map(|l| l.amount.value).sum()
}

fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 0.005, "{a} and by hand {b}");
}

#[test]
fn the_job_by_hand() {
    // 200 x 4.35 + 200 x 1.10 x 1.50 + 200 x 6.00 = 870 + 330 + 1,200
    near(cost(&mut job().0), 2400.0);
}

/// Point 4 and the round trip: a material with no price of the job's own and a supplier's quote beside it goes out and
/// comes back so; the quote does not take the place of the price that is not there.
#[test]
fn no_price_beside_a_quote_comes_back_as_it_went() {
    let (mut a, _) = job();
    let mut g = given_all(&mut a);
    *cell(&mut g, "Prices", &[("Material", "Wall tile"), ("Supplier", "")], "Price") = "Unknown".into();
    database::bring_in(&mut a, &g, false).unwrap();
    assert_eq!(price(&mut a, "Wall tile")[0], ["Wall tile", "SF", "", "", "Unknown", "the database workbook"]);
    let g = given_all(&mut a);
    let before = file::save(&mut a);
    assert_eq!(set(&database::bring_in(&mut a, &g, false).unwrap()), 0);
    assert_eq!(file::save(&mut a), before, "byte for byte");
    let mut b = Job::new("Second (not a real job)", "test", "test");
    database::bring_in(&mut b, &g, false).unwrap();
    assert_eq!(database::out(&mut b), database::out(&mut a), "row for row in an empty job");
    // A supplier's price new to a material with none still prices the job, as a list of his does (call 108).
    let mut g = given_all(&mut a);
    g.iter_mut().find(|t| t.name == "Prices").unwrap().rows.push(["Grout", "bag", "18", "Supplier A", "Assumed", "a made-up quote"].map(String::from).to_vec());
    g.iter_mut().find(|t| t.name == "Prices").unwrap().numbers.push(99);
    database::bring_in(&mut a, &g, false).unwrap();
    assert_eq!(price(&mut a, "Grout")[0][2], "18");
}

/// Point 1: words typed beside the price are the estimator's own and are kept; an older workbook whose words are a supplier's
/// list that says another figure is not believed.
#[test]
fn where_a_price_came_from() {
    let (mut a, _) = job();
    let old = given_all(&mut a);
    let mut g = old.clone();
    *cell(&mut g, "Prices", &[("Material", "Wall tile"), ("Supplier", "")], "Price") = "$5.00/SF".into();
    *cell(&mut g, "Prices", &[("Material", "Wall tile"), ("Supplier", "")], "Where from") = "a made-up phone call".into();
    database::bring_in(&mut a, &g, false).unwrap();
    assert_eq!(price(&mut a, "Wall tile")[0], ["Wall tile", "SF", "5", "", "Assumed", "a made-up phone call"]);
    // The first workbook again, with $6.00 typed: its words are "Supplier A's price list", which says $4.35.
    let mut g = old;
    *cell(&mut g, "Prices", &[("Material", "Wall tile"), ("Supplier", "")], "Price") = "6".into();
    database::bring_in(&mut a, &g, false).unwrap();
    assert_eq!(price(&mut a, "Wall tile")[0], ["Wall tile", "SF", "6", "", "Assumed", "the database workbook"]);
    // Brought into a job that never had it, the words cannot be weighed against the job's: they stand, and it is said.
    let mut b = Job::new("Second (not a real job)", "test", "test");
    let mut only: Vec<Given> = g.into_iter().filter(|t| t.name == "Prices").collect();
    only[0].name = "prices".into();
    let w = database::bring_in(&mut b, &only, false).unwrap();
    assert!(tab(&w, "Prices").notes.iter().any(|n| n.contains("Supplier A's row says $4.35/SF")), "{:?}", tab(&w, "Prices").notes);
}

/// Point 2: a price, a line made wholly otherwise, "20%" and a blank "how sure" typed on an assembly's rows; what is priced
/// with it follows, and the figures say they are from the workbook.
#[test]
fn an_assemblys_figures_typed_over() {
    let (mut a, wall) = job();
    let mut g = given_all(&mut a);
    let backer = [("Assembly", "Tiled wall"), ("Line", "Backer board")];
    *cell(&mut g, "Assemblies", &backer, "Waste %") = "20%".into();
    *cell(&mut g, "Assemblies", &backer, "Waste: how sure") = "".into();
    *cell(&mut g, "Assemblies", &backer, "Unit cost") = "$2.00/SF".into();
    let labor = [("Assembly", "Tiled wall"), ("Line", "Set the tile")];
    *cell(&mut g, "Assemblies", &labor, "Quantity") = "plan_length".into();
    *cell(&mut g, "Assemblies", &labor, "Unit cost") = "$10.00/LF".into();
    let w = database::bring_in(&mut a, &g, false).unwrap();
    let said = &tab(&w, "Assemblies").done[0];
    for want in ["2 rows changed, 1 as it was", "Waste % 10 becomes 20", "Unit cost $1.5/SF becomes $2/SF", "Quantity net_area becomes plan_length", "1 wall priced with it follows"] {
        assert!(said.contains(want), "{want}: {said}");
    }
    // 870 + 200 x 1.20 x 2.00 + 25 x 10.00 = 870 + 480 + 250
    near(cost(&mut a), 1600.0);
    let e = a.find(&wall).unwrap();
    let l = a.world.get::<Cost>(e).unwrap().lines.iter().find(|l| l.description == "Backer board").unwrap().clone();
    let w = l.waste.unwrap();
    assert_eq!((w.value, w.status, w.source.as_str()), (Some(20.0), Status::Assumed, "the database workbook"));
    assert_eq!((l.unit_cost.value, l.unit_cost.source.as_str()), (Some(2.0), "the database workbook"));
}

/// What a person entered on the wall stays and is named: a price on a line whose quantity now comes in another unit keeps
/// its quantity too, and a line that comes off says what was on it.
#[test]
fn what_was_entered_on_a_thing_stays_and_is_named() {
    let (mut a, wall) = job();
    let e = a.find(&wall).unwrap();
    let mut c = a.world.get::<Cost>(e).unwrap().clone();
    c.lines[2].unit_cost = value::Val::known(7.0, "$/SF", "his made-up price");
    a.world.entity_mut(e).insert(c);
    a.derive();
    let clean = given_all(&mut a);
    let mut g = clean.clone();
    let labor = [("Assembly", "Tiled wall"), ("Line", "Set the tile")];
    *cell(&mut g, "Assemblies", &labor, "Quantity") = "plan_length".into();
    *cell(&mut g, "Assemblies", &labor, "Unit cost") = "$10.00/LF".into();
    let mut b = file::load(&file::save(&mut a)).unwrap().0;
    let w = database::bring_in(&mut b, &g, false).unwrap();
    let said = &tab(&w, "Assemblies").done[0];
    assert!(said.contains("Set the tile keeps its own quantity, outside_net_area") && said.contains("Set the tile keeps its own price, $7.00/SF"), "{said}");
    near(cost(&mut b), 870.0 + 330.0 + 1400.0);
    // Renamed in the tab: a row taken out and a row added; the typed price is not lost without a word.
    let mut g = clean;
    *cell(&mut g, "Assemblies", &labor, "Line") = "Lay the tile".into();
    let w = database::bring_in(&mut a, &g, false).unwrap();
    let said = &tab(&w, "Assemblies").done[0];
    assert!(said.contains("Lay the tile: added") && said.contains("Set the tile: taken out") && said.contains("$7.00/SF entered on it (it came to $1,400.00)"), "{said}");
    near(cost(&mut a), 870.0 + 330.0 + 1200.0);
}

/// An assembly said to go on something else than what is priced with it is refused, and the job is as it was.
#[test]
fn an_assembly_is_not_taken_from_under_what_is_priced_with_it() {
    let (mut a, wall) = job();
    let mut g = given_all(&mut a);
    for r in g.iter_mut().find(|t| t.name == "Assemblies").unwrap().rows.iter_mut().skip(1) {
        r[1] = "Floor".into();
        r[9] = "plan_area".into();
    }
    let before = file::save(&mut a);
    let why = database::bring_in(&mut a, &g, false).unwrap_err();
    assert!(why.contains(&wall) && why.contains("does not go on a wall"), "{why}");
    assert_eq!(file::save(&mut a), before);
}

/// The tab sorted another way, nothing else changed: nothing in the price moves, and no row is called missing.
#[test]
fn a_tab_sorted_another_way() {
    let (mut a, _) = job();
    let mut g = given_all(&mut a);
    for t in g.iter_mut().filter(|t| t.name == "Assemblies" || t.name == "Prices") {
        t.rows[1..].sort_by(|x, y| y.get(7).cmp(&x.get(7)).then(y.cmp(x)));
    }
    let w = database::bring_in(&mut a, &g, false).unwrap();
    assert!(w.tabs.iter().all(|t| t.brought.not_used.is_empty() && !t.brought.notes.iter().any(|n| n.contains("not in the tab"))));
    assert!(tab(&w, "Prices").done.is_empty(), "{:?}", tab(&w, "Prices").done);
    near(cost(&mut a), 2400.0);
}

/// A thing set down from an item carries its assembly's item line under the item's own name, in the item's trade: it
/// follows as well, and keeps both.
#[test]
fn a_thing_set_down_from_an_item_follows() {
    let mut a = Job::new("Own database (not a real job)", "test", "test");
    let head = LIBRARY.lines().next().unwrap();
    let lib = format!("{head}\nSet a fixture,Fixture,,,,Unknown,not coded,Fixture,Material,1,,,,,,,,,,,,,,,yes,,,\nSet a fixture,Fixture,,,,Unknown,not coded,Hook it up,Subcontract,1,,,,,,,,,,,,$100.00/EA,Assumed,a made-up rate,,,1,");
    let came = tables::assemblies_in(&mut a, &rows(&lib), None).unwrap();
    assert!(came.not_used.is_empty(), "{:?}", came.not_used);
    tables::items_in(&mut a, &rows("Item,Trade,Kind,Drawn as,Width,Depth,Height,How sure,Where from\nHall sink,15 Mechanical,fixture,box,20 in,18 in,8 in,Assumed,made up"), None).unwrap();
    ed::item_priced_as(&mut a, "Hall sink", Some("Set a fixture")).unwrap();
    let how = Entered { status: Status::Assumed, source: "made up" };
    let level = ed::storey(&mut a, "Main", "0 ft", "8 ft", how).unwrap();
    let sink = ed::place_item(&mut a, &level, "Hall sink", [5.0, 5.0], "30 in", how).unwrap();
    let mut g = given_all(&mut a);
    *cell(&mut g, "Assemblies", &[("Line", "Hook it up")], "Unit cost") = "$125.00/EA".into();
    *cell(&mut g, "Assemblies", &[("Line", "Fixture")], "Waste %") = "5".into();
    let w = database::bring_in(&mut a, &g, false).unwrap();
    let said = &tab(&w, "Assemblies").done[0];
    assert!(said.contains("1 fixture priced with it follows") && !said.contains("keeps"), "{said}");
    let e = a.find(&sink).unwrap();
    let lines = a.world.get::<Cost>(e).unwrap().lines.clone();
    assert_eq!(lines.iter().map(|l| l.description.as_str()).collect::<Vec<_>>(), ["Hall sink", "Hook it up"]);
    assert!(lines.iter().all(|l| l.division.map(|d| d.number()) == Some(15)));
    assert_eq!(lines[0].waste.as_ref().and_then(|w| w.value), Some(5.0));
    assert_eq!(lines[1].unit_cost.value, Some(125.0));
}

/// The starter database writes over nothing the job has: an assembly changed by a person is refused as it was before.
#[test]
fn the_starter_changes_no_assembly() {
    let mut a = Job::new("Starter (not a real job)", "test", "test");
    let starter: Vec<Given> = database::starter_files().iter().map(|(n, t)| Given { name: n.to_string(), rows: rows(t), numbers: Vec::new(), lost: Vec::new() }).collect();
    database::bring_in(&mut a, &starter, true).unwrap();
    let mut g = given_all(&mut a);
    let t = g.iter_mut().find(|t| t.name == "Assemblies").unwrap();
    let waste = t.rows.iter().position(|r| r[13] == "10").expect("a line of the starter with 10 % waste");
    t.rows[waste][13] = "12".into();
    assert_eq!(set(&database::bring_in(&mut a, &g, false).unwrap()), 1);
    let before = file::save(&mut a);
    assert!(database::bring_in(&mut a, &starter, true).is_err());
    assert_eq!(file::save(&mut a), before);
}
