//! Contract 490E (call 490 points 4 to 11): the estimate window says figures a reader can trust. Each sentence is worked once,
//! in the model; the figures are worked by hand in `demos/figuresaid.md` and beside each check here. Made-up jobs; every name,
//! price and figure is invented.

use buildos_world::components::{Footprint, Rise};
use buildos_world::solve;
use buildos_world::editing::{self as ed, Entered};
use buildos_world::value::{Status, Val};
use buildos_world::vif::vif;
use buildos_world::*;

const DRAWN: Entered = Entered { status: Status::Assumed, source: "a made-up plan" };
const TAPED: Entered = Entered { status: Status::Known, source: "tape" };

fn traced<T>(value: T, unit: &str) -> Val<T> {
    Val { value: Some(value), unit: unit.to_string(), status: Status::Assumed, source: "scaled off a made-up plan".to_string() }
}

/// A hip roof on 24 ft by 16 ft, 6:12 all round, with underlayment at $0.50/SF on the planes of the edges given.
fn roofed(edges: &[usize]) -> Job {
    roofed_at(9.0, edges)
}

/// The same with its eaves at a height, in feet.
fn roofed_at(eave: f64, edges: &[usize]) -> Job {
    let mut job = Job::new("A roof (not a real job)", "test", "test");
    let footprint = Footprint { overhang: None, height_above_plate: None, points: traced(vec![[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]], "ft"), eave_height: traced(units::Len::One(eave), "ft"), edges: (0..4).map(|_| traced(Rise::Pitch(6.0), "in/12")).collect() };
    solve::new_roof(&mut job, "Main roof", footprint).unwrap();
    for edge in edges {
        let mut q = job.world.query::<(&Node, &Solved)>();
        let plane = q.iter(&job.world).find(|(_, s)| s.edge == Some(*edge)).map(|(n, _)| n.path.clone()).unwrap();
        price(&mut job, &plane, "Underlayment", "surface_area", "$0.50/SF");
    }
    job.derive();
    job
}

fn price(job: &mut Job, path: &str, line: &str, quantity: &str, at: &str) {
    job.add_line(path, line, quantity, Some(Class::Material), false).unwrap();
    job.set_on_line(path, "unit_cost", Some(line), Some(at), Status::Known, "a made-up price").unwrap();
}

/// A first job: four walls round 24 ft by 30 ft, 9 ft high.
fn four_walls(how: Entered) -> (Job, Vec<String>) {
    let mut job = Job::new("A first job (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "Ground", "0 ft", "9 ft", how).unwrap();
    let t = ed::wall_type(&mut job, "Outside, 6 in", "6 in", how).unwrap();
    let walls = ed::walls(&mut job, &level, &t, &[[0.0, 0.0], [24.0, 0.0], [24.0, 30.0], [0.0, 30.0]], true, ed::Top::Height("9 ft"), how).unwrap();
    job.derive();
    (job, walls)
}

// ---- point 4: the price bar

#[test]
fn the_bar_says_the_whole_price_where_every_dollar_is_in_question() {
    // Four walls, each a line of $10.00/LF on its length, 24.5 + 30.5 + 24.5 + 30.5 = 110 LF at their outside faces
    // (call 511; 108 on their center lines): $1,100.00, all of it Assumed.
    let (mut job, walls) = four_walls(DRAWN);
    for w in &walls {
        price(&mut job, w, "Plate", "plan_length", "$10.00/LF");
    }
    job.derive();
    let list = vif(&mut job);
    let n = list.questions.len();
    assert_eq!((list.riding, view::estimate(&mut job).job_cost.value), (Some(1100.0), Some(1100.0)));
    assert_eq!(list.bar_said(), format!("{n} VIF, the whole price"));
}

#[test]
fn the_bar_says_the_dollars_where_some_of_the_cost_is_settled() {
    // The roof's underlayment, 143.1084 SF at $0.50, $71.55, beside a Known wall 24 ft by 9 ft: 216 SF at $2.00, $432.00.
    // The roof is drawn on the wall's center line, its outside face 3 in further out. A roof meets its walls at that face (call 505): eaves at
    // 9 ft stand 3 in x 6/12 = 1 1/2 in under a 9 ft wall there, one thing more to verify with the wall's dollars on it too; eaves at
    // 9 ft 1 1/2 in meet it, and the wall is settled.
    for (eave, bar) in [(9.0, "6 VIF, the whole price"), (9.125, "5 VIF, $71.55 cost impact")] {
        let mut job = roofed_at(eave, &[1]);
        assert_eq!(vif(&mut job).bar_said(), "5 VIF, the whole price");
        let level = ed::storey(&mut job, "Ground", "0 ft", "9 ft", TAPED).unwrap();
        let t = ed::wall_type(&mut job, "Outside, 6 in", "6 in", TAPED).unwrap();
        let wall = ed::walls(&mut job, &level, &t, &[[0.0, 0.0], [24.0, 0.0]], false, ed::Top::Height("9 ft"), TAPED).unwrap().remove(0);
        price(&mut job, &wall, "Gypsum board", "net_area", "$2.00/SF");
        job.derive();
        assert_eq!(view::estimate(&mut job).job_cost.value, Some(503.55));
        assert_eq!(vif(&mut job).bar_said(), bar);
        let off: Vec<String> = vif(&mut job).questions.iter().filter(|q| q.eave_off.is_some()).map(|q| q.to_do()).collect();
        assert_eq!(off, if eave == 9.0 { vec!["Roof 1 1/2 in below the walls' top: 8 ft 10 1/2 in at the outside face, top at 9 ft."] } else { vec![] });
    }
}

#[test]
fn the_bar_says_the_count_alone_where_nothing_is_priced() {
    assert_eq!(vif(&mut roofed(&[])).bar_said(), "5 VIF");
}

#[test]
fn the_whole_price_is_of_what_is_priced_so_far() {
    // A line that waits for a price is in no dollars, of the list or of the job: all $245.00 of the cost there is (24.5 LF) rides on the list.
    let (mut job, walls) = four_walls(DRAWN);
    price(&mut job, &walls[0], "Plate", "plan_length", "$10.00/LF");
    job.add_line(&walls[1], "Studs", "plan_length", Some(Class::Material), false).unwrap();
    job.derive();
    let list = vif(&mut job);
    assert_eq!((list.riding, list.riding_unpriced), (Some(245.0), 1));
    assert_eq!(list.bar_said(), format!("{} VIF, the whole price", list.questions.len()));
}

// ---- point 5: a dollar is on one row

#[test]
fn a_plane_says_its_dollars_are_the_roofs() {
    // Edge 1's plane: 128 SF on plan x 1.118034 = 143.1084 SF, $71.55; edge 2's: 64 x 1.118034 = 71.5542 SF, $35.78. The roof has
    // both, $107.33, and each plane is with it.
    for (edges, on_roof) in [(vec![1], 71.55), (vec![1, 2], 107.33)] {
        let mut job = roofed(&edges);
        let list = vif(&mut job);
        assert_eq!(list.riding, Some(on_roof));
        assert_eq!((list.questions[0].name.as_str(), list.questions[0].dollars, list.questions[0].with.as_deref()), ("Main roof", Some(on_roof), None));
        assert_eq!(list.questions[0].with_said(), None);
        for q in &list.questions[1..=edges.len()] {
            assert_eq!(q.with_said().as_deref(), Some("with Main roof"), "{}", q.name);
            assert!(q.dollars.is_some(), "the figure is kept for the order");
        }
        assert!(list.questions[edges.len() + 1..].iter().all(|q| q.with.is_none() && q.dollars.is_none()));
    }
}

#[test]
fn two_rows_of_the_same_lines_are_one_figure() {
    // One line on one wall: its length's, its level's and its type's rows of the same dollars are the first one's, and the rows that
    // give their dollars add to no more than the total here.
    let (mut job, walls) = four_walls(DRAWN);
    price(&mut job, &walls[0], "Plate", "plan_length", "$10.00/LF");
    job.derive();
    let list = vif(&mut job);
    assert_eq!(list.riding, Some(245.0));
    let own: f64 = list.questions.iter().filter(|q| q.with.is_none()).filter_map(|q| q.dollars).sum();
    assert_eq!(own, 245.0, "{:#?}", list.questions.iter().map(|q| (&q.name, q.dollars, &q.with)).collect::<Vec<_>>());
}

#[test]
fn a_part_of_anothers_dollars_is_still_its_own_figure() {
    // Two walls priced: $245.00 and $305.00 are different lines, and neither is the other's.
    let (mut job, walls) = four_walls(DRAWN);
    price(&mut job, &walls[0], "Plate", "plan_length", "$10.00/LF");
    price(&mut job, &walls[1], "Plate", "plan_length", "$10.00/LF");
    job.derive();
    let list = vif(&mut job);
    for (wall, at) in [(&walls[0], 245.0), (&walls[1], 305.0)] {
        let q = list.questions.iter().find(|q| &q.path == wall && q.clash.is_none()).unwrap();
        assert_eq!((q.dollars, q.with.as_deref()), (Some(at), None));
    }
}

#[test]
fn the_list_is_in_the_order_it_was_and_points_at_a_row_above() {
    for mut job in [sample::house_priced(), sample::house_assembled()] {
        let list = vif(&mut job);
        let dollars: Vec<f64> = list.questions.iter().filter_map(|q| q.dollars).collect();
        assert!(dollars.windows(2).all(|w| w[0] >= w[1]));
        for (i, q) in list.questions.iter().enumerate() {
            if let Some(with) = &q.with {
                assert!(list.questions[..i].iter().any(|above| above.what() == *with && above.with.is_none() && above.dollars >= q.dollars), "{} is with {with}, which is on no row above it with its own figure", q.what());
            }
        }
    }
}

// ---- point 6: a list's count is in one unit

fn cells(rows: &[&[&str]]) -> Vec<Vec<String>> {
    rows.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect()
}

#[test]
fn a_price_list_counts_prices_and_says_why_the_counts_differ() {
    let mut job = Job::new("A price list (not a real job)", "test", "test");
    let list = cells(&[&["Material", "Unit", "Price"], &["Felt", "roll", "20.00"], &["Nails", "box", "9.40"], &["Lead", "lb", "call"]]);
    // Three rows; two priced, each new to the job; one with no price that can be read.
    let b = tables::prices_in(&mut job, &list, None, None, true, Some(DRAWN)).unwrap();
    assert_eq!(b.done.len(), 4, "the replies are not prices: {:?}", b.done);
    assert_eq!(b.count_said().unwrap(), "3 prices read, 2 set: 1 not used; 2 materials new to the job");
    // The same list again: each as the job has it.
    let b = tables::prices_in(&mut job, &list, None, None, true, Some(DRAWN)).unwrap();
    assert_eq!(b.count_said().unwrap(), "3 prices read, 0 set: 2 already in the job, 1 not used");
    // Every price set, and nothing else done: two figures that agree need no reason.
    let list = cells(&[&["Material", "Unit", "Price"], &["Felt", "roll", "21.00"], &["Nails", "box", "9.50"]]);
    let b = tables::prices_in(&mut job, &list, None, None, true, Some(DRAWN)).unwrap();
    assert_eq!(b.count_said().unwrap(), "2 prices read, 2 set");
}

#[test]
fn a_price_that_also_prices_a_line_of_its_name_says_so() {
    let (mut job, walls) = four_walls(DRAWN);
    for w in &walls[..2] {
        job.add_line(w, "Felt", "face_area", Some(Class::Material), false).unwrap();
        job.set_on_line(w, "unit_cost", Some("Felt"), Some("unknown"), Status::Unknown, "not entered").ok();
    }
    let list = cells(&[&["Material", "Unit", "Price"], &["Felt", "SF", "0.20"]]);
    job.add_material("Felt", "SF").unwrap();
    let b = tables::prices_in(&mut job, &list, None, None, true, Some(DRAWN)).unwrap();
    assert_eq!(b.count_said().unwrap(), "1 price read, 1 set; 2 line items of the same name priced by it", "{b:?}");
}

#[test]
fn a_prior_estimate_says_every_line_it_kept() {
    let mut job = Job::new("A prior estimate (not a real job)", "test", "test");
    let four = cells(&[&["Description", "Quantity", "Unit", "Unit cost", "Amount"], &["Panels", "700", "lb", "8.50", "5950.00"], &["Underlayment", "650", "SF", "0.90", "585.00"], &["Gutters", "120", "LF", "14.00", ""], &["Dumpster", "1", "EA", "450.00", "450.00"]]);
    let (_, b) = tables::prior_in(&mut job, "before", &four, None, DRAWN).unwrap();
    assert_eq!(b.count_said().unwrap(), "4 lines read, 4 kept to compare");
    let mut with_total = four;
    with_total.push(cells(&[&["Total", "", "", "", "8665.00"]]).remove(0));
    let (_, b) = tables::prior_in(&mut job, "with a total", &with_total, None, DRAWN).unwrap();
    assert_eq!(b.count_said().unwrap(), "5 lines read, 4 kept to compare: 1 not used");
}

#[test]
fn the_samples_own_price_list_reconciles() {
    // The sample's own list written out and brought into a new job that starts with the starter's materials: 128 rows, each a price set
    // or one the starter had at the same figure, and the 15 replies above the prices set are the materials the starter lacks. The replies
    // (124) are not the prices set (109): the window said "128 read" beside the replies.
    let rows = tables::prices_out(&mut sample::house_assembled());
    let mut job = Job::new("A first job (not a real job)", "test", "test");
    starter::start(&mut job).unwrap();
    let b = tables::prices_in(&mut job, &rows, None, None, true, None).unwrap();
    let c = b.counts.clone().unwrap();
    assert_eq!(b.rows, c.taken + b.same + b.held.len() + c.no_price + b.not_used.len(), "every row is counted once: {c:?}");
    assert_eq!(b.done.len(), c.taken + c.new + c.named, "and every reply is a price set, a material added or a line priced by its name");
    assert_eq!(b.count_said().unwrap(), "128 prices read, 109 set: 19 already in the job; 15 materials new to the job");
}

// ---- point 7: what is bought whole

#[test]
fn a_count_over_one_is_plural_as_trades_write_it() {
    for (x, unit, said) in [(31.0, "sheet", "31 sheets"), (1.0, "sheet", "1 sheet"), (7.0, "sheet", "7 sheets"), (2.0, "box", "2 boxes"), (3.0, "roll", "3 rolls"), (14.0, "pail", "14 pails"), (5.0, "piece", "5 pieces"), (2.0, "bag", "2 bags"), (49.0, "bundle", "49 bundles"), (14.0, "CY", "14 CY"), (33.0, "gal", "33 gal"), (12.0, "EA", "12 EA"), (2.0, "SQ", "2 SQ"), (3.0, "lb", "3 lb"), (2.0, "sheets", "2 sheets")] {
        assert_eq!(units::counted(x, unit), said);
    }
}

#[test]
fn every_unit_sold_whole_reads_as_a_count() {
    for mut job in [sample::house_priced(), sample::house_assembled()] {
        for row in export::whole_adds(&view::estimate(&mut job)).rows {
            assert_eq!(row.bought(), format!("{}, {} worked out", units::counted(row.whole, &row.unit), row.worked));
            assert!(!row.bought().starts_with(&format!("{} sheet,", row.whole)) || row.whole == 1.0, "{}", row.said());
        }
    }
}

#[test]
fn the_workbooks_recap_counts_whole_ones_in_the_plural_too() {
    // The roof's sheathing: 48.4248 sheets, 49 bought (demos/samplejob.md). Its heading, "Rounding up", is the windows' and the printed
    // estimate's (`sheet.rs`, demos/figuresaid.sh).
    let mut job = sample::house_assembled();
    let recap = export::values(&export::estimate_out(&mut job, true)[1..2]);
    let row = recap.iter().find(|r| r.iter().any(|c| c.contains("48.4248"))).unwrap();
    assert!(row.iter().any(|c| c.contains("49 sheets, 48.4248 worked out")), "{row:?}");
    assert_eq!(export::ROUNDING_UP, "Rounding up");
}

// ---- points 9 and 11: what the price leaves out, and the divisions with nothing in them

#[test]
fn what_the_price_leaves_out_says_what_each_is() {
    assert_eq!((view::no_line_said(7), view::no_price_said(5)), ("7 drawn, no line".to_string(), "5 lines, no price".to_string()));
    assert_eq!((view::no_line_said(1), view::no_price_said(1)), ("1 drawn, no line".to_string(), "1 line, no price".to_string()));
}

#[test]
fn the_divisions_with_no_line_are_counted() {
    // Four walls with a plate (Division 6) and board (Division 9) on one: 14 of the sixteen have no line.
    let (mut job, walls) = four_walls(DRAWN);
    price(&mut job, &walls[0], "Plate", "plan_length", "$10.00/LF");
    job.set_division(&walls[0], Some("Plate"), Division::WoodAndPlastics).unwrap();
    job.derive();
    assert_eq!(view::estimate(&mut job).empty_divisions_said().as_deref(), Some("15 divisions with no line"));
    job.add_line(&walls[0], "Board", "net_area", Some(Class::Material), false).unwrap();
    job.set_division(&walls[0], Some("Board"), Division::Finishes).unwrap();
    job.derive();
    assert_eq!(view::estimate(&mut job).empty_divisions_said().as_deref(), Some("14 divisions with no line"), "a line with no price is a line");
    assert_eq!(view::estimate(&mut sample::house_priced()).empty_divisions_said(), None, "the sample has a line in all sixteen");
}

// ---- point 10: a line the list priced

#[test]
fn the_first_line_a_list_prices_is_the_one_to_show() {
    let (mut job, walls) = four_walls(DRAWN);
    job.add_line(&walls[0], "Studs", "plan_length", Some(Class::Material), false).unwrap();
    job.add_line(&walls[1], "Felt", "face_area", Some(Class::Material), false).unwrap();
    job.derive();
    let before = view::estimate(&mut job);
    assert_eq!(pricelist::first_priced(&before, &before), None);
    job.set_on_line(&walls[1], "unit_cost", Some("Felt"), Some("$0.20/SF"), Status::Known, "a made-up price").unwrap();
    job.derive();
    let after = view::estimate(&mut job);
    assert_eq!(pricelist::first_priced(&before, &after), Some((walls[1].clone(), "Felt".to_string())));
}
