//! Call 538 (contract 538G) at the command line: `award` carries the bid in the price, `--beside` does not. The figures are in
//! `demos/awardcarried.md`. Every name and price is made up.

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

/// The house with the plumbing bid at one Total of `total` (where it is empty, none: one row is "excluded" and none is priced), and the bid's number.
fn house(tag: &str, total: &str) -> (PathBuf, String) {
    let dir = std::env::temp_dir().join(format!("buildos-538g-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    ok(&dir, &["sixteen", "j.json"]);
    ok(&dir, &["export", "subcontractor", "j.json", "pl.csv", "--system", "Plumbing"]);
    let sheet = std::fs::read_to_string(dir.join("pl.csv")).unwrap();
    assert!(sheet.contains("\nTotal,"));
    let back = sheet.replacen("\nTotal,", &format!("\nTotal,{total}"), 1);
    let back = if total.is_empty() { back.replacen("verify on site,,,", "verify on site,excluded,,", 1) } else { back };
    std::fs::write(dir.join("back.csv"), back).unwrap();
    ok(&dir, &["import", "bid", "j.json", "back.csv", "--from", "Test Pipe Co"]);
    let list = ok(&dir, &["bids", "j.json"]);
    let at = list.find("(bid-").unwrap() + 1;
    let bid = list[at..].split(')').next().unwrap().to_string();
    (dir, bid)
}

#[test]
fn award_carries_the_bid_and_decline_puts_our_figures_back() {
    let (dir, bid) = house("carried", "18500");
    let first = ok(&dir, &["estimate", "j.json"]);
    let said = ok(&dir, &["award", "j.json", &bid, "--status", "Known", "--source", "signed"]);
    assert!(said.contains("in the price: $18,500.00 in place of our ~$9,453.94, 96 lines"), "{said}");
    assert!(said.contains("the price was ~$468,909.98 and is ~$479,656.70"), "{said}");
    let is = ok(&dir, &["estimate", "j.json"]);
    assert!(is.contains("awarded, in the price: $18,500.00; our estimate ~$9,453.94") && is.contains("~$479,656.70"), "{is}");
    assert!(ok(&dir, &["estimate", "j.json", "by-item"]).contains("awarded, in the price: $18,500.00; our estimate ~$9,453.94"));
    ok(&dir, &["export", "page", "j.json", "pm.html", "--for", "pm"]);
    assert!(std::fs::read_to_string(dir.join("pm.html")).unwrap().contains("awarded, in the price: $18,500.00; our estimate ~$9,453.94"));
    let said = ok(&dir, &["decline", "j.json", &bid, "--status", "Known", "--source", "by phone"]);
    assert!(said.contains("the price was ~$479,656.70 and is ~$468,909.98"), "{said}");
    assert_eq!(ok(&dir, &["estimate", "j.json"]), first);
}

#[test]
fn beside_is_awards_alone_and_a_bid_with_no_figure_is_awarded_beside_only() {
    let (dir, bid) = house("beside", "");
    let before = std::fs::read(dir.join("j.json")).unwrap();
    let k = ["--status", "Known", "--source", "signed"];
    for (args, want) in [
        (vec!["award", "j.json", &bid, k[0], k[1], k[2], k[3]], "--beside"),
        (vec!["decline", "j.json", &bid, k[0], k[1], k[2], k[3], "--beside"], "decline takes a bid, --status and --source, not --beside"),
        (vec!["award", "j.json", &bid, k[0], k[1], k[2], k[3], "--beside", "--beside"], "--beside given twice"),
    ] {
        let (good, said) = run(&dir, &args);
        assert!(!good && said.contains(want), "{args:?}\n{said}");
        assert_eq!(std::fs::read(dir.join("j.json")).unwrap(), before);
    }
    let said = ok(&dir, &["award", "j.json", &bid, k[0], k[1], k[2], k[3], "--beside"]);
    // The water heater's row is "excluded": 9,453.94 less our 2,100.00 for it.
    assert!(said.contains("awarded, not in the price: no figure against our ~$7,353.94"), "{said}");
    assert!(said.contains("not in the bid: water heater: Set and connected"), "{said}");
}
