//! Call 233 at the command line (contract 233M): the sample whole house does not move, and the new shapes and items show in the words a
//! person reads. Everything is made up.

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

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("buildos-233-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn sum(text: &[u8]) -> String {
    use std::io::Write;
    let mut child = Command::new("sha256sum").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(text).unwrap();
    String::from_utf8_lossy(&child.wait_with_output().unwrap().stdout)[..16].to_string()
}

/// The sample whole house, its estimate, its clash list and its verify-in-field list: held to the sums of copies made before call 233.
/// The verify list's was 14bd89dcaf5908e3 before call 462 loop 5: its five findings are now under its head, and no question of it moved.
#[test]
fn the_sample_whole_house_and_what_is_said_of_it_are_what_they_were() {
    let dir = folder("sample");
    ok(&dir, &["sixteen", "h.json"]);
    assert_eq!(sum(&std::fs::read(dir.join("h.json")).unwrap()), "3c22b2aa849db36e");
    // The verify list: e199695a562ab455 before call 477 point 3 (the findings print after the questions; the same lines, in another order).
    // The list was f2f9e668a7bb0a34 before call 485: its nine doors are each asked their hand, and no other row moved.
    // Joined: the verify list is 3f7245a43711f4d0 with both call 485 (nine doors asked their hand: 24a2db0e530cee92 alone) and contract
    // 482E (its dollars marked: 30db99b6e6222556 alone) in it; with the `~` taken off the dollars it is 24a2db0e530cee92 to the letter.
    // Contract 482E: the estimate's f4e624b8646cd803 and the verify list's f2f9e668a7bb0a34 before it. The estimate moved by the `~` and `?`
    // of 86 lines on things not Known and of the totals over them and the line that says $20,146.70 rests on them, and by nothing else (demos/linesure.md 2b holds the rest); the verify
    // list by the same mark on its dollars, and by no word. Clashes did not move.
    // Joined over 464F and 452B2, the estimate is 9cad1d90dcab7a82 (a725434ae45676b0 before contract 482E).
    // Call 490 (contract 490C), joined over the above: the clash list was b5f7aca26cc3bb20 and each of its lines gained where it is,
    // nothing else; the verify list was 3f7245a43711f4d0 and one line moved, the riser and the vent at 20 ft up, from "on first floor"
    // to "on second floor". The estimate did not move.
    // Contract 465W3 (the replies in the trade's words): the estimate was 9cad1d90dcab7a82, the clash list 1f538a7c93fc60cd, the verify list
    // c4ae422e48e9670a. Read line by line against those: every figure of the estimate's 719 lines is as it was; the two lists moved in words,
    // and an overlap said in hundredths of an inch is said in sixteenths, as a tape reads.
    // Contract 538F: the estimate was e36b663604ce8868; it gained one line, "Receptacles: 2 drawn and priced; the rooms' rule counts 50".
    // Contract 543K: the estimate was bd41f4b088fdafc9; the headings of 44 things whose name both floors have gained their level, nothing else.
    // Call 550: the verify list was 31761493477b3f84. Its head moved from $26,766.89 on 80 lines to $30,546.20 on 116, and six types' rows
    // from "no cost impact" to their dollars; sorted, every other line of the 157 is as it was.
    // Call 566: the verify list was 630a31f0a829e403. Each of its 93 rows has a line under it that says where; no line it had moved.
    // Call 565: the estimate was bf6035be8751c2f8. One line of its recap, "$20,034.20 of it Assumed", is two: "$19,868.90 of it Assumed"
    // and "$165.30 of it Unknown"; no other line of it moved.
    // Call 564: the verify list was e72c946edf9c535d. Its head moved to $29,586.20 on 108 lines and nine doors' rows to their unit and
    // hardware ($2,585.00 and eight at $825.00, 2 lines each); no other line of 157 moved.
    for (verb, want) in [("estimate", "06014cba61d0889b"), ("clashes", "027674fcfb939015"), ("vif", "e40b541bec3db653")] {
        let said = ok(&dir, &[verb, "h.json"]);
        assert_eq!(sum(said.as_bytes()), want, "{verb} of the sample house moved");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The chest at the command line: 57 items; a receptacle says its shape and its blocks; the range is drawn as a range.
#[test]
fn the_chest_lists_the_new_items_and_the_seven_say_what_they_are_drawn_as() {
    let dir = folder("chest");
    ok(&dir, &["new", "j.json", "Devices (not a real job)"]);
    let said = ok(&dir, &["import", "items", "j.json", "starter"]);
    assert!(said.contains("  set: 57"), "{said}");
    let list = ok(&dir, &["items", "j.json"]);
    assert!(list.contains("the things that can be placed, by trade (57)"), "{list}");
    for (item, drawn) in [("Range, 30 in", "a range"), ("Refrigerator", "a refrigerator"), ("Dishwasher", "a dishwasher"), ("Washer", "a laundry machine"), ("Dryer", "a laundry machine"), ("Air handler", "an air handler"), ("Panelboard, 200 A", "a panelboard"), ("Duplex receptacle", "a receptacle"), ("Switch", "a switch")] {
        let line = list.lines().find(|l| l.contains(&format!("{item} ["))).unwrap_or_else(|| panic!("{item}: {list}"));
        assert!(line.contains(&format!("drawn as {drawn}")), "{line}");
    }
    let one = ok(&dir, &["items", "j.json", "Duplex receptacle"]);
    assert!(one.contains("sizes: 2.75 in wide, 0.5 in deep, 4.5 in high; ~"), "{one}");
    assert!(one.contains("drawn as a receptacle") && one.contains("its shape is "), "{one}");
    let _ = std::fs::remove_dir_all(&dir);
}
