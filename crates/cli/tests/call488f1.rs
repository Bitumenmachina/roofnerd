//! What the saved job gains and what is read of it (contract 488F, piece 1; call 505), at the command line. The figures are
//! worked by hand in `demos/onewall.md` and `demos/roofmeets.md`. Made-up houses.

use std::path::{Path, PathBuf};
use std::process::Command;

const A: [&str; 4] = ["--status", "Assumed", "--source", "made-up plan"];
const K: [&str; 4] = ["--status", "Known", "--source", "made-up plan"];
const BOX: &str = "0,0 24,0 24,16 0,16";

fn try_run(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_buildos")).current_dir(dir).args(args).output().unwrap();
    (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

fn run(dir: &Path, args: &[&str]) -> String {
    let (ok, said) = try_run(dir, args);
    assert!(ok, "{args:?}\n{said}");
    said
}

fn known(dir: &Path, args: &[&str]) -> String {
    run(dir, &[args, &K[..]].concat())
}

/// The paths a reply names, of this kind, in its order.
fn paths(said: &str, stem: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for word in said.split(|c: char| !(c.is_alphanumeric() || c == '-')) {
        if word.strip_prefix(stem).and_then(|n| n.strip_prefix('-')).is_some_and(|n| n.len() >= 4 && n.chars().all(|c| c.is_ascii_digit())) && !found.iter().any(|f| f == word) {
            found.push(word.to_string());
        }
    }
    found
}

struct House {
    dir: PathBuf,
    level: String,
    walls: Vec<String>,
}

/// 24 ft by 16 ft to the outside faces, 9 ft high, 6 in walls; a 4 in partition across at 12 ft; two rooms.
fn house(tag: &str) -> House {
    let dir = std::env::temp_dir().join(format!("buildos-call488f1-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    run(&dir, &["new", "j.json", "One wall, one figure (not a real job)"]);
    let level = paths(&known(&dir, &["level", "j.json", "ground", "--elevation", "0 ft", "--height", "9 ft"]), "level").remove(0);
    let six = paths(&known(&dir, &["type", "j.json", "wall", "wall 6 in", "--thickness", "6 in"]), "type").remove(0);
    let four = paths(&known(&dir, &["type", "j.json", "wall", "partition 4 in", "--thickness", "4 in"]), "type").remove(0);
    let mut walls = paths(&known(&dir, &["wall", "j.json", &level, &six, "--points", BOX, "--closed", "--height", "9 ft", "--face", "outside"]), "wall");
    walls.extend(paths(&known(&dir, &["wall", "j.json", &level, &four, "--points", "12,0.5 12,15.5", "--height", "9 ft"]), "wall"));
    known(&dir, &["room", "j.json", &level, "Kitchen", "--at", "6,8"]);
    known(&dir, &["room", "j.json", &level, "Living", "--at", "18,8"]);
    assert_eq!(walls.len(), 5);
    House { dir, level, walls }
}

fn roof(h: &House, eave: &str, more: &[&str]) -> String {
    run(&h.dir, &[&["roof", "j.json", "Main roof", "--points", BOX, "--pitch", "6:12", "--eave-height", eave][..], more, &A[..]].concat())
}

fn saved(dir: &Path) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(dir.join("j.json")).unwrap()).unwrap()
}

fn footprint(dir: &Path) -> serde_json::Value {
    saved(dir)["data"].as_array().unwrap().iter().find_map(|e| e["attributes"].get("pl::footprint").cloned()).unwrap()
}

// ---------------------------------------------------------------- 1 and 2: the overhang and the height above plate

#[test]
fn the_overhang_is_a_value_of_its_own() {
    let h = house("over");
    let made = roof(&h, "8 ft 6 in", &["--overhang", "1 ft"]);
    let path = paths(&made, "roof").remove(0);
    let f = footprint(&h.dir);
    assert_eq!((&f["overhang"]["value"], &f["overhang"]["unit"], &f["overhang"]["status"]), (&serde_json::json!(1.0), &serde_json::json!("ft"), &serde_json::json!("Assumed")));
    assert!(f.get("height_above_plate").is_none(), "none said is not written: {f}");
    assert!(run(&h.dir, &["show", "j.json", &path]).contains("~ overhang"));
    // Typed over, with its status; and one that is no length is refused.
    known(&h.dir, &["set", "j.json", &path, "overhang", "5 ft"]);
    assert_eq!(footprint(&h.dir)["overhang"]["status"], "Known");
    for bad in ["-1 ft", "12"] {
        let before = std::fs::read(h.dir.join("j.json")).unwrap();
        assert!(!try_run(&h.dir, &[&["set", "j.json", &path, "overhang", bad][..], &K[..]].concat()).0, "{bad}");
        assert_eq!(std::fs::read(h.dir.join("j.json")).unwrap(), before);
    }
    // With none said there is no field.
    let h = house("none");
    roof(&h, "9 ft", &[]);
    assert!(footprint(&h.dir).get("overhang").is_none());
}

#[test]
fn a_roof_meets_its_walls_at_their_outside_face() {
    // 6:12 for 1 ft: 6 in. The eave's edge at 8 ft 6 in is 9 ft over the face.
    let h = house("meets");
    let path = paths(&roof(&h, "8 ft 6 in", &["--overhang", "1 ft"]), "roof").remove(0);
    assert!(!run(&h.dir, &["vif", "j.json"]).contains("walls' top"));
    known(&h.dir, &["set", "j.json", &path, "eave_height", "9 ft"]);
    let list = run(&h.dir, &["vif", "j.json"]);
    assert!(list.contains("roof 6 in above the walls' top: 9 ft 6 in at the outside face, top at 9 ft"), "{list}");
    // 6 in above plate said: it meets.
    run(&h.dir, &["measure", "j.json", &path, "height above plate", "6 in", "--source", "made-up tape"]);
    assert!(!run(&h.dir, &["vif", "j.json"]).contains("walls' top"));
    assert_eq!(footprint(&h.dir)["height_above_plate"]["status"], "Known");
    known(&h.dir, &["set", "j.json", &path, "height_above_plate", "2 in"]);
    let list = run(&h.dir, &["vif", "j.json"]);
    assert!(list.contains("roof 4 in above the walls' top plus 2 in above plate: 9 ft 6 in at the outside face, top at 9 ft"), "{list}");
    assert!(run(&h.dir, &["show", "j.json", &path]).contains("height above plate"));
    // Said as it is drawn.
    let h = house("said");
    roof(&h, "8 ft 9 in", &["--overhang", "1 ft", "--height-above-plate", "3 in"]);
    assert!(!run(&h.dir, &["vif", "j.json"]).contains("walls' top"));
    assert_eq!(footprint(&h.dir)["height_above_plate"]["value"], 3.0);
}

#[test]
fn the_sample_house_roof_meets_its_walls() {
    let dir = house("sample").dir;
    run(&dir, &["house", "h.json"]);
    let list = run(&dir, &["vif", "h.json"]);
    assert!(!list.contains("walls' top") && !list.contains("at the outside face"), "{list}");
    // 19 ft of wall less 0.75 ft at 6:12, 4 1/2 in.
    assert!(run(&dir, &["show", "h.json"]).lines().any(|l| l.contains("eave height") && l.contains("18.625 ft")));
}

// ---------------------------------------------------------------- 4: the builder

#[test]
fn the_builder_is_held_and_said_where_a_price_is() {
    let h = house("builder");
    run(&h.dir, &["line", "j.json", &h.walls[0], "Siding", "outside_net_area", "--cost-type", "subcontract", "--division", "7"]);
    let page = |h: &House, who: &str| {
        run(&h.dir, &["export", "page", "j.json", "p.html", "--for", who]);
        std::fs::read_to_string(h.dir.join("p.html")).unwrap()
    };
    let name = "Example Homes (made up)";
    assert!(!page(&h, "owner").contains("Builder"));
    let before = std::fs::read(h.dir.join("j.json")).unwrap();
    assert!(run(&h.dir, &["builder", "j.json"]).contains("No builder said"));
    run(&h.dir, &["builder", "j.json", name]);
    assert_eq!(saved(&h.dir)["header"]["builder"], name);
    assert!(run(&h.dir, &["builder", "j.json"]).contains(name));
    assert!(page(&h, "owner").contains(name));
    assert!(run(&h.dir, &["proposal", "j.json"]).contains(name));
    for lens in ["subcontractor", "pm"] {
        run(&h.dir, &["export", lens, "j.json", "l.csv"]);
        let sheet = std::fs::read_to_string(h.dir.join("l.csv")).unwrap();
        assert!(sheet.lines().next().unwrap().contains(name), "{lens}: {sheet}");
    }
    // A copy carries it.
    run(&h.dir, &["copy", "j.json", "c.json", "--for", "The plumber"]);
    assert!(run(&h.dir, &["builder", "c.json"]).contains(name));
    // Taken away, the job is as it was.
    run(&h.dir, &["builder", "j.json", "none"]);
    assert_eq!(std::fs::read(h.dir.join("j.json")).unwrap(), before);
    for lens in ["subcontractor", "pm"] {
        run(&h.dir, &["export", lens, "j.json", "l.csv"]);
        assert!(!std::fs::read_to_string(h.dir.join("l.csv")).unwrap().contains("Builder"), "{lens}");
    }
}

// ---------------------------------------------------------------- 5: a room's clear size

#[test]
fn a_room_that_is_a_rectangle_gives_its_clear_width_and_depth() {
    // 24 ft less two 6 in walls and the 4 in partition is 22 ft 8 in, half of it 11 ft 4 in; 16 ft less 1 ft is 15 ft.
    let h = house("rooms");
    assert!(run(&h.dir, &["show", "j.json"]).contains("clear size: 11 ft 4 in × 15 ft"));
    let takeoff = run(&h.dir, &["takeoff", "j.json"]);
    assert!(takeoff.contains("Kitchen: 11 ft 4 in × 15 ft clear") && takeoff.contains("Living: 11 ft 4 in × 15 ft clear"), "{takeoff}");
    // An L has none and says so.
    let ell = house("ell");
    let six = paths(&run(&ell.dir, &["show", "j.json", &ell.walls[0]]), "type").remove(0);
    let up = paths(&known(&ell.dir, &["level", "j.json", "second", "--elevation", "10 ft", "--height", "9 ft"]), "level").remove(0);
    known(&ell.dir, &["wall", "j.json", &up, &six, "--points", "0,0 40,0 40,20 20,20 20,34 0,34", "--closed", "--height", "9 ft", "--face", "outside"]);
    known(&ell.dir, &["room", "j.json", &up, "Den", "--at", "5,5"]);
    assert!(run(&ell.dir, &["takeoff", "j.json"]).contains("Den: no clear size, not a rectangle"));
}

// ---------------------------------------------------------------- 6: one row for an item's size

#[test]
fn an_items_size_is_flagged_once() {
    let h = house("items");
    std::fs::write(h.dir.join("i.csv"), "item,kind,width,width: how sure,width: where from,depth,depth: how sure,depth: where from,height,height: how sure,height: where from\nMade-up range,Equipment,30 in,Assumed,made-up,25 in,Assumed,made-up,36 in,Assumed,made-up\n").unwrap();
    run(&h.dir, &["import", "items", "j.json", "i.csv"]);
    let listed = run(&h.dir, &["show", "j.json"]);
    let item = paths(listed.lines().find(|l| l.contains("Made-up range")).expect("the item"), "type").remove(0);
    known(&h.dir, &["place", "j.json", &h.level, &item, "--at", "4,3"]);
    let shown = run(&h.dir, &["show", "j.json"]);
    let flagged = shown.split("Flagged values:").nth(1).unwrap();
    let sizes: Vec<&str> = flagged.lines().filter(|l| l.contains("ade-up range") && ["size:", "width:", "depth:", "height:"].iter().any(|w| l.contains(w)) && !l.contains("follows from")).collect();
    assert_eq!(sizes.len(), 1, "{sizes:#?}");
    assert!(sizes[0].contains("30 × 25 × 36 in"), "{sizes:#?}");
}

// ---------------------------------------------------------------- 7: a name that is taken

#[test]
fn a_name_in_use_says_what_has_it() {
    let h = house("names");
    let up = paths(&known(&h.dir, &["level", "j.json", "roof", "--elevation", "9 ft", "--height", "8 ft"]), "level").remove(0);
    let before = std::fs::read(h.dir.join("j.json")).unwrap();
    let (ok, said) = try_run(&h.dir, &[&["roof", "j.json", "roof", "--points", BOX, "--pitch", "6:12", "--eave-height", "9 ft"][..], &A[..]].concat());
    assert!(!ok && said.contains(&format!("\"roof\" is the job's level ({up})")) && said.trim().lines().count() == 1, "{said}");
    assert_eq!(std::fs::read(h.dir.join("j.json")).unwrap(), before);
    let made = paths(&roof(&h, "9 ft", &[]), "roof").remove(0);
    let (ok, said) = try_run(&h.dir, &[&["level", "j.json", "Main roof", "--elevation", "18 ft", "--height", "8 ft"][..], &K[..]].concat());
    assert!(!ok && said.contains(&format!("\"Main roof\" is the job's roof ({made})")), "{said}");
}

// ---------------------------------------------------------------- 8: one wall, one figure

#[test]
fn the_takeoff_reads_an_outside_wall_at_its_outside_face() {
    // Outside 2 x (24 + 16) = 80 LF; the partition 15 LF. 95 LF, x 9 ft = 855 SF.
    let h = house("wall");
    let said = run(&h.dir, &["takeoff", "j.json"]);
    for want in ["95.00 LF", "855.00 SF", "of them wall 6 in: 4 walls, 80.00 LF; face 720.00 SF; net 720.00 SF, outside face", "of them partition 4 in: 1 wall, 15.00 LF; face 135.00 SF; net 135.00 SF, one face", "outside walls at the outside face, partitions one face"] {
        assert!(said.contains(want), "{want}\n{said}");
    }
    // The center line's figures stay and are named so.
    let shown = run(&h.dir, &["show", "j.json", &h.walls[0]]);
    assert!(shown.lines().any(|l| l.contains("plan length") && l.contains("23.5 LF") && l.contains("center line")), "{shown}");
}
