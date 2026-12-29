//! Contract 543I points 2 to 4 (DECISIONS.md call 543): a job file, the job's workbook and a sheet's scale that are not what they look
//! like. The figures by hand are in `demos/notwhole.md`. Everything is made up.

mod common;
use buildos_world::database::{self, Given};
use buildos_world::file::{load, open, save};
use buildos_world::plans::{Drawing, Scale};
use buildos_world::units::Len;
use buildos_world::value::{Status, Val};
use buildos_world::*;
use common::*;

fn at_version(v: &str) -> String {
    save(&mut sample::house_priced()).replace("\"dataVersion\": \"1.0.0\"", &format!("\"dataVersion\": \"{v}\""))
}

#[test]
fn a_job_of_a_newer_version_is_refused_and_one_of_this_or_an_older_is_opened() {
    for v in ["9.0.0", "1.0.1", "1.10", "2"] {
        let want = format!("it was saved by a newer version ({v}; this one reads 1.0.0): open it with that version. Nothing was changed");
        assert_eq!(load(&at_version(v)).err().as_ref(), Some(&want));
        assert_eq!(open(&at_version(v)).err(), Some(want));
    }
    for v in ["1.0.0", "1.0", "0.9.12"] {
        assert!(open(&at_version(v)).is_ok(), "{v}");
    }
}

#[test]
fn a_job_whose_list_of_what_it_holds_is_gone_says_so_and_saves_whole() {
    let text = save(&mut sample::house_priced());
    assert_eq!(open(&text).unwrap().1.list_gone_said(), None);
    let (mut job, report) = open(&edit(&text, |v| drop(v.as_object_mut().unwrap().remove("schemas")))).unwrap();
    assert!(report.list_gone_said().unwrap().starts_with("its own list of what it holds is gone"));
    assert_eq!(save(&mut job), text);
}

#[test]
fn a_damaged_job_is_refused_by_the_names_of_its_things_with_what_to_do_next() {
    let text = save(&mut sample::house_priced());
    let why = |t: String| open(&t).err().unwrap();
    let next = "Open the recovery copy beside it (its name ends .recovery) or an earlier copy";
    let wall = entries(&text).iter().find_map(|(_, e)| e["children"]["south wall"].as_str().map(str::to_string)).unwrap();
    let gone = why(edit(&text, |v| v["data"].as_array_mut().unwrap().retain(|e| e["path"] != wall.as_str())));
    assert_eq!(gone, format!("level \"first floor\" has a wall, \"south wall\", that is not in the file. {next}"));
    let odd = why(edit(&text, |v| drop(attrs(v, &wall)["pl::wall"].as_object_mut().unwrap().remove("line"))));
    assert!(odd.starts_with("wall \"south wall\", its wall: ") && odd.ends_with(next) && !odd.contains(&wall), "{odd}");
    let round = why(edit(&text, |v| {
        let level = entry(v, "job-0001")["children"].as_object_mut().unwrap().remove("first floor").unwrap();
        entry(v, &wall)["children"] = serde_json::json!({ "round": level });
    }));
    for word in ["child", "path", "parent", "-0"] {
        assert!(!round.contains(word), "{word}: {round}");
    }
    assert!(why("hello".into()).ends_with(next));
}

fn tabs(job: &mut Job, change: impl Fn(&mut Vec<Vec<String>>)) -> Vec<Given> {
    database::out(job)
        .into_iter()
        .map(|(name, mut rows)| {
            if name == "Prices" {
                change(&mut rows);
            }
            Given { name: name.into(), numbers: (1..=rows.len()).collect(), rows, lost: Vec::new() }
        })
        .collect()
}

/// The assembled sample's workbook with one cell of its second row typed over, brought back into the job it came from: what the Prices
/// tab says, the job being as it was.
fn back(col: usize, to: &str) -> buildos_world::tables::Brought {
    let mut job = sample::house_assembled();
    let was = save(&mut job);
    let given = tabs(&mut job, |rows| {
        assert_eq!(rows[1][0], "Gravel base, 4 in");
        rows[1][col] = to.to_string();
    });
    let whole = database::bring_in(&mut job, &given, false).unwrap();
    assert_eq!(save(&mut job), was);
    whole.tabs.into_iter().find(|t| t.name == "Prices").unwrap().brought
}

#[test]
fn an_emptied_price_is_said_and_left_as_it_was() {
    let price = back(2, "");
    assert_eq!(price.not_used, [(2, "Gravel base, 4 in: its price is empty; for no price, write Unknown. Left as it was".to_string())]);
    assert!(!price.notes.iter().any(|n| n.contains("blank")), "{:?}", price.notes);
}

fn blank_is_said(col: usize, heading: &str) {
    let notes = back(col, "").notes;
    let want = format!("row 2: Gravel base, 4 in: \"{heading}\" is blank: left as it was");
    assert_eq!(notes.iter().filter(|n| n.contains("Gravel")).collect::<Vec<_>>(), [&want]);
}

#[test]
fn an_emptied_how_sure_is_said() {
    blank_is_said(4, "How sure");
}

#[test]
fn an_emptied_where_from_is_said() {
    blank_is_said(5, "Where from");
}

#[test]
fn a_respelled_name_is_said_and_one_as_it_was_is_not() {
    let (typed, same) = std::thread::scope(|s| {
        let same = s.spawn(|| back(0, "Gravel base, 4 in").notes);
        (back(0, "Gravel base 4in").notes, same.join().unwrap())
    });
    assert!(typed.contains(&"row 2: \"Gravel base 4in\" is read as Gravel base, 4 in: its name was not changed".to_string()), "{typed:?}");
    assert!(!same.iter().any(|n| n.contains("blank") || n.contains("is read as")), "{same:?}");
}

/// A drawing with its scale set from two places `apart` of its page's units from each other.
fn drawn(file: &str, size: [f64; 2], apart: f64, feet: f64) -> Drawing {
    let val = |unit: &str| (unit.to_string(), Status::Assumed, "made-up".to_string());
    let (unit, status, source) = val("ft");
    Drawing {
        file: Val { value: Some(file.into()), unit: String::new(), status, source: source.clone() },
        page: 1,
        bytes: 1,
        checksum: "0".into(),
        size,
        scale: Some(Scale { from: [100.0, 90.0], to: [100.0 + apart, 90.0], distance: Val { value: Some(Len::One(feet)), unit: unit.clone(), status, source: source.clone() } }),
        at: Val { value: Some([0.0, 0.0]), unit, status, source },
        lined_up: None,
        earlier: Vec::new(),
        layers_off: Vec::new(),
        marks: Vec::new(),
    }
}

#[test]
fn a_scale_that_is_no_floor_plans_is_asked_about() {
    let pdf = |feet: f64| drawn("plan.pdf", [792.0, 612.0], 540.0, feet).scale_question();
    // 540 points are 7.5 in: a floor plan's scales, and one 1.7 per cent off 1/4 in.
    for feet in [30.0, 30.5, 15.0, 60.0, 120.0, 7.5 / 0.24] {
        assert_eq!(pdf(feet), None, "{feet}");
    }
    let ends = |feet: f64, nearest: &str| {
        let said = pdf(feet).unwrap();
        assert!(said.ends_with(&format!("; the nearest a floor plan is drawn at is {nearest} between the two points")), "{said}");
        said
    };
    assert!(ends(3.0, "1/2\" = 1'-0\", which is 15' 0\"").contains("is not a scale drawings are made at (the nearest are 3\" = 1'-0\" and 1:5)"));
    assert!(ends(2.5, "1/2\" = 1'-0\", which is 15' 0\"").starts_with("3\" = 1'-0\" is a detail's scale, not a floor plan's: "));
    assert!(ends(300.0, "1/16\" = 1'-0\", which is 120' 0\"").starts_with("1\" = 40' 0\" is a site plan's scale, not a floor plan's: "));
    // A picture 1,584 dots across: 11 / (1/2) = 22 ft and 48 / (1/16) = 768 ft are the least and the most a sheet of a floor plan covers.
    let picture = |feet: f64| drawn("plan.png", [1584.0, 1224.0], 1584.0, feet).scale_question();
    for (feet, asked) in [(4.4, true), (21.9, true), (22.1, false), (44.0, false), (767.0, false), (769.0, true)] {
        assert_eq!(picture(feet).is_some(), asked, "{feet}");
    }
    assert_eq!(drawn("plan.dxf", [240.0, 144.0], 240.0, 2.0).scale_question(), None);
}
