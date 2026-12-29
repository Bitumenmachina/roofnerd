//! Contract 543I point 1 (DECISIONS.md call 543): a BIM file whose lines point at what is not there says so. The figures by hand are in
//! `demos/notwhole.md`. Everything is made up.

use buildos_ifc::{import, revised, write::export};
use buildos_world::editing::Entered;
use buildos_world::value::Status;
use buildos_world::*;

const HOW: Entered = Entered { status: Status::Assumed, source: "made-up" };

fn whole() -> String {
    export(&mut sample::house_priced(), "house.ifc", "2026-01-31T09:30:00").unwrap().text
}

/// The number of the line of a kind that names this, and the file without the line.
fn less(text: &str, what: &str, name: &str) -> (String, String) {
    let line = text.lines().find(|l| l.contains(&format!("={what}(")) && l.contains(&format!("'{name}'"))).unwrap();
    (line.split('=').next().unwrap().to_string(), text.lines().filter(|l| *l != line).collect::<Vec<_>>().join("\n"))
}

fn into_empty(text: &str) -> buildos_ifc::Brought {
    import(&mut Job::new("empty (not a real job)", "test", "test"), text.as_bytes(), "cut.ifc", HOW).unwrap()
}

#[test]
fn a_wall_cut_out_of_the_file_is_said_and_the_rest_is_read() {
    let text = whole();
    let b = into_empty(&text);
    assert_eq!((b.cut, b.made["walls"], b.made["doors"]), (None, 20, 9));
    let (at, cut) = less(&text, "IFCWALL", "south wall");
    // 3 holes, 1 level, 3 sets of notes and quantities.
    let said = format!("7 lines point at {at}, which is not in the file: the file is cut or damaged. They say it was a wall");
    let b = into_empty(&cut);
    assert_eq!((b.cut.as_deref(), b.made["walls"]), (Some(said.as_str()), 19));
    // Against the job it came from, whose wall is not gone but cut: said first there too.
    let r = revised(&mut sample::house_priced(), cut.as_bytes()).unwrap().unwrap();
    assert!(r.said().starts_with(&format!("{said}. this model is of this job")), "{}", r.said());
}

#[test]
fn a_door_cut_out_and_two_things_cut_out() {
    let (door, cut) = less(&whole(), "IFCDOOR", "front door");
    let b = into_empty(&cut);
    assert_eq!((b.cut.unwrap(), b.made["doors"]), (format!("4 lines point at {door}, which is not in the file: the file is cut or damaged. They say it was a door"), 8));
    // The wall as well: 7 + 4 lines, less the one that puts both on their level, is 10.
    let (wall, both) = less(&cut, "IFCWALL", "south wall");
    let said = into_empty(&both).cut.unwrap();
    assert!(said.starts_with("10 lines point at 2 things that are not in the file: the file is cut or damaged. Not there: "), "{said}");
    assert!(said.contains(&format!("{wall}, a wall (7 lines)")) && said.contains(&format!("{door}, a door (4 lines)")), "{said}");
}

/// A thing made of several, `(A(..)B(..))`, is read past and is in the file: a line that points at it points at something.
#[test]
fn a_line_that_points_at_a_thing_of_several_parts_is_whole() {
    let text = whole().replacen("ENDSEC;\nEND-ISO", "#999998=(IFCREPRESENTATIONITEM()IFCSTYLEDITEM($));\n#999999=IFCSTYLEDITEM(#999998,(),$);\nENDSEC;\nEND-ISO", 1);
    assert!(text.contains("#999998="));
    assert_eq!(into_empty(&text).cut, None);
}
