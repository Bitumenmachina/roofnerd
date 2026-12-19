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

#[test]
fn u12_the_reply_of_import_prices_ends_with_the_job_cost() {
    let dir = sample("cost");
    typed(&dir, "Wall sheathing", "22.00");
    // 84 sheets x $0.60 = $50.40 on $358,885.22 (contract 410C).
    let said = ok(&dir, &[&["import", "prices", "j.json", "typed.csv"][..], &K[..]].concat());
    assert_eq!(last_line(&said), "  the job cost was $358,885.22 and is now $358,935.62", "{said}");
    // The same price set by its name says the same figures, in the same words.
    let dir2 = sample("set");
    let set = ok(&dir2, &[&["set", "j.json", "Wall sheathing", "price", "22.00"][..], &K[..]].concat());
    assert!(set.lines().any(|l| l == "the job cost was $358,885.22 and is now $358,935.62"), "{set}");
    // Brought in as a yard's: the job's own price stands, and the job cost is as it was.
    let dir3 = sample("yard");
    typed(&dir3, "Wall sheathing", "22.00");
    let said = ok(&dir3, &[&["import", "prices", "j.json", "typed.csv", "--supplier", "Cedar Flats Lumber (made up)"][..], &K[..]].concat());
    assert_eq!(last_line(&said), "  the job cost is as it was: $358,885.22", "{said}");
    // Nothing set: no line of the job cost.
    let said = ok(&dir, &[&["import", "prices", "j.json", "quote.csv"][..], &K[..]].concat());
    assert!(said.contains("  set: 0") && !said.contains("the job cost"), "{said}");
    for d in [dir, dir2, dir3] {
        let _ = std::fs::remove_dir_all(d);
    }
}
