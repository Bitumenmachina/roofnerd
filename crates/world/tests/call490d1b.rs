//! Contract 490D1b (the lead's two rulings on 490D1): a panelboard set down with no height said hangs with its top at 6 ft, and
//! a built-in appliance set into the cabinet that houses it is no clash. Every size and place is made up.

use buildos_world::building::clash::{clashes, ClashKind};
use buildos_world::building::forms::{housed_in, Form};
use buildos_world::editing as ed;
use buildos_world::value::{Status, Val};
use buildos_world::{units, Item, Job, Kind, Placed};

const IN: f64 = 1.0 / 12.0;
const SAID: &str = "item's mounting height; the highest breaker handle stays under 6 ft 7 in, NEC 240.24(A)";

fn how() -> ed::Entered<'static> {
    ed::Entered { status: Status::Known, source: "made-up plan" }
}

fn job() -> (Job, String) {
    let mut job = Job::new("set down (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "Ground", "0 ft", "9 ft", how()).expect("a level");
    (job, level)
}

fn size(typed: &str) -> Val<units::Len> {
    let (len, unit) = units::parse_length(typed).expect("a length");
    Val { value: Some(len), unit: unit.to_string(), status: Status::Assumed, source: "a typical size".into() }
}

fn item(job: &mut Job, name: &str, form: Option<&str>, high: &str) -> String {
    let none = || Val::<String>::unknown("", "not chosen");
    let it = Item { category: Kind::Equipment, maker: none(), model: none(), width: size("15 in"), depth: size("4 in"), height: size(high), weight: None, sheet: String::new(), division: None, form: form.map(str::to_string), priced_as: None };
    ed::item(job, name, it).expect("an item")
}

fn up(job: &mut Job, path: &str) -> (f64, Status, String) {
    let e = job.find(path).expect("placed");
    let p = job.world.get::<Placed>(e).expect("placed").clone();
    (p.offset.feet().expect("a height"), p.offset.status, p.offset.source)
}

/// 30 in high with its top at 6 ft: its foot is 72 - 30 = 42 in up, 3 ft 6 in. 20 in high: 52 in up.
#[test]
fn a_panelboard_with_no_height_said_hangs_with_its_top_at_six_feet() {
    let (mut job, level) = job();
    for (name, form, high, foot) in [("Panelboard, 200 A", Some("panelboard"), "30 in", 42.0), ("Subpanel, 60 A", Some("panelboard"), "20 in", 52.0), ("Panelboard, garage", None, "30 in", 42.0)] {
        let it = item(&mut job, name, form, high);
        let set = ed::place_item(&mut job, &level, &it, [5.0, 5.0], "", how()).expect(name);
        let (at, status, source) = up(&mut job, &set);
        assert!((at - foot * IN).abs() < 1e-9, "{name}: {at}");
        assert_eq!((status, source.as_str()), (Status::Assumed, SAID), "{name}");
    }
}

#[test]
fn a_height_that_is_said_wins() {
    let (mut job, level) = job();
    let it = item(&mut job, "Panelboard, 200 A", Some("panelboard"), "30 in");
    for (typed, feet) in [("4 ft", 4.0), ("0 ft", 0.0)] {
        let set = ed::place_item(&mut job, &level, &it, [5.0, 5.0], typed, how()).expect("placed");
        assert_eq!(up(&mut job, &set), (feet, Status::Known, "made-up plan".to_string()));
    }
}

/// What has no mounting height of its own stands on the floor as it did, and so does a panelboard taller than 6 ft.
#[test]
fn what_has_no_mounting_height_stands_on_the_floor() {
    let (mut job, level) = job();
    // Contract 499M point 2: a height nobody gave is not Known, and one too tall for its row says so.
    let (none, tall) = ("no height given, set on the floor; made-up plan", "set on the floor: 7' 6\" high is too tall for its mounting height (panelboard, top 6 ft up)");
    for (name, form, high, said) in [("Water heater, 50 gal", None, "60 in", none), ("Switchboard", Some("panelboard"), "90 in", tall)] {
        let it = item(&mut job, name, form, high);
        let set = ed::place_item(&mut job, &level, &it, [5.0, 5.0], "", how()).expect(name);
        assert_eq!(up(&mut job, &set), (0.0, Status::Assumed, said.to_string()), "{name}");
    }
}

/// How many two things are in each other, of a job with these set down: kind, name, place, height up, size in inches.
fn hard(things: &[(Kind, &str, [f64; 2], f64, [f64; 3])]) -> usize {
    let (mut job, level) = job();
    for (kind, name, at, up, s) in things {
        ed::place(&mut job, &level, *kind, name, *at, &format!("{up} in"), Some(s.map(|v| v * IN)), None, how()).expect(name);
    }
    clashes(&mut job, None).expect("tested").found.iter().filter(|c| c.how == ClashKind::Hard).count()
}

const OVEN_CABINET: (Kind, &str, [f64; 2], f64, [f64; 3]) = (Kind::Furnishing, "Oven cabinet, 30 in", [15.0, 8.0], 0.0, [30.0, 24.0, 84.0]);
const OVEN: (Kind, &str, [f64; 2], f64, [f64; 3]) = (Kind::Equipment, "Wall oven, 27 in", [15.0, 8.0], 30.0, [27.0, 24.0, 29.0]);
const SINK_BASE: (Kind, &str, [f64; 2], f64, [f64; 3]) = (Kind::Furnishing, "Cabinet, sink base, 36 in", [6.0, 8.0], 0.0, [36.0, 24.0, 34.5]);
const SINK: (Kind, &str, [f64; 2], f64, [f64; 3]) = (Kind::Fixture, "Kitchen sink", [6.0, 8.0], 28.0, [33.0, 22.0, 8.0]);
const COOKTOP: (Kind, &str, [f64; 2], f64, [f64; 3]) = (Kind::Equipment, "Cooktop, 30 in", [6.0, 8.0], 32.0, [30.0, 21.0, 4.0]);

#[test]
fn an_appliance_in_the_cabinet_that_houses_it_is_no_clash() {
    assert_eq!(hard(&[OVEN_CABINET, OVEN]), 0, "an oven in its cabinet");
    assert_eq!(hard(&[OVEN, OVEN_CABINET]), 0, "the oven placed first");
    assert_eq!(hard(&[SINK_BASE, SINK]), 0, "a sink in a sink base");
    assert_eq!(hard(&[(Kind::Furnishing, "Cabinet, base, 36 in", SINK_BASE.2, 0.0, SINK_BASE.4), COOKTOP]), 0, "a cooktop in a base cabinet");
}

#[test]
fn an_appliance_in_anything_else_is_a_clash_as_it_was() {
    // Half out of its cabinet's side; on the floor of it, under no opening; in a base cabinet; in a cabinet that is not tall.
    assert_eq!(hard(&[OVEN_CABINET, (OVEN.0, OVEN.1, [16.0, 8.0], 30.0, OVEN.4)]), 1, "half out of the side");
    assert_eq!(hard(&[OVEN_CABINET, (OVEN.0, OVEN.1, OVEN.2, 0.0, OVEN.4)]), 1, "on the floor");
    assert_eq!(hard(&[SINK_BASE, (OVEN.0, OVEN.1, SINK_BASE.2, 3.0, OVEN.4)]), 1, "an oven in a sink base");
    assert_eq!(hard(&[OVEN_CABINET, (Kind::Equipment, "Water heater, 30 gal", OVEN.2, 30.0, [18.0, 18.0, 30.0])]), 1, "a heater in an oven cabinet");
    assert_eq!(hard(&[SINK_BASE, (SINK.0, SINK.1, [7.0, 8.0], 28.0, SINK.4)]), 1, "a sink half over the next cabinet");
    assert_eq!(hard(&[SINK_BASE, (SINK.0, SINK.1, SINK.2, 10.0, SINK.4)]), 1, "a sink down inside the cabinet, not in its top");
    assert_eq!(hard(&[OVEN, (Kind::Equipment, "Wall oven, 24 in", OVEN.2, 40.0, OVEN.4)]), 1, "two ovens");
    // The cabinet's own neighbour is tested still: two things are looked at, not all that stands there.
    assert_eq!(hard(&[OVEN_CABINET, OVEN, (Kind::Furnishing, "Chair", OVEN.2, 0.0, [18.0, 18.0, 34.0])]), 2, "a chair in both");
}

/// The codes of the chest's boxes, which say their form: a sink goes in a sink base and in a base with doors, not in one of drawers.
#[test]
fn a_box_by_its_code_houses_what_it_can() {
    let set = |s: [f64; 3], up: f64| ([6.0, 8.0, up * IN], 0.0, s.map(|v| v * IN));
    let in_box = |code: &str, form: Form, name: &str, thing: ([f64; 3], f64, [f64; 3])| housed_in((Some(Form::BaseCabinet), code, set(SINK_BASE.4, 0.0)), (Some(form).filter(|f| *f == Form::Sink), name, thing));
    let (sink, cooktop) = (set(SINK.4, 28.0), set(COOKTOP.4, 32.0));
    assert!(in_box("SB36", Form::Sink, "Kitchen sink", sink) && in_box("B36", Form::Sink, "Kitchen sink", sink));
    assert!(!in_box("DB36", Form::Sink, "Kitchen sink", sink));
    assert!(in_box("DB36", Form::Tank, "Cooktop, 30 in", cooktop));
}

#[test]
fn the_samples_clashes_are_what_they_were() {
    let mut job = buildos_world::sample::house();
    // 11 before contract 488F2 mended the sample's own six; the five left are held by name in call488f2.rs.
    assert_eq!(clashes(&mut job, None).expect("tested").in_the_same_space().len(), 5);
}
