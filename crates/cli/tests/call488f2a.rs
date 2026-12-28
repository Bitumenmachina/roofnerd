//! Contract 488F piece 2a (calls 511 and 515), at the command line. The figures are worked by hand in demos/outsidewalls.md. Made-up houses.

use std::path::{Path, PathBuf};
use std::process::Command;

const K: [&str; 4] = ["--status", "Known", "--source", "made-up plan"];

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

fn made(said: &str, stem: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for word in said.split(|c: char| !(c.is_alphanumeric() || c == '-')) {
        if word.strip_prefix(stem).is_some_and(|n| n.len() == 5 && n.starts_with('-')) && !found.iter().any(|f| f == word) {
            found.push(word.to_string());
        }
    }
    found
}

/// Four 6 in walls, 24 ft by 16 ft on their center lines, 9 ft high; a partition across at 12 ft; a 3 ft by 7 ft door, 21 SF, its
/// center 4 ft along the south wall; a room each side.
fn house(tag: &str) -> (PathBuf, String, Vec<String>) {
    let dir = std::env::temp_dir().join(format!("buildos-call488f2a-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    run(&dir, &["new", "j.json", "Outside walls (not a real job)"]);
    let level = made(&known(&dir, &["level", "j.json", "ground", "--elevation", "0 ft", "--height", "9 ft"]), "level").remove(0);
    let six = made(&known(&dir, &["type", "j.json", "wall", "wall 6 in", "--thickness", "6 in"]), "type").remove(0);
    let mut walls = made(&known(&dir, &["wall", "j.json", &level, &six, "--points", "0,0 24,0 24,16 0,16", "--closed", "--height", "9 ft"]), "wall");
    walls.extend(made(&known(&dir, &["wall", "j.json", &level, &six, "--points", "12,0 12,16", "--height", "9 ft"]), "wall"));
    let door = made(&known(&dir, &["type", "j.json", "door", "door 3 ft", "--width", "3 ft", "--height", "7 ft"]), "type").remove(0);
    known(&dir, &["door", "j.json", &walls[0], &door, "--offset", "4 ft", "--sill", "0 ft"]);
    known(&dir, &["room", "j.json", &level, "Kitchen", "--at", "6,8"]);
    known(&dir, &["room", "j.json", &level, "Living", "--at", "18,8"]);
    assert_eq!(walls.len(), 5);
    (dir, level, walls)
}

/// Point 6, the plan set: 24 ft + 2 x 3 in = 24'-6"; the partition's line stands 12'-3" from each end; the door's center, 4 ft along
/// the center line, is 4'-3" from the outside corner. The partition is on its own line, 16'-0".
#[test]
fn the_plan_set_dimensions_an_outside_wall_at_its_outside_face() {
    let (dir, level, walls) = house("sheet");
    let said = run(&dir, &["plan-set", "j.json", &level, "s.pdf", "--date", "2026-12-27", "--list"]);
    for want in [
        "overall: across 24'-6\", up the page 16'-6\"",
        &format!("{}  24'-6\"", walls[0]),
        &format!("{}  16'-6\"", walls[1]),
        &format!("{}  16'-0\"", walls[4]),
        "south, openings: 4'-3\" 20'-3\" (adds to 24'-6\")",
        "south, partitions: 12'-3\" 12'-3\" (adds to 24'-6\")",
        "south, overall: 24'-6\" (adds to 24'-6\")",
        "west, overall: 16'-6\" (adds to 16'-6\")",
        "OUTSIDE WALLS ARE TO OUTSIDE FACES, OTHERS TO THEIR LINES.",
        "lettering faults: 0",
    ] {
        assert!(said.contains(want), "{want}\n{said}");
    }
}

/// A sheet reads the walls on it: the east wall comes down and the house goes on 12 ft. As it stands the south wall is 24'-6" to its
/// two outside corners; as the work leaves it 24'-3", to where the new wall goes on, and 12'-3" more.
#[test]
fn a_sheet_reads_the_walls_that_are_on_it() {
    let (dir, level, walls) = house("sheets");
    known(&dir, &["mark", "j.json", &walls[1], "demolish"]);
    known(&dir, &["mark", "j.json", &walls[0], &walls[2], &walls[3], &walls[4], "existing"]);
    known(&dir, &["wall", "j.json", &level, "type-0003", "--points", "24,0 36,0 36,16 24,16", "--height", "9 ft"]);
    known(&dir, &["room-line", "j.json", &level, "--points", "24,0 24,16"]);
    let said = run(&dir, &["plan-set", "j.json", &level, "s.pdf", "--date", "2026-12-27", "--list"]);
    let pages: Vec<&str> = said.split("\npage ").skip(1).collect();
    assert_eq!(pages.len(), 3, "{said}");
    assert!(pages[0].contains(&format!("{}  24'-6\"", walls[0])) && pages[0].contains("overall: across 24'-6\", up the page 16'-6\""), "{}", pages[0]);
    assert!(pages[2].contains(&format!("{}  24'-3\"", walls[0])) && pages[2].contains("overall: across 36'-6\", up the page 16'-6\""), "{}", pages[2]);
}

/// Walls off square: each is dimensioned along its outside face, and the angle at a corner is between the walls' own lines, which meet
/// there (their outside faces end past it). A wing at 30 degrees: 180 - 30 = 150 at 30,0; 118 and 178 at the other two. South,
/// 30 ft + 3 in at the square corner + 0.25 tan 15 degrees (0.0670) = 30.3170 ft, 30'-3 13/16".
#[test]
fn the_angles_of_a_wing_are_between_the_walls_own_lines() {
    let (dir, _, _) = house("wing");
    run(&dir, &["new", "w.json", "Wing (not a real job)"]);
    let level = made(&known(&dir, &["level", "w.json", "ground", "--elevation", "0 ft", "--height", "9 ft"]), "level").remove(0);
    let six = made(&known(&dir, &["type", "w.json", "wall", "wall 6 in", "--thickness", "6 in"]), "type").remove(0);
    known(&dir, &["wall", "w.json", &level, &six, "--points", "0,0 30,0 47.3205,10 41.3205,20.3923 30,20 0,20", "--closed", "--height", "9 ft"]);
    let said = run(&dir, &["plan-set", "w.json", &level, "s.pdf", "--date", "2026-12-27", "--list"]);
    for want in ["angles: 3\n", ": 150°", ": 118°", ": 178°", "south, partitions: 30'-3 13/16\" (adds to 30'-3 13/16\")"] {
        assert!(said.contains(want), "{want}\n{said}");
    }
}

/// Point 6, the BIM file: the south wall 24.5 ft, 24.5 x 9 = 220.5 SF, less the door's 21 = 199.5; the partition 16 ft, 144 SF.
/// Since call 533 (contract 533F) these are under the program's own names, and the standard's are the bodies', each corner in one
/// wall and not two: 24.5, 16, 24 and 15.5 ft round (80 = 2 x (24 + 16)), the partition 16.
#[test]
fn the_bim_files_quantities_are_the_outside_faces() {
    let (dir, _, _) = house("bim");
    run(&dir, &["export", "ifc", "j.json", "s.ifc"]);
    let file = std::fs::read_to_string(dir.join("s.ifc")).unwrap();
    let every = |name: &str| -> Vec<f64> {
        let mut got: Vec<f64> = file.lines().filter(|l| l.contains(&format!("('{name}',")) && l.contains("IFCQUANTITY")).map(|l| l.split(",$,").nth(1).unwrap().split(',').next().unwrap().parse().unwrap()).collect();
        got.sort_by(f64::total_cmp);
        got
    };
    let both = |outside: &str, inside: &str| -> Vec<f64> {
        let mut all = [every(outside), every(inside)].concat();
        all.sort_by(f64::total_cmp);
        all
    };
    assert_eq!(both("Length, outside face", "Length, center line"), [16.0, 16.5, 16.5, 24.5, 24.5]);
    assert_eq!(both("Area, outside face", "Area, one face"), [144.0, 148.5, 148.5, 220.5, 220.5]);
    assert_eq!(both("Net area, outside face", "Net area, one face"), [144.0, 148.5, 148.5, 199.5, 220.5]);
    assert_eq!(every("Length"), [15.5, 16.0, 16.0, 24.0, 24.5]);
    assert_eq!(every("GrossSideArea"), [139.5, 144.0, 144.0, 216.0, 220.5]);
    assert_eq!(every("NetSideArea"), [139.5, 144.0, 144.0, 199.5, 216.0]);
}

/// Point 7: the Assumed and the Unknown counted are the rows of the list under them. An item 30 x 25 x 36 in set down once is one row.
#[test]
fn the_count_over_a_list_is_the_length_of_the_list() {
    let (dir, level, _) = house("count");
    std::fs::write(dir.join("i.csv"), "item,kind,width,width: how sure,width: where from,depth,depth: how sure,depth: where from,height,height: how sure,height: where from\nMade-up range,Equipment,30 in,Assumed,made-up,25 in,Assumed,made-up,36 in,Assumed,made-up\n").unwrap();
    run(&dir, &["import", "items", "j.json", "i.csv"]);
    let shown = run(&dir, &["show", "j.json"]);
    let item = made(shown.lines().find(|l| l.contains("Made-up range")).expect("the item"), "type").remove(0);
    known(&dir, &["place", "j.json", &level, &item, "--at", "4,3"]);
    let shown = run(&dir, &["show", "j.json"]);
    let counts = shown.lines().find(|l| l.contains(" Known, ") && l.ends_with(" Unknown")).unwrap();
    let n: Vec<usize> = counts.split(|c: char| !c.is_ascii_digit()).filter(|w| !w.is_empty()).map(|w| w.parse().unwrap()).collect();
    let list = shown.split("Flagged values:\n").nth(1).unwrap().lines().take_while(|l| l.starts_with("  ")).count();
    assert!(list > 0);
    assert_eq!(n[1] + n[2], list, "{counts}\n{shown}");
}

/// Point 8: the builder is on the materials to quote and on the page of each of the five; with none said, nothing holds a place for it.
#[test]
fn the_builder_is_named_on_what_the_yard_and_the_architect_are_sent() {
    let (dir, _, _) = house("builder");
    let name = "Example Homes";
    let out = |dir: &Path| {
        run(dir, &["export", "supplier", "j.json", "q.csv"]);
        let mut all = vec![std::fs::read_to_string(dir.join("q.csv")).unwrap().lines().next().unwrap().to_string()];
        for party in ["architect", "supplier", "owner", "subcontractor", "pm"] {
            run(dir, &["export", "page", "j.json", "p.html", "--for", party]);
            let page = std::fs::read_to_string(dir.join("p.html")).unwrap();
            let at = page.find("For the ").unwrap();
            all.push(page[at..].split('<').next().unwrap().to_string());
        }
        all
    };
    for said in out(&dir) {
        assert!(!said.to_lowercase().contains("from"), "{said}");
    }
    run(&dir, &["builder", "j.json", name]);
    for said in out(&dir) {
        assert!(said.contains(name), "{said}");
    }
}

/// Point 5 where it cannot be done: sides at two pitches are refused in one line and the job is untouched; with no overhang said
/// before, the eave line stays and it says so.
#[test]
fn an_overhang_that_cannot_move_the_eave_line_says_why() {
    let (dir, _, _) = house("eave");
    let roof = made(&known(&dir, &["roof", "j.json", "Main roof", "--points", "0,0 24,0 24,16 0,16", "--pitch", "6:12", "--eave-height", "8 ft 6 in", "--overhang", "1 ft"]), "roof").remove(0);
    known(&dir, &["set", "j.json", &roof, "edge:1", "8:12"]);
    let before = std::fs::read(dir.join("j.json")).unwrap();
    let (ok, said) = try_run(&dir, &[&["set", "j.json", &roof, "overhang", "2 ft"][..], &K[..]].concat());
    assert!(!ok && said.contains("the sides rise at 8:12 and 6:12"), "{said}");
    assert_eq!(std::fs::read(dir.join("j.json")).unwrap(), before);
    let (dir, _, _) = house("eave-none");
    let roof = made(&known(&dir, &["roof", "j.json", "Main roof", "--points", "-1,-1 25,-1 25,17 -1,17", "--pitch", "6:12", "--eave-height", "9 ft"]), "roof").remove(0);
    let said = known(&dir, &["set", "j.json", &roof, "overhang", "9 in"]);
    assert!(said.contains("The eave line stays where it is drawn"), "{said}");
}
