//! Call 485, the door's hand (contract 485D): the hinge and the swing of a door are said of its wall's line, and the hand is worked out
//! from them in one place. Written before the code. Every case on paper is in `demos/doorhand.md`; everything here is made up.
//!
//! The job: one level, 9 ft high; four walls 6 in thick round 30 ft by 20 ft, and a partition across at 15 ft.

use buildos_world::building::hand::{self, hands, Opens};
use buildos_world::building::{Hinge, Operation, Swing};
use buildos_world::editing::{self as ed, Entered, OnWall, Top};
use buildos_world::value::Status;
use buildos_world::*;

const KNOWN: Entered = Entered { status: Status::Known, source: "made-up survey" };
const CLOCKWISE: [[f64; 2]; 4] = [[0.0, 0.0], [0.0, 20.0], [30.0, 20.0], [30.0, 0.0]];
const OTHER_WAY: [[f64; 2]; 4] = [[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [0.0, 20.0]];
const FOUR: [(&str, &str); 4] = [("first", "left"), ("first", "right"), ("second", "left"), ("second", "right")];

struct Made {
    job: Job,
    level: String,
    outside: Vec<String>,
    partition: String,
    door: String,
}

fn made(round: &[[f64; 2]; 4]) -> Made {
    let mut job = Job::new("Doors (not a real job)", "test", "2026-12-25");
    let level = ed::storey(&mut job, "Main", "0 ft", "9 ft", KNOWN).unwrap();
    let wt = ed::wall_type(&mut job, "Wall, 6 in", "6 in", KNOWN).unwrap();
    let door = ed::opening_type(&mut job, "Door, 2-6 x 6-8", Kind::Door, "2 ft 6 in", "6 ft 8 in", KNOWN).unwrap();
    let outside = ed::walls(&mut job, &level, &wt, round, true, Top::Height("9 ft"), KNOWN).unwrap();
    let partition = ed::walls(&mut job, &level, &wt, &[[15.0, 0.0], [15.0, 20.0]], false, Top::Height("9 ft"), KNOWN).unwrap().remove(0);
    Made { job, level, outside, partition, door }
}

fn a_door(m: &mut Made, wall: &str, at: &str, facts: Option<(&str, &str)>) -> String {
    let path = ed::opening(&mut m.job, wall, Kind::Door, &m.door, OnWall::Offset(at), "0 ft", KNOWN).unwrap();
    if let Some((hinge, swing)) = facts {
        m.job.set(&path, "hinge", Some(hinge), Status::Known, "made-up survey").unwrap();
        m.job.set(&path, "swing", Some(swing), Status::Known, "made-up survey").unwrap();
    }
    path
}

fn words(job: &mut Job, path: &str) -> (String, String, Status) {
    let Some(Opens::Swings(h)) = hands(job).remove(path) else { panic!("{path} has no hand") };
    (h.hardware().to_string(), h.yard().to_string(), h.status)
}

/// The eight of `demos/doorhand.md`: outdoors on the left of a wall drawn clockwise.
#[test]
fn the_eight_doors_have_the_hands_worked_on_paper() {
    let mut m = made(&CLOCKWISE);
    let (north, partition) = (m.outside[1].clone(), m.partition.clone());
    let on_paper = [
        (&north, [("RHR", "left hand"), ("RH", "right hand"), ("LHR", "right hand"), ("LH", "left hand")]),
        (&partition, [("LH", "left hand"), ("RH", "right hand"), ("RH", "right hand"), ("LH", "left hand")]),
    ];
    for (wall, want) in on_paper {
        for (i, (hardware, yard)) in want.into_iter().enumerate() {
            let path = a_door(&mut m, wall, ["2 ft", "6 ft", "10 ft", "13 ft 6 in"][i], Some(FOUR[i]));
            assert_eq!(words(&mut m.job, &path), (hardware.into(), yard.into(), Status::Known), "{wall} {:?}", FOUR[i]);
        }
    }
}

/// The same outside walls drawn the other way round: outdoors is on the right, so the person stands on the other side. By hand, standing on
/// the right the first end is on his left: first/left opens in, LH; first/right out, LHR; second/left in, RH; second/right out, RHR. The
/// yard's hand does not ask where outdoors is: left, right, right, left as before.
#[test]
fn a_wall_drawn_the_other_way_puts_outdoors_on_its_other_side() {
    let mut m = made(&OTHER_WAY);
    let south = m.outside[0].clone();
    let want = [("LH", "left hand"), ("LHR", "right hand"), ("RH", "right hand"), ("RHR", "left hand")];
    for (i, (hardware, yard)) in want.into_iter().enumerate() {
        let path = a_door(&mut m, &south, ["2 ft", "6 ft", "10 ft", "13 ft 6 in"][i], Some(FOUR[i]));
        assert_eq!(words(&mut m.job, &path), (hardware.into(), yard.into(), Status::Known), "{:?}", FOUR[i]);
    }
}

/// A wall that closes round nothing: neither side is told to be outdoors. It is said from the side it does not open into, Assumed.
#[test]
fn where_outdoors_is_not_told_the_hand_is_assumed_and_says_so() {
    let mut m = made(&CLOCKWISE);
    let level = m.level.clone();
    let wt = ed::wall_type_for(&mut m.job, "6 in", KNOWN).unwrap();
    let alone = ed::walls(&mut m.job, &level, &wt, &[[50.0, 0.0], [50.0, 20.0]], false, Top::Height("9 ft"), KNOWN).unwrap().remove(0);
    let path = a_door(&mut m, &alone, "8 ft", Some(("first", "left")));
    assert_eq!(words(&mut m.job, &path), ("LH".into(), "left hand".into(), Status::Assumed));

    let Opens::Swings(h) = &hands(&mut m.job)[&path] else { panic!("no hand") };
    assert_eq!(h.from, hand::From::NotTold);
}

/// The hand is no surer than the less sure of the two facts; with one, or one marked Unknown, it is not said, and what is missing is named.
#[test]
fn a_hand_is_no_surer_than_the_less_sure_fact() {
    let mut m = made(&CLOCKWISE);
    let north = m.outside[1].clone();
    let path = a_door(&mut m, &north, "10 ft", None);
    assert_eq!(hands(&mut m.job)[&path], Opens::NotSaid("its hinge is not said, and its swing is not said".into()));
    m.job.set(&path, "hinge", Some("first"), Status::Known, "made-up schedule").unwrap();
    assert_eq!(hands(&mut m.job)[&path], Opens::NotSaid("its swing is not said".into()));
    m.job.set(&path, "swing", Some("right"), Status::Assumed, "made-up sketch").unwrap();
    assert_eq!(words(&mut m.job, &path), ("RH".into(), "right hand".into(), Status::Assumed));
    m.job.set(&path, "swing", Some("right"), Status::Known, "made-up schedule").unwrap();
    assert_eq!(words(&mut m.job, &path).2, Status::Known);
    m.job.set(&path, "hinge", None, Status::Unknown, "nobody looked").unwrap();
    assert_eq!(hands(&mut m.job)[&path], Opens::NotSaid("its hinge is not said".into()));
}

/// A window and an opening have no hand, and a word that is neither end or neither side is refused; nothing is changed by a refusal.
#[test]
fn what_is_no_door_has_no_hand() {
    let mut m = made(&CLOCKWISE);
    let north = m.outside[1].clone();
    let door = a_door(&mut m, &north, "4 ft", None);
    let mut others = Vec::new();
    for (kind, at) in [(Kind::Window, "12 ft"), (Kind::Opening, "20 ft")] {
        let t = ed::opening_type(&mut m.job, &format!("{kind} 3 x 4"), kind, "3 ft", "4 ft", KNOWN).unwrap();
        others.push(ed::opening(&mut m.job, &north, kind, &t, OnWall::Offset(at), "1 ft", KNOWN).unwrap());
    }
    let before = file::save(&mut m.job);
    for path in &others {
        for (field, word) in [("hinge", "first"), ("swing", "left")] {
            let why = m.job.set(path, field, Some(word), Status::Known, "made-up").unwrap_err();
            assert!(why.contains("has no hand"), "{why}");
        }
        let at = m.job.find(path).unwrap();
        let mut put = m.job.world.get::<Opening>(at).unwrap().clone();
        put.hinge = Some(value::Val { value: Some(Hinge::First), unit: String::new(), status: Status::Known, source: "made-up".into() });
        let kind = m.job.kind(path).unwrap();
        assert!(building::check_opening(path, kind, &put).unwrap_err().contains("has no hand"));
    }
    assert!(m.job.set(&door, "hinge", Some("left"), Status::Known, "made-up").unwrap_err().contains("first or second"));
    assert!(m.job.set(&door, "swing", Some("in"), Status::Known, "made-up").unwrap_err().contains("left or right"));
    assert_eq!(file::save(&mut m.job), before);
}

/// A job saved before reads and is written back byte for byte, and says no word of either fact; one that says them comes back the same.
#[test]
fn the_saved_job_carries_the_two_facts_and_an_older_one_is_untouched() {
    for mut job in [sample::house(), sample::house_priced()] {
        let text = file::save(&mut job);
        assert!(!text.contains("\"hinge\"") && !text.contains("\"swing\""));
        let (mut back, _) = file::load(&text).unwrap();
        assert!(file::save(&mut back) == text, "written back byte for byte");
    }
    let mut m = made(&CLOCKWISE);
    let north = m.outside[1].clone();
    let path = a_door(&mut m, &north, "10 ft", Some(("second", "right")));
    let text = file::save(&mut m.job);
    let (mut back, _) = file::load(&text).unwrap();
    assert!(file::save(&mut back) == text);
    let at = back.find(&path).unwrap();
    let o = back.world.get::<Opening>(at).unwrap();
    assert_eq!((o.hinge.as_ref().unwrap().value, o.swing.as_ref().unwrap().value), (Some(Hinge::Second), Some(Swing::Right)));
    assert_eq!(o.hinge.as_ref().unwrap().source, "made-up survey");
    // A window that says one is refused as the file is read.
    let bad = text.replacen("\"pl::class\": \"Door\"", "\"pl::class\": \"Window\"", 1);
    if bad != text {
        assert!(file::load(&bad).is_err());
    }
}

/// A door nobody has said the hand of is asked it, with what is priced on it riding; one that is said is not.
#[test]
fn a_door_with_no_hand_is_on_the_list_with_its_dollars() {
    let mut m = made(&CLOCKWISE);
    let north = m.outside[1].clone();
    let (said, bare) = (a_door(&mut m, &north, "6 ft", Some(("first", "left"))), a_door(&mut m, &north, "16 ft 6 in", None));
    m.job.derive();
    let list = vif::vif(&mut m.job);
    let text = format!("{list:?}");
    assert!(text.contains(&bare) && text.contains("hand"), "{text}");
    assert!(!text.contains(&said), "{text}");
}

/// A door there already, or to come down, is bought by nobody: it says "hand not said" and is asked nothing (485D2).
#[test]
fn a_door_nobody_buys_is_not_asked_its_hand() {
    use buildos_world::WorkStatus::{Demolish, Existing, New, Temporary};
    let mut m = made(&CLOCKWISE);
    let north = m.outside[1].clone();
    let path = a_door(&mut m, &north, "10 ft", None);
    m.job.set(&path, "hinge", Some("first"), Status::Assumed, "made-up sketch").unwrap();
    for (status, asked) in [(New, true), (Existing, false), (Demolish, false), (Temporary, true), (New, true)] {
        ed::mark(&mut m.job, &[path.clone()], status, ed::ItsLines::Keep, KNOWN).unwrap();
        let text = format!("{:?}", vif::vif(&mut m.job));
        assert_eq!((text.contains("\"hand\""), text.contains("\"hinge\"")), (asked, asked), "{status:?}: {text}");
        assert!(matches!(&hands(&mut m.job)[&path], Opens::NotSaid(_)), "{status:?}");
    }
}

/// On site a fact that is drawn right is found as drawn; one that is not is set, and typing it as a reading says so.
#[test]
fn a_hinge_is_found_as_drawn_or_set() {
    let mut m = made(&CLOCKWISE);
    let north = m.outside[1].clone();
    let path = a_door(&mut m, &north, "10 ft", None);
    m.job.set(&path, "hinge", Some("first"), Status::Assumed, "made-up sketch").unwrap();
    let why = ed::measure(&mut m.job, &path, "hinge", ed::Reading::Length("second"), None, "KT").unwrap_err();
    assert!(why.contains("first or second") && why.contains("set it"), "{why}");
    ed::measure(&mut m.job, &path, "hinge", ed::Reading::Same, None, "KT").unwrap();
    let at = m.job.find(&path).unwrap();
    let hinge = m.job.world.get::<Opening>(at).unwrap().hinge.clone().unwrap();
    assert_eq!((hinge.value, hinge.status), (Some(Hinge::First), Status::Known));
}

/// How a door opens is its type's (call 485 point 5): only one that swings has a hinge and a swing, and a hand to ask for.
#[test]
fn a_door_that_does_not_swing_has_no_hand_and_says_how_it_opens() {
    let mut m = made(&CLOCKWISE);
    let north = m.outside[1].clone();
    let mut at = 3;
    for opens in Operation::ALL {
        let t = ed::opening_type(&mut m.job, &format!("Made-up {}", opens.said()), Kind::Door, "2 ft", "7 ft", KNOWN).unwrap();
        m.job.set(&t, "operation", Some(opens.said()), Status::Known, "made-up schedule").unwrap();
        let path = ed::opening(&mut m.job, &north, Kind::Door, &t, OnWall::Offset(&format!("{at} ft")), "0 ft", KNOWN).unwrap();
        // Past the partition's end, 14 ft 9 in to 15 ft 3 in along the wall (contract 543K).
        at += if at == 12 { 6 } else { 3 };
        let swings = opens == Operation::Swing;
        let text = file::save(&mut m.job);
        assert_eq!(text.contains(&format!("\"value\": \"{}\"", opens.said())), !swings, "swing is left out of the file");
        let list = format!("{:?}", vif::vif(&mut m.job).questions);
        assert_eq!(list.contains(&path), swings, "{opens:?}: only a swinging door is asked its hand");
        if swings {
            continue;
        }
        assert_eq!(hands(&mut m.job)[&path], Opens::Otherwise(opens, Status::Known));
        assert_eq!(hand::said(&mut m.job)[&path], opens.door());
        for (field, word) in [("hinge", "first"), ("swing", "left")] {
            let why = m.job.set(&path, field, Some(word), Status::Known, "made-up").unwrap_err();
            assert!(why.contains(opens.door()) && why.contains("has no hand"), "{why}");
        }
    }
    let text = file::save(&mut m.job);
    let (mut back, _) = file::load(&text).unwrap();
    assert!(file::save(&mut back) == text);
}

/// From swing to another with doors handed is refused, naming them, until the hands are taken off; a file that says both is refused.
#[test]
fn a_type_with_handed_doors_does_not_stop_swinging_in_silence() {
    let mut m = made(&CLOCKWISE);
    let (north, t) = (m.outside[1].clone(), m.door.clone());
    let path = a_door(&mut m, &north, "10 ft", Some(("first", "left")));
    let before = file::save(&mut m.job);
    let why = m.job.set(&t, "operation", Some("pocket"), Status::Known, "made-up").unwrap_err();
    assert!(why.contains("door 1") && why.contains("to none first"), "{why}");
    assert_eq!(file::save(&mut m.job), before);
    m.job.set(&path, "hinge", Some("none"), Status::Known, "made-up").unwrap();
    m.job.set(&path, "swing", Some("none"), Status::Known, "made-up").unwrap();
    m.job.set(&t, "operation", Some("pocket"), Status::Known, "made-up").unwrap();
    let pocket = file::save(&mut m.job);
    m.job.set(&t, "operation", Some("swing"), Status::Known, "made-up").unwrap();
    assert!(!file::save(&mut m.job).contains("\"operation\""));
    // The two put in one file by hand.
    let mut value: serde_json::Value = serde_json::from_str(&pocket).unwrap();
    for e in value["data"].as_array_mut().unwrap() {
        if e["path"] == path.as_str() {
            let mut hinge = e["attributes"]["pl::opening"]["type"].clone();
            hinge["value"] = "first".into();
            e["attributes"]["pl::opening"]["hinge"] = hinge;
        }
    }
    assert!(file::load(&value.to_string()).err().unwrap().contains("has no hand"));
    // On a window's type, on the door itself, and a word that is no way to open.
    let w = ed::opening_type(&mut m.job, "Window, 3 x 4", Kind::Window, "3 ft", "4 ft", KNOWN).unwrap();
    assert!(m.job.set(&w, "operation", Some("sliding"), Status::Known, "made-up").unwrap_err().contains("a door's to say"));
    assert!(m.job.set(&path, "operation", Some("sliding"), Status::Known, "made-up").unwrap_err().contains(&t));
    assert!(m.job.set(&t, "operation", Some("revolving"), Status::Known, "made-up").unwrap_err().contains("overhead"));
    assert!(m.job.set(&t, "operation", None, Status::Unknown, "made-up").is_err());
}

/// The door a person draws by its size alone is one that swings, though the job has a slider of that size.
#[test]
fn a_door_drawn_by_its_size_is_never_given_a_sliders_type() {
    let mut m = made(&CLOCKWISE);
    let t = m.door.clone();
    m.job.set(&t, "operation", Some("sliding"), Status::Known, "made-up").unwrap();
    let by_size = ed::opening_type_for(&mut m.job, Kind::Door, "2 ft 6 in", "6 ft 8 in", KNOWN).unwrap();
    assert_ne!(by_size, t);
}
