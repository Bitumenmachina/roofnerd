//! Contract 538D (DECISIONS.md call 538): a door or a window read from a model is where its body is; no folder of the machine is written
//! out; a room goes as a design program shows one, up to its ceiling, and a door's and a window's mark is its tag; the file says which
//! quantities are which. The figures on paper are in `demos/ifcplace.md`. Everything is made up.

use buildos_ifc::step::{parse, Entity, File, V};
use buildos_ifc::{import, revised as read, take_revised, write::export};
use buildos_world::editing::{self as ed, Entered, OnWall, Top};
use buildos_world::value::Status;
use buildos_world::*;
use std::collections::BTreeMap;

const WHEN: &str = "2026-01-31T09:30:00";
const REV_B: Entered = Entered { status: Status::Known, source: "revision B" };
const MADE: Entered = Entered { status: Status::Known, source: "made-up plan" };

fn num(v: &V) -> f64 {
    match v {
        V::Real(x) => *x,
        V::Int(i) => *i as f64,
        other => panic!("no number: {other:?}"),
    }
}

fn get<'a>(f: &'a File, v: &V) -> &'a Entity {
    let V::Ref(id) = v else { panic!("no reference: {v:?}") };
    &f.entities[id]
}

fn list(v: &V) -> &[V] {
    let V::List(l) = v else { panic!("no list: {v:?}") };
    l
}

fn word(v: &V) -> &str {
    if let V::Str(s) = v { s } else { "" }
}

/// A file written as text, a line a thing, that can be changed as a designer's program would.
struct Text(BTreeMap<u64, String>, String, String);

impl Text {
    fn of(text: &str) -> Text {
        let (head, rest) = text.split_once("DATA;\n").unwrap();
        let (data, tail) = rest.split_once("ENDSEC;").unwrap();
        let lines = data.lines().filter_map(|l| l.strip_prefix('#')?.split_once('=').map(|(n, t)| (n.parse().unwrap(), t.to_string()))).collect();
        Text(lines, format!("{head}DATA;\n"), format!("ENDSEC;{tail}"))
    }
    fn text(&self) -> String {
        format!("{}{}{}", self.1, self.0.iter().map(|(n, t)| format!("#{n}={t}\n")).collect::<String>(), self.2)
    }
    fn named(&self, class: &str, called: &str) -> u64 {
        *self.0.iter().find(|(_, t)| t.starts_with(&format!("{class}('")) && t.contains(&format!(",'{called}',"))).unwrap_or_else(|| panic!("no {class} {called}")).0
    }
    fn refs(&self, n: u64) -> Vec<u64> {
        self.0[&n].split('#').skip(1).map(|p| p.chars().take_while(char::is_ascii_digit).collect::<String>().parse().unwrap()).collect()
    }
    fn part(&self, of: u64, class: &str) -> u64 {
        let mut next = self.refs(of);
        while !next.is_empty() {
            if let Some(n) = next.iter().find(|n| self.0[n].starts_with(&format!("{class}("))) {
                return *n;
            }
            next = next.iter().flat_map(|n| self.refs(*n)).collect();
        }
        panic!("#{of} has no {class}");
    }
    fn swap(&mut self, n: u64, from: &str, to: &str) {
        let line = self.0.get_mut(&n).unwrap();
        assert!(line.contains(from), "{line} has no {from}");
        *line = line.replacen(from, to, 1);
    }
    fn add(&mut self, line: &str) -> u64 {
        let n = self.0.keys().last().unwrap() + 1;
        self.0.insert(n, line.to_string());
        n
    }
    /// The hole a door or a window fills.
    fn hole(&self, filling: u64) -> u64 {
        self.refs(*self.0.iter().find(|(_, l)| l.starts_with("IFCRELFILLS") && l.contains(&format!(",#{filling})"))).unwrap().0)[0]
    }
    fn of_a(&self, thing: u64, class: &str) -> u64 {
        *self.refs(thing).iter().find(|n| self.0[n].starts_with(&format!("{class}("))).unwrap()
    }
    /// Its placement given another corner, in the frame it is placed in.
    fn place(&mut self, thing: u64, at: &str) {
        let axes = self.refs(self.of_a(thing, "IFCLOCALPLACEMENT"))[1];
        let corner = self.refs(axes)[0];
        self.0.insert(corner, format!("IFCCARTESIANPOINT(({at}));"));
    }
    /// The middle its rectangle is drawn about, in its own frame.
    fn draw(&mut self, thing: u64, at: &str) {
        let rect = self.part(self.of_a(thing, "IFCPRODUCTDEFINITIONSHAPE"), "IFCRECTANGLEPROFILEDEF");
        let middle = self.part(rect, "IFCCARTESIANPOINT");
        self.0.insert(middle, format!("IFCCARTESIANPOINT(({at}));"));
    }
    fn widen(&mut self, thing: u64, from: &str, to: &str) {
        let rect = self.part(self.of_a(thing, "IFCPRODUCTDEFINITIONSHAPE"), "IFCRECTANGLEPROFILEDEF");
        self.swap(rect, from, to);
    }
}

/// The sample's file and its first floor's west door: 2 ft 8 in wide, its corner 8 ft along the partition, so its center at 9 ft 4 in.
fn west() -> (Job, Text, u64, u64) {
    let mut job = sample::house();
    let t = Text::of(&export(&mut job, "house.ifc", WHEN).unwrap().text);
    let door = t.named("IFCDOOR", "west door");
    let hole = t.hole(door);
    (job, t, door, hole)
}

/// What is said to differ of a file against its job.
fn differs(job: &mut Job, t: &Text) -> Vec<String> {
    let rev = read(job, t.text().as_bytes()).unwrap().expect("this job's own model");
    rev.differs.iter().map(|d| format!("{}: {}", d.what, d.said())).collect()
}

/// A door or a window of a file read into an empty job: its center along its wall, its sill, its width and its height, in feet.
fn read_new(t: &Text, called: &str) -> [f64; 4] {
    let mut job = Job::new("read back (not a real job)", "test", "test");
    import(&mut job, t.text().as_bytes(), "theirs.ifc", REV_B).unwrap();
    the_opening(&mut job, called)
}

fn the_opening(job: &mut Job, called: &str) -> [f64; 4] {
    job.derive();
    let e = *job.order.iter().find(|e| job.world.get::<Opening>(**e).is_some() && job.world.get::<Node>(**e).is_some_and(|n| n.name == called)).unwrap_or_else(|| panic!("no {called}"));
    let (o, m) = (job.world.get::<Opening>(e).unwrap(), job.world.get::<Measure>(e).unwrap());
    [o.offset.feet().unwrap(), o.sill.feet().unwrap(), m.0["width"].value.unwrap(), m.0["height"].value.unwrap()]
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.001
}

#[track_caller]
fn stands(got: [f64; 4], want: [f64; 4]) {
    assert!(got.iter().zip(want).all(|(a, b)| near(*a, b)), "{got:?} where it is {want:?}");
}

const DOOR_HIGH: f64 = 6.0 + 8.0 / 12.0;
const WEST_WIDE: f64 = 2.0 + 8.0 / 12.0;

// ---- Point 1: a door or a window is where its body is.

#[test]
fn point_1_a_door_placed_by_its_center_with_its_shape_about_it_has_not_moved() {
    let (mut job, mut t, door, hole) = west();
    for thing in [door, hole] {
        t.place(thing, "9.333333,0.,0.");
        t.draw(thing, "0.,0.");
    }
    assert_eq!(differs(&mut job, &t), Vec::<String>::new());
    // 8 ft + half of 2 ft 8 in.
    stands(read_new(&t, "west door"), [8.0 + 4.0 / 3.0, 0.0, WEST_WIDE, DOOR_HIGH]);
}

#[test]
fn point_1_a_door_moved_by_its_shape_alone_is_moved() {
    let (mut job, mut t, door, hole) = west();
    for thing in [door, hole] {
        t.draw(thing, "4.333333,0.");
    }
    let said = differs(&mut job, &t);
    assert!(said.len() == 1 && said[0].contains("west door") && said[0].contains("moved 3 ft east"), "{said:?}");
    // 9 ft 4 in + 3 ft.
    stands(read_new(&t, "west door"), [12.0 + 1.0 / 3.0, 0.0, WEST_WIDE, DOOR_HIGH]);
    take_revised(&mut job, t.text().as_bytes(), "rev-b.ifc", REV_B, false).unwrap();
    stands(the_opening(&mut job, "west door"), [12.0 + 1.0 / 3.0, 0.0, WEST_WIDE, DOOR_HIGH]);
}

#[test]
fn point_1_a_door_widened_about_its_center_is_wider_and_has_not_moved() {
    // Its shape alone, and its shape and the width it is said to be: 3 ft either way.
    for said_too in [false, true] {
        let (mut job, mut t, door, hole) = west();
        for thing in [door, hole] {
            t.widen(thing, ",2.666667,", ",3.,");
        }
        if said_too {
            t.swap(door, ",2.666667,", ",3.,");
        }
        let said = differs(&mut job, &t);
        assert!(said.len() == 1 && said[0].contains("3 ft by 6 ft 8 in where the job has 2 ft 8 in by 6 ft 8 in") && !said[0].contains("moved"), "{said:?}");
        stands(read_new(&t, "west door"), [8.0 + 4.0 / 3.0, 0.0, 3.0, DOOR_HIGH]);
    }
}

#[test]
fn point_1_a_door_with_two_widths_says_so() {
    // Its shape 3 ft wide, and 2 ft 8 in said of it and cut for it: which is meant is the designer's to say.
    let (mut job, mut t, door, _) = west();
    t.widen(door, ",2.666667,", ",3.,");
    let said = differs(&mut job, &t);
    assert!(said.len() == 1 && said[0].contains("its body is 3 ft by 6 ft 8 in") && !said[0].contains("moved"), "{said:?}");
    stands(read_new(&t, "west door"), [8.0 + 4.0 / 3.0, 0.0, WEST_WIDE, DOOR_HIGH]);
    let was = the_opening(&mut job, "west door");
    take_revised(&mut job, t.text().as_bytes(), "rev-b.ifc", REV_B, false).unwrap();
    assert_eq!(the_opening(&mut job, "west door"), was, "and it is not taken");
}

#[test]
fn point_1_a_window_drawn_about_its_middle_up_and_along_is_where_it_was() {
    // The south wall's west window: 5 ft square, its center 7 ft 6 in along, its sill at 2 ft 6 in, so its middle is 5 ft up.
    let mut job = sample::house();
    let mut t = Text::of(&export(&mut job, "house.ifc", WHEN).unwrap().text);
    let window = t.named("IFCWINDOW", "west window");
    for thing in [window, t.hole(window)] {
        t.place(thing, "7.5,0.,5.");
        t.draw(thing, "0.,0.");
        let solid = t.part(t.of_a(thing, "IFCPRODUCTDEFINITIONSHAPE"), "IFCEXTRUDEDAREASOLID");
        let from = t.refs(t.of_a(solid, "IFCAXIS2PLACEMENT3D"))[0];
        t.0.insert(from, "IFCCARTESIANPOINT((0.,0.,-2.5));".into());
    }
    assert_eq!(differs(&mut job, &t), Vec::<String>::new());
    stands(read_new(&t, "west window"), [7.5, 2.5, 5.0, 5.0]);
}

#[test]
fn point_1_a_door_with_no_body_read_is_where_its_hole_is() {
    // No body, and one of a sort that is not read. The hole's shape is drawn 3 ft east and the door is placed where it was.
    for mesh in [false, true] {
        let (mut job, mut t, door, hole) = west();
        let shape = t.of_a(door, "IFCPRODUCTDEFINITIONSHAPE");
        if mesh {
            let body = t.add("IFCFACETEDBREP($);");
            let rep = t.of_a(shape, "IFCSHAPEREPRESENTATION");
            let old = t.of_a(rep, "IFCEXTRUDEDAREASOLID");
            t.swap(rep, &format!("#{old})"), &format!("#{body})"));
        } else {
            t.swap(door, &format!("#{shape},"), "$,");
        }
        assert_eq!(differs(&mut job, &t), Vec::<String>::new(), "as it was, it has not moved");
        stands(read_new(&t, "west door"), [8.0 + 4.0 / 3.0, 0.0, WEST_WIDE, DOOR_HIGH]);
        t.draw(hole, "4.333333,0.");
        let said = differs(&mut job, &t);
        assert!(said.len() == 1 && said[0].contains("moved 3 ft east"), "{said:?}");
        stands(read_new(&t, "west door"), [12.0 + 1.0 / 3.0, 0.0, WEST_WIDE, DOOR_HIGH]);
    }
}

#[test]
fn point_1_a_door_with_no_body_in_a_larger_hole_keeps_the_place_it_is_given() {
    // A rough opening 2 in wider and 1 in higher, 1 in either side, starting at the same floor: the door stands in it where it is placed.
    let (mut job, mut t, door, hole) = west();
    let shape = t.of_a(door, "IFCPRODUCTDEFINITIONSHAPE");
    t.swap(door, &format!("#{shape},"), "$,");
    t.widen(hole, ",2.666667,", ",2.833333,");
    assert_eq!(differs(&mut job, &t), Vec::<String>::new());
    stands(read_new(&t, "west door"), [8.0 + 4.0 / 3.0, 0.0, WEST_WIDE, DOOR_HIGH]);
}

#[test]
fn point_1_a_door_moved_to_as_far_from_the_other_end_of_its_wall_is_moved() {
    // A 40 ft wall with a 3 ft door centered 10 ft from its west end, then 10 ft from its east: 20 ft east.
    let mut job = Job::new("One wall (not a real job)", "test", "test");
    let l = ed::storey(&mut job, "first floor", "0 ft", "9 ft", MADE).unwrap();
    let w = ed::wall_type(&mut job, "wall 6 in", "6 in", MADE).unwrap();
    let wall = ed::walls(&mut job, &l, &w, &[[0.0, 0.0], [40.0, 0.0]], false, Top::Height("9 ft"), MADE).unwrap().remove(0);
    let d = ed::opening_type_for(&mut job, Kind::Door, "36 in", "80 in", MADE).unwrap();
    ed::opening(&mut job, &wall, Kind::Door, &d, OnWall::Offset("10 ft"), "0 ft", MADE).unwrap();
    let mut t = Text::of(&export(&mut job, "wall.ifc", WHEN).unwrap().text);
    let door = *t.0.iter().find(|(_, l)| l.starts_with("IFCDOOR(")).unwrap().0;
    for thing in [door, t.hole(door)] {
        t.draw(thing, "21.5,0.");
    }
    let said = differs(&mut job, &t);
    assert!(said.len() == 1 && said[0].contains("moved 20 ft east"), "{said:?}");
}

// ---- Point 2: nothing written out names a folder of the machine.

/// A drawing laid from a folder away from the job, given its scale, and a wall traced over it.
fn traced(old: bool) -> Job {
    let mut job = Job::new("Traced (not a real job)", "test", "test");
    let l = ed::storey(&mut job, "first floor", "0 ft", "9 ft", MADE).unwrap();
    let read = plans::Read { file: "../../srv/client/Maple Lane (2026)/farmhouse.pdf", page: 4, bytes: 9, checksum: "0123456789abcdef", size: [792.0, 612.0] };
    let d = plans::add(&mut job, &l, "A-1", read, MADE).unwrap();
    plans::calibrate(&mut job, &d, [0.0, 0.0], [720.0, 0.0], "40 ft", MADE).unwrap();
    let mut from = plans::traced_from(&mut job, &d).unwrap();
    if old {
        from = "traced from A-1 (../../srv/client/Maple Lane (2026)/farmhouse.pdf, page 4)".into();
    }
    let how = Entered { status: Status::Assumed, source: &from };
    let w = ed::wall_type(&mut job, "wall 6 in", "6 in", MADE).unwrap();
    ed::walls(&mut job, &l, &w, &[[0.0, 0.0], [40.0, 0.0], [40.0, 28.0], [0.0, 28.0]], true, Top::Height("9 ft"), how).unwrap();
    assert_eq!(plans::traced_over(&mut job, &d).unwrap().len(), 4, "each wall is known by its source to be traced over it");
    job
}

#[test]
fn point_2_a_traced_job_goes_out_with_the_drawings_name_and_no_folder() {
    // A job traced now, and one saved before this with the folder in each source.
    for old in [false, true] {
        let mut job = traced(old);
        if old {
            let saved = file::save(&mut job);
            let mut back = file::load(&saved).unwrap().0;
            assert_eq!(file::save(&mut back), saved, "it opens as it was");
        }
        let text = export(&mut job, "traced.ifc", WHEN).unwrap().text;
        // Four walls, each with its line, its type and its height sourced to the drawing.
        assert_eq!(text.matches("traced from A-1 (farmhouse.pdf, page 4)").count(), 12);
        for folder in ["/srv/client", "Maple Lane", "../"] {
            assert!(!text.contains(folder), "{folder} is in the BIM file");
        }
        for e in view::elements(&mut job) {
            for r in e.rows {
                assert!(!format!("{} {} {}", r.text, r.basis, r.note).contains("Maple Lane"), "{r:?}");
            }
        }
    }
}

#[test]
fn point_2_a_source_keeps_all_but_the_folder() {
    for (was, is) in [
        ("traced from A-1 (plan.pdf, page 1)", "traced from A-1 (plan.pdf, page 1)"),
        ("traced from A-1 (../x/plan.pdf, page 1); 2 openings in it", "traced from A-1 (plan.pdf, page 1); 2 openings in it"),
        ("traced from A-1 (old) (../x (2026)/plan, rev 2.pdf, page 12)", "traced from A-1 (old) (plan, rev 2.pdf, page 12)"),
        ("traced from 1/4 in plan (plan.pdf, page 1)", "traced from 1/4 in plan (plan.pdf, page 1)"),
        (r"traced from A-1 (..\Clients\plan.pdf, page 1)", "traced from A-1 (plan.pdf, page 1)"),
        ("moved: traced from A (a/p.pdf, page 1), then traced from B (b/q.pdf, page 2)", "moved: traced from A (p.pdf, page 1), then traced from B (q.pdf, page 2)"),
        ("field sheet 3/4, by P. Mason", "field sheet 3/4, by P. Mason"),
    ] {
        assert_eq!(plans::without_folder(was), is);
    }
}

#[test]
fn point_2_a_partys_copy_holds_the_drawings_name_alone() {
    let mut job = traced(true);
    let copy = copyback::copy_sent(&mut job, "Cedar Framing", copyback::Sent::Unpriced).unwrap().text;
    assert!(!copy.contains("/srv/client") && !copy.contains("Maple Lane"), "a folder is in the copy");
    assert!(copy.contains("\"farmhouse.pdf\"") && copy.contains("traced from A-1 (farmhouse.pdf, page 4)"));
    // It comes back unchanged: nothing differs, and the job's own drawing is where it was.
    let mut back = file::load(&copy).unwrap().0;
    let got = copyback::compare(&mut job, &mut back).unwrap();
    assert!(got.changes.is_empty(), "{:?}", got.changes);
    assert!(file::save(&mut job).contains("Maple Lane (2026)/farmhouse.pdf"));
}

// ---- Point 3: a room as a design program shows it, and the marks.

/// A thing's body: the area it is drawn round and how far it is pushed.
fn body(f: &File, thing: &Entity) -> (f64, f64) {
    let shape = get(f, &thing.args[6]);
    let pushed = get(f, &list(&get(f, &list(&shape.args[2])[0]).args[3])[0]);
    let line = get(f, &get(f, &pushed.args[0]).args[2]);
    let ring: Vec<[f64; 2]> = list(&line.args[0]).iter().map(|p| list(&get(f, p).args[0])).map(|c| [num(&c[0]), num(&c[1])]).collect();
    ((ring.windows(2).map(|w| w[0][0] * w[1][1] - w[1][0] * w[0][1]).sum::<f64>() / 2.0).abs(), num(&pushed.args[3]))
}

#[test]
fn point_3_a_room_has_its_number_and_its_name_and_stops_at_its_ceiling() {
    let mut job = sample::house();
    let f = parse(export(&mut job, "house.ifc", WHEN).unwrap().text.as_bytes()).unwrap();
    let rooms: Vec<&Entity> = f.entities.values().filter(|e| e.name == "IFCSPACE").collect();
    assert_eq!(rooms.len(), 10);
    let mut tall = Vec::new();
    for r in &rooms {
        assert!(!word(&r.args[2]).is_empty() && !word(&r.args[7]).is_empty(), "{r:?}");
        tall.push(body(&f, r).1);
    }
    // The first floor's partitions stop at 9 ft, under the second floor's 12 in; the second floor's at 8 ft.
    tall.sort_by(f64::total_cmp);
    assert_eq!(tall, [8.0, 8.0, 8.0, 8.0, 8.0, 9.0, 9.0, 9.0, 9.0, 9.0]);
    let living = rooms.iter().find(|r| word(&r.args[7]) == "living room").unwrap();
    assert_eq!(word(&living.args[2]), "101");
    let (area, high) = body(&f, living);
    // 39.5 x 15.5625 = 614.71875 SF, x 9 = 5,532.47 CF.
    assert!(near(area, 614.71875) && (area * high - 5532.47).abs() < 0.01, "{area} x {high}");
}

#[test]
fn point_3_a_room_under_a_floor_with_a_half_wall_in_it_stops_at_the_floor() {
    // 20 by 12, 10 ft to the next level, a 12 in floor over it, and a 3 ft 6 in half wall: 9 ft, not 3 ft 6 in and not 10 ft.
    let mut job = Job::new("One room (not a real job)", "test", "test");
    let l = ed::storey(&mut job, "first floor", "0 ft", "10 ft", MADE).unwrap();
    let up = ed::storey(&mut job, "second floor", "10 ft", "9 ft", MADE).unwrap();
    let w = ed::wall_type(&mut job, "wall 6 in", "6 in", MADE).unwrap();
    let around = [[0.0, 0.0], [20.0, 0.0], [20.0, 12.0], [0.0, 12.0]];
    ed::walls(&mut job, &l, &w, &around, true, Top::Height("10 ft"), MADE).unwrap();
    ed::walls(&mut job, &l, &w, &[[8.0, 0.0], [8.0, 12.0]], false, Top::Height("42 in"), MADE).unwrap();
    let t = ed::floor_type(&mut job, "Framed floor, 12 in", "12 in", MADE).unwrap();
    ed::floor(&mut job, &up, &t, ed::FloorBy::Points(&around), MADE).unwrap();
    ed::room(&mut job, &l, "den", [14.0, 6.0], MADE).unwrap();
    let f = parse(export(&mut job, "den.ifc", WHEN).unwrap().text.as_bytes()).unwrap();
    let den = f.entities.values().find(|e| e.name == "IFCSPACE").unwrap();
    // It has no number: its name is both.
    assert_eq!((word(&den.args[2]), word(&den.args[7])), ("den", "den"));
    assert!(near(body(&f, den).1, 9.0), "{:?}", body(&f, den));
}

#[test]
fn point_3_a_room_of_this_programs_file_comes_back_by_its_name_and_number() {
    let text = export(&mut sample::house(), "house.ifc", WHEN).unwrap().text;
    let mut back = Job::new("read back (not a real job)", "test", "test");
    import(&mut back, text.as_bytes(), "house.ifc", REV_B).unwrap();
    let mut q = back.world.query::<(&Node, &Room)>();
    let rooms: BTreeMap<String, Option<String>> = q.iter(&back.world).map(|(n, r)| (n.name.clone(), r.number.as_ref().and_then(|v| v.value.clone()))).collect();
    assert_eq!(rooms.get("living room"), Some(&Some("101".to_string())), "{rooms:?}");
}

#[test]
fn point_3_a_file_sent_before_this_says_nothing_of_its_rooms_names() {
    // A room had no Name in it, and its name in LongName.
    let mut job = sample::house();
    let mut t = Text::of(&export(&mut job, "house.ifc", WHEN).unwrap().text);
    let rooms: Vec<u64> = t.0.iter().filter(|(_, l)| l.starts_with("IFCSPACE(")).map(|(n, _)| *n).collect();
    for r in rooms {
        let line = t.0[&r].clone();
        let mut parts = line.splitn(4, ',');
        let (guid, none, _, rest) = (parts.next().unwrap(), parts.next().unwrap(), parts.next().unwrap(), parts.next().unwrap());
        t.0.insert(r, format!("{guid},{none},$,{rest}"));
    }
    assert_eq!(differs(&mut job, &t), Vec::<String>::new());
    // And a number the designer changed is said.
    let mut t = Text::of(&export(&mut job, "house.ifc", WHEN).unwrap().text);
    let living = *t.0.iter().find(|(_, l)| l.starts_with("IFCSPACE(") && l.contains("'living room'")).unwrap().0;
    t.swap(living, "'101'", "'A101'");
    let said = differs(&mut job, &t);
    assert!(said.len() == 1 && said[0].contains("numbered A101 where the job has 101"), "{said:?}");
}

#[test]
fn point_3_each_doors_and_windows_mark_is_its_tag() {
    let mut job = sample::house();
    let page = page::page(&mut job, page::Party::Architect, None, Err("no picture"), "2026-01-31").unwrap().html;
    let f = parse(export(&mut job, "house.ifc", WHEN).unwrap().text.as_bytes()).unwrap();
    let tags = |class: &str| -> Vec<String> {
        let mut t: Vec<String> = f.entities.values().filter(|e| e.name == class).map(|e| word(&e.args[7]).to_string()).collect();
        t.sort_by_key(|t| t[1..].parse::<usize>().unwrap());
        t
    };
    assert_eq!(tags("IFCDOOR"), (1..=9).map(|n| format!("D{n}")).collect::<Vec<_>>());
    assert_eq!(tags("IFCWINDOW"), (1..=17).map(|n| format!("W{n}")).collect::<Vec<_>>());
    assert!(page.contains("D9") && page.contains("W17"), "the architect's page has them");
}

// ---- Point 4: which quantities are which.

#[test]
fn point_4_the_file_says_whose_each_set_of_quantities_is() {
    let written = export(&mut sample::house(), "house.ifc", WHEN).unwrap();
    let f = parse(written.text.as_bytes()).unwrap();
    let ours: Vec<&Entity> = f.entities.values().filter(|e| e.name == "IFCELEMENTQUANTITY" && word(&e.args[2]) == format!("{}_Quantities", name::NAME)).collect();
    assert!(ours.len() >= 18, "{}", ours.len());
    for q in ours {
        let said = word(&q.args[3]);
        assert!(said.contains("the base quantities are the body's") && said.contains("these are the estimate's") && said.contains("outside face round the corner"), "{said}");
    }
    assert_eq!(written.notes.iter().filter(|n| n.contains("base quantities") && n.contains("estimate's")).count(), 1, "{:?}", written.notes);
}
