//! Call 440 (contract 440S1) at the command line: `export subcontractor`, `import bid`, `bids`, `show`. The figures are in
//! `demos/bids.md`. Every name and price is made up.

use std::path::{Path, PathBuf};
use std::process::Command;

fn run(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_buildos")).current_dir(dir).args(args).output().unwrap();
    (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

fn ok(dir: &Path, args: &[&str]) -> String {
    let (good, said) = run(dir, args);
    assert!(good, "{args:?}\n{said}");
    said
}

fn sample(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("buildos-440-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    ok(&dir, &["sixteen", "j.json", "--assembled"]);
    ok(&dir, &["export", "subcontractor", "j.json", "r.csv", "--division", "3"]);
    dir
}

/// The request with a Total written on it.
fn with_total(dir: &Path, to: &str, figure: &str) {
    let text = std::fs::read_to_string(dir.join("r.csv")).unwrap();
    assert!(text.contains("\nTotal,\n"), "{text}");
    std::fs::write(dir.join(to), text.replace("\nTotal,\n", &format!("\nTotal,{figure}\n"))).unwrap();
}

#[test]
fn a_bid_goes_out_comes_back_and_stands_beside_the_estimate() {
    let dir = sample("back");
    let before = ok(&dir, &["estimate", "j.json"]);
    assert!(ok(&dir, &["bids", "j.json"]).contains("no bids on this job"));
    with_total(&dir, "back.csv", "\"$22,000.00\"");
    // $22,000.00 less $20,490.95.
    let said = ok(&dir, &["import", "bid", "j.json", "back.csv", "--from", "Granite Concrete"]);
    // Call 468 point 7: a lump sum is said once, not as every row Not priced.
    assert!(said.contains("$22,000.00, their Total") && said.contains("$5,879.00 over") && said.contains("one Total for the whole") && !said.contains("Not priced"), "{said}");
    let list = ok(&dir, &["bids", "j.json", "--division", "3"]);
    assert!(list.contains("Division 3, Concrete") && list.contains("$16,121.00") && list.contains("+$5,879.00"), "{list}");
    assert!(ok(&dir, &["bids", "j.json", "--division", "4"]).contains("no bids on Division 4, Masonry"));
    assert_eq!(ok(&dir, &["estimate", "j.json"]), before);
    ok(&dir, &["check", "j.json"]);
}

#[test]
fn a_refused_bid_leaves_the_job_as_it_was() {
    let dir = sample("refused");
    let before = std::fs::read(dir.join("j.json")).unwrap();
    with_total(&dir, "bad.csv", "about 20k");
    for (sheet, from, want) in [("bad.csv", Some("Ames"), "\"about 20k\" is not a figure"), ("r.csv", Some("Ames"), "nothing is filled in"), ("r.csv", None, "--from"), ("r.csv", Some(" "), "--from")] {
        let mut args = vec!["import", "bid", "j.json", sheet];
        if let Some(from) = from {
            args.extend(["--from", from]);
        }
        let (good, said) = run(&dir, &args);
        assert!(!good && said.contains(want), "{args:?}\n{said}");
        assert_eq!(std::fs::read(dir.join("j.json")).unwrap(), before);
    }
}

/// Contract 440S1b (call 449): a request with no rows writes no file, and `Base bid` with a figure is his Total, which stands whole (call 450).
#[test]
fn an_empty_request_writes_no_file_and_a_lump_sum_is_his_total() {
    let dir = sample("mends");
    // The sample has no line in Division 5, Metals.
    let (good, said) = run(&dir, &["export", "subcontractor", "j.json", "none.csv", "--division", "5"]);
    assert!(!good && said.contains("no line in Division 5, Metals") && !dir.join("none.csv").exists(), "{said}");
    let text = std::fs::read_to_string(dir.join("r.csv")).unwrap();
    std::fs::write(dir.join("lump.csv"), format!("{text}Base bid:,\"$22,000.00\"\n")).unwrap();
    let said = ok(&dir, &["import", "bid", "j.json", "lump.csv", "--from", "Granite Concrete"]);
    assert!(said.contains("$22,000.00, their Total") && said.contains("one Total for the whole") && !said.contains("Not priced"), "{said}");
    let list = ok(&dir, &["bids", "j.json"]);
    assert!(!list.contains("not like for like") && list.contains("+$5,879.00"), "{list}");
}

/// Contract 440S1c (call 451): what the reading has no place for is said by `bids` and `show`; a Total of nothing alone is refused.
#[test]
fn what_is_not_read_is_said_by_the_list_and_a_total_of_nothing_is_refused() {
    let dir = sample("unread");
    with_total(&dir, "back.csv", "\"$22,000.00\"");
    let text = std::fs::read_to_string(dir.join("back.csv")).unwrap();
    std::fs::write(dir.join("back.csv"), format!("{text}Grand Total,\"$23,500.00\"\n")).unwrap();
    ok(&dir, &["import", "bid", "j.json", "back.csv", "--from", "Granite Concrete"]);
    let list = ok(&dir, &["bids", "j.json"]);
    let want = "1 thing on their sheet not read: Grand Total $23,500.00";
    assert!(list.contains("not like for like") && list.contains("$22,000.00") && list.contains(want) && !list.contains("$5,879.00"), "{list}");
    let at = list.find("(bid-").unwrap() + 1;
    let id = list[at..].split(')').next().unwrap();
    assert!(ok(&dir, &["show", "j.json", id]).contains(want));
    let before = std::fs::read(dir.join("j.json")).unwrap();
    with_total(&dir, "zero.csv", "0");
    let (good, said) = run(&dir, &["import", "bid", "j.json", "zero.csv", "--from", "Ames"]);
    assert!(!good && said.contains("nothing is filled in"), "{said}");
    assert_eq!(std::fs::read(dir.join("j.json")).unwrap(), before);
}

/// Contract 440S1d (call 454): what another tab of his workbook holds is said by `bids` and `show` and marks the bid; the
/// workbook as it was sent, with a Total on it, stands whole; what is never read is said once.
#[test]
fn another_tab_of_his_workbook_marks_the_bid() {
    use buildos_sheets::{xlsx, Cell, Tab};
    let dir = sample("tabs");
    ok(&dir, &["export", "subcontractor", "j.json", "r.xlsx", "--division", "3"]);
    let sent = buildos_sheets::read(&std::fs::read(dir.join("r.xlsx")).unwrap(), None).unwrap();
    // Each row at its own place: the empty rows between are put back.
    let mut rows: Vec<Vec<Cell>> = vec![vec![]; *sent.numbers.last().unwrap()];
    for (row, n) in sent.rows.iter().zip(&sent.numbers) {
        rows[n - 1] = row.iter().map(|c| c.parse().map(Cell::Number).unwrap_or_else(|_| Cell::Text(c.clone()))).collect();
    }
    let at = rows.iter().position(|r| r.first() == Some(&Cell::Text("Total".into()))).unwrap();
    rows[at] = vec![Cell::Text("Total".into()), Cell::Number(22000.0)];
    let tab = |name: &str, rows: Vec<Vec<Cell>>| Tab { name: name.into(), rows, head: 0, widths: vec![] };
    // Call 468 point 2: a comment on a cell is read now, and said.
    let says = "page footers and a tab's name are not read";
    let words = |w: &str| vec![Cell::Text(w.into())];
    for (more, want) in [(vec![], None), (vec![words("Excludes painting")], Some("tab Notes: Excludes painting")), (vec![words("By owner"), vec![], words("Permits"), words("Pumping")], Some("excludes: tab Notes: By owner; tab Notes: Permits; tab Notes: Pumping"))] {
        std::fs::write(dir.join("back.xlsx"), xlsx(&[tab("Scope", rows.clone()), tab("Notes", more)]).unwrap()).unwrap();
        let said = ok(&dir, &["import", "bid", "j.json", "back.xlsx", "--from", "Granite Concrete"]);
        assert_eq!(said.matches(says).count(), 1, "{said}");
        let list = ok(&dir, &["bids", "j.json"]);
        let id = &list[list.find("(bid-").unwrap() + 1..];
        let shown = ok(&dir, &["show", "j.json", &id[..id.find(')').unwrap()]]);
        match want {
            Some(want) => assert!([&said, &list, &shown].iter().all(|s| s.contains("not like for like") && s.contains(want)) && !list.contains("$5,879.00"), "{list}\n{shown}"),
            None => assert!(list.contains("+$5,879.00; Submitted") && !shown.contains("not like for like"), "{list}\n{shown}"),
        }
    }
}
