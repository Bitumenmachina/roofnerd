//! Contract 538F at the command line: the bid request asks for all of the work and says what it does not carry. A test a point, on
//! the sample house, by the verbs a person types. The figures are worked by hand in demos/requestwhole.md; every name and dollar is
//! made up.

use std::path::{Path, PathBuf};
use std::process::Command;

const K: [&str; 4] = ["--status", "Known", "--source", "made-up"];
const BARE: &str = "no price of ours";

fn run(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_buildos")).current_dir(dir).env("BUILDOS_ME", dir.join("me.txt")).args(args).output().unwrap();
    (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

#[track_caller]
fn does(dir: &Path, args: &[&str]) -> String {
    let (ok, said) = run(dir, args);
    assert!(ok, "{args:?}: {}", said.lines().take(4).collect::<Vec<_>>().join(" / "));
    said
}

#[track_caller]
fn known(dir: &Path, args: &[&str]) -> String {
    does(dir, &[args, &K[..]].concat())
}

/// A folder with one of the two sample houses in it as j.json; `assembled` is the one priced from the starter's assemblies.
fn house(name: &str, assembled: bool) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("call538f-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // Each house is made once by the program, and every test works on a copy of its file.
    static MADE: [std::sync::OnceLock<String>; 2] = [const { std::sync::OnceLock::new() }; 2];
    let made = MADE[assembled as usize].get_or_init(|| {
        does(&dir, if assembled { &["sixteen", "j.json", "--assembled"] } else { &["sixteen", "j.json"] });
        text(&dir, "j.json")
    });
    std::fs::write(dir.join("j.json"), made).unwrap();
    dir
}

fn text(d: &Path, name: &str) -> String {
    std::fs::read_to_string(d.join(name)).unwrap()
}

#[track_caller]
fn has(text: &str, all: &[&str]) {
    for w in all {
        assert!(text.contains(w), "not said: {w}\n{text}");
    }
}

#[track_caller]
fn never(text: &str, all: &[&str]) {
    for w in all {
        assert!(!text.contains(w), "said, and should not be: {w}\n{text}");
    }
}

/// A bid request as a person reads it: a cell's doubled quotes as they were typed.
#[track_caller]
fn request(d: &Path, job: &str, cut: &[&str]) -> String {
    does(d, &[&["export", "subcontractor", job, "r.csv"], cut].concat());
    text(d, "r.csv").replace("\"\"", "\"")
}

#[track_caller]
fn page(d: &Path, job: &str, cut: &[&str]) -> String {
    does(d, &[&["export", "page", job, "r.html", "--for", "subcontractor"], cut].concat());
    text(d, "r.html")
}

fn row<'a>(request: &'a str, name: &str) -> &'a str {
    request.lines().find(|l| l.trim_start_matches('"').starts_with("No. ") && [format!(",{name},"), format!(",\"{name}\",")].iter().any(|w| l.contains(w))).unwrap_or_else(|| panic!("no row on {name}\n{request}"))
}

#[test]
fn one_work_with_no_price_is_a_row_of_every_request_it_belongs_on() {
    let d = house("one", false);
    known(&d, &["place", "j.json", "first floor", "fixture", "hose bibb", "--at", "0,10", "--offset", "2 ft", "--system", "Cold water"]);
    known(&d, &["run", "j.json", "first floor", "pipe", "Pipe 3/4 in round", "--points", "20,22 25,22", "--height", "1 ft", "--system", "Cold water"]);
    known(&d, &["place", "j.json", "first floor", "fixture", "smoke alarm", "--at", "12,12", "--offset", "7 ft", "--system", "Power"]);
    // On no system, a pipe is still the plumber's.
    known(&d, &["run", "j.json", "first floor", "pipe", "Pipe 1/2 in round", "--points", "20,24 32,24", "--height", "1 ft"]);
    for (cut, rows) in [(&[][..], 4), (&["--system", "Plumbing"], 3), (&["--system", "Cold water"], 2), (&["--division", "15"], 3), (&["--division", "16"], 1), (&["--system", "Power"], 1), (&["--system", "HVAC"], 0), (&["--division", "9"], 0)] {
        assert_eq!(request(&d, "j.json", cut).matches(BARE).count(), rows, "the sheet, {cut:?}");
        let page = page(&d, "j.json", cut);
        assert_eq!(page.matches(BARE).count(), rows, "the page, {cut:?}");
        never(&page, &["Drawn, not in this list"]);
    }
    has(&does(&d, &["export", "subcontractor", "j.json", "r.csv"]), &["; 4 drawn with no price of ours"]);
    let all = request(&d, "j.json", &[]);
    has(row(&all, "hose bibb"), &[",1,EA,", "first floor", "bottom 24 in AFF"]);
    // A pipe on no system is not on a request cut to one, which says so.
    has(&request(&d, "j.json", &["--system", "Cold water"]), &["1 thing placed in no system is not in this list"]);
    never(&request(&d, "j.json", &["--system", "Plumbing"]), &["placed in no system"]);
}

#[test]
fn one_work_with_no_price_on_two_systems_is_priced_once_and_named_on_the_other() {
    let d = house("once", false);
    let mut doc: serde_json::Value = serde_json::from_str(&text(&d, "j.json")).unwrap();
    // Lavatory 1 with its line taken off: it stands on cold, hot and waste.
    for x in doc["data"].as_array_mut().unwrap() {
        if x["path"] == "fixture-0153" {
            x["attributes"].as_object_mut().unwrap().remove("pl::cost");
        }
    }
    std::fs::write(d.join("j.json"), doc.to_string()).unwrap();
    has(row(&request(&d, "j.json", &["--system", "Cold water"]), "lavatory 1"), &[BARE]);
    let hot = request(&d, "j.json", &["--system", "Hot water"]);
    assert!(!hot.contains(BARE));
    has(&hot, &["Priced on the request for Cold water, not here:", "lavatory 1, first floor: Fixture, 1 EA"]);
}

#[test]
fn two_a_thing_in_no_system_is_said_and_listed() {
    let d = house("two", false);
    let said = known(&d, &["place", "j.json", "first floor", "fixture", "floor drain", "--at", "30,10", "--offset", "0 ft"]);
    has(&said, &["no line item, so no price", "in no system, so on no trade's request", "--system"]);
    has(&known(&d, &["place", "j.json", "first floor", "equipment", "sump pump", "--at", "31,10", "--offset", "0 ft"]), &["in no system, so on no trade's request"]);
    // A sink is the plumber's by what it is; a chair is on no trade's list, and is not said to be missing from one.
    let sink = known(&d, &["place", "j.json", "first floor", "fixture", "laundry sink", "--at", "33,10", "--offset", "0 ft"]);
    has(&sink, &["in no system: on the request for division 15 alone"]);
    never(&known(&d, &["place", "j.json", "first floor", "furnishing", "chair", "--at", "35,10", "--offset", "0 ft"]), &["system"]);
    never(&known(&d, &["place", "j.json", "first floor", "fixture", "hose bibb", "--at", "0,10", "--offset", "2 ft", "--system", "Cold water"]), &["in no system"]);
    let all = request(&d, "j.json", &[]);
    has(&all, &["In no trade: 2 things drawn in no system, with no price of ours:", "floor drain, first floor", "sump pump, first floor"]);
    never(&all, &["chair"]);
    has(&request(&d, "j.json", &["--system", "Plumbing"]), &["2 things placed in no system are not in this list", "laundry sink"]);
    has(&request(&d, "j.json", &["--division", "16"]), &["2 things placed in no system are not in this list"]);
    has(&request(&d, "j.json", &["--system", "Cold water"]), &["3 things placed in no system are not in this list"]);
    has(&page(&d, "j.json", &["--division", "16"]), &["2 things placed in no system are not in this list"]);
    never(&request(&house("two-none", false), "j.json", &[]), &["In no trade", "in no system"]);
}

#[test]
fn two_an_item_is_placed_on_a_system_too() {
    let d = house("item", false);
    std::fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/../../library/items.csv"), d.join("items.csv")).unwrap();
    does(&d, &["import", "items", "j.json", "items.csv"]);
    has(&known(&d, &["place", "j.json", "first floor", "Duplex receptacle", "--at", "8,1", "--offset", "1 ft"]), &["in no system"]);
    never(&known(&d, &["place", "j.json", "first floor", "Duplex receptacle", "--at", "9,1", "--offset", "1 ft", "--system", "Power"]), &["in no system"]);
    assert_eq!(request(&d, "j.json", &["--system", "Power"]).matches(BARE).count(), 1);
}

#[test]
fn three_what_the_rooms_rule_counts_is_said_beside_what_is_drawn() {
    let d = house("three", false);
    let said = "Receptacles: 2 drawn and priced; the rooms' rule counts 50";
    for text in [does(&d, &["estimate", "j.json"]), request(&d, "j.json", &["--division", "16"]), request(&d, "j.json", &["--system", "Power"]), request(&d, "j.json", &[]), page(&d, "j.json", &["--division", "16"]).replace("&#39;", "'")] {
        has(&text, &[said]);
    }
    for cut in [&["--system", "Plumbing"][..], &["--division", "9"]] {
        never(&request(&d, "j.json", cut), &["rooms' rule"]);
    }
    known(&d, &["place", "j.json", "first floor", "fixture", "receptacle", "--at", "8,1", "--offset", "1 ft", "--system", "Power"]);
    has(&does(&d, &["estimate", "j.json"]), &["Receptacles: 3 drawn, 2 of them priced; the rooms' rule counts 50"]);
}

#[test]
fn four_a_place_with_no_fitting_is_on_the_request_by_its_sizes() {
    let d = house("four", false);
    let all = request(&d, "j.json", &["--system", "Plumbing"]);
    has(&all, &[
        "Cold water: 6 places where a run meets another with no fitting drawn, Assumed: 1 of 1\" x 1/2\", 2 of 3/4\" x 3/4\", 3 of 3/4\" x 1/2\"",
        "Hot water: 3 places where a run meets another with no fitting drawn, Assumed: 2 of 3/4\" x 3/4\", 1 of 3/4\" x 1/2\"",
        "Sanitary: 4 places where a run meets another with no fitting drawn, Assumed: 1 of 4\" x 2\", 2 of 3\" x 3\" x 2\", 1 of 3\" x 1 1/2\"",
        "By size: Fitting, installed: 1\" elbow: first floor 3 EA; 3 EA in all",
        "By size: Fitting, installed: size unknown: first floor 2 EA; 2 EA in all",
    ]);
    never(&all, &["Supply air:", "Power:"]);
    let one = request(&d, "j.json", &["--system", "Hot water"]);
    has(&one, &["Hot water: 3 places"]);
    never(&one, &["Cold water: 6 places"]);
    has(&request(&d, "j.json", &["--system", "HVAC"]), &["Supply air: 10 places where a run meets another with no fitting drawn, Assumed: 2 of 16\" x 8\" with 6\" round, 3 of 14\" x 8\" with 6\" round, 1 of 12\" x 8\" with 12\" x 8\", 4 of 12\" x 8\" with 6\" round"]);
}

#[test]
fn five_a_resized_runs_elbow_is_resized_or_said() {
    let d = house("five", false);
    let (one, two) = ("cold main to the baths, piece 1 of 2", "cold main to the baths, piece 2 of 2");
    let check = "cold main to the baths, elbow 1 is on it, and keeps the size it was made: check it";
    does(&d, &["copy", "j.json", "c.json", "--for", "Drip Plumbing"]);
    let out = known(&d, &["size", "c.json", one, "1 in"]);
    assert_eq!(out.matches(check).count(), 1, "{out}");
    has(&does(&d, &["compare", "j.json", "c.json"]), &[check]);
    std::fs::copy(d.join("j.json"), d.join("t.json")).unwrap();
    has(&does(&d, &["take", "t.json", "c.json", "--all"]), &[check]);
    has(row(&request(&d, "t.json", &["--system", "Plumbing"]), "cold main to the baths, elbow 1"), &["keeps the size it was made: check it", "3/4\" elbow"]);
    assert!(page(&d, "t.json", &["--system", "Plumbing"]).contains("keeps the size it was made: check it"));
    let out = known(&d, &["size", "c.json", two, "1 in"]);
    has(&out, &["cold main to the baths, elbow 1 is on it, and is 1 in now"]);
    never(&out, &["check it"]);
    let all = request(&d, "c.json", &["--system", "Plumbing"]);
    has(row(&all, "cold main to the baths, elbow 1"), &["1\" elbow", "Assumed"]);
    never(&all, &["keeps the size"]);
    // Taken whole, the elbow comes with its pipe and nothing is left to check.
    let whole = does(&d, &["take", "j.json", "c.json", "--all"]);
    never(&whole, &["check it"]);
    has(row(&request(&d, "j.json", &["--system", "Plumbing"]), "cold main to the baths, elbow 1"), &["1\" elbow"]);
}

#[test]
fn six_a_fixture_moved_off_its_pipes_says_so() {
    let d = house("six", false);
    std::fs::copy(d.join("j.json"), d.join("m.json")).unwrap();
    let left = "its cold, hot and waste connections stayed behind: 3 open ends";
    let out = known(&d, &["move", "m.json", "lavatory 1", "--by", "2 ft east"]);
    has(&out, &[left]);
    never(&out, &["nothing followed"]);
    has(&does(&d, &["compare", "j.json", "m.json"]), &[left]);
    let all = request(&d, "m.json", &["--system", "Plumbing"]);
    has(row(&all, "lavatory 1"), &["its cold, hot and waste connections are open: 3 open ends"]);
    has(&all, &["Cold water: 3 open ends: lavatory 1: its Cold water connection; water service, piece 1 of 4: its first end; cold to lavatory 1, piece 2 of 2: its second end", "Hot water: 2 open ends", "Sanitary: 3 open ends", "Vent: 1 open end: "]);
    has(&does(&d, &["take", "j.json", "m.json", "--all"]), &[left]);
    // Moved again, what was open already is not said to have been left behind now.
    never(&known(&d, &["move", "m.json", "lavatory 1", "--by", "1 ft east"]), &["stayed behind"]);
    // A thing on no pipe moves as it did.
    known(&d, &["place", "j.json", "first floor", "fixture", "hose bibb", "--at", "0,10", "--offset", "2 ft"]);
    never(&known(&d, &["move", "j.json", "hose bibb", "--by", "1 ft east"]), &["stayed behind"]);
}

#[test]
fn seven_the_files_say_what_the_price_leaves_out() {
    let d = house("seven", false);
    does(&d, &["export", "pm", "j.json", "pm.csv"]);
    never(&text(&d, "pm.csv"), &["Leaves out:"]);
    for y in ["22", "24"] {
        known(&d, &["run", "j.json", "first floor", "pipe", "Pipe 3/4 in round", "--points", &format!("20,{y} 25,{y}"), "--height", "1 ft", "--system", "Cold water"]);
    }
    does(&d, &["export", "pm", "j.json", "pm.csv"]);
    let pm = text(&d, "pm.csv");
    let lines: Vec<&str> = pm.lines().collect();
    let at = lines.iter().position(|l| l.starts_with("Job cost,")).unwrap();
    assert_eq!(lines[at + 1].trim_matches(['"', ',']), "Leaves out: 2 pipes, not priced");
}

#[test]
fn eight_they_and_their_and_a_bid_by_its_company() {
    let d = house("eight", false);
    let filled = |system: &str, total: &str| {
        let sent = request(&d, "j.json", &["--system", system]);
        assert!(sent.contains("\nTotal,"));
        std::fs::write(d.join("b.csv"), text(&d, "r.csv").replace("\nTotal,", &format!("\nTotal,{total}"))).unwrap();
        does(&d, &["import", "bid", "j.json", "b.csv", "--from", "Test Pipe Co"])
    };
    let came = filled("Plumbing", "18500");
    // Every word under the rows is ours: none of it is read as theirs.
    has(&came, &["their bid: $18,500.00", "one Total for the whole"]);
    never(&came, &["not read", "Fitting, installed", "places where", "open end"]);
    has(&known(&d, &["award", "j.json", "test pipe co"]), &["Test Pipe Co, on system Plumbing: Awarded", "their bid: $18,500.00"]);
    let more = filled("Power", "4200");
    let (ok, two) = run(&d, &[&["award", "j.json", "Test Pipe Co"], &K[..]].concat());
    assert!(!ok);
    has(&two, &["Test Pipe Co has 2 bids", "system Plumbing (bid-0293)", "system Power (bid-0294)"]);
    has(&known(&d, &["decline", "j.json", "bid-0294"]), &["Declined"]);
    let all = [came, more, two, does(&d, &["bids", "j.json"]), does(&d, &["show", "j.json"])].concat();
    let words: Vec<&str> = all.split(|c: char| !c.is_alphanumeric()).collect();
    assert!(!words.iter().any(|w| ["he", "his", "him", "He", "His"].contains(w)), "{all}");
}

#[test]
fn eight_a_change_with_no_price_has_no_job_cost_with_and_without() {
    let d = house("free", false);
    std::fs::copy(d.join("j.json"), d.join("m.json")).unwrap();
    known(&d, &["move", "m.json", "lavatory 1", "--by", "2 ft east"]);
    let out = does(&d, &["compare", "j.json", "m.json"]);
    never(&out, &["job cost with it"]);
    has(&out, &["job cost $394,705.37 now, $394,705.37 with all taken"]);
    // A change that moves the price still has both.
    known(&d, &["set", "m.json", "window-0028", "type", "Window 5 ft × 5 ft"]);
    assert_eq!(does(&d, &["compare", "j.json", "m.json"]).matches("job cost with it").count(), 1);
}
