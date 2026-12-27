//! Contract 499O: the words of carrying, of an allowance put on every wall at once, and of the page's last two rows, as
//! a person at the command line reads them. Every figure is made up.

use std::path::{Path, PathBuf};
use std::process::Command;

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("call499o-{name}-{}", std::process::id()));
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

#[test]
fn an_allowance_on_every_wall_is_answered_in_a_builders_words() {
    let dir = folder("walls");
    does(&dir, &["house", "j.json"]);
    let was = std::fs::read(dir.join("j.json")).unwrap();
    for args in [vec!["walls", "allowance", "24"], vec!["walls", "allowance", "24", "--status", "Known", "--source", "made-up"], vec!["walls", "allowance"], vec!["walls", "allowance", "off"]] {
        let (ok, said) = run(&dir, &[&["set", "j.json"][..], &args[..]].concat());
        assert!(!ok, "{args:?}: {said}");
        assert!(said.contains("an allowance is put on one wall at a time"), "{args:?}: {said}");
        assert!(said.contains("buildos set j.json wall-") && said.lines().count() <= 3, "{args:?}: {said}");
        assert!(!said.contains("--status is required") && !said.contains("--status: Known") && !said.contains("usage"), "{args:?}: {said}");
    }
    assert!(std::fs::read(dir.join("j.json")).unwrap() == was, "the job was changed");
}

#[test]
fn carry_with_nothing_after_it_says_what_is_missing() {
    let dir = folder("carry");
    does(&dir, &["house", "j.json"]);
    for thing in ["walls", "wall-0010"] {
        let (ok, said) = run(&dir, &["set", "j.json", thing, "carry"]);
        assert!(!ok);
        assert!(said.contains("carry takes lines or allowance after it: what carries"), "{said}");
        assert_eq!(said.lines().count(), 1, "not the whole usage: {said}");
    }
}

/// The allowance typed with the words the refusal gives is taken.
#[test]
fn the_way_the_refusal_gives_is_a_way() {
    let dir = folder("way");
    does(&dir, &["house", "j.json"]);
    let (_, said) = run(&dir, &["set", "j.json", "walls", "allowance", "24"]);
    let at = said.find("buildos set j.json ").unwrap_or_else(|| panic!("{said}"));
    let wall = said[at..].split_whitespace().nth(3).unwrap();
    let done = does(&dir, &["set", "j.json", wall, "allowance", "24", "--status", "Known", "--source", "made-up"]);
    assert!(done.contains("allowance"), "{done}");
}

#[test]
fn the_estimate_names_an_allowance_left_out_and_counts_the_one_carried() {
    let dir = folder("rooms");
    does(&dir, &["sixteen", "j.json"]);
    // The living room's allowance has its area. The utility's does not once the wet wall round it is to come down.
    for room in ["room-0039", "room-0042"] {
        does(&dir, &["set", "j.json", room, "allowance", "10", "--status", "Known", "--source", "made-up"]);
    }
    does(&dir, &["mark", "j.json", "wall-0017", "demolish", "--keep", "--status", "Known", "--source", "made-up"]);
    let said = does(&dir, &["estimate", "j.json"]);
    // The two rooms are one space now, so the utility has no area of its own; both rooms carry lines too.
    assert!(said.contains("? utility's allowance: it has no floor area: "), "{said}");
    assert!(said.contains("taken on it: 1 allowance\n") && said.contains("lines and 1 allowance\n") && said.contains("1 thing carried at an allowance\n"), "{said}");
    for not in ["room-0042: its allowance", "floor_area has no", "2 things carried at an allowance", "2 allowances"] {
        assert!(!said.contains(not), "{not}: {said}");
    }
}
