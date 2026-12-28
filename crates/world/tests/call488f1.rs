//! Contract 488F piece 1 (call 505), in the model: a job from before opens and is written back as it was; the rule of meet by hand;
//! an outside wall read at its outside face; a room's clear size; the figures are worked by hand in demos/onewall.md and
//! demos/roofmeets.md.

use buildos_world::building::{self, clear_sizes, eave_reach, eaves_off, overhang_of, plate_of, wall_read, EaveOff};
use buildos_world::units::Len;
use buildos_world::{file, Footprint, Job, Kind, Status, Val};

/// A made-up house written by the program before this contract (24 ft by 16 ft, a roof at 6:12 with a 1 ft overhang said in words).
const BEFORE: &str = include_str!("data/house-before-488f1.json");

fn before() -> Job {
    file::load(BEFORE).expect("the old job opens").0
}

fn foot(job: &mut Job) -> Footprint {
    let roof = job.find("roof-0014").expect("its roof");
    job.world.get::<Footprint>(roof).expect("a footprint").clone()
}

fn put(job: &mut Job, f: Footprint) {
    job.put("roof-0014", f).expect("put");
    buildos_world::solve::solve(job, "roof-0014").expect("solves");
    job.derive();
}

fn ft(x: f64) -> Val<Len> {
    Val { value: Some(Len::One(x)), unit: "ft".into(), status: Status::Known, source: "made up".into() }
}

fn the_one(job: &mut Job) -> EaveOff {
    let mut off = eaves_off(job);
    assert_eq!(off.len(), 1, "{off:?}");
    off.remove(0)
}

#[test]
fn a_job_from_before_is_written_back_byte_for_byte() {
    let (mut job, report) = file::load(BEFORE).expect("opens");
    assert!(report.stale.is_empty(), "{:?}", report.stale);
    assert_eq!(job.builder(), None);
    let f = foot(&mut job);
    assert_eq!((f.overhang.clone(), f.height_above_plate.clone()), (None, None));
    // What its words say is still read: 1 ft, as sure as the outline; and no height above plate is 0 ft, Assumed.
    let said = overhang_of(&f).expect("said in words");
    assert_eq!((said.feet(), said.status), (Some(1.0), Status::Assumed));
    assert_eq!((plate_of(&f).feet(), plate_of(&f).status), (Some(0.0), Status::Assumed));
    assert_eq!(file::save(&mut job).trim_end(), BEFORE.trim_end());
}

#[test]
fn where_both_are_there_the_field_is_the_figure() {
    let mut f = foot(&mut before());
    assert_eq!(eave_reach(&f), 4.0);
    f.overhang = Some(ft(6.0));
    assert_eq!((overhang_of(&f).and_then(|v| v.feet()), eave_reach(&f)), (Some(6.0), 6.0));
}

/// 6:12 and 1 ft out: the plane is 6 in over the eave at the walls' outside face. Walls 9 ft.
#[test]
fn a_roof_meets_its_walls_at_their_outside_face() {
    let mut job = before();
    assert_eq!(the_one(&mut job).said(), "roof 6 in above the walls' top: 9 ft 6 in at the outside face, top at 9 ft");
    assert_eq!(the_one(&mut job).drawn(), "eave height 9 ft; at the walls' outside face 9 ft 6 in; walls' top 9 ft");
    let with = |job: &mut Job, eave: f64, plate: Option<f64>| {
        let mut f = foot(job);
        (f.eave_height, f.height_above_plate) = (ft(eave), plate.map(ft));
        put(job, f);
    };
    // 9 ft less 6 in; and a height above plate moves where it meets, not the eave.
    with(&mut job, 8.5, None);
    assert_eq!(eaves_off(&mut job), Vec::new());
    with(&mut job, 9.0, Some(0.5));
    assert_eq!(eaves_off(&mut job), Vec::new());
    with(&mut job, 9.0, Some(2.0 / 12.0));
    assert_eq!(the_one(&mut job).said(), "roof 4 in above the walls' top plus 2 in above plate: 9 ft 6 in at the outside face, top at 9 ft");
    assert_eq!(the_one(&mut job).drawn(), "eave height 9 ft; at the walls' outside face 9 ft 6 in; walls' top 9 ft; height above plate 2 in");
    // A tape reads a quarter inch: 1/4 in is not a question, 3/8 in is.
    with(&mut job, 8.5 + 0.25 / 12.0, None);
    assert_eq!(eaves_off(&mut job), Vec::new());
    with(&mut job, 8.5 + 0.375 / 12.0, None);
    assert_eq!(the_one(&mut job).said(), "roof 3/8 in above the walls' top: 9 ft 3/8 in at the outside face, top at 9 ft");
}

/// The outline typed the other way round is the same roof.
#[test]
fn an_outline_drawn_either_way_round_meets_alike() {
    let mut job = before();
    let mut f = foot(&mut job);
    f.points.value.as_mut().expect("points").reverse();
    f.edges.reverse();
    put(&mut job, f);
    assert_eq!(the_one(&mut job).said(), "roof 6 in above the walls' top: 9 ft 6 in at the outside face, top at 9 ft");
}

/// Each side at its own pitch: 6:12 on the long sides and 12:12 on the short, 1 ft out all round. 6 in over and 12 in over.
#[test]
fn each_side_goes_by_its_own_pitch() {
    let mut job = before();
    let mut f = foot(&mut job);
    for i in [1, 3] {
        f.edges[i].value = Some(buildos_world::Rise::Pitch(12.0));
    }
    f.eave_height = ft(8.5);
    put(&mut job, f);
    let said = the_one(&mut job).said();
    assert!(said.starts_with("roof 6 in above the top of ") && said.ends_with(": 9 ft 6 in at the outside face, top at 9 ft"), "{said}");
    assert_eq!(the_one(&mut job).walls, ["wall-0006", "wall-0008"]);
}

#[test]
fn an_outside_wall_is_read_at_its_outside_face_and_a_partition_by_one() {
    let mut job = before();
    let read = |job: &mut Job, path: &str| {
        let wall = job.find(path).expect("the wall");
        let r = wall_read(&job.world, wall).expect("read");
        (r.outside, r.length.value, r.face.value, r.net.value)
    };
    assert_eq!(read(&mut job, "wall-0005"), (true, Some(24.0), Some(216.0), Some(195.0)));
    assert_eq!(read(&mut job, "wall-0006"), (true, Some(16.0), Some(144.0), Some(144.0)));
    assert_eq!(read(&mut job, "wall-0009"), (false, Some(15.0), Some(135.0), Some(135.0)));
    let level = building::storey_totals(&mut job).remove(0);
    assert_eq!((level.walls.value, level.wall_face.value, level.wall_net.value, level.walls_read), (Some(95.0), Some(855.0), Some(834.0), [4, 1]));
    // What a line reads does not move, and the line says which figure it is.
    let lines: Vec<(Option<f64>, String)> = buildos_world::view::elements(&mut job).into_iter().find(|e| e.path == "wall-0005").expect("it").rows.into_iter().filter(|r| r.label.starts_with("quantity:")).map(|r| (r.number, r.basis)).collect();
    assert_eq!(lines.iter().map(|l| l.0).collect::<Vec<_>>(), [Some(190.5), Some(423.0)]);
    assert!(lines[0].1.ends_with("(net area is on its center line)") && lines[1].1.ends_with("(face area is on its center line)"), "{lines:?}");
}

#[test]
fn a_room_has_a_clear_width_and_depth() {
    let mut job = before();
    let sizes = clear_sizes(&mut job);
    let kitchen = sizes["room-0012"].expect("a rectangle");
    assert_eq!((kitchen.said().as_str(), kitchen.status), ("11 ft 4 in × 15 ft", Status::Assumed));
    // One wall away, the two spaces are one: both points are in it, and the first has it.
    job.remove("wall-0009").expect("removed");
    job.derive();
    let sizes = clear_sizes(&mut job);
    assert_eq!(sizes["room-0012"].map(|s| s.said()), Ok("23 ft × 15 ft".to_string()));
    assert_eq!(sizes["room-0013"], Err("another room has its space"));
}

#[test]
fn a_name_taken_says_what_has_it() {
    let mut job = before();
    let root = "job-0001";
    let level = job.add(root, Kind::Storey, "roof").map_err(|e| e.to_string());
    let why = match level {
        Err(why) => why,
        Ok(_) => job.add(root, Kind::Roof, "roof").expect_err("taken"),
    };
    assert!(why.contains("\"roof\" is the job's ") && !why.contains('\n') && why.ends_with("rename one of them"), "{why}");
    assert_eq!(why.matches("rename one of them").count(), 1);
}
