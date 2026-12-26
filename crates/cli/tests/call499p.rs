//! Contract 499P: a page cut to a trade at the command line, a type taken by its name, and one window of a type changed. The cabin
//! and its figures are made up; `demos/page.md` has them worked by hand.

use std::path::{Path, PathBuf};
use std::process::Command;

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("call499p-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_buildos")).current_dir(dir).args(args).output().unwrap();
    (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

fn does(dir: &Path, args: &[&str]) -> String {
    let (ok, said) = run(dir, args);
    assert!(ok, "{args:?}: {}", said.lines().take(3).collect::<Vec<_>>().join(" / "));
    said
}

fn refused(dir: &Path, args: &[&str]) -> String {
    let was = std::fs::read(dir.join("j.json")).unwrap();
    let (ok, said) = run(dir, args);
    assert!(!ok, "{args:?} was taken: {said}");
    assert!(std::fs::read(dir.join("j.json")).unwrap() == was, "{args:?} wrote over the job");
    said
}

/// The tag a command says it made.
fn made(dir: &Path, args: &[&str]) -> String {
    let with: Vec<&str> = args.iter().copied().chain(["--status", "Known", "--source", "made-up"]).collect();
    let said = does(dir, &with);
    let word = |w: &&str| w.rsplit_once('-').is_some_and(|(a, n)| a.chars().all(|c| c.is_ascii_lowercase()) && n.len() == 4 && n.bytes().all(|b| b.is_ascii_digit()));
    said.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).find(word).unwrap_or_else(|| panic!("no tag in {said}")).to_string()
}

/// A wall 30 ft long with a Casement (3 ft by 4 ft) at 5 ft and a Picture (6 ft by 4 ft) at 12 ft: the wall and the two windows, and
/// the two types.
fn cabin(dir: &Path) -> [String; 6] {
    does(dir, &["new", "j.json", "A made-up cabin"]);
    let level = made(dir, &["level", "j.json", "Main", "--elevation", "0 ft", "--height", "8 ft"]);
    let outside = made(dir, &["type", "j.json", "wall", "Outside, 6 in", "--thickness", "6 in"]);
    let wall = made(dir, &["wall", "j.json", &level, &outside, "--points", "0,0 30,0", "--height", "8 ft"]);
    let casement = made(dir, &["type", "j.json", "window", "Casement", "--width", "3 ft", "--height", "4 ft"]);
    let picture = made(dir, &["type", "j.json", "window", "Picture", "--width", "6 ft", "--height", "4 ft"]);
    let one = made(dir, &["window", "j.json", &wall, &casement, "--offset", "5 ft", "--sill", "3 ft"]);
    let two = made(dir, &["window", "j.json", &wall, &picture, "--offset", "12 ft", "--sill", "3 ft"]);
    [level, wall, one, two, casement, picture]
}

fn width(dir: &Path, thing: &str) -> String {
    let said = does(dir, &["show", "j.json", thing]);
    said.lines().find(|l| l.trim_start_matches(['=', ' ', '~']).starts_with("width ")).unwrap_or_else(|| panic!("{said}")).split_whitespace().skip_while(|w| *w != "width").skip(1).collect::<Vec<_>>().join(" ")
}

#[test]
fn a_type_is_taken_by_its_name_or_its_tag() {
    let dir = folder("names");
    let [level, wall, .., casement, _] = cabin(&dir);
    made(&dir, &["type", "j.json", "door", "Entry", "--width", "3 ft", "--height", "6 ft 8 in"]);
    made(&dir, &["type", "j.json", "pipe", "Copper, type L", "--round", "1/2 in"]);
    made(&dir, &["wall", "j.json", &level, "OUTSIDE, 6 in", "--points", "0,10 30,10", "--height", "8 ft"]);
    let by_name = made(&dir, &["window", "j.json", &wall, "casement", "--offset", "18 ft", "--sill", "3 ft"]);
    assert_eq!(width(&dir, &by_name), "3 ft");
    made(&dir, &["window", "j.json", &wall, &casement, "--offset", "23 ft", "--sill", "3 ft"]);
    made(&dir, &["door", "j.json", &wall, " Entry ", "--offset", "27 ft", "--sill", "0 ft"]);
    made(&dir, &["run", "j.json", &level, "pipe", "copper, type l", "--points", "2,2 12,2", "--height", "2 ft"]);
    made(&dir, &["run", "j.json", &level, "pipe", "copper, type l", "--points", "2,2", "--height", "2 ft", "--rises-to", "5 ft"]);
}

#[test]
fn a_name_that_is_no_type_of_that_kind_is_said_to_be_none_and_of_two_both_tags_are_said() {
    let dir = folder("refused");
    let [level, wall, .., casement, _] = cabin(&dir);
    let how = ["--status", "Known", "--source", "made-up"];
    let window = |of: &str| refused(&dir, &[&["window", "j.json", &wall, of, "--offset", "20 ft", "--sill", "3 ft"][..], &how].concat());
    let said = window("Awning");
    assert!(said.contains("\"Awning\"") && said.contains("is not a door or window type in this job"), "{said}");
    // A wall's type is no window's, by its name as by its tag.
    assert!(window("Outside, 6 in").contains("is not a door or window type in this job"));
    let other = made(&dir, &["type", "j.json", "window", "casement", "--width", "2 ft", "--height", "3 ft"]);
    let said = window("Casement");
    assert!(said.contains(&casement) && said.contains(&other) && !said.contains("is not a door"), "{said}");
    let said = refused(&dir, &[&["run", "j.json", &level, "pipe", "Casement", "--points", "2,2 12,2", "--height", "2 ft"][..], &how].concat());
    assert!(!said.contains("2 types"), "{said}");
}

#[test]
fn a_windows_size_is_its_types_and_the_two_ways_said_both_work() {
    let dir = folder("size");
    let [_, _, one, two, _, picture] = cabin(&dir);
    for field in ["width", "height"] {
        for more in [&[][..], &["--status", "Known", "--source", "made-up"][..]] {
            let said = refused(&dir, &[&["set", "j.json", &two, field, "3 ft"][..], more].concat());
            assert_eq!(said.trim().lines().count(), 1, "{said}");
            for part in [picture.as_str(), "Picture", "make a type of that size", &format!("set {two} type"), &format!("measure {picture} {field}"), "every opening of it"] {
                assert!(said.contains(part), "{part:?} is not in: {said}");
            }
            assert!(!said.contains("already means something on a line") && !said.contains("--line"), "{said}");
        }
    }
    // The first way: a type of that size, given to the one window. The other is as it was.
    does(&dir, &["type", "j.json", "window", "Picture, 5 ft", "--width", "5 ft", "--height", "4 ft", "--status", "Known", "--source", "made-up"]);
    let said = does(&dir, &["set", "j.json", &two, "type", "picture, 5 ft"]);
    assert!(said.contains(&two) && said.contains("Picture, 5 ft"), "{said}");
    assert_eq!((width(&dir, &two).as_str(), width(&dir, &one).as_str()), ("5 ft", "3 ft"));
    // The second: the type measured, and every opening of it changed.
    does(&dir, &["set", "j.json", &two, "type", &picture, "--status", "Known", "--source", "made-up"]);
    does(&dir, &["measure", "j.json", &picture, "width", "4 ft", "--source", "made-up tape"]);
    assert_eq!(width(&dir, &two), "4 ft");
}

#[test]
fn a_windows_type_is_no_doors_and_is_never_asked_for_a_line() {
    let dir = folder("type");
    let [_, _, one, ..] = cabin(&dir);
    made(&dir, &["type", "j.json", "door", "Entry", "--width", "3 ft", "--height", "6 ft 8 in"]);
    for (of, why) in [("Awning", "is not a door or window type in this job"), ("Entry", "door"), ("Outside, 6 in", "is not a door or window type in this job")] {
        let said = refused(&dir, &["set", "j.json", &one, "type", of]);
        assert!(said.contains(why) && !said.contains("--line") && !said.contains("an element takes"), "{of}: {said}");
    }
    // Priced as it is drawn: six lines on a window did not make the word a line's.
    does(&dir, &["sixteen", "s.json"]);
    let said = does(&dir, &["set", "s.json", "window-0021", "type", "Window 4 ft × 5 ft"]);
    assert!(!said.contains("--line") && said.contains("window-0021 is now a Window 4 ft × 5 ft") && said.contains("check them against its new size"), "{said}");
}

#[test]
fn an_opening_priced_by_its_types_rule_follows_its_new_type_and_a_line_put_on_by_hand_is_left() {
    let dir = folder("priced");
    let [_, _, one, two, _, picture] = cabin(&dir);
    does(&dir, &["import", "assemblies", "j.json", "starter"]);
    made(&dir, &["type", "j.json", "window", "Wide", "--width", "5 ft", "--height", "4 ft"]);
    does(&dir, &["line", "j.json", &two, "Made-up shutter", "1 EA", "--status", "Known", "--source", "made-up"]);
    does(&dir, &["set", "j.json", "Wide", "priced_as", "Window"]);
    // Priced as nothing: it takes what the new type is priced as.
    let said = does(&dir, &["set", "j.json", &one, "type", "Wide"]);
    assert!(said.contains("priced as \"Window\", by its type"), "{said}");
    // A line put on by hand is not priced over.
    let said = does(&dir, &["set", "j.json", &two, "type", "Wide"]);
    assert!(said.contains("its prices are as they were") && !said.contains("priced as"), "{said}");
    // Its rule gone with the type it leaves, what it was priced at stays and is said.
    let said = does(&dir, &["set", "j.json", &one, "type", &picture]);
    assert!(said.contains("its prices are as they were"), "{said}");
}

#[test]
fn a_page_is_cut_to_a_trade_and_only_the_subs_is() {
    let dir = folder("page");
    does(&dir, &["sixteen", "j.json"]);
    for (system, has, not) in [("Plumbing", "water closet 1", "air handler"), ("hvac", "air handler", "water closet 1"), ("Sanitary", "water closet 1", "register, office")] {
        does(&dir, &["export", "page", "j.json", "p.html", "--for", "subcontractor", "--division", "15", "--system", system]);
        let page = std::fs::read_to_string(dir.join("p.html")).unwrap();
        let rows = &page[page.find("<section").unwrap()..page.rfind("</section>").unwrap()];
        assert!(rows.contains(has) && !rows.contains(not), "{system}");
    }
    let said = refused(&dir, &["export", "page", "j.json", "q.html", "--for", "subcontractor", "--system", "Steam"]);
    assert!(said.contains("no system called \"Steam\"") && said.contains("Sanitary"), "{said}");
    let said = refused(&dir, &["export", "page", "j.json", "q.html", "--for", "architect", "--system", "Sanitary"]);
    assert!(said.contains("only the subcontractor's page"), "{said}");
    assert!(!dir.join("q.html").exists());
}
