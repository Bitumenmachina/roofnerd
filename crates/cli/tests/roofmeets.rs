//! `buildos roof --overhang` (contract 487R2): the roof it makes, what it says and what it refuses. The figures are worked by
//! hand in `demos/roofmeets.md`; the window's Roof tool is held to the same ones in the window's own crate. A made-up house.

use std::path::{Path, PathBuf};
use std::process::Command;

const K: [&str; 4] = ["--status", "Known", "--source", "made-up plan"];

fn run(dir: &Path, args: &[&str]) -> (Option<i32>, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_buildos")).current_dir(dir).args(args).output().unwrap();
    (out.status.code(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

fn done(dir: &Path, args: &[&str]) -> String {
    let (code, said) = run(dir, &[args, &K[..]].concat());
    assert_eq!(code, Some(0), "{args:?}\n{said}");
    said
}

fn walled(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("buildos-roofmeets-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    assert_eq!(run(&dir, &["new", "j.json", "A roof and its walls (not a real job)"]).0, Some(0));
    let first = |said: String| said.split(':').next().unwrap().to_string();
    let level = first(done(&dir, &["level", "j.json", "ground", "--elevation", "0 ft", "--height", "9 ft"]));
    let six = first(done(&dir, &["type", "j.json", "wall", "wall 6 in", "--thickness", "6 in"]));
    done(&dir, &["wall", "j.json", &level, &six, "--points", "0,0 24,0 24,16 0,16", "--closed", "--height", "9 ft", "--face", "outside"]);
    dir
}

fn roof<'a>(points: &'a str, more: &[&'a str]) -> Vec<&'a str> {
    [&["roof", "j.json", "Main roof", "--points", points, "--pitch", "6:12", "--eave-height", "9 ft"][..], more].concat()
}

/// The roof's figures, kind by kind, to a hundredth, off the saved job.
fn figures(dir: &Path) -> Vec<(&'static str, f64)> {
    let job: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join("j.json")).unwrap()).unwrap();
    [("RoofPlane", "plan_area"), ("RoofPlane", "surface_area"), ("Eave", "true_length"), ("Ridge", "true_length"), ("Hip", "true_length")]
        .map(|(kind, name)| {
            let sum: f64 = job["data"].as_array().unwrap().iter().filter(|e| e["attributes"]["pl::class"] == kind).map(|e| e["attributes"]["pl::measure"][name]["value"].as_f64().unwrap()).sum();
            (name, (sum * 100.0).round() / 100.0)
        })
        .to_vec()
}

#[test]
fn a_roof_with_an_overhang_is_the_one_worked_by_hand() {
    let hand = vec![("plan_area", 468.0), ("surface_area", 523.24), ("true_length", 88.0), ("true_length", 8.0), ("true_length", 54.0)];
    let dir = walled("hand");
    let said = done(&dir, &roof("0,0 24,0 24,16 0,16", &["--overhang", "1 ft"]));
    assert!(said.contains("  overhang 1 ft from the walls' outside face"), "{said}");
    assert_eq!(figures(&dir), hand);
    // The eave line itself, with no overhang said, as the verb always took it.
    let dir = walled("line");
    let said = done(&dir, &roof("-1,-1 25,-1 25,17 -1,17", &[]));
    assert!(!said.contains("overhang"), "{said}");
    assert_eq!(figures(&dir), hand);
}

#[test]
fn an_overhang_that_is_no_length_is_refused_and_the_file_is_left() {
    let dir = walled("refused");
    let before = std::fs::read(dir.join("j.json")).unwrap();
    for (over, words) in [("12", "12 ft or 12 in"), ("-1 ft", "overhang")] {
        let (code, said) = run(&dir, &[&roof("0,0 24,0 24,16 0,16", &["--overhang", over])[..], &K[..]].concat());
        assert!(code != Some(0) && said.contains(words), "{over}: {said}");
        assert_eq!(std::fs::read(dir.join("j.json")).unwrap(), before);
    }
    let (_, usage) = run(&dir, &["help"]);
    assert!(usage.contains("--overhang"), "{usage}");
}
