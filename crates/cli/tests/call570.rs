//! Call 570 (contract 542E point 6, the gap call 547 left): a window made another type where both types are priced as one assembly
//! is at the price of what it replaced, and the field's list asks its price. The cabin and its figures are made up.

use std::path::{Path, PathBuf};
use std::process::Command;

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("call570-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn does(dir: &Path, args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_buildos")).current_dir(dir).args(args).output().unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "{args:?}: {}", said.lines().take(3).collect::<Vec<_>>().join(" / "));
    said
}

fn made(dir: &Path, args: &[&str]) -> String {
    let with: Vec<&str> = args.iter().copied().chain(["--status", "Known", "--source", "made-up"]).collect();
    let said = does(dir, &with);
    let word = |w: &&str| w.rsplit_once('-').is_some_and(|(a, n)| a.chars().all(|c| c.is_ascii_lowercase()) && n.len() == 4 && n.bytes().all(|b| b.is_ascii_digit()));
    said.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).find(word).unwrap_or_else(|| panic!("no tag in {said}")).to_string()
}

#[test]
fn a_window_made_another_type_of_the_same_assembly_is_asked_its_price() {
    let dir = folder("gap");
    does(&dir, &["new", "j.json", "A made-up cabin"]);
    let level = made(&dir, &["level", "j.json", "Main", "--elevation", "0 ft", "--height", "8 ft"]);
    let outside = made(&dir, &["type", "j.json", "wall", "Outside, 6 in", "--thickness", "6 in"]);
    let wall = made(&dir, &["wall", "j.json", &level, &outside, "--points", "0,0 30,0", "--height", "8 ft"]);
    let casement = made(&dir, &["type", "j.json", "window", "Casement", "--width", "3 ft", "--height", "4 ft"]);
    made(&dir, &["type", "j.json", "window", "Picture", "--width", "6 ft", "--height", "4 ft"]);
    let window = made(&dir, &["window", "j.json", &wall, &casement, "--offset", "5 ft", "--sill", "3 ft"]);
    does(&dir, &["import", "assemblies", "j.json", "starter"]);
    does(&dir, &["set", "j.json", "Casement", "priced_as", "Window"]);
    does(&dir, &["set", "j.json", "Picture", "priced_as", "Window"]);
    does(&dir, &["set", "j.json", &window, "unit_cost", "900", "--line", "Window unit", "--status", "Known", "--source", "made-up quote"]);
    // Nothing to ask while it is what it was priced as.
    assert!(!does(&dir, &["vif", "j.json"]).contains("price it"));
    let said = does(&dir, &["set", "j.json", &window, "type", "Picture", "--status", "Known", "--source", "made-up"]);
    assert!(said.contains("priced as \"Window\", by its type"), "{said}");
    assert!(said.contains("1 thing is at the price of what it replaced") && said.contains("priced as the 3 ft x 4 ft it was; it is 6 ft x 4 ft now"), "{said}");
    let list = does(&dir, &["vif", "j.json"]);
    assert!(list.contains("1 item, ~$900.00 cost impact") && list.contains("Priced as Casement; now Picture: price it."), "{list}");
    // Priced again, the question is gone.
    does(&dir, &["set", "j.json", &window, "unit_cost", "1400", "--line", "Window unit", "--status", "Known", "--source", "made-up quote"]);
    assert!(!does(&dir, &["vif", "j.json"]).contains("price it"));
}

/// Contract 543M ruling 1, its last pairs: a wall's length that was read stands when the wall that meets it is read after.
#[test]
fn a_walls_length_that_was_read_stands_when_the_wall_it_meets_is_read() {
    let dir = folder("walls");
    let traced = |args: &[&str]| {
        let with: Vec<&str> = args.iter().copied().chain(["--status", "Assumed", "--source", "traced"]).collect();
        let said = does(&dir, &with);
        said.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).find(|w| w.starts_with("wall-") || w.starts_with("level-") || w.starts_with("type-")).unwrap_or_else(|| panic!("no tag in {said}")).to_string()
    };
    does(&dir, &["new", "j.json", "A made-up shed"]);
    let level = traced(&["level", "j.json", "Main", "--elevation", "0 ft", "--height", "8 ft"]);
    let outside = traced(&["type", "j.json", "wall", "Outside, 6 in", "--thickness", "6 in"]);
    let south = traced(&["wall", "j.json", &level, &outside, "--points", "0,0 20,0", "--height", "8 ft"]);
    let east = traced(&["wall", "j.json", &level, &outside, "--points", "20,0 20,12", "--height", "8 ft"]);
    let outside_length = |wall: &str| {
        let said = does(&dir, &["show", "j.json", wall]);
        said.lines().find(|l| l.contains("outside length")).unwrap_or_else(|| panic!("{said}")).split_whitespace().rev().nth(1).unwrap().to_string()
    };
    let said = does(&dir, &["measure", "j.json", &south, "wall line", "20 ft 4 in", "--source", "JM, tape"]);
    assert!(said.contains("wall line is 20' 4\" on its outside face, measured") && said.contains("its east end stays on wall 2"), "{said}");
    assert_eq!(outside_length(&south), "20.3333");
    let said = does(&dir, &["measure", "j.json", &east, "wall line", "12 ft 2 in", "--source", "JM, tape"]);
    assert!(said.contains("its south end stays on wall 1"), "{said}");
    assert_eq!((outside_length(&south), outside_length(&east)), ("20.3333".to_string(), "12.1667".to_string()), "both are what the tape read");
}
