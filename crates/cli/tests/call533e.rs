//! Contract 533E at the command line: what each party is sent is true and is theirs. A test a point, on the two sample houses, by the
//! verbs a person types. The figures are worked by hand in demos/partiestrue.md; every name and dollar is made up.

use std::path::{Path, PathBuf};
use std::process::Command;

const K: [&str; 4] = ["--status", "Known", "--source", "made-up"];
const DAY: &str = "s sent by Example Homes";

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
    let dir = std::env::temp_dir().join(format!("call533e-{name}-{}", std::process::id()));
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

/// With one space where there are more, so that a row's columns and a line gone on under itself read alike.
fn one_space(t: &str) -> String {
    t.split_whitespace().collect::<Vec<_>>().join(" ")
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
        assert!(!text.contains(w), "said, and should not be: {w}");
    }
}

/// Every cost line of a job file, the assemblies' too.
fn lines(file: &str) -> Vec<serde_json::Value> {
    let doc: serde_json::Value = serde_json::from_str(file).unwrap();
    doc["data"].as_array().unwrap().iter().flat_map(|d| [d["attributes"]["pl::cost"]["lines"].as_array().cloned(), d["attributes"]["pl::recipe"]["cost"]["lines"].as_array().cloned()]).flatten().flatten().collect()
}

/// The rows of a CSV with no line broken inside a cell, by its cells.
fn rows(csv: &str) -> Vec<Vec<String>> {
    csv.lines().map(|l| {
        let (mut cells, mut cell, mut quoted) = (Vec::new(), String::new(), false);
        for c in l.trim_start_matches('\u{feff}').chars() {
            match c {
                '"' => quoted = !quoted,
                ',' if !quoted => cells.push(std::mem::take(&mut cell)),
                c => cell.push(c),
            }
        }
        cells.push(cell);
        cells
    }).collect()
}

#[test]
fn one_a_copy_sent_with_the_price_shows_the_builders_price() {
    let d = house("price", true);
    does(&d, &["builder", "j.json", "Example Homes"]);
    let builders = does(&d, &["proposal", "j.json"]);
    has(&builders, &["$422,152.46"]);
    let said = does(&d, &["copy", "j.json", "p.json", "--for", "Pat Owner", "--with", "price"]);
    has(&said, &["the price, $422,152.46, and each part's price", "no hours, no costs, no markup, no other party's prices"]);
    // The price and not one figure it is made of.
    let file = text(&d, "p.json");
    assert!(lines(&file).iter().all(|l| l["unit_cost"]["value"].is_null()), "a unit cost went");
    assert!(lines(&file).iter().all(|l| l["order"]["unit"] != "hr" || l["order"]["factor"]["value"].is_null()), "a production rate went");
    assert!(!file.contains("made-up book rate"));
    let copys = does(&d, &["proposal", "p.json"]);
    has(&copys, &["$422,152.46", DAY]);
    never(&copys, &["$389,334.51", "no price yet", "leaves out"]);
    // Every part as the builder's own page has it.
    let part = |t: &str| t.lines().skip_while(|l| *l != "The work, by part").take_while(|l| !l.is_empty()).map(str::to_string).collect::<Vec<_>>();
    assert_eq!(part(&copys), part(&builders));
    let est = does(&d, &["estimate", "p.json"]);
    has(&est, &["$422,152.46", DAY]);
    does(&d, &["export", "page", "p.json", "p.html", "--for", "owner"]);
    has(&text(&d, "p.html"), &["$422,152.46", DAY]);
    // The workbook's Price row (the estimate's CSV is its lines alone, the builder's own too, and holds no price).
    let price = |name: &str| {
        let tabs = buildos_sheets::read_tabs(&std::fs::read(d.join(name)).unwrap()).unwrap();
        tabs.into_iter().flat_map(|t| t.rows).find(|r| r.first().is_some_and(|c| c == "Price") && r.get(1).is_some_and(|c| c.contains("422"))).map(|r| r[1].clone())
    };
    does(&d, &["export", "estimate", "p.json", "p.xlsx"]);
    assert_eq!(price("p.xlsx").as_deref(), Some("422152.46"));
    // With the costs too, and twenty of them held back as another yard's: the same one price.
    let said = does(&d, &["copy", "j.json", "c.json", "--for", "Pat Owner", "--with", "costs"]);
    has(&said, &["unit costs and labor rates, hours, overhead, profit and the price, $422,152.46", "20 costs of yours are another yard's price: not sent"]);
    let est = does(&d, &["estimate", "c.json"]);
    has(&est, &["$422,152.46", DAY]);
    never(&est, &["$389,334.51"]);
    does(&d, &["export", "estimate", "c.json", "c.xlsx"]);
    assert_eq!(price("c.xlsx").as_deref(), Some("422152.46"));
}

#[test]
fn one_what_the_owner_changes_moves_no_price_and_is_said() {
    let d = house("changed", false);
    does(&d, &["copy", "j.json", "p.json", "--for", "Pat Owner", "--with", "price"]);
    never(&does(&d, &["proposal", "p.json"]), &["changed since"]);
    known(&d, &["set", "p.json", "window-0028", "type", "Window 5 ft × 5 ft"]);
    has(&does(&d, &["proposal", "p.json"]), &["$468,909.98", "1 thing changed since: not in this price"]);
    // Back with the builder it is his job that prices it: 152.89 less, as he would have it himself.
    has(&does(&d, &["compare", "j.json", "p.json"]), &["price $468,909.98 now, $468,757.09 with all taken"]);
}

#[test]
fn two_a_subs_copy_has_no_hours_of_the_builders() {
    let d = house("hours", true);
    let said = does(&d, &["copy", "j.json", "s.json", "--for", "Drip Plumbing"]);
    has(&said, &["no hours, no costs, no markup, no other party's prices", "--with hours"]);
    let file = text(&d, "s.json");
    let timed: Vec<_> = lines(&file).into_iter().filter(|l| l["order"]["unit"] == "hr").collect();
    assert!(timed.len() > 140 && timed.iter().all(|l| l["order"]["factor"]["value"].is_null()), "{}", timed.len());
    // Sixty days of a superintendent are the builder's time as much as his eight hours a day are.
    let days = timed.iter().find(|l| l["description"] == "Superintendent, days on site").unwrap();
    assert!(days["quantity"] != "60" && days["inputs"].as_object().unwrap().values().all(|v| v["value"].is_null()));
    does(&d, &["check", "s.json"]);
    // Nor in what is written from it.
    does(&d, &["export", "estimate", "s.json", "s.csv"]);
    let csv = text(&d, "s.csv");
    assert!(rows(&csv).iter().filter(|r| r.get(4).is_some_and(|u| u == "hr")).all(|r| r[3].is_empty()), "hours in the estimate");
    never(&csv, &["SF/hr", "hr/EA", "hr/SF", "480"]);
    does(&d, &["export", "page", "s.json", "s.html", "--for", "pm"]);
    let page = text(&d, "s.html");
    assert!(!page.contains("40 SF/hr") && !page.contains("480 hr"));
    // Untouched, it changes nothing when it comes back.
    has(&does(&d, &["take", "j.json", "s.json", "--all"]), &["nothing to take"]);
    // And they go when the builder says so.
    let said = does(&d, &["copy", "j.json", "t.json", "--for", "Drip Plumbing", "--with", "hours"]);
    has(&said, &["your hours and production rates", "no costs, no markup, no other party's prices"]);
    never(&said, &["no hours"]);
    does(&d, &["export", "estimate", "t.json", "t.csv"]);
    has(&text(&d, "t.csv"), &["40 SF/hr", "480"]);
}

#[test]
fn three_a_room_is_under_what_its_floor_is_made_of_now() {
    let d = house("tile", true);
    does(&d, &["set", "j.json", "room-0039", "made_of", "Tile flooring", "--line", "Hardwood flooring"]);
    let page = one_space(&does(&d, &["proposal", "j.json"]));
    let under = |t: &str, what: &str, next: &str| t.split_once(what).unwrap_or_else(|| panic!("{t}")).1.split(next).next().unwrap().to_string();
    let (wood, tile) = (under(&page, "Hardwood flooring", "Shelving"), under(&page, "Tile flooring", "Hardwood flooring"));
    assert!(!wood.contains("living room") && wood.contains("kitchen 157 SF"), "{wood}");
    assert!(tile.contains("living room 615 SF"), "{tile}");
    has(&page, &["$421,078.94"]);
    does(&d, &["export", "page", "j.json", "o.html", "--for", "owner"]);
    let html = one_space(&text(&d, "o.html"));
    assert!(under(&html, "Tile flooring", "Hardwood flooring").contains("living room 615 SF"));
}

#[test]
fn four_over_an_allowance_is_said_to_the_homeowner() {
    let d = house("over", false);
    known(&d, &["set", "j.json", "room-0039", "allowance", "8"]);
    known(&d, &["set", "j.json", "room-0039", "unit_cost", "20", "--line", "Hardwood flooring"]);
    let page = one_space(&does(&d, &["proposal", "j.json"]));
    // 10,211.36 over in cost; 10 % of it is 1,021.14, and 8 % of the two together 898.60: 12,131.10 as it reaches the price.
    has(&page, &[
        "$462,621.18",
        "Allowance: Living room $4,917.75",
        "Living room: for its floor, base and ceiling, $8.00/SF on 614.72 SF",
        "Chosen: Hardwood flooring",
        "With overhead and profit, $12,131.10 more than the price, if what is chosen stays",
    ]);
    // The three at cost, then the price's change (contract 542H point 4).
    has(&page, &["Allowance $4,917.75; chosen $15,129.11; $10,211.36 over"]);
    does(&d, &["set", "j.json", "room-0039", "carry", "lines"]);
    let page = one_space(&does(&d, &["proposal", "j.json"]));
    has(&page, &["$474,752.26", "Settled", "Living room: the allowance was $4,917.75", "In its place: Hardwood flooring", "What is chosen is in the price: with overhead and profit, $12,131.10 more than its allowance"]);
    has(&page, &["Allowance $4,917.75; chosen $15,129.11; $10,211.36 over"]);
    never(&page, &["Allowance: Living room"]);
}

#[test]
fn five_the_head_says_what_the_price_leaves_out() {
    let d = house("door", false);
    known(&d, &["door", "j.json", "wall-0012", "Door 3 ft × 6 ft 8 in", "--offset", "20 ft", "--sill", "0 ft"]);
    let page = one_space(&does(&d, &["proposal", "j.json"]));
    let head = page.split("What you are buying").next().unwrap();
    has(head, &["$468,249.45", "Leaves out: 1 door, not priced"]);
    never(&page, &["Yours to decide", "is drawn and not priced"]);
}

#[test]
fn six_what_you_are_buying_names_every_part_paid_for() {
    for (assembled, inside) in [(false, "8 interior doors panel"), (true, "8 interior doors not chosen yet")] {
        let d = house(if assembled { "buying-a" } else { "buying" }, assembled);
        let page = one_space(&does(&d, &["proposal", "j.json"]));
        let buying = page.split_once("What you are buying").unwrap().1.split("The work, by part").next().unwrap().to_string();
        has(&buying, &["1 exterior door", inside, "Residential elevator, two stops", "Sauna, prefabricated", "Kitchen appliances", "Laundry appliances", "Closet shelving", "water closet (2)", "lavatory (2)", "kitchen sink", "heat pump", "water heater", "receptacle (2); light (2)"]);
        assert_eq!(buying.contains("Cabinets") && buying.contains("Countertops"), assembled);
        never(&buying, &["Set and connected", "Piping", "elbow", "register", "light, hall"]);
    }
}

#[test]
fn seven_what_a_trade_has_drawn_and_nobody_priced_is_a_row_to_price() {
    let d = house("drawn", false);
    does(&d, &["export", "subcontractor", "j.json", "one.csv", "--division", "15"]);
    known(&d, &["run", "j.json", "level-0007", "pipe", "Pipe 3/4 in round", "--points", "20,22 26,22", "--height", "1 ft", "--system", "system-0089"]);
    let said = does(&d, &["export", "subcontractor", "j.json", "two.csv", "--division", "15"]);
    let (one, two) = (text(&d, "one.csv"), text(&d, "two.csv"));
    assert_ne!(one, two);
    has(&said, &["1 drawn with no price of ours"]);
    let of = |csv: &str| rows(csv).into_iter().filter(|r| r.len() > 12 && r[6].contains("no price of ours")).collect::<Vec<_>>();
    assert!(of(&one).is_empty());
    let row = &of(&two)[0];
    assert_eq!((of(&two).len(), row[1].as_str(), row[3].as_str(), row[4].as_str(), row[11].as_str(), row[12].as_str()), (1, "pipe 1", "6", "LF", "Cold water", "first floor"), "{row:?}");
    assert!(row[13].contains("3/4"), "{row:?}");
    // 67.12 LF of it before, 73.12 now.
    has(&one, &["67.12 LF in all"]);
    has(&two, &["73.12 LF in all"]);
    // It is priced there by the sub, and what he wrote comes back.
    let filled: String = two.lines().map(|l| if l.contains("no price of ours") { l.replacen("no price of ours,,,", "no price of ours,30,180,", 1) } else { l.to_string() } + "\n").collect();
    assert_ne!(filled, two);
    std::fs::write(d.join("his.csv"), filled).unwrap();
    let said = does(&d, &["import", "bid", "j.json", "his.csv", "--from", "Drip Plumbing"]);
    has(&said, &["$180.00"]);
    never(&said, &["not in their bid by the row"]);
}

#[test]
fn seven_added_work_with_no_price_is_said_when_a_copy_comes_back() {
    let d = house("added", false);
    does(&d, &["copy", "j.json", "s.json", "--for", "Drip Plumbing"]);
    known(&d, &["run", "s.json", "level-0007", "pipe", "Pipe 3/4 in round", "--points", "20,22 26,22", "--height", "1 ft", "--system", "system-0089"]);
    let said = does(&d, &["compare", "j.json", "s.json"]);
    has(&said, &["added work with no price: 1 thing"]);
    let said = does(&d, &["take", "j.json", "s.json", "--all"]);
    has(&said, &["the job cost is as it was: $394,705.37; 1 thing added has no price yet"]);
}

#[test]
fn eight_the_sheet_takes_the_trades_own_word_and_lists_a_fixture_once() {
    let d = house("plumbing", false);
    let said = does(&d, &["export", "subcontractor", "j.json", "p.csv", "--system", "Plumbing"]);
    has(&said, &["wrote p.csv"]);
    let csv = text(&d, "p.csv");
    let on: Vec<Vec<String>> = rows(&csv).into_iter().filter(|r| r.len() > 12 && r[0].starts_with("No. ")).collect();
    // The page's own count of the same trade.
    has(&does(&d, &["export", "page", "j.json", "p.html", "--for", "subcontractor", "--system", "plumbing"]), &["lines of scope: 96"]);
    assert_eq!(on.len(), 96);
    let mut refs: Vec<&String> = on.iter().map(|r| &r[0]).collect();
    refs.sort();
    refs.dedup();
    assert_eq!(refs.len(), 96, "a thing is on it twice");
    assert_eq!(on.iter().filter(|r| r[1] == "lavatory 1").count(), 1);
    never(&csv, &["Ductwork", "heat pump"]);
    has(&csv, &["Scope: Plumbing", "51 other lines under 15 Mechanical are not in this list"]);
    // It comes back against the plumbing alone, and not the ducts.
    let filled: String = csv.lines().map(|l| if l.starts_with("Total,") { "Total,14500".to_string() } else { l.to_string() } + "\n").collect();
    std::fs::write(d.join("his.csv"), filled).unwrap();
    let said = does(&d, &["import", "bid", "j.json", "his.csv", "--from", "Drip Plumbing"]);
    has(&said, &["$14,500.00", "96 lines"]);
    has(&run(&d, &["export", "subcontractor", "j.json", "x.csv", "--system", "Drywall"]).1, &["Plumbing and HVAC are taken too"]);
}
