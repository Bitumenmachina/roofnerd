//! Contract 499M at the command line: what `place`, `import database` and `set` say of a mounting height. Everything is made up.

use std::path::{Path, PathBuf};
use std::process::Command;

fn run(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_buildos")).current_dir(dir).args(args).output().unwrap();
    (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

fn ok(dir: &Path, args: &[&str]) -> String {
    let (good, said) = run(dir, args);
    assert!(good, "{args:?}: {said}");
    said
}

fn made(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("buildos-499m-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("in")).unwrap();
    ok(&dir, &["new", "j.json", "Mounting heights (not a real job)"]);
    ok(&dir, &["import", "items", "j.json", "starter"]);
    ok(&dir, &["storey", "j.json", "Ground", "--elevation", "0 ft", "--height", "9 ft", "--status", "Known", "--source", "made-up plan"]);
    dir
}

fn bring(dir: &Path, row: &str) -> (bool, String) {
    std::fs::write(dir.join("in/mounting heights.csv"), format!("Drawn as,Hangs,How sure,Where from\n{row}\n")).unwrap();
    run(dir, &["import", "database", "j.json", "in"])
}

/// The one level of the job made above, after the starter's fifty-eight items.
const LEVEL: &str = "level-0059";

fn place(dir: &Path, item: &str) -> String {
    ok(dir, &["place", "j.json", LEVEL, item, "--at", "5,5", "--status", "Known", "--source", "walked it"])
}

#[test]
fn a_panel_too_tall_for_its_row_is_said_by_place_and_by_the_import() {
    let dir = made("tall");
    place(&dir, "Panelboard, 200 A");
    let (good, said) = bring(&dir, "panelboard,top 2 ft up,Known,made-up");
    assert!(good && said.contains("panelboard: 1 thing in the job is too tall to hang at top 2 ft up"), "{said}");
    let said = place(&dir, "Panelboard, 200 A");
    assert!(said.contains("too tall") && said.contains("on the floor") && said.trim().lines().count() == 1, "{said}");
    let path = said.split(':').next().unwrap().to_string();
    let shown = ok(&dir, &["show", "j.json", &path]);
    let height = shown.lines().find(|l| l.contains("height above its level")).unwrap();
    // `show` marks what is Assumed; where it came from is in the job.
    assert!(height.trim().starts_with('~') && height.contains("0 ft") && !height.contains("(walked it)"), "{height}");
    let saved = std::fs::read_to_string(dir.join("j.json")).unwrap();
    assert_eq!(saved.matches("set on the floor: 2' 6\\\" high is too tall for its mounting height (panelboard, top 2 ft up)").count(), 1);
}

#[test]
fn a_things_height_set_is_told_how_to_measure_it_and_that_works() {
    let dir = made("set");
    let path = place(&dir, "Switch").split(':').next().unwrap().to_string();
    let (good, said) = run(&dir, &["set", "j.json", &path, "offset", "6 ft", "--status", "Assumed", "--source", "made-up"]);
    assert!(!good && said.contains("\"height above its level\"") && !said.contains("wbs"), "{said}");
    ok(&dir, &["measure", "j.json", &path, "height above its level", "6 ft", "--source", "made-up"]);
}

#[test]
fn a_name_that_is_no_item_and_no_kind_refuses_the_table_in_three_lines() {
    let dir = made("neither");
    let (good, said) = bring(&dir, "counter receptacle,center 42 in AFF,Assumed,made-up");
    assert!(!good && said.contains("nor an item in this job") && !said.contains("shower base"), "{said}");
}
