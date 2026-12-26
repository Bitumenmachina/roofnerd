//! Contract 464L (call 464 part B): one rate a crew, and the starter's production rates. The figures are worked by hand in
//! `demos/crew.md`, written before it was built. Every job, name and dollar is made up.

use std::path::{Path, PathBuf};
use std::process::Command;

const A: [&str; 4] = ["--status", "Assumed", "--source", "made-up"];
const FRAME: &str = "Frame the partition";

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("call464l-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The program run, as a person runs it: whether it did it, and all it said.
fn run(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_buildos")).current_dir(dir).args(args).output().unwrap();
    (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

fn does(dir: &Path, args: &[&str]) -> String {
    let (ok, said) = run(dir, args);
    assert!(ok, "{args:?}: {}", said.lines().take(3).collect::<Vec<_>>().join(" / "));
    said
}

fn refuses(dir: &Path, args: &[&str]) -> String {
    let before = std::fs::read(dir.join("j.json")).unwrap();
    let (ok, said) = run(dir, args);
    assert!(!ok && !said.contains("usage:"), "{args:?} was taken, or answered with the usage: {}", said.lines().take(3).collect::<Vec<_>>().join(" / "));
    assert_eq!(std::fs::read(dir.join("j.json")).unwrap(), before, "a refusal changed the job");
    said
}

fn with<'a>(args: &[&'a str]) -> Vec<&'a str> {
    [args, &A[..]].concat()
}

/// Wall 4 of demos/crew.md: 23 ft 5 1/2 in by 8 ft, 187.67 SF, as the starter's 2x4 partition. The wall is wall-0004.
fn wall(name: &str) -> PathBuf {
    let dir = folder(name);
    does(&dir, &["new", "j.json", "Wall 4 (not a real job)"]);
    does(&dir, &with(&["level", "j.json", "Ground", "--elevation", "0 ft", "--height", "8 ft"]));
    does(&dir, &with(&["type", "j.json", "wall", "Partition", "--thickness", "4 1/2 in"]));
    does(&dir, &with(&["wall", "j.json", "level-0002", "type-0003", "--points", "0,0 23.458333333333332,0", "--height", "8 ft"]));
    does(&dir, &["import", "assemblies", "j.json", "starter"]);
    does(&dir, &["apply", "j.json", "wall-0004", "Interior partition, 2x4", "--source", "made-up"]);
    dir
}

/// One line of the estimate as it is printed, with what is said under it.
fn line(dir: &Path, description: &str) -> String {
    let said = does(dir, &["estimate", "j.json"]);
    let rows: Vec<&str> = said.lines().collect();
    let at = rows.iter().position(|l| l.starts_with(&format!("  {description} "))).unwrap_or_else(|| panic!("no {description:?}: {said}"));
    let mut out = vec![rows[at]];
    out.extend(rows[at + 1..].iter().take_while(|l| l.starts_with("      ")));
    out.join("\n")
}

/// The starter's rows, each by its headings.
fn starter() -> Vec<std::collections::BTreeMap<String, String>> {
    let rows = buildos_world::building::shape::csv_rows(buildos_world::tables::STARTER_LIBRARY);
    rows[1..].iter().map(|r| rows[0].iter().cloned().zip(r.iter().cloned()).collect()).collect()
}

#[test]
fn a1_the_starters_labor_rows_carry_a_production_rate_each_from_a_page_of_a_guide_or_say_they_have_none() {
    let labor: Vec<_> = starter().into_iter().filter(|r| r["Cost type"] == "Labor").collect();
    assert_eq!(labor.len(), 61);
    let (without, rated): (Vec<_>, Vec<_>) = labor.iter().partition(|r| r["Ordered at"].starts_with("unknown "));
    let mut names: Vec<&str> = without.iter().map(|r| r["Line"].as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["Lay the insulation and membrane", "Set in place", "Set the beam", "Set the cabinets and tops", "Shore the floor above"]);
    assert!(without.iter().all(|r| r["Ordered at: how sure"] == "Unknown" && r["Ordered at: where from"] == "no production rate entered"));
    for r in &rated {
        assert_eq!(r["Ordered at: how sure"], "Assumed", "{}", r["Line"]);
        let from = &r["Ordered at: where from"];
        assert!(from.starts_with("starter, to be confirmed: ") && from.contains(", p. "), "{}: {from}", r["Line"]);
    }
    // No dollar rate is in it.
    assert!(labor.iter().all(|r| r["Unit cost"] == "$?/hr" && r["Unit cost: how sure"] == "Unknown"));
    // The rates as demos/crew.md works them.
    let hand = [
        ("Frame the floor and lay the subfloor", "21 SF/hr"), ("Frame and sheathe the wall", "15 SF/hr"), ("Frame the ceiling", "40 SF/hr"), ("Sheathe the roof", "50 SF/hr"),
        ("Hang the siding", "21 SF/hr"), ("Insulate the wall", "83 SF/hr"), ("Blow the attic", "62 SF/hr"), ("Hang and finish the board", "21 SF/hr"), ("Hang and finish the ceiling", "16 SF/hr"),
        ("Install base and trim", "14 LF/hr"), ("Paint the inside face", "67 SF/hr"), ("Paint the partition", "67 SF/hr"), ("Paint the ceiling", "67 SF/hr"),
        ("Lay underlayment and shingles", "27 SF/hr"), ("Lay the roof", "0.27 SQ/hr"), ("Set the window", "2.5 hr/EA"), ("Set the post", "1 EA/hr"),
        ("Place the footing concrete", "2.5 CY/hr"), ("Place the wall concrete", "2.5 CY/hr"), ("Place the pad concrete", "2.5 CY/hr"),
    ];
    for (name, at) in hand {
        let its: Vec<_> = rated.iter().filter(|r| r["Line"] == name).collect();
        assert!(!its.is_empty() && its.iter().all(|r| r["Ordered at"] == at), "{name}: {:?}", its.iter().map(|r| &r["Ordered at"]).collect::<Vec<_>>());
    }
    for (assembly, name, at) in [("Interior partition, 2x4", FRAME, "30 SF/hr"), ("Interior partition, 2x6", FRAME, "20 SF/hr"), ("Room, hardwood floor", "Lay the flooring", "31 SF/hr"), ("Kitchen", "Lay the flooring", "31 SF/hr"), ("Bath, tile floor", "Lay the flooring", "6 SF/hr"), ("Laundry or utility room", "Lay the flooring", "6 SF/hr"), ("Entry door", "Hang the door", "5.5 hr/EA"), ("Interior door", "Hang the door", "4 hr/EA")] {
        assert!(rated.iter().any(|r| r["Assembly"] == assembly && r["Line"] == name && r["Ordered at"] == at), "{assembly}: {name} at {at}");
    }
}

#[test]
fn a2_one_rate_prices_the_partition_he_worked_by_hand() {
    let dir = wall("one");
    // Before: its hours, and no dollars. 187.67 / 30 = 6.2556 hr.
    let before = line(&dir, FRAME);
    assert!(before.contains("~6.2556 hr") && before.contains("no price") && !before.contains('$'), "{before}");
    let said = does(&dir, &with(&["crew", "j.json", "Wood and Plastics", "$55/hr"]));
    assert!(said.contains("6 Wood and Plastics") && said.contains("$55.00/hr") && said.contains("prices 1 labor line"), "{said}");
    let after = line(&dir, FRAME);
    assert!(after.contains("~$55.00/hr") && after.contains("~$344.06"), "{after}");
    // Division 9's lines wait: that crew has no rate.
    assert!(line(&dir, "Paint the partition").contains("no price"));
    // The thing's own rows say whose rate it is, and where it came from.
    let show = does(&dir, &["show", "j.json", "wall-0004"]);
    let row = show.lines().find(|l| l.contains("unit cost: Frame the partition")).unwrap();
    assert!(row.contains("55.00") && row.contains("6 Wood and Plastics crew") && row.contains("made-up"), "{row}");
    // It is taken again as the same number however the trade is said.
    for trade in ["6", "wood and plastics", "6 Wood and Plastics", "Division 6"] {
        does(&dir, &with(&["crew", "j.json", trade, "$55/hr"]));
    }
    assert!(line(&dir, FRAME).contains("~$344.06"));
    // Unknown again: no dollars, never $0.00.
    does(&dir, &["crew", "j.json", "6", "unknown", "--source", "made-up"]);
    assert!(line(&dir, FRAME).contains("no price"));
    assert!(does(&dir, &["check", "j.json"]).len() > 1);
}

#[test]
fn a3_a_rate_on_the_line_stands_over_the_crews_and_says_so() {
    let dir = wall("own");
    does(&dir, &with(&["crew", "j.json", "6", "$55/hr"]));
    does(&dir, &with(&["set", "j.json", "wall-0004", "unit_cost", "$60/hr", "--line", FRAME]));
    // Hours are held to four places: 6.2556 x 60 = 375.34.
    let own = line(&dir, FRAME);
    assert!(own.contains("~$375.34") && own.contains("its own rate stands over the 6 Wood and Plastics crew's $55.00/hr"), "{own}");
    let table = does(&dir, &["crew", "j.json"]);
    let row = table.lines().find(|l| l.contains("6 Wood and Plastics")).unwrap();
    assert!(row.contains("1 at its own rate"), "{table}");
    // The crew's rate changed moves nothing of it.
    let said = does(&dir, &with(&["crew", "j.json", "6", "$58/hr"]));
    assert!(said.contains("prices no labor line") && said.contains("1 at its own rate"), "{said}");
    assert!(line(&dir, FRAME).contains("~$375.34"));
    // Its own taken off: the crew's prices it again. 6.2556 x 58 = 362.82.
    does(&dir, &["set", "j.json", "wall-0004", "unit_cost", "unknown", "--line", FRAME, "--status", "Unknown", "--source", "made-up"]);
    assert!(line(&dir, FRAME).contains("~$362.82"));
}

#[test]
fn a4_a_line_names_another_trade_and_an_assembly_carries_it_out_and_back() {
    let dir = wall("trade");
    does(&dir, &with(&["crew", "j.json", "9", "$52/hr"]));
    // Painters are a crew of their own: the paint line names it, and waits for its rate.
    let said = does(&dir, &["trade", "j.json", "wall-0004", "Painter", "--line", "Paint the partition"]);
    assert!(said.contains("Painter"), "{said}");
    assert!(line(&dir, "Paint the partition").contains("no price"));
    does(&dir, &with(&["crew", "j.json", "painter", "$40/hr"]));
    // 2 x 187.67 / 67 = 5.6020 hr x 40 = 224.08; the board stays with the finishes: 375.3333 / 21 = 17.8730 x 52 = 929.40.
    assert!(line(&dir, "Paint the partition").contains("~$224.08"), "{}", line(&dir, "Paint the partition"));
    assert!(line(&dir, "Hang and finish the board").contains("~$929.40"));
    // The recap still has it in division 9, and nothing but a labor line takes a trade.
    let said = refuses(&dir, &["trade", "j.json", "wall-0004", "Painter", "--line", "Studs, 2x4 at 16 in"]);
    assert!(said.contains("Labor line"), "{said}");
    // Its division's trade named goes back to the division's.
    does(&dir, &["trade", "j.json", "wall-0004", "9", "--line", "Paint the partition"]);
    // 5.6020 x 52 = 291.30.
    assert!(line(&dir, "Paint the partition").contains("~$291.30"));
    assert!(!std::fs::read_to_string(dir.join("j.json")).unwrap().contains("\"crew\": \"9"), "the division's own trade is not written on the line");

    // An assembly's row names its trade beside its cost type, and the table brings it back.
    let mut rows = buildos_world::building::shape::csv_rows(buildos_world::tables::STARTER_LIBRARY);
    let (name, class) = (7, 8);
    let own: Vec<Vec<String>> = rows.drain(1..).filter(|r| r[0] == "Interior partition, 2x4").map(|mut r| { r[0] = "Painted by painters".into(); if r[name] == "Paint the partition" { r[class] = "Labor, Painter".into(); } r }).collect();
    rows.extend(own);
    let cell = |c: &str| format!("\"{}\"", c.replace('"', "\"\""));
    let csv = |rows: &[Vec<String>]| rows.iter().map(|r| r.iter().map(|c| cell(c)).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join("\n") + "\n";
    std::fs::write(dir.join("a.csv"), csv(&rows)).unwrap();
    does(&dir, &["import", "assemblies", "j.json", "a.csv"]);
    does(&dir, &["apply", "j.json", "wall-0004", "Painted by painters", "--source", "made-up", "--change"]);
    assert!(line(&dir, "Paint the partition").contains("~$224.08"), "{}", line(&dir, "Paint the partition"));
    does(&dir, &["export", "assemblies", "j.json", "b.csv"]);
    let back = buildos_world::building::shape::csv_rows(&std::fs::read_to_string(dir.join("b.csv")).unwrap());
    let painted: Vec<_> = back.iter().filter(|r| r[0] == "Painted by painters" && r[name] == "Paint the partition").collect();
    assert_eq!((painted.len(), painted[0][class].as_str()), (1, "Labor, Painter"));
    assert!(back.iter().filter(|r| r[0] == "Interior partition, 2x4" && r[name] == "Paint the partition").all(|r| r[class] == "Labor"));
    // A trade beside anything but Labor is refused, by its row.
    let mut wrong = rows.clone();
    wrong.iter_mut().filter(|r| r[name] == "Studs, 2x4 at 16 in").for_each(|r| r[class] = "Material, Painter".into());
    wrong.iter_mut().skip(1).for_each(|r| r[0] = "Wrong".into());
    std::fs::write(dir.join("w.csv"), csv(&wrong)).unwrap();
    let (_, said) = run(&dir, &["import", "assemblies", "j.json", "w.csv"]);
    assert!(said.contains("trade") && said.contains("Labor"), "{said}");
}

#[test]
fn a5_a_price_lists_row_by_the_hour_that_names_a_trade_is_that_crews_rate() {
    let dir = wall("list");
    let list = |name: &str, text: &str| std::fs::write(dir.join(name), text).unwrap();
    list("a.csv", "Material,Unit,Price\nCarpenter,hr,55.00\n9 Finishes,hour,$52.00/hr\n\"Stud, 2x4\",EA,4.00\nHelper,hr,30.00\n");
    let said = does(&dir, &with(&["import", "prices", "j.json", "a.csv"]));
    assert!(said.contains("6 Wood and Plastics crew") && said.contains("9 Finishes crew") && said.contains("Helper") && said.contains("names no trade"), "{said}");
    assert!(line(&dir, FRAME).contains("~$344.06"));
    // With --add, a row by the hour is still no material.
    let said = does(&dir, &with(&["import", "prices", "j.json", "a.csv", "--add"]));
    assert!(said.contains("the same as the job already has: 3") && said.contains("names no trade"), "{said}");
    // A trade the job names, by its own name.
    does(&dir, &["trade", "j.json", "wall-0004", "Painter", "--line", "Paint the partition"]);
    list("b.csv", "Material,Unit,Price\nPAINTER,hr,40.00\n");
    does(&dir, &with(&["import", "prices", "j.json", "b.csv"]));
    assert!(line(&dir, "Paint the partition").contains("~$224.08"));
    // Two rows at two rates: neither.
    list("c.csv", "Material,Unit,Price\nFinishes,hr,50.00\n9,hr,51.00\n");
    let said = does(&dir, &with(&["import", "prices", "j.json", "c.csv"]));
    assert!(said.contains("two") && said.contains("neither"), "{said}");
    assert!(line(&dir, "Hang and finish the board").contains("~$929.40"));
    // Far from the one it has (more than twice): held as any price is, unless it is said to be taken.
    list("d.csv", "Material,Unit,Price\nFinishes,hr,520.00\n");
    let said = does(&dir, &with(&["import", "prices", "j.json", "d.csv"]));
    assert!(said.contains("10 times"), "{said}");
    assert!(line(&dir, "Hang and finish the board").contains("~$929.40"));
    does(&dir, &with(&["import", "prices", "j.json", "d.csv", "--take-far"]));
    assert!(line(&dir, "Hang and finish the board").contains("~$9,293.96"), "{}", line(&dir, "Hang and finish the board"));
    // Under a supplier's name a crew's rate is not taken: it is the job's own.
    let said = run(&dir, &with(&["import", "prices", "j.json", "a.csv", "--supplier", "Yard A"])).1;
    assert!(said.contains("a crew's rate is the job's own"), "{said}");
    assert!(line(&dir, "Hang and finish the board").contains("~$9,293.96"));
}

#[test]
fn a6_the_table_goes_out_and_comes_back_by_itself_and_in_the_workbook() {
    let dir = wall("table");
    does(&dir, &["export", "crew-rates", "j.json", "empty.csv"]);
    let rows = buildos_world::building::shape::csv_rows(&std::fs::read_to_string(dir.join("empty.csv")).unwrap());
    assert_eq!(rows[0], ["Trade", "Rate", "How sure", "Where from"]);
    assert_eq!((rows.len(), rows[1][0].as_str(), rows[6][0].as_str(), rows[16][0].as_str()), (17, "1 General Requirements", "6 Wood and Plastics", "16 Electrical"));
    assert!(rows[1..].iter().all(|r| r[1].is_empty() && r[2] == "Unknown" && r[3] == "no rate entered"), "{rows:?}");
    // The blank table brought in changes nothing, and is not refused.
    let before = std::fs::read(dir.join("j.json")).unwrap();
    does(&dir, &["import", "crew-rates", "j.json", "empty.csv"]);
    assert_eq!(std::fs::read(dir.join("j.json")).unwrap(), before);
    // The workbook of a job with no crew rate is the six tabs it was.
    let said = does(&dir, &["export", "database", "j.json", "six.xlsx"]);
    assert!(!said.contains("Crew rates"), "{said}");

    does(&dir, &["trade", "j.json", "wall-0004", "Painter", "--line", "Paint the partition"]);
    does(&dir, &with(&["crew", "j.json", "6", "$55/hr"]));
    does(&dir, &["crew", "j.json", "Painter", "$40.25/hr", "--status", "Known", "--source", "our own, made-up"]);
    does(&dir, &["crew", "j.json", "Tile setter", "unknown", "--source", "to be asked"]);
    does(&dir, &["export", "crew-rates", "j.json", "a.csv"]);
    let text = std::fs::read_to_string(dir.join("a.csv")).unwrap();
    let rows = buildos_world::building::shape::csv_rows(&text);
    assert_eq!(rows.len(), 19);
    assert!(rows.contains(&["6 Wood and Plastics", "$55.00/hr", "Assumed", "made-up"].map(String::from).to_vec()), "{text}");
    assert!(rows.contains(&["Painter", "$40.25/hr", "Known", "our own, made-up"].map(String::from).to_vec()), "{text}");
    assert!(rows.contains(&["Tile setter", "", "Unknown", "to be asked"].map(String::from).to_vec()), "{text}");
    does(&dir, &["export", "database", "j.json", "db.xlsx"]);

    for (job, how) in [("k.json", ["import", "crew-rates", "k.json", "a.csv"]), ("m.json", ["import", "database", "m.json", "db.xlsx"])] {
        does(&dir, &["new", job, "Another (not a real job)"]);
        let said = does(&dir, &how);
        assert!(said.contains("set: ") || said.contains("Crew rates"), "{said}");
        does(&dir, &["export", "crew-rates", job, "back.csv"]);
        assert_eq!(std::fs::read_to_string(dir.join("back.csv")).unwrap(), text, "{job}");
    }
    // What the file is, said by its headings alone.
    assert!(does(&dir, &["kind", "a.csv"]).contains("crew rates"));
    // A row that cannot be used says why, and the others are taken.
    std::fs::write(dir.join("bad.csv"), "Trade,Rate,How sure,Where from\n6,$57/hr,Assumed,made-up\n9,$50/SF,Assumed,made-up\n16,$61/hr,Assumed,\n,$5/hr,Assumed,made-up\n6,$59/hr,Assumed,made-up\n").unwrap();
    let said = does(&dir, &["import", "crew-rates", "j.json", "bad.csv"]);
    assert!(said.contains("not used: 4") && said.contains("row 3") && said.contains("row 4") && said.contains("row 5") && said.contains("row 6"), "{said}");
    // 6.2556 x 57 = 356.57.
    assert!(line(&dir, FRAME).contains("~$356.57"));
}

#[test]
fn a7_an_older_job_has_nothing_of_it_and_a_spoiled_table_is_refused_on_opening() {
    let dir = wall("older");
    let old = std::fs::read_to_string(dir.join("j.json")).unwrap();
    assert!(!old.contains("pl::crew") && !old.contains("\"crew\""), "a job with no crew rate says nothing of one");
    does(&dir, &with(&["crew", "j.json", "6", "$55/hr"]));
    let new = std::fs::read_to_string(dir.join("j.json")).unwrap();
    assert!(new.contains("pl::crew_rates"));
    for (from, to, why) in [("$/hr\",\n", "$/SF\",\n", "hr"), ("\"value\": 55.0", "\"value\": -5.0", "zero")] {
        let at = new.find("\"pl::crew_rates\": {").unwrap();
        let spoiled = format!("{}{}", &new[..at], new[at..].replacen(from, to, 1));
        assert_ne!(spoiled, new, "{from} is in it");
        std::fs::write(dir.join("s.json"), spoiled).unwrap();
        let (ok, said) = run(&dir, &["estimate", "s.json"]);
        assert!(!ok && said.contains("6 Wood and Plastics") && said.contains(why), "{said}");
    }
    for (rate, why) in [("-5", "zero"), ("$55/SF", "hr"), ("fifty", "fifty")] {
        assert!(refuses(&dir, &with(&["crew", "j.json", "6", rate])).contains(why), "{rate}");
    }
    assert!(refuses(&dir, &["crew", "j.json", "6", "$50/hr"]).contains("--status"));
    assert!(refuses(&dir, &with(&["crew", "j.json", " ", "$50/hr"])).contains("trade"));
}

/// Where 464L meets call 461 (the join): a database that writes an assembly's labor row otherwise changes the assembly, and
/// the things priced with it take the row's trade.
#[test]
fn a4_a_trade_written_in_the_database_follows_onto_what_is_priced_with_the_assembly() {
    let dir = wall("follows");
    does(&dir, &with(&["crew", "j.json", "6", "$52/hr"]));
    does(&dir, &with(&["crew", "j.json", "painter", "$40/hr"]));
    // 187.67 / 30 = 6.2556 hr x 52 = 325.29 at the carpenters' rate.
    assert!(line(&dir, FRAME).contains("~$325.29"), "{}", line(&dir, FRAME));
    // A line a person has changed follows cell by cell: half the wall framed, 3.1278 hr x 52 = 162.65.
    does(&dir, &with(&["set", "j.json", "wall-0004", "quantity", "face_area / 2", "--line", FRAME]));
    assert!(line(&dir, FRAME).contains("~$162.65"), "{}", line(&dir, FRAME));
    does(&dir, &["export", "database", "j.json", "db"]);
    let tab = std::fs::read_dir(dir.join("db")).unwrap().map(|e| e.unwrap().path()).find(|p| p.file_name().unwrap().to_string_lossy().to_lowercase().contains("assemblies")).unwrap();
    let written = std::fs::read_to_string(&tab).unwrap();
    let changed: String = written.lines().map(|l| if l.contains("Interior partition, 2x4") && l.contains(FRAME) { l.replacen(",Labor,", ",\"Labor, Painter\",", 1) } else { l.to_string() } + "\n").collect();
    assert_ne!(changed, written, "no row of the framing line was found");
    std::fs::write(&tab, changed).unwrap();
    does(&dir, &["import", "database", "j.json", "db"]);
    // His quantity stands, at the painters' rate: 3.1278 x 40 = 125.11.
    assert!(line(&dir, FRAME).contains("~$125.11"), "{}", line(&dir, FRAME));
}
