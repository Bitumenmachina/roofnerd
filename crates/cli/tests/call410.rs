//! Call 410 (contract 410Y2 point 5): the reply of `import prices` ends with the job cost before and after, in the words
//! `set ... price` says it in, when a price was set. The sample whole house priced from the starter, as
//! `demos/unitprice.md` u12 has it, worked by hand there. A made-up job; every name and price is invented.

use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_buildos");
const K: [&str; 4] = ["--status", "Known", "--source", "a yard's prices on our sheet (made up)"];

fn ok(dir: &Path, args: &[&str]) -> String {
    let out = Command::new(BIN).current_dir(dir).args(args).output().unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(0), "{args:?}\n{said}");
    said
}

fn sample(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("buildos-410-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    ok(&dir, &["sixteen", "j.json", "--assembled"]);
    ok(&dir, &["export", "supplier", "j.json", "quote.csv"]);
    dir
}

/// The sheet as a yard had it before contract 469Y: the studs and rafters that now stand a row a size, on one row again
/// with their pieces added up and no size said: for the point that asks of a row's total (y4). Every other point reads
/// the sheet as it is written now.
fn one_row_each(dir: &Path) {
    let text = std::fs::read_to_string(dir.join("quote.csv")).unwrap();
    let mut out: Vec<(String, f64, String)> = Vec::new();
    for line in text.lines() {
        let cut = ["\"Stud, ", "\"Rafter, "].iter().any(|n| line.starts_with(n)).then(|| line.split_once("\",")).flatten();
        let Some((name, rest)) = cut else {
            out.push((line.to_string(), 0.0, String::new()));
            continue;
        };
        let cells: Vec<&str> = rest.splitn(4, ',').collect();
        let pieces: f64 = cells[0].parse().unwrap();
        match out.iter_mut().find(|r| r.0 == name) {
            Some(r) => r.1 += pieces,
            None => out.push((name.to_string(), pieces, format!("{},{}", cells[1], cells[2]))),
        }
    }
    let lines: Vec<String> = out.into_iter().map(|(name, n, rest)| if rest.is_empty() { name } else { format!("{name}\",{n},{rest},,") }).collect();
    std::fs::write(dir.join("quote.csv"), lines.join("\n") + "\n").unwrap();
}

/// The yard's sheet with one price typed in its last column, by what is quoted.
fn typed(dir: &Path, name: &str, price: &str) {
    let text = std::fs::read_to_string(dir.join("quote.csv")).unwrap();
    let mut out = String::new();
    for line in text.lines() {
        if line.starts_with(&format!("{name},")) || line.starts_with(&format!("\"{name}\",")) {
            out.push_str(&format!("{},{price}\n", line.strip_suffix(',').expect("the row ends in an empty price")));
        } else {
            out.push_str(&format!("{line}\n"));
        }
    }
    std::fs::write(dir.join("typed.csv"), out).unwrap();
}

fn last_line(said: &str) -> &str {
    said.lines().rfind(|l| !l.trim().is_empty()).unwrap_or("")
}

fn second_last(said: &str) -> &str {
    said.lines().filter(|l| !l.trim().is_empty()).rev().nth(1).unwrap_or("")
}

/// The yard's sheet with prices typed in its last column, by what is quoted, into `typed.csv`.
fn typed_many(dir: &Path, prices: &[(&str, &str)]) {
    let text = std::fs::read_to_string(dir.join("quote.csv")).unwrap();
    let mut out = String::new();
    for line in text.lines() {
        match prices.iter().find(|(name, _)| line.starts_with(&format!("{name},")) || line.starts_with(&format!("\"{name}\","))) {
            Some((_, price)) => out.push_str(&format!("{},{price}\n", line.strip_suffix(',').expect("the row ends in an empty price"))),
            None => out.push_str(&format!("{line}\n")),
        }
    }
    std::fs::write(dir.join("typed.csv"), out).unwrap();
}

#[test]
fn u12_the_reply_of_import_prices_ends_with_the_job_cost() {
    let dir = sample("cost");
    typed(&dir, "Wall sheathing", "22.00");
    // 86.0346 sheets x $0.60, each line to the cent, = $51.62 on $355,347.19 (355,097.22 before contract 488F2; contract 452B2, the starter's waste; 81.9376 sheets
    // and $49.18 on $353,959.81 before it).
    let said = ok(&dir, &[&["import", "prices", "j.json", "typed.csv"][..], &K[..]].concat());
    // Contract 410Y3 point 3: under the job-cost line, where the job cost moved, what moved it (it was the last line).
    assert_eq!(second_last(&said), "  the job cost was $355,347.19 and is now $355,398.81", "{said}");
    assert_eq!(last_line(&said), "  moved most: Wall sheathing +$51.62", "{said}");
    // The same price set by its name says the same figures, in the same words.
    let dir2 = sample("set");
    let set = ok(&dir2, &[&["set", "j.json", "Wall sheathing", "price", "22.00"][..], &K[..]].concat());
    assert!(set.lines().any(|l| l == "the job cost was $355,347.19 and is now $355,398.81"), "{set}");
    // Brought in as a yard's: the job's own price stands, and the job cost is as it was.
    let dir3 = sample("yard");
    typed(&dir3, "Wall sheathing", "22.00");
    let said = ok(&dir3, &[&["import", "prices", "j.json", "typed.csv", "--supplier", "Cedar Flats Lumber (made up)"][..], &K[..]].concat());
    assert_eq!(last_line(&said), "  the job cost is as it was: $355,347.19", "{said}");
    // Nothing set: no line of the job cost.
    let said = ok(&dir, &[&["import", "prices", "j.json", "quote.csv"][..], &K[..]].concat());
    assert!(said.contains("  set: 0") && !said.contains("the job cost"), "{said}");
    for d in [dir, dir2, dir3] {
        let _ = std::fs::remove_dir_all(d);
    }
}

// ---------------------------------------------------------------- contract 410Y3: where the money moved

#[test]
fn u16_the_reply_names_the_three_materials_that_moved_the_job_cost_most() {
    let dir = sample("most");
    typed_many(&dir, &[("Interior door, prehung", "312"), ("Stud, 2x6", "6.50"), ("Wall sheathing", "22.00"), ("Underlayment", "100.00")]);
    // +16.00, -136.15, +51.62 and +7.74 (0.4981 and 0.2767 roll, two planes each, at $100 = $154.96, less $147.22): the three largest by their size, the fourth not named.
    let said = ok(&dir, &[&["import", "prices", "j.json", "typed.csv"][..], &K[..]].concat());
    assert_eq!(second_last(&said), "  the job cost was $355,347.19 and is now $355,286.40", "{said}");
    assert_eq!(last_line(&said), "  moved most: Stud, 2x6 -$136.15; Wall sheathing +$51.62; Interior door, prehung +$16.00", "{said}");
    // As a yard's, the job cost is as it was and nothing is named.
    let dir2 = sample("most-yard");
    typed_many(&dir2, &[("Interior door, prehung", "312"), ("Stud, 2x6", "6.50")]);
    let said = ok(&dir2, &[&["import", "prices", "j.json", "typed.csv", "--supplier", "Cedar Flats Lumber (made up)"][..], &K[..]].concat());
    assert_eq!(last_line(&said), "  the job cost is as it was: $355,347.19", "{said}");
    assert!(!said.contains("moved most"), "{said}");
    // A price set by its name says what it always said.
    let set = ok(&dir2, &[&["set", "j.json", "Wall sheathing", "price", "22.00"][..], &K[..]].concat());
    assert!(!set.contains("moved most") && !set.contains("had none before"), "{set}");
    for d in [dir, dir2] {
        let _ = std::fs::remove_dir_all(d);
    }
}

#[test]
fn u17_a_price_with_none_before_it_is_said_and_named_in_what_moved() {
    let dir = sample("none-before");
    ok(&dir, &["set", "j.json", "Interior door, prehung", "price", "unknown", "--status", "Unknown", "--source", "made up: to be quoted"]);
    typed(&dir, "Interior door, prehung", "312");
    let said = ok(&dir, &[&["import", "prices", "j.json", "typed.csv"][..], &K[..]].concat());
    assert!(said.contains("  NOTE: 1 price had none before it: nothing to check it against"), "{said}");
    // $355,347.19 - 8 x $310.00 = $352,867.19; + 8 x $312.00 = $355,363.19 (contract 452B2; $351,479.81 and $353,975.81 before it).
    assert_eq!(second_last(&said), "  the job cost was $352,867.19 (8 lines left out of it) and is now $355,363.19", "{said}");
    assert_eq!(last_line(&said), "  moved most: Interior door, prehung +$2,496.00", "{said}");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn u19_a_row_made_of_no_material_is_set_on_its_lines() {
    let dir = std::env::temp_dir().join(format!("buildos-410-shed-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let a = ["--status", "Assumed", "--source", "made up"];
    let first = |said: String| said.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).find(|w| w.len() > 5 && w.contains('-') && w.rsplit('-').next().is_some_and(|n| n.len() == 4 && n.chars().all(|c| c.is_ascii_digit()))).unwrap().to_string();
    ok(&dir, &["new", "s.json", "A made-up shed (not a real job)"]);
    ok(&dir, &["import", "assemblies", "s.json", "starter"]);
    let level = first(ok(&dir, &[&["level", "s.json", "Main", "--elevation", "0 ft", "--height", "9 ft"][..], &a[..]].concat()));
    let outside = first(ok(&dir, &[&["type", "s.json", "wall", "Outside, 6 in", "--thickness", "6 in"][..], &a[..]].concat()));
    let partition = first(ok(&dir, &[&["type", "s.json", "wall", "Partition, 4 in", "--thickness", "4 in"][..], &a[..]].concat()));
    ok(&dir, &[&["wall", "s.json", &level, &outside, "--points", "0,0 20,0 20,12 0,12", "--closed", "--height", "9 ft"][..], &a[..]].concat());
    ok(&dir, &[&["wall", "s.json", &level, &partition, "--points", "10,0 10,12", "--height", "9 ft"][..], &a[..]].concat());
    let floor = first(ok(&dir, &[&["type", "s.json", "floor", "Floor, 12 in", "--thickness", "12 in"][..], &a[..]].concat()));
    ok(&dir, &[&["floor", "s.json", &level, &floor, "--walls"][..], &a[..]].concat());
    ok(&dir, &[&["room", "s.json", &level, "Den", "--at", "5,6"][..], &a[..]].concat());
    ok(&dir, &[&["room", "s.json", &level, "Office", "--at", "15,6"][..], &a[..]].concat());
    ok(&dir, &["set", "s.json", "rooms", "priced_as", "Room, hardwood floor"]);
    ok(&dir, &["set", "s.json", "Outside, 6 in", "priced_as", "Exterior wall, 2x6, lap siding"]);
    ok(&dir, &["set", "s.json", "Partition, 4 in", "priced_as", "Interior partition, 2x4"]);
    ok(&dir, &["export", "supplier", "s.json", "quote.csv"]);
    let prices = [
        ("Stud, 2x6", "7.00"), ("Plate, 2x6", "9.00"), ("Header", "4.00"), ("Sill, 2x6", "1.00"), ("Wall sheathing", "22.00"), ("Weather barrier", "150.00"),
        ("Batt insulation", "1.00"), ("Lap siding", "3.00"), ("Corner board", "2.00"), ("Gypsum board", "14.00"), ("Joint compound", "10.00"), ("Joint tape", "0.05"),
        ("Board screws", "8.00"), ("Primer", "20.00"), ("Paint", "40.00"), ("Stud, 2x4", "4.00"), ("Plate, 2x4", "6.00"), ("Sill, 2x4", "1.00"),
        ("Hardwood flooring", "5.00"), ("Underlayment paper", "0.10"), ("Base and trim", "3.00"),
    ];
    typed_many(&dir, &prices);
    let said = ok(&dir, &[&["import", "prices", "s.json", "typed.csv"][..], &K[..]].concat());
    // The shed has no opening: its Header, Sill and Corner board come to 0, and are not asked for (call 464 part D): 21 - 3 = 18.
    assert!(said.contains("  set: 18") && said.contains("  not used: 0"), "{said}");
    assert!(said.contains("Base and trim: no material of that name; set on its 2 lines"), "{said}");
    assert!(said.contains("  NOTE: 18 prices had none before them: nothing to check them against"), "{said}");
    // The rows' own sums, by hand in demos/unitprice.md u19: $6,023.04 (call 511: the batts 18 SF more at $1.00; $6,005.04 before it), a cent either way the sheet's four places.
    let cost = second_last(&said);
    let now: f64 = cost.rsplit_once("is now $").and_then(|(_, x)| x.split_whitespace().next()).map(|x| x.replace(',', "")).and_then(|x| x.parse().ok()).unwrap_or_else(|| panic!("{said}"));
    assert!(cost.starts_with("  the job cost was no figure and is now ") && (now - 6_023.04).abs() <= 0.01 + 1e-9, "{said}");
    assert_eq!(last_line(&said), "  moved most: Lap siding +$1,960.20; Hardwood flooring +$1,157.18; Batt insulation +$594.00", "{said}");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn u20_a_unit_with_a_full_stop_comes_back_in_the_programs_own_price_list() {
    let dir = sample("gal");
    ok(&dir, &["material", "j.json", "Sealer (made up)", "Gal."]);
    let set = ok(&dir, &["set", "j.json", "Sealer (made up)", "price", "12.50", "--status", "Assumed", "--source", "made-up price"]);
    assert!(set.contains("$12.50/Gal."), "{set}");
    ok(&dir, &["export", "prices", "j.json", "prices.csv"]);
    let said = ok(&dir, &["import", "prices", "j.json", "prices.csv"]);
    assert!(said.contains("  not used: 0") && !said.contains("priced by the Gal"), "{said}");
    let _ = std::fs::remove_dir_all(dir);
}

// ---------------------------------------------------------------- contract 410Y4: a price that lands far off is held

#[test]
fn y4_a_far_price_is_held_and_said_and_taken_only_with_take_far() {
    // Studs at their row's total, 389 x $7.54 = $2,933.06 (demos/unitprice.md u21), and wall sheathing at $22.00.
    let dir = sample("held");
    one_row_each(&dir);
    typed_many(&dir, &[("Stud, 2x6", "2933.06"), ("Wall sheathing", "22.00")]);
    let said = ok(&dir, &[&["import", "prices", "j.json", "typed.csv"][..], &K[..]].concat());
    let lines: Vec<&str> = said.lines().collect();
    let at = lines.iter().position(|l| *l == "  held: 1").unwrap_or_else(|| panic!("{said}"));
    // Beside what was set, after its rows: the held row, and once under it what to do.
    assert_eq!(lines[at - 2..at], ["  set: 1", "    Wall sheathing: $21.40/sheet becomes $22.00/sheet"], "{said}");
    assert_eq!(lines[at + 1], "    Stud, 2x6: $2,933.06/EA is 428 times the job's $6.85/EA; it reads like the row's total (389 x $7.54)", "{said}");
    assert_eq!(lines[at + 2], "    a held price is not taken: if it is right, set it, or bring the list again with --take-far", "{said}");
    assert!(!said.contains("twice it or more"), "{said}");
    // The job cost moved by the sheathing alone: its 8 lines, 86.0346 sheets, $1,841.14 to $1,892.76 (contract 452B2).
    assert_eq!(second_last(&said), "  the job cost was $355,347.19 and is now $355,398.81", "{said}");
    assert_eq!(last_line(&said), "  moved most: Wall sheathing +$51.62", "{said}");
    // The same sheet again: the studs are held again, and the job cost line is written though nothing was set.
    let said = ok(&dir, &[&["import", "prices", "j.json", "typed.csv"][..], &K[..]].concat());
    assert!(said.contains("  set: 0") && said.contains("  held: 1"), "{said}");
    assert_eq!(last_line(&said), "  the job cost is as it was: $355,398.81", "{said}");
    // With --take-far the studs are taken, with the note a far price had: 389 x ($2,933.06 - $6.85) = +$1,138,295.69.
    let said = ok(&dir, &[&["import", "prices", "j.json", "typed.csv", "--take-far"][..], &K[..]].concat());
    assert!(said.contains("  set: 1") && !said.contains("  held: "), "{said}");
    assert!(said.contains("  NOTE: Stud, 2x6: $2,933.06/EA was $6.85/EA: twice it or more; check the unit"), "{said}");
    assert_eq!(second_last(&said), "  the job cost was $355,398.81 and is now $1,493,694.50", "{said}");
    let _ = std::fs::remove_dir_all(dir);
}
