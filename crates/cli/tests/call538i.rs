//! Contract 538I at the command line: the owner's page says what is so. On `sixteen --assembled`, by the verbs a person types. The figures
//! are worked by hand in demos/ownertrue.md; every name and dollar is made up.

use std::path::{Path, PathBuf};
use std::process::Command;

const MADE_UP: [&str; 4] = ["--status", "Assumed", "--source", "made-up"];
const COVERS: &str = "The price covers everything drawn";
const OLD: &str = "1 thing is at the price of what it replaced: front window";
const NOT_SENT: &str = "The price was not sent with this copy";
const SIX: &str = "Window 6 ft x 5 ft";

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
fn set(dir: &Path, args: &[&str]) -> String {
    does(dir, &[args, &MADE_UP[..]].concat())
}

/// A folder with the sample house priced from the starter's assemblies in it as j.json.
fn house(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("call538i-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    static MADE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let made = MADE.get_or_init(|| {
        does(&dir, &["sixteen", "j.json", "--assembled"]);
        std::fs::read_to_string(dir.join("j.json")).unwrap()
    });
    std::fs::write(dir.join("j.json"), made).unwrap();
    dir
}

#[track_caller]
fn has(text: &str, all: &[&str]) {
    let one = text.split_whitespace().collect::<Vec<_>>().join(" ");
    for w in all {
        assert!(one.contains(w), "not said: {w}\n{text}");
    }
}

#[track_caller]
fn never(text: &str, all: &[&str]) {
    let one = text.split_whitespace().collect::<Vec<_>>().join(" ");
    for w in all {
        assert!(!one.contains(w), "said, and should not be: {w}\n{text}");
    }
}

fn web(dir: &Path, file: &str) -> String {
    does(dir, &["export", "page", file, "page.html", "--for", "owner"]);
    let page = std::fs::read_to_string(dir.join("page.html")).unwrap();
    // Its words, without the house's own data behind them.
    page.split("<script").next().unwrap().to_string()
}

/// The 6 ft window put where the 4 ft one was, in one file.
fn wider(dir: &Path, file: &str) -> String {
    set(dir, &["type", file, "window", SIX, "--width", "6 ft", "--height", "5 ft"]);
    set(dir, &["set", file, "window-0024", "type", SIX])
}

#[test]
fn one_a_window_at_the_price_of_what_it_replaced_is_said_wherever_the_price_is_read() {
    let d = house("old");
    has(&wider(&d, "j.json"), &[OLD, "and front window, first floor, east wall, is at its old price"]);
    let page = does(&d, &["proposal", "j.json"]);
    has(&page, &["$422,057.87", OLD]);
    never(&page, &[COVERS]);
    // Beside the price, before what is bought.
    has(page.split("What you are buying").next().unwrap(), &[OLD]);
    has(&web(&d, "j.json"), &["$422,057.87", OLD]);
    has(&does(&d, &["estimate", "j.json"]), &[OLD]);
    // Priced for itself, it is at no old price. 1 EA at $900.00.
    set(&d, &["set", "j.json", "window-0024", "unit_cost", "900", "--line", "Window unit"]);
    never(&does(&d, &["proposal", "j.json"]), &["what it replaced"]);
}

#[test]
fn one_put_back_or_given_a_type_with_a_price_it_is_at_no_old_price() {
    let d = house("back");
    wider(&d, "j.json");
    set(&d, &["set", "j.json", "window-0024", "type", "Window 4 ft × 5 ft"]);
    let page = does(&d, &["proposal", "j.json"]);
    has(&page, &["$422,152.46", COVERS]);
    never(&page, &["what it replaced"]);
}

#[test]
fn one_a_price_typed_on_the_window_itself_is_the_old_ones_too() {
    let d = house("own");
    // $900.00 for the 4 ft window, and then it is a 6 ft one.
    does(&d, &["set", "j.json", "window-0024", "unit_cost", "900", "--line", "Window unit", "--status", "Known", "--source", "quote"]);
    has(&wider(&d, "j.json"), &[OLD]);
    let file = std::fs::read_to_string(d.join("j.json")).unwrap();
    let unit = |file: &str| -> serde_json::Value {
        let doc: serde_json::Value = serde_json::from_str(file).unwrap();
        let w = doc["data"].as_array().unwrap().iter().find(|x| x["path"] == "window-0024").unwrap().clone();
        w["attributes"]["pl::cost"]["lines"].as_array().unwrap().iter().find(|l| l["description"] == "Window unit").unwrap()["unit_cost"].clone()
    };
    assert_eq!((unit(&file)["status"].as_str(), unit(&file)["value"].as_f64()), (Some("Assumed"), Some(900.0)));
    // Put back, the price is what it was, and as sure.
    set(&d, &["set", "j.json", "window-0024", "type", "Window 4 ft × 5 ft"]);
    let back = unit(&std::fs::read_to_string(d.join("j.json")).unwrap());
    assert_eq!((back["status"].as_str(), back["source"].as_str()), (Some("Known"), Some("quote")));
    never(&does(&d, &["proposal", "j.json"]), &["what it replaced"]);
}

#[test]
fn one_when_a_copy_comes_back_compare_and_take_say_it() {
    let d = house("copy");
    does(&d, &["copy", "j.json", "o.json", "--for", "Dana Hill"]);
    wider(&d, "o.json");
    has(&does(&d, &["compare", "j.json", "o.json"]), &["$422,057.87 with all taken", OLD]);
    has(&does(&d, &["take", "j.json", "o.json", "--all"]), &[OLD]);
    has(&does(&d, &["proposal", "j.json"]), &["$422,057.87", OLD]);
    // And the page of a copy sent with that price has it as the builder's does.
    does(&d, &["copy", "j.json", "p.json", "--for", "Dana Hill", "--with", "price"]);
    let page = does(&d, &["proposal", "p.json"]);
    has(&page, &["$422,057.87", OLD]);
    never(&page, &[COVERS, "changed since"]);
}

#[test]
fn two_the_price_covers_everything_only_where_it_does() {
    let d = house("covers");
    has(&does(&d, &["proposal", "j.json"]), &[COVERS]);
    does(&d, &["copy", "j.json", "p.json", "--for", "Dana Hill", "--with", "price"]);
    has(&does(&d, &["proposal", "p.json"]), &[COVERS]);
    set(&d, &["move", "p.json", "wall-0011", "--by", "2,0"]);
    let page = does(&d, &["proposal", "p.json"]);
    has(&page, &["$422,152.46", "changed since it was sent; see above"]);
    never(&page, &[COVERS]);
    wider(&d, "j.json");
    has(&does(&d, &["proposal", "j.json"]), &["Not covered The price does not cover: 1 thing at the price of what it replaced; see above"]);
}

#[test]
fn two_and_not_over_an_allowance_that_is_carried() {
    let d = house("allowance");
    set(&d, &["set", "j.json", "room-0039", "allowance", "8"]);
    let page = does(&d, &["proposal", "j.json"]);
    has(&page, &["1 thing over its allowance; see above"]);
    never(&page, &[COVERS]);
}

#[test]
fn three_a_window_is_set_to_a_type_the_job_has() {
    for (n, typed) in ["Window 5 ft × 5 ft", "Window 5 ft x 5 ft", "window 5 FT X 5 ft", "type-0020"].into_iter().enumerate() {
        let d = house(&format!("type{n}"));
        has(&set(&d, &["set", "j.json", "window-0024", "type", typed]), &["window-0024 is now a Window 5 ft × 5 ft"]);
        // The 5 ft type is priced as "Window", as the 4 ft one is, at one price for every size: the unit is at the price it had (contract
        // 542H point 1). 5 SF more of the wall is out.
        has(&does(&d, &["proposal", "j.json"]), &[OLD]);
        let (ok, said) = run(&d, &[&["set", "j.json", "window-0024", "type", typed], &MADE_UP[..]].concat());
        assert!(!ok && said.contains("is already \"Window") && said.contains("has every line of it"), "{said}");
    }
}

#[test]
fn four_a_copy_sent_without_the_price_says_so() {
    let d = house("plain");
    does(&d, &["copy", "j.json", "o.json", "--for", "Dana Hill"]);
    for page in [does(&d, &["proposal", "o.json"]), web(&d, "o.json")] {
        has(&page, &[NOT_SENT]);
        never(&page, &["no price yet", "items of work", "Contract price", "$", "no cost is tied"]);
    }
    let est = does(&d, &["estimate", "o.json"]);
    assert_eq!(est.matches(NOT_SENT).count(), 1);
    // ("left out" is read elsewhere there: a framing count says "1 piece under 6 in left out".)
    // The column of the builder's own prices is headed "ours" (contract 538C point 6; "generic" before the join of call 541).
    let heads_ours = |text: &str| text.lines().any(|l| l.trim() == "ours" || l.trim_start().starts_with("ours "));
    never(&est, &["generic", "kept by the builder", "leaves out"]);
    assert!(!heads_ours(&est), "a column of ours on a copy sent without the price\n{est}");
    // The builder's own estimate is as it was.
    let own = does(&d, &["estimate", "j.json"]);
    assert!(heads_ours(&own), "the builder's own estimate has no column of ours\n{own}");
    // What the party adds with no price is still named: the builder did not keep it back.
    does(&d, &["line", "o.json", "job-0001", "Porch swing", "1", "--status", "Known", "--source", "made-up count", "--cost-type", "material", "--division", "12"]);
    has(&does(&d, &["estimate", "o.json"]), &["? job-0001: \"Porch swing\": the line has no price"]);
}

#[test]
fn five_what_has_no_price_is_named_beside_the_price() {
    let d = house("brick");
    for wall in ["wall-0010", "wall-0011", "wall-0012", "wall-0013"] {
        does(&d, &["apply", "j.json", wall, "Exterior wall, 2x6, brick veneer", "--source", "made-up", "--change"]);
    }
    let named = ["Brick veneer on 4 walls has no price yet", "Brick ties and flashing on 4 walls have no price yet", "The price will go up when they have one"];
    let page = does(&d, &["proposal", "j.json"]);
    has(page.split("What you are buying").next().unwrap(), &named);
    has(&page, &["$400,311.90", "The price does not cover: 8 items of work; see above"]);
    never(&page, &[COVERS]);
    let web = web(&d, "j.json");
    has(&web, &named);
    assert!(web.contains("<p class=\"said short\">Brick veneer on 4 walls has no price yet</p>"));
    // And on the page of a copy sent with that price.
    does(&d, &["copy", "j.json", "p.json", "--for", "Dana Hill", "--with", "price"]);
    has(&does(&d, &["proposal", "p.json"]), &named);
}

#[test]
fn six_a_price_good_until_a_day_that_is_past_says_so() {
    let d = house("until");
    const PAST: &str = "the price was good until January 1, 2020: that day is past";
    has(&does(&d, &["proposal", "j.json", "--good-until", "2020-01-01"]), &["Price was good until January 1, 2020", PAST]);
    has(&does(&d, &["export", "owner", "j.json", "p.pdf", "--good-until", "2020-01-01"]), &[PAST]);
    has(&does(&d, &["export", "page", "j.json", "p.html", "--for", "owner", "--good-until", "2020-01-01"]), &[PAST]);
    has(&std::fs::read_to_string(d.join("p.html")).unwrap(), &["Price was good until January 1, 2020"]);
    let page = does(&d, &["proposal", "j.json", "--good-until", "2099-01-31"]);
    has(&page, &["Price good until January 31, 2099"]);
    never(&page, &["was good until", "is past"]);
}
