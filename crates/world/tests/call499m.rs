//! Contract 499M: what the electrician and the builder met in the table of mounting heights. The figures are by hand in
//! demos/mounting.md (n1 to n7). Every name, size and height is made up.

use buildos_world::database::{self, Given};
use buildos_world::value::Status;
use buildos_world::{editing as ed, file, tables, Item, Job, Placed};

fn how() -> ed::Entered<'static> {
    ed::Entered { status: Status::Known, source: "walked it" }
}

fn rows(text: &str) -> Vec<Vec<String>> {
    buildos_world::building::shape::csv_rows(text).into_iter().filter(|r| !r.is_empty()).collect()
}

fn job() -> (Job, String) {
    let mut job = Job::new("Mounting heights (not a real job)", "test", "test");
    tables::items_in(&mut job, &rows(tables::STARTER_ITEMS), None).unwrap();
    let level = ed::storey(&mut job, "Ground", "0 ft", "9 ft", how()).unwrap();
    (job, level)
}

fn table(of: &[[&str; 4]]) -> Vec<Vec<String>> {
    std::iter::once(&tables::MOUNTING_HEADINGS).chain(of).map(|r| r.map(String::from).to_vec()).collect()
}

fn bring(job: &mut Job, of: &[[&str; 4]]) -> tables::Brought {
    let b = tables::mounting_heights_in(job, &table(of), None).unwrap();
    assert!(b.not_used.is_empty(), "{b:?}");
    b
}

/// A row of the table as it goes out.
fn row(job: &mut Job, name: &str) -> Option<Vec<String>> {
    tables::mounting_heights_out(job).into_iter().find(|r| r[0] == name)
}

/// The starter's source for one kind.
fn starter_source(name: &str) -> String {
    rows(tables::STARTER_MOUNTING).into_iter().find(|r| r[0] == name).unwrap()[3].clone()
}

fn set(job: &mut Job, level: &str, item: &str) -> (String, Vec<String>) {
    ed::place_item_said(job, level, item, [5.0, 5.0], "", how()).unwrap()
}

/// How many inches up a thing's foot is, how sure, and where from.
fn up(job: &mut Job, path: &str) -> (f64, Status, String) {
    let e = job.find(path).unwrap();
    let o = job.world.get::<Placed>(e).unwrap().offset.clone();
    ((o.feet().unwrap() * 12.0 * 1e6).round() / 1e6, o.status, o.source)
}

/// An item of the job's own, the same as one it has under another name, drawn as `form`.
fn like(job: &mut Job, of: &str, name: &str, form: Option<&str>) -> String {
    let mut it = {
        let mut q = job.world.query::<(&buildos_world::Node, &Item)>();
        q.iter(&job.world).find(|(n, _)| n.name == of).map(|(_, it)| it.clone()).unwrap()
    };
    it.form = form.map(str::to_string);
    ed::item(job, name, it).unwrap()
}

// 1. A height changed is not sourced to the standard it left.

#[test]
fn a_height_changed_with_its_source_left_says_it_was_typed_and_what_it_was() {
    let (mut job, level) = job();
    let standard = starter_source("switch");
    // Known typed beside it does not make it so: its source is the old height's.
    for sure in ["Assumed", "Known"] {
        bring(&mut job, &[["switch", "top 3 ft 8 in up", sure, &standard]]);
        let r = row(&mut job, "switch").unwrap();
        assert_eq!((r[1].as_str(), r[2].as_str()), ("top 3 ft 8 in up", "Assumed"));
        assert!(r[3].starts_with("typed in the mounting heights table; it was top 4 ft up") && r[3].contains(&standard), "{}", r[3]);
        // 44 - 4 1/2 = 39 1/2 in.
        let (path, _) = set(&mut job, &level, "Switch");
        assert_eq!(up(&mut job, &path), (39.5, Status::Assumed, r[3].clone()));
        tables::mounting_heights_in(&mut job, &rows(tables::STARTER_MOUNTING), None).unwrap();
    }
    // Typed over again, it says the height before, and does not pile one on the other.
    bring(&mut job, &[["switch", "top 3 ft 8 in up", "Assumed", &standard]]);
    let typed = row(&mut job, "switch").unwrap()[3].clone();
    bring(&mut job, &[["switch", "top 3 ft 6 in up", "Assumed", &typed]]);
    let again = row(&mut job, "switch").unwrap()[3].clone();
    assert!(again.contains("it was top 3 ft 8 in up") && !again.contains("WashU") && again.matches("typed in the mounting heights table").count() == 1, "{again}");
}

#[test]
fn a_height_changed_with_its_source_changed_keeps_what_was_typed() {
    let (mut job, _) = job();
    let his = ["switch", "top 3 ft 8 in up", "Known", "our own, made-up"];
    bring(&mut job, &[his]);
    assert_eq!(row(&mut job, "switch").unwrap(), his);
    // Out, and into another job whose switch is the starter's: as it was typed.
    let mut other = Job::new("Another (not a real job)", "test", "test");
    let out = tables::mounting_heights_out(&mut job);
    tables::mounting_heights_in(&mut other, &out, None).unwrap();
    assert_eq!(tables::mounting_heights_out(&mut other), out);
}

/// The same table brought in again, and one written before the change and changed again, cite the standard no more than the first did.
#[test]
fn the_same_table_brought_in_twice_does_not_bring_the_standard_back() {
    let (mut job, _) = job();
    let (standard, own) = (starter_source("switch"), "our own, made-up");
    let his = [["switch", "top 3 ft 8 in up", "Assumed", standard.as_str()]];
    bring(&mut job, &his);
    let first = row(&mut job, "switch").unwrap();
    let b = bring(&mut job, &his);
    assert_eq!((b.done.len(), b.same, row(&mut job, "switch").unwrap()), (0, 1, first));
    bring(&mut job, &[["switch", "top 3 ft 6 in up", "Assumed", &standard]]);
    let r = row(&mut job, "switch").unwrap();
    assert!(r[1] == "top 3 ft 6 in up" && r[3].starts_with("typed in the mounting heights table; it was "), "{r:?}");
    // Over a row of the builder's own, too: the standard is for 4 ft.
    bring(&mut job, &[["switch", "top 5 ft up", "Known", own]]);
    bring(&mut job, &his);
    let r = row(&mut job, "switch").unwrap();
    assert!(r[2] == "Assumed" && r[3].starts_with("typed in the mounting heights table; it was top 4 ft up: "), "{r:?}");
    // The builder's own source the same way.
    bring(&mut job, &[["tank", "top 5 ft up", "Known", own]]);
    for _ in 0..2 {
        bring(&mut job, &[["tank", "top 6 ft up", "Known", own]]);
        let r = row(&mut job, "tank").unwrap();
        assert_eq!((r[2].as_str(), r[3].as_str()), ("Assumed", "typed in the mounting heights table; it was top 5 ft up: our own, made-up"));
    }
    // And the standard's own height put back is the standard's.
    bring(&mut job, &[["switch", "top 4 ft up", "Assumed", &standard]]);
    assert_eq!(row(&mut job, "switch").unwrap()[3], standard);
}

/// 48 in is 4 ft: the standard gives that height still, however it is written; the center at that height is another.
#[test]
fn the_same_height_written_another_way_keeps_its_source() {
    let (mut job, _) = job();
    let standard = starter_source("switch");
    bring(&mut job, &[["switch", "top 48 in up", "Assumed", &standard]]);
    assert_eq!(row(&mut job, "switch").unwrap()[3], standard);
    bring(&mut job, &[["switch", "center 48 in up", "Assumed", &standard]]);
    assert!(row(&mut job, "switch").unwrap()[3].starts_with("typed in the mounting heights table"));
}

// 2. A thing too tall for its row.

/// 30 in high with its top at 24 in would have its foot 6 in under the floor.
#[test]
fn a_thing_too_tall_for_its_row_stands_on_the_floor_assumed_and_says_why() {
    let (mut job, level) = job();
    let before = set(&mut job, &level, "Panelboard, 200 A").0;
    let b = bring(&mut job, &[["panelboard", "top 2 ft up", "Known", "made-up"]]);
    assert!(b.notes.iter().any(|n| n == "panelboard: 1 thing in the job is too tall to hang at top 2 ft up"), "{:?}", b.notes);
    assert_eq!(up(&mut job, &before).0, 42.0, "a thing already set keeps its height");
    let (path, notes) = set(&mut job, &level, "Panelboard, 200 A");
    let (at, status, source) = up(&mut job, &path);
    assert_eq!((at, status), (0.0, Status::Assumed));
    assert!(source.contains("panelboard, top 2 ft up") && source.contains("too tall"), "{source}");
    assert!(notes.iter().any(|n| n.contains("too tall") && n.contains("top 2 ft up") && n.contains("on the floor") && !n.contains('\n')), "{notes:?}");
    // 24 in up to the top of a thing 24 in high is the floor, and it hangs there by its row.
    let b = bring(&mut job, &[["panelboard", "top 2 ft 6 in up", "Known", "made-up, again"]]);
    assert!(!b.notes.iter().any(|n| n.contains("too tall")), "{:?}", b.notes);
    let (path, notes) = set(&mut job, &level, "Panelboard, 200 A");
    assert_eq!(up(&mut job, &path), (0.0, Status::Known, "made-up, again".to_string()));
    assert!(!notes.iter().any(|n| n.contains("too tall")), "{notes:?}");
}

#[test]
fn a_height_nobody_gave_is_never_known() {
    let (mut job, level) = job();
    let (path, _) = set(&mut job, &level, "Water heater, 50 gal");
    let (at, status, source) = up(&mut job, &path);
    assert_eq!((at, status), (0.0, Status::Assumed));
    assert!(source.contains("no height given"), "{source}");
    // Where it stands is as sure as was said; a height that is given is as sure as that.
    let e = job.find(&path).unwrap();
    assert_eq!(job.world.get::<Placed>(e).unwrap().at.status, Status::Known);
    let given = ed::place_item(&mut job, &level, "Water heater, 50 gal", [9.0, 5.0], "0 ft", how()).unwrap();
    assert_eq!(up(&mut job, &given), (0.0, Status::Known, "walked it".to_string()));
}

// 4. A row may name an item.

/// 42 - 2 1/4 = 39 3/4 in at the counter; 18 - 2 1/4 = 15 3/4 in elsewhere.
#[test]
fn an_items_own_row_comes_before_its_kinds() {
    let (mut job, level) = job();
    like(&mut job, "Duplex receptacle", "Counter receptacle", Some("receptacle"));
    // Not that item, though its words are in the name, and it says nothing of what it is drawn as.
    like(&mut job, "Duplex receptacle", "Counter receptacle, spare", None);
    let b = bring(&mut job, &[["COUNTER receptacle", "center 3 ft 6 in up", "Assumed", "made-up"]]);
    assert_eq!(b.done, ["Counter receptacle: center 3 ft 6 in up"]);
    for (item, inches) in [("Counter receptacle", 39.75), ("Duplex receptacle", 15.75), ("Counter receptacle, spare", 15.75)] {
        let (path, _) = set(&mut job, &level, item);
        assert_eq!(up(&mut job, &path).0, inches, "{item}");
    }
    // It is saved, goes out with the tables and comes back whole.
    let saved = file::save(&mut job);
    let (back, _) = file::load(&saved).unwrap();
    assert_eq!(back.mounting_heights(), job.mounting_heights());
    let given: Vec<Given> = database::out(&mut job).into_iter().map(|(n, rows)| Given { name: n.to_string(), rows, ..Given::default() }).collect();
    let mut other = Job::new("Another (not a real job)", "test", "test");
    database::bring_in(&mut other, &given, false).unwrap();
    assert_eq!(other.mounting_heights(), job.mounting_heights());
}

/// The starter's item "Switch" is drawn as a switch: the one row is both, and other switches follow it still.
#[test]
fn a_name_that_is_an_item_and_a_kind_is_the_rows_of_both() {
    let (mut job, level) = job();
    like(&mut job, "Switch", "Dimmer, made-up", Some("switch"));
    bring(&mut job, &[["Switch", "top 5 ft up", "Assumed", "made-up"]]);
    assert_eq!(tables::mounting_heights_out(&mut job).len(), 5);
    for item in ["Switch", "Dimmer, made-up"] {
        let (path, _) = set(&mut job, &level, item);
        assert_eq!(up(&mut job, &path).0, 55.5, "{item}");
    }
}

#[test]
fn a_row_follows_its_item_renamed_and_goes_with_it() {
    let (mut job, level) = job();
    let it = like(&mut job, "Duplex receptacle", "Counter receptacle", Some("receptacle"));
    bring(&mut job, &[["Counter receptacle", "center 3 ft 6 in up", "Assumed", "made-up"]]);
    ed::rename_item(&mut job, &it, "Island receptacle").unwrap();
    assert!(row(&mut job, "Counter receptacle").is_none() && row(&mut job, "Island receptacle").is_some());
    let (path, _) = set(&mut job, &level, "Island receptacle");
    assert_eq!(up(&mut job, &path).0, 39.75);
    ed::remove(&mut job, &path).unwrap();
    ed::remove(&mut job, &it).unwrap();
    assert!(job.mounting_heights().0.is_empty());
}

#[test]
fn a_name_that_is_neither_is_refused_with_each_list_named_on_a_line() {
    let (mut job, _) = job();
    let b = tables::mounting_heights_in(&mut job, &table(&[["counter receptacle", "center 3 ft 6 in up", "Assumed", "made-up"]]), None).unwrap();
    let why = &b.not_used[0].1;
    let lines: Vec<&str> = why.lines().collect();
    assert_eq!(lines.len(), 3, "{why}");
    assert!(lines[1].contains("Items") && lines[2].contains("Shapes"), "{why}");
    assert!(!why.contains("wardrobe") && !why.contains("shower base"), "not every kind run together: {why}");
}

// 5. The trade's writing.

#[test]
fn a_height_is_read_as_the_trade_writes_it_and_written_one_way() {
    for (typed, out, by_hand) in [
        ("top 48 in AFF", "top 48 in up", 43.5),
        ("top 4 ft AFF", "top 4 ft up", 43.5),
        ("top 4 ft A.F.F.", "top 4 ft up", 43.5),
        ("center 18 in", "center 18 in up", 15.75),
        ("centre 18 in up", "center 18 in up", 15.75),
        ("18 in to center", "center 18 in up", 15.75),
        ("18 in AFF to center", "center 18 in up", 15.75),
        ("48\" to top", "top 48 in up", 43.5),
        ("4 ft to the top", "top 4 ft up", 43.5),
        ("top 48 in above finished floor", "top 48 in up", 43.5),
        ("Top 4 FT UP", "top 4 ft up", 43.5),
    ] {
        let (mut job, level) = job();
        let b = tables::mounting_heights_in(&mut job, &table(&[["switch", typed, "Assumed", "made-up"]]), None).unwrap();
        assert!(b.not_used.is_empty(), "{typed}: {:?}", b.not_used);
        assert_eq!(row(&mut job, "switch").unwrap()[1], out, "{typed}");
        let (path, _) = set(&mut job, &level, "Switch");
        assert_eq!(up(&mut job, &path).0, by_hand, "{typed}");
    }
}

/// No survey in record/research says which AFF alone means, so it is asked.
#[test]
fn aff_alone_is_asked_top_or_center() {
    let (mut job, _) = job();
    let b = tables::mounting_heights_in(&mut job, &table(&[["switch", "48 in AFF", "Assumed", "made-up"], ["receptacle", "18 in", "Assumed", "made-up"], ["thermostat", "top", "Assumed", "made-up"]]), None).unwrap();
    assert_eq!(b.not_used.len(), 3, "{b:?}");
    assert_eq!(b.not_used[0].1, "switch: \"48 in AFF\" does not say top or center: write \"top 48 in up\" or \"center 48 in up\"");
}

// 6. Smaller.

#[test]
fn a_row_of_the_builders_own_emptied_is_taken_out_and_the_programs_four_are_not() {
    let (mut job, level) = job();
    bring(&mut job, &[["tank", "center 4 ft up", "Assumed", "made-up"], ["sink", "top 3 ft up", "Assumed", "made-up"]]);
    let b = bring(&mut job, &[["tank", "", "Assumed", "made-up"], ["sink", "", "Unknown", "made-up"], ["switch", "", "Unknown", "made-up"]]);
    assert_eq!(b.done, ["tank: taken out; it was center 4 ft up", "sink: taken out; it was top 3 ft up"]);
    let stays: Vec<&String> = b.notes.iter().filter(|n| n.contains("stays") || n.contains("cannot be taken out")).collect();
    assert!(!stays.is_empty() && stays.iter().all(|n| n.starts_with("switch")), "{:?}", b.notes);
    let left = tables::mounting_heights_in(&mut job, &table(&[["switch", "", "Assumed", "made-up"]]), None).unwrap();
    assert!(left.not_used[0].1.contains("cannot be taken out"), "{left:?}");
    assert!(job.mounting_heights().0.is_empty());
    let (path, _) = set(&mut job, &level, "Water heater, 50 gal");
    assert_eq!(up(&mut job, &path).0, 0.0);
}

#[test]
fn a_table_of_one_row_says_nothing_of_the_programs() {
    let (mut job, _) = job();
    let b = bring(&mut job, &[["tank", "center 4 ft up", "Assumed", "made-up"]]);
    assert!(!b.notes.iter().any(|n| n.contains("not in the table")), "{:?}", b.notes);
    let b = bring(&mut job, &[["switch", "top 5 ft up", "Assumed", "made-up"]]);
    let left: Vec<&String> = b.notes.iter().filter(|n| n.contains("not in the table")).collect();
    assert_eq!(left, ["tank is in the job and not in the table: left as it is"]);
}

#[test]
fn a_height_above_the_level_is_taken_and_cautioned() {
    let (mut job, level) = job();
    let b = bring(&mut job, &[["switch", "top 30 ft up", "Assumed", "made-up"], ["tank", "top 9 ft up", "Assumed", "made-up"]]);
    let high: Vec<&String> = b.notes.iter().filter(|n| n.contains("Ground")).collect();
    assert_eq!(high, ["switch: top 30 ft up is higher than Ground (9 ft)"]);
    let (path, notes) = set(&mut job, &level, "Switch");
    assert_eq!(up(&mut job, &path).0, 355.5);
    assert_eq!(notes.iter().filter(|n| n.contains("higher than Ground (9 ft)")).count(), 1, "{notes:?}");
}

#[test]
fn a_thing_s_height_set_is_answered_with_the_way_that_works() {
    let (mut job, level) = job();
    let (path, _) = set(&mut job, &level, "Switch");
    let why = job.set(&path, "offset", Some("6 ft"), Status::Assumed, "made-up").unwrap_err();
    assert!(why.contains(&format!("measure <job> {path} \"height above its level\" \"6 ft\"")), "{why}");
    assert!(!why.contains("wbs") && !why.contains("eave_height") && !why.contains("offset"), "{why}");
    ed::measure(&mut job, &path, "height above its level", ed::Reading::Length("6 ft"), None, "made-up").unwrap();
    assert_eq!(up(&mut job, &path).0, 72.0);
}
