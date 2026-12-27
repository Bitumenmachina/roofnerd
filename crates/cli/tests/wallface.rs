//! `buildos wall --face` (contract 452C3): what the verb says it laid, what it refuses, and what the verb list says of
//! the points. The figures are worked by hand in `demos/wallface.md`. A made-up house.

use std::path::{Path, PathBuf};
use std::process::Command;

const K: [&str; 4] = ["--status", "Known", "--source", "made-up plan"];

fn run(dir: &Path, args: &[&str]) -> (Option<i32>, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_buildos")).current_dir(dir).args(args).output().unwrap();
    (out.status.code(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

fn made(dir: &Path, args: &[&str]) -> String {
    let (code, said) = run(dir, &[args, &K[..]].concat());
    assert_eq!(code, Some(0), "{args:?}\n{said}");
    said.split(':').next().unwrap().to_string()
}

fn job(tag: &str) -> (PathBuf, String, String) {
    let dir = std::env::temp_dir().join(format!("buildos-wallface-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    assert_eq!(run(&dir, &["new", "j.json", "Walls by a face (not a real job)"]).0, Some(0));
    let level = made(&dir, &["level", "j.json", "ground", "--elevation", "0 ft", "--height", "9 ft"]);
    let six = made(&dir, &["type", "j.json", "wall", "wall 6 in", "--thickness", "6 in"]);
    (dir, level, six)
}

#[test]
fn the_verb_says_each_walls_length_on_its_face_and_on_its_center_line() {
    let (dir, level, six) = job("says");
    let base = ["wall", "j.json", &level, &six, "--points", "0,0 40,0 40,28 0,28", "--closed", "--height", "9 ft"];
    let (code, said) = run(&dir, &[&base[..], &["--face", "outside"], &K[..]].concat());
    assert_eq!(code, Some(0), "{said}");
    let lines: Vec<&str> = said.lines().collect();
    assert!(lines[0].starts_with("4 walls: wall-"), "{said}");
    assert_eq!(lines[1], "  wall 1: 40 ft on its outside face, 39 ft 6 in on its center line", "{said}");
    assert_eq!(lines[4], "  wall 4: 28 ft on its outside face, 27 ft 6 in on its center line", "{said}");
    // With no face said, the one length: its points are its center line.
    let (dir, level, six) = job("bare");
    let (code, said) = run(&dir, &[&["wall", "j.json", &level, &six, "--points", "0,0 20,0", "--height", "9 ft"][..], &K[..]].concat());
    assert_eq!(code, Some(0), "{said}");
    assert_eq!(said.lines().nth(1), Some("  wall 1: 20 ft on its center line"), "{said}");
}

#[test]
fn a_side_or_a_face_that_does_not_fit_the_run_is_refused_in_one_line() {
    let (dir, level, six) = job("refused");
    let before = std::fs::read(dir.join("j.json")).unwrap();
    for (points, more, words) in [
        ("0,0 20,0 20,10", &["--face", "outside"][..], "--side left or --side right"),
        ("0,0 20,0 20,10", &["--closed", "--face", "inside", "--side", "left"][..], "--side is for an open run"),
        ("0,0 20,0", &["--side", "left"][..], "--side goes with --face"),
        ("0,0 20,0", &["--face", "front"][..], "outside, inside or center"),
        ("0,0 20,0", &["--face", "outside", "--side", "north"][..], "left or right"),
    ] {
        let (code, said) = run(&dir, &[&["wall", "j.json", &level, &six, "--points", points, "--height", "9 ft"][..], more, &K[..]].concat());
        assert!(code != Some(0) && said.contains(words) && said.trim_end().lines().count() == 1, "{more:?}: {said}");
        assert_eq!(std::fs::read(dir.join("j.json")).unwrap(), before);
    }
}

#[test]
fn the_verb_list_says_which_line_a_walls_points_are_on() {
    let dir = std::env::temp_dir();
    let (_, list) = run(&dir, &[]);
    let wall = list.lines().find(|l| l.trim_start().starts_with("buildos wall <file>")).unwrap();
    assert!(wall.contains("[--face outside|inside|center] [--side left|right]"), "{wall}");
    // The note stands with the verb's own lines (contract 465W3): `buildos wall` with nothing after it prints them.
    let (_, own) = run(&dir, &["wall"]);
    assert!(own.contains("[--face outside|inside|center] [--side left|right]") && own.contains("center line unless --face"), "{own}");
}

#[test]
fn a_type_of_an_assemblys_name_is_named_where_it_shuts_the_starter_out() {
    let (dir, _, _) = job("name");
    let slab = made(&dir, &["type", "j.json", "floor", "Slab on grade, 4 in", "--thickness", "4 in"]);
    let before = std::fs::read(dir.join("j.json")).unwrap();
    let (code, said) = run(&dir, &["import", "assemblies", "j.json", "starter"]);
    assert!(code != Some(0) && said.contains(&format!("\"Slab on grade, 4 in\" is the job's floor type ({slab}): rename one of them")), "{said}");
    assert_eq!(std::fs::read(dir.join("j.json")).unwrap(), before);
}
