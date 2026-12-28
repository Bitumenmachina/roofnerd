//! Call 433 (what the judge of the yard's rows found, points 1 and 2). A made-up job; every name and price is invented.
//!
//! D1. `set <job> <material> order ...` moves money with no price changed: the reply says the job cost before and
//!     after, and that the price is as it was. The sample whole house, assembled: its gypsum board is 7,270.4864 SF
//!     with its waste, bought at 32 SF/sheet for $14.20 a sheet: 227.2027 sheets. Said to be bought at 48 SF/sheet it
//!     is 151.4685 sheets, 75.7342 fewer, $1,075.44 less at the same $14.20 (each line to its own cent). Nothing else
//!     moves, so the job cost goes from $358,552.98 to $357,477.54 ($358,570.88 to $357,495.44 since contract 410D: the
//!     slab's yards and the roof's sheathing). Contract 464F (the board on the inside faces): 221.8487 sheets, 73.9496
//!     fewer at 48, so $358,498.75 to $357,448.70.
//! D11. An "ordered at" is shown in full: 9.4 gal of compound to 1,000 SF in 4.5 gal pails is 0.002088889 pail/SF,
//!     and 370 LF of tape to 1,000 SF in 250 LF rolls is 0.00148 roll/SF. Neither is shown cut to four places.

use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_buildos");
const K: [&str; 4] = ["--status", "Known", "--source", "the yard stocks 4 x 12 (made up)"];

fn ok(dir: &Path, args: &[&str]) -> String {
    let out = Command::new(BIN).current_dir(dir).args(args).output().unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(0), "{args:?}\n{said}");
    said
}

fn sample(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("buildos-433-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    ok(&dir, &["sixteen", "j.json", "--assembled"]);
    dir
}

#[test]
fn d1_an_order_changed_says_the_job_cost_before_and_after() {
    let dir = sample("d1");
    let mut args = vec!["set", "j.json", "Gypsum board", "order", "48 SF/sheet"];
    args.extend(K);
    let said = ok(&dir, &args);
    let lines: Vec<&str> = said.lines().collect();
    assert_eq!(lines[0], "set Gypsum board order = 48 SF/sheet (Known)", "{said}");
    // The board alone moves it, -$1,050.09 since contract 488F2 (26 lines: $3,150.38 less $2,100.29; -$1,050.05 on $355,097.22 before it); the job cost since contract 452B2 ($353,959.81 to $352,909.76 before it).
    assert_eq!(lines[1], "  the job cost was $355,347.19 and is now $354,297.10", "{said}");
    assert_eq!(lines[2], "  its price is as it was: check it is the price of what is now bought", "{said}");

    // Said again, nothing moves, and the price is not spoken of.
    let again = ok(&dir, &args);
    let lines: Vec<&str> = again.lines().collect();
    assert_eq!(lines[1], "  the job cost is as it was: $354,297.10", "{again}");
    assert!(!again.contains("its price is as it was"), "{again}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn d11_an_ordered_at_is_shown_in_full() {
    let dir = sample("d11");
    let said = ok(&dir, &["show", "j.json", "wall-0010"]);
    assert!(said.contains("order factor: Joint compound 2.088889 pails per 1,000 SF"), "{said}");
    assert!(said.contains("order factor: Joint tape 1.48 rolls per 1,000 SF"), "{said}");
    assert!(said.contains("order factor: Gypsum board, inside face 32 SF/sheet"), "{said}");
    assert!(!said.contains("0.0021 pail/SF") && !said.contains("0.0015 roll/SF"), "{said}");
    let _ = std::fs::remove_dir_all(&dir);
}
