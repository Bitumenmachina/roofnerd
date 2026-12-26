//! Contract 493H: the mounting heights are the builder's table. Out and back whole, saved only where they differ from the
//! starter's, and read by a thing set down after them. The figures are by hand in demos/mounting.md. Every size is made up.

use buildos_world::database::{self, Given};
use buildos_world::value::{Status, Val};
use buildos_world::{editing as ed, file, tables, units, Item, Job, Kind, Placed};

const KEY: &str = "pl::mounting";

fn how() -> ed::Entered<'static> {
    ed::Entered { status: Status::Known, source: "made-up plan" }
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

/// Set one down with no height said: its path.
fn set(job: &mut Job, level: &str, item: &str) -> String {
    ed::place_item(job, level, item, [5.0, 5.0], "", how()).unwrap()
}

/// How many inches up a thing's foot is, how sure, and where from.
fn up(job: &mut Job, path: &str) -> (f64, Status, String) {
    let e = job.find(path).unwrap();
    let o = job.world.get::<Placed>(e).unwrap().offset.clone();
    (o.feet().unwrap() * 12.0, o.status, o.source)
}

const HIS: [&str; 4] = ["panelboard", "top 5 ft 6 in up", "Known", "our own, made-up"];

#[test]
fn the_starters_table_goes_out_as_it_is_and_changes_nothing_coming_back() {
    let (mut job, _) = job();
    let out = tables::mounting_heights_out(&mut job);
    assert_eq!(out, rows(tables::STARTER_MOUNTING));
    let before = file::save(&mut job);
    let b = tables::mounting_heights_in(&mut job, &out, None).unwrap();
    assert_eq!((b.done.len(), b.same, b.not_used.len()), (0, out.len() - 1, 0));
    assert_eq!(file::save(&mut job), before);
    assert!(!before.contains(KEY), "a job that never changed a height says nothing of one");
}

/// By hand: 72 - 30 = 42; 18 - 4 1/2 / 2 = 15 3/4; 48 - 4 1/2 = 43 1/2; 60 - 4 13/16 / 2 = 57 19/32.
#[test]
fn each_starter_row_hangs_its_item_by_its_top_or_its_center() {
    let (mut job, level) = job();
    for (item, inches) in [("Panelboard, 200 A", 42.0), ("Duplex receptacle", 15.75), ("Switch", 43.5), ("Thermostat", 57.59375)] {
        let path = set(&mut job, &level, item);
        let (at, status, source) = up(&mut job, &path);
        assert!((at - inches).abs() < 1e-9, "{item}: {at}");
        assert!(status == Status::Assumed && source.starts_with("item's mounting height"), "{item}: {source}");
    }
}

#[test]
fn a_thing_set_after_a_change_takes_it_and_one_set_before_keeps_its_own() {
    let (mut job, level) = job();
    let first = set(&mut job, &level, "Panelboard, 200 A");
    let was = up(&mut job, &first);
    let b = tables::mounting_heights_in(&mut job, &table(&[HIS]), None).unwrap();
    assert_eq!(b.done, ["panelboard: top 6 ft up becomes top 5 ft 6 in up"]);
    assert!(b.notes.iter().any(|n| n == "1 height read; things already set keep theirs"), "{:?}", b.notes);
    assert_eq!(up(&mut job, &first), was);
    // 66 - 30 = 36 in.
    let second = set(&mut job, &level, "Panelboard, 200 A");
    let (at, status, source) = up(&mut job, &second);
    assert!((at - 36.0).abs() < 1e-9, "{at}");
    assert_eq!((status, source.as_str()), (Status::Known, "our own, made-up"));
}

#[test]
fn a_changed_height_is_saved_alone_opened_again_and_gone_when_put_back() {
    let (mut job, _) = job();
    let plain = file::save(&mut job);
    tables::mounting_heights_in(&mut job, &table(&[HIS]), None).unwrap();
    let saved = file::save(&mut job);
    assert!(saved.contains(KEY));
    assert_eq!(job.mounting_heights().0.keys().collect::<Vec<_>>(), ["panelboard"], "the job's own rows and no other");
    let (mut back, _) = file::load(&saved).unwrap();
    assert_eq!(file::save(&mut back), saved);
    assert_eq!(tables::mounting_heights_out(&mut back)[1], HIS);
    tables::mounting_heights_in(&mut back, &rows(tables::STARTER_MOUNTING), None).unwrap();
    assert!(back.mounting_heights().0.is_empty());
    let put_back = file::save(&mut back);
    assert!(put_back.lines().filter(|l| l.contains(KEY)).count() <= 1, "only the file's own list of keys may still name it");
    // One never changed and saved is what it was; an old job opens with the starter's rows.
    let (mut old, _) = file::load(&plain).unwrap();
    assert_eq!(tables::mounting_heights_out(&mut old), rows(tables::STARTER_MOUNTING));
    assert_eq!(file::save(&mut old), plain);
}

#[test]
fn a_height_comes_back_as_it_was_typed() {
    let (mut job, _) = job();
    let typed = table(&[["tank", "center 4 ft up", "Assumed", "made-up"], ["register", "top 7.1234567 ft up", "Assumed", "made-up"], ["sink", "top 34 1/2 in up", "Known", "made-up"], ["desk", "", "Unknown", "to be asked"]]);
    let b = tables::mounting_heights_in(&mut job, &typed, None).unwrap();
    assert!(b.not_used.is_empty() && b.done.len() == 4, "{b:?}");
    let out = tables::mounting_heights_out(&mut job);
    let whole = database::out(&mut job);
    assert_eq!(whole.last().map(|(n, r)| (*n, r)), Some((database::MOUNTING_TAB, &out)));
    let given: Vec<Given> = whole.iter().map(|(n, r)| Given { name: n.to_string(), rows: r.clone(), ..Given::default() }).collect();
    let mut other = Job::new("Another (not a real job)", "test", "test");
    database::bring_in(&mut other, &given, false).unwrap();
    assert_eq!(tables::mounting_heights_out(&mut other), out);
    assert_eq!(other.mounting_heights(), job.mounting_heights());
}

#[test]
fn a_row_that_cannot_be_used_says_why_and_the_others_are_taken() {
    let (mut job, _) = job();
    let b = tables::mounting_heights_in(
        &mut job,
        &table(&[
            ["switch", "top 5 ft up", "Assumed", ""],
            ["receptacle", "6 ft up", "Assumed", "made-up"],
            ["hat rack", "top 6 ft up", "Assumed", "made-up"],
            ["", "top 6 ft up", "Assumed", "made-up"],
            ["thermostat", "top 0 ft up", "Assumed", "made-up"],
            ["thermostat", "top 5 ft up", "Unknown", "made-up"],
            ["thermostat", "", "Assumed", "made-up"],
            ["thermostat", "top 5 ft up", "maybe", "made-up"],
            HIS,
            ["Panelboard", "top 5 ft up", "Assumed", "made-up"],
        ]),
        None,
    )
    .unwrap();
    assert_eq!(b.done.len(), 1);
    assert_eq!(b.not_used.iter().map(|(n, _)| *n).collect::<Vec<_>>(), [2, 3, 4, 5, 6, 7, 8, 9, 11]);
    assert!(b.not_used[0].1.contains("does not say where its height came from"), "{}", b.not_used[0].1);
    // A row left with no height leaves the one the job has, and says so.
    let b = tables::mounting_heights_in(&mut job, &table(&[["panelboard", "", "Unknown", "to be asked"]]), None).unwrap();
    assert!(b.done.is_empty() && b.notes.iter().any(|n| n == "panelboard: no height on its row; top 5 ft 6 in up stays"), "{b:?}");
    assert!(tables::mounting_heights_in(&mut job, &[vec!["Drawn as".into(), "Color".into()]], None).is_err());
}

#[test]
fn a_spoiled_table_is_refused_on_opening() {
    let (mut job, _) = job();
    tables::mounting_heights_in(&mut job, &table(&[["tank", "center 4 ft up", "Assumed", "made-up"]]), None).unwrap();
    let saved = file::save(&mut job);
    let at = saved.find("\"pl::mounting\": {").unwrap();
    for (from, to) in [("4.0", "-4.0"), ("\"center\"", "\"sideways\""), ("\"made-up\"", "\"\""), ("\"tank\"", "\" \"")] {
        let spoiled = format!("{}{}", &saved[..at], saved[at..].replacen(from, to, 1));
        assert_ne!(spoiled, saved, "{from} is in it");
        assert!(file::load(&spoiled).is_err(), "{from} to {to}");
    }
}

/// A thing whose item says nothing of what it is drawn as goes by a whole word of its name.
#[test]
fn a_name_is_read_by_its_words() {
    let (mut job, level) = job();
    let none = || Val::<String>::unknown("", "not chosen");
    let size = |typed: &str| {
        let (len, unit) = units::parse_length(typed).unwrap();
        Val { value: Some(len), unit: unit.to_string(), status: Status::Assumed, source: "a typical size".into() }
    };
    let like = Item { category: Kind::Fixture, maker: none(), model: none(), width: size("2 3/4 in"), depth: size("1/2 in"), height: size("4 1/2 in"), weight: None, sheet: String::new(), division: None, form: None, priced_as: None };
    for (name, inches) in [("Dimmer switch", 43.5), ("Switchgear", 0.0)] {
        let it = ed::item(&mut job, name, like.clone()).unwrap();
        let path = set(&mut job, &level, &it);
        assert!((up(&mut job, &path).0 - inches).abs() < 1e-9, "{name}");
    }
}
