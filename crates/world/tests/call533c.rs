//! Contract 533C (call 533; the builder's judge of 2026-12-28, findings 3, 8 and 9): the dollars riding on a question are
//! true, a row says which value it asks, and the field's sheet asks in a carpenter's words. The cottage is the judge's, drawn
//! by the functions the verbs call; its figures are worked by hand in `demos/ridingtrue.md`. Every price is made up.

use std::collections::BTreeMap;

use buildos_world::building::eave_line;
use buildos_world::editing::{self as ed, Entered, Face, FloorBy, OnFace, OnWall, Reading, Top};
use buildos_world::value::{Status, Val};
use buildos_world::vif::vif;
use buildos_world::*;

const PLAN: Entered = Entered { status: Status::Assumed, source: "a made-up plan" };

fn price(job: &mut Job, path: &str, line: &str, quantity: &str, at: &str) {
    job.add_line(path, line, quantity, Some(Class::Material), false).unwrap();
    job.set_on_line(path, "unit_cost", Some(line), Some(at), Status::Known, "a made-up price").unwrap();
}

struct Cottage {
    job: Job,
    level: String,
    outside: String,
    partition: String,
    slab: String,
    roof: String,
}

fn plan<T>(value: T, unit: &str) -> Val<T> {
    Val { value: Some(value), unit: unit.to_string(), status: PLAN.status, source: PLAN.source.to_string() }
}

/// 32 ft by 24 ft to the outside faces of 6 in walls, 9 ft high; two 4.5 in partitions make three rooms; a slab by its walls; a hip
/// roof at 6:12 with its eaves 1 ft out. $8/SF on each room's floor, $2/SF on each roof plane, $3/SF on the slab, $4/SF on each wall.
fn cottage(eave: f64) -> Cottage {
    let mut job = Job::new("The cottage (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "First floor", "0 ft", "9 ft", PLAN).unwrap();
    let outside = ed::wall_type(&mut job, "2x6 ext", "6 in", PLAN).unwrap();
    let partition = ed::wall_type(&mut job, "2x4 int", "4.5 in", PLAN).unwrap();
    let door = ed::opening_type(&mut job, "3068", Kind::Door, "3 ft", "6 ft 8 in", PLAN).unwrap();
    let window = ed::opening_type(&mut job, "3040", Kind::Window, "3 ft", "4 ft", PLAN).unwrap();
    let slab_type = ed::floor_type(&mut job, "slab", "4 in", PLAN).unwrap();
    let corners = [[0.0, 0.0], [32.0, 0.0], [32.0, 24.0], [0.0, 24.0]];
    let out = Some(OnFace { face: Face::Outside, side: None });
    let mut walls: Vec<String> = ed::walls_laid(&mut job, &level, &outside, &corners, true, out, Top::Height("9 ft"), PLAN).unwrap().into_iter().map(|w| w.path).collect();
    for line in [[[16.0, 0.5], [16.0, 23.5]], [[16.0, 12.0], [31.5, 12.0]]] {
        walls.extend(ed::walls(&mut job, &level, &partition, &line, false, Top::Height("9 ft"), PLAN).unwrap());
    }
    for (wall, at) in [(0, "5 ft"), (4, "5 ft"), (5, "14 ft")] {
        ed::opening(&mut job, &walls[wall], Kind::Door, &door, OnWall::Offset(at), "0 ft", PLAN).unwrap();
    }
    for (wall, at) in [(0, "20 ft"), (1, "10 ft")] {
        ed::opening(&mut job, &walls[wall], Kind::Window, &window, OnWall::Offset(at), "3 ft", PLAN).unwrap();
    }
    let slab = ed::floor(&mut job, &level, &slab_type, FloorBy::Walls, PLAN).unwrap().path;
    let rooms: Vec<String> = [("Great", [8.0, 12.0]), ("Bed 1", [24.0, 6.0]), ("Bed 2", [24.0, 18.0])].into_iter().map(|(n, at)| ed::room(&mut job, &level, n, at, PLAN).unwrap()).collect();
    let line = eave_line(&mut job, &corners, 1.0).unwrap();
    let points = Val { value: Some(line.points.clone()), unit: "ft".to_string(), status: Status::Assumed, source: format!("a made-up plan; {}", line.said("1 ft", "typed", "the line given")) };
    let footprint = Footprint {
        overhang: Some(plan(units::Len::One(1.0), "ft")),
        height_above_plate: None,
        points,
        eave_height: plan(units::Len::One(eave), "ft"),
        edges: (0..4).map(|_| plan(Rise::Pitch(6.0), "in/12")).collect(),
    };
    let roof = solve::new_roof(&mut job, "Main", footprint).unwrap().0;
    for room in &rooms {
        price(&mut job, room, "Hardwood floor", "floor_area", "$8.00/SF");
    }
    let planes: Vec<String> = job.world.query::<(&Node, &Solved)>().iter(&job.world).filter(|(_, s)| s.edge.is_some()).map(|(n, _)| n.path.clone()).collect();
    for plane in &planes {
        price(&mut job, plane, "Shingles", "surface_area", "$2.00/SF");
    }
    price(&mut job, &slab, "Slab", "plan_area", "$3.00/SF");
    for wall in &walls {
        price(&mut job, wall, "Framing", "net_area", "$4.00/SF");
    }
    job.derive();
    Cottage { job, level, outside, partition, slab, roof }
}

/// Each priced line's amount, and the job cost.
fn priced(job: &mut Job) -> (BTreeMap<(String, String), f64>, f64) {
    let e = view::estimate(job);
    (e.lines.iter().filter(|l| l.counts()).filter_map(|l| Some(((l.path.clone(), l.description.clone()), l.amount.value?))).collect(), e.job_cost.value.unwrap_or(0.0))
}

fn again(job: &mut Job) -> Job {
    file::load(&file::save(job)).unwrap().0
}

fn stepped(job: &mut Job, path: &str, label: &str, by: f64) -> Option<Result<Job, String>> {
    let e = view::elements(job).into_iter().find(|e| e.path == path)?;
    let row = e.rows.iter().find(|r| !r.derived && r.label == label)?;
    let (len, unit) = units::parse_length(&row.text).ok()?;
    let now = len.feet(unit).ok()? + by;
    let mut copy = again(job);
    Some(ed::measure(&mut copy, path, label, Reading::Length(&format!("{now} ft")), None, "tape").map(|_| copy))
}

/// The step the list uses where a length is measured to see what it moves: an inch.
const STEP: f64 = 1.0 / 12.0;

type Line = (String, String);

/// The lines that come to another amount with the value an inch more (an inch less, where the job does not take an inch more),
/// what they came to before it, and how far the job cost went. None where the value is not a length, or neither inch fits.
fn an_inch(job: &mut Job, path: &str, label: &str) -> Option<(Vec<Line>, f64, f64)> {
    let (was, cost) = priced(job);
    let mut off = match stepped(job, path, label, STEP)? {
        Ok(job) => job,
        Err(_) => stepped(job, path, label, -STEP)?.ok()?,
    };
    let (now, then) = priced(&mut off);
    let moved: Vec<Line> = was.iter().filter(|(k, v)| now.get(*k).is_none_or(|x| (x - *v).abs() > 0.0005)).map(|(k, _)| k.clone()).collect();
    let dollars = moved.iter().map(|k| was[k]).sum();
    Some((moved, dollars, then - cost))
}

/// The job cost less the job cost with these lines at no dollars: the dollars that are riding, as a difference of two prices.
fn without(job: &mut Job, lines: &[Line]) -> f64 {
    let cost = priced(job).1;
    let mut copy = again(job);
    for (path, line) in lines {
        copy.set_on_line(path, "unit_cost", Some(line), Some("$0.00/SF"), Status::Known, "taken out to see what is left").unwrap();
    }
    copy.derive();
    cost - priced(&mut copy).1
}

fn near(got: f64, hand: f64, what: &str) {
    assert!((got - hand).abs() < 0.006, "{what}: {got:.4}, by hand {hand:.2}");
}

fn rides_on(job: &mut Job, path: &str, label: &str) -> f64 {
    let list = vif(job);
    list.questions.iter().filter(|q| q.path == path && q.clash.is_none()).find_map(|q| q.on_value(label)).unwrap_or(0.0)
}

fn cell(job: &mut Job, path: &str, label: &str, heading: &str) -> String {
    let table = fieldsheet::make(job).table();
    let (reference, column) = (format!("{} {label}", path.rsplit('-').next().unwrap().trim_start_matches('0')), table[0].iter().position(|h| h == heading).unwrap());
    table.iter().find(|r| r.get(9) == Some(&reference)).unwrap_or_else(|| panic!("no row {reference}"))[column].clone()
}

/// The two partitions are the inside faces of all three rooms: Great 15.3125 x 23, each bed 15.3125 x 11.3125, 698.6328 SF at $8.
/// An inch thicker takes half an inch off each room's side at each: 3.1736 SF, $25.39.
#[test]
fn the_partitions_thickness_carries_the_three_floors_beside_them() {
    let mut c = cottage(9.0);
    let (lines, before, went) = an_inch(&mut c.job, &c.partition, "wall thickness").unwrap();
    assert_eq!(lines.iter().map(|l| l.1.as_str()).collect::<Vec<_>>(), ["Hardwood floor"; 3]);
    near(before, 5589.06, "what the three floors come to");
    near(went, -25.39, "the price, an inch thicker");
    near(without(&mut c.job, &lines), 5589.06, "the price less the price without them");
    near(rides_on(&mut c.job, &c.partition, "wall thickness"), 5589.06, "the list");
}

/// 34 x 26 ft at 6:12, at $2: two planes of 305.2233 SF, $610.45, and two of 188.9477 SF, $377.90. The eave an inch further out
/// each way: 308.3985 SF, $616.80, and 191.3779 SF, $382.76, $22.42 more.
#[test]
fn the_overhang_carries_the_whole_roof() {
    let mut c = cottage(9.0);
    let (lines, before, went) = an_inch(&mut c.job, &c.roof, "overhang").unwrap();
    assert_eq!(lines.iter().map(|l| l.1.as_str()).collect::<Vec<_>>(), ["Shingles"; 4]);
    near(before, 1976.70, "what the four planes come to");
    near(went, 22.42, "the price, an inch further out");
    near(without(&mut c.job, &lines), 1976.70, "the price less the price without them");
    near(rides_on(&mut c.job, &c.roof, "overhang"), 1976.70, "the list");
}

/// The outside walls are held at their outside faces: thicker, they take from the rooms and leave the slab where it is.
#[test]
fn a_type_held_at_the_outside_face_carries_the_rooms_and_not_the_slab() {
    let mut c = cottage(9.0);
    let (lines, before, _) = an_inch(&mut c.job, &c.outside, "wall thickness").unwrap();
    assert!(lines.iter().all(|l| l.0 != c.slab), "{lines:?}");
    // The two partitions that end on the outside walls follow the face (call 542, contract 542B point 3), so their framing rides
    // on the thickness too: 187 SF and 119.5 SF at $4.00, $748.00 + $478.00 = $1,226.00 over the $5,589.06 of before (call 546).
    near(before, 6815.06, "what an inch moves");
    near(rides_on(&mut c.job, &c.outside, "wall thickness"), 6815.06, "the list");
}

/// Every length the list asks on the cottage, an inch off: the row's dollars are those of the lines that moved, and where the row
/// has none the price stands still. The eaves are drawn at the walls' top, and a foot short of it.
#[test]
fn no_length_with_no_dollars_moves_the_price_and_no_other_says_less_than_it_moves() {
    let mut tried = 0;
    for eave in [9.0, 8.0] {
        let mut job = cottage(eave).job;
        let text = file::save(&mut job);
        // The row of a roof and the walls it stands on has its own arithmetic (call 505).
        let asked: Vec<(String, String, String, f64)> = vif(&mut job).questions.iter().filter(|q| q.clash.is_none() && q.eave_off.is_none()).flat_map(|q| q.values.iter().filter(|v| v.2).map(|v| (q.path.clone(), q.name.clone(), v.0.clone(), q.on_value(&v.0).unwrap_or(0.0)))).collect();
        let wrong: Vec<String> = std::thread::scope(|s| {
            let parts: Vec<_> = asked.chunks(asked.len().div_ceil(4)).map(|part| {
                let text = &text;
                s.spawn(move || {
                    let mut job = file::load(text).unwrap().0;
                    part.iter().filter_map(|(path, name, label, said)| {
                        let (_, dollars, went) = an_inch(&mut job, path, label)?;
                        let ok = said + 0.006 >= dollars && (*said > 0.0 || went.abs() < 0.006);
                        (!ok).then(|| format!("eave {eave}: {name}, {label}: the list has {said:.2}, the lines that move come to {dollars:.2}, the price goes {went:+.2}"))
                    }).collect::<Vec<_>>()
                })
            }).collect();
            parts.into_iter().flat_map(|p| p.join().unwrap()).collect()
        });
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        tried += asked.len();
    }
    assert!(tried > 30, "{tried} lengths asked");
}

/// Lines with no price are not "no dollars": the row says it cannot be worked out, and why.
#[test]
fn lines_with_no_price_are_not_worked_out_and_never_no_dollars() {
    let mut c = cottage(9.0);
    let rooms: Vec<Line> = priced(&mut c.job).0.into_keys().filter(|l| l.1 == "Hardwood floor").collect();
    for (path, line) in &rooms {
        c.job.set_on_line(path, "unit_cost", Some(line), None, Status::Unknown, "not priced yet").unwrap();
    }
    c.job.derive();
    let said = cell(&mut c.job, &c.partition, "wall thickness", "Cost impact");
    assert!(said.starts_with("not worked out: ") && said.contains("no price"), "{said}");
    // The level's own elevation moves nothing here: that one is "no dollars" still.
    let said = cell(&mut c.job, &c.level, "elevation", "Cost impact");
    assert_eq!(said, "no dollars");
}

/// The roof is on the list twice, and each row's head says which of its values it asks; no two rows read the same.
#[test]
fn a_thing_listed_twice_says_what_tells_the_two_apart() {
    let mut c = cottage(8.0);
    let heads: Vec<String> = vif(&mut c.job).questions.iter().map(|q| q.what()).collect();
    let roof: Vec<&str> = heads.iter().map(String::as_str).filter(|h| *h == "Main" || h.starts_with("Main:")).collect();
    assert_eq!(roof, ["Main: eave at the walls", "Main: footprint, overhang and pitch"]);
    let mut once = heads.clone();
    once.sort();
    once.dedup();
    assert_eq!(once.len(), heads.len(), "{heads:?}");
}

/// The outside walls' lines are 6 in inside the 32 by 24 ft: 31 ft 6 in and 23 ft 6 in. Each is said by its outside face (contract 538A). The partition runs 0.5 to 23.5 ft, 23 ft.
#[test]
fn the_fields_sheet_asks_in_a_carpenters_words() {
    let mut c = cottage(9.0);
    let has = |job: &mut Job, path: &str, label: &str| cell(job, path, label, "The job has");
    let walls: Vec<String> = view::elements(&mut c.job).into_iter().filter(|e| e.path.starts_with("wall-")).map(|e| e.path).collect();
    assert_eq!(has(&mut c.job, &walls[0], "wall line"), "south wall, 32 ft on its outside face, 23 ft 6 in on center from the north wall");
    assert_eq!(has(&mut c.job, &walls[1], "wall line"), "east wall, 24 ft on its outside face, 31 ft 6 in on center from the west wall");
    let partition = has(&mut c.job, &walls[4], "wall line");
    assert_eq!(partition, "runs north and south, 23 ft, its south end 16 ft east and 6 in north of the outside southwest corner");
    assert_eq!(has(&mut c.job, &c.roof, "footprint"), "34 ft by 26 ft");
    assert_eq!(has(&mut c.job, &c.roof, "edge 1"), "6:12");
    let table = fieldsheet::make(&mut c.job).table();
    assert!(!table.iter().flatten().any(|cell| cell.contains(") to (") || cell.contains("in/12") || cell.contains("points ft")), "{table:?}");
}

/// A sheet sent out before these words has a wall's line by its coordinates and a pitch as 6 in/12: it still comes back.
#[test]
fn a_sheet_in_the_old_words_is_still_taken() {
    let mut c = cottage(9.0);
    let mut table = fieldsheet::make(&mut c.job).table();
    let (had, found) = (table[0].iter().position(|h| h == "The job has").unwrap(), table[0].iter().position(|h| h == "As found").unwrap());
    let wall = view::elements(&mut c.job).into_iter().find(|e| e.path.starts_with("wall-")).unwrap().path;
    let number = |p: &str| p.rsplit('-').next().unwrap().trim_start_matches('0').to_string();
    let old = [(format!("{} wall line", number(&wall)), "(0.25, 0.25) to (31.75, 0.25) ft"), (format!("{} edge 1", number(&c.roof)), "6 in/12"), (format!("{} footprint", number(&c.roof)), "4 points ft")];
    for (reference, words) in &old {
        let row = table.iter_mut().find(|r| r.get(9) == Some(reference)).unwrap_or_else(|| panic!("no row {reference}"));
        (row[had], row[found]) = (words.to_string(), "same".to_string());
        row[7] = "JM".to_string();  // a row that names no one is not taken (call 567)
    }
    let numbers: Vec<usize> = (1..=table.len()).collect();
    let brought = fieldsheet::bring(&mut c.job, &table, &numbers, "old.csv", false).unwrap();
    assert_eq!((brought.done.len(), brought.not_taken.len()), (3, 0), "{:?}", brought.not_taken);
}
