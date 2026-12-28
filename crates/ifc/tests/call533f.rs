//! Contract 533F (DECISIONS.md call 533): the BIM file's base quantities are its solids', by the standard's own definitions; a revised
//! file brought into the job it came from says what changed and changes nothing; a slab on grade comes back as one; what the file does
//! not write is said. The figures on paper are in `demos/ifcqto.md` and `demos/ifcrev.md`. Everything is made up.

use buildos_ifc::step::{parse, Entity, File, V};
use buildos_ifc::{import, revised as read, take_revised, write::export};
use buildos_world::editing::{self as ed, ByWalls, Entered, FloorBy, Top};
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

/// The figures of one named set on each thing that has it, by the thing's number in the file.
fn sets(f: &File, called: &str) -> BTreeMap<u64, BTreeMap<String, f64>> {
    let mut out = BTreeMap::new();
    for rel in f.entities.values().filter(|e| e.name == "IFCRELDEFINESBYPROPERTIES") {
        let set = get(f, &rel.args[5]);
        if set.name != "IFCELEMENTQUANTITY" || word(&set.args[2]) != called {
            continue;
        }
        let figures: BTreeMap<String, f64> = list(&set.args[5]).iter().map(|q| get(f, q)).map(|q| (word(&q.args[0]).to_string(), num(&q.args[3]))).collect();
        for thing in list(&rel.args[4]) {
            let V::Ref(id) = thing else { continue };
            out.insert(*id, figures.clone());
        }
    }
    out
}

/// The rectangle a thing's body is, and how far it is pushed: long, across, up.
fn solid(f: &File, thing: &Entity) -> [f64; 3] {
    let shape = get(f, &thing.args[6]);
    let body = list(&shape.args[2]).iter().map(|r| get(f, r)).find(|r| word(&r.args[1]) == "Body").unwrap();
    let pushed = get(f, &list(&body.args[3])[0]);
    let rect = get(f, &pushed.args[0]);
    assert_eq!(rect.name, "IFCRECTANGLEPROFILEDEF");
    [num(&rect.args[3]), num(&rect.args[4]), num(&pushed.args[3])]
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.001
}

#[test]
fn point_1_each_walls_and_footings_base_quantities_are_its_solids() {
    let f = parse(export(&mut sample::house(), "house.ifc", WHEN).unwrap().text.as_bytes()).unwrap();
    let walls = sets(&f, "Qto_WallBaseQuantities");
    let ours = sets(&f, &format!("{}_Quantities", name::NAME));
    let mut cut: BTreeMap<u64, f64> = BTreeMap::new();
    for rel in f.entities.values().filter(|e| e.name == "IFCRELVOIDSELEMENT") {
        let [w, _, h] = solid(&f, get(&f, &rel.args[5]));
        let V::Ref(wall) = rel.args[4] else { continue };
        *cut.entry(wall).or_default() += w * h;
    }
    let mut seen = 0;
    for (id, e) in f.entities.iter().filter(|(_, e)| e.name == "IFCWALL") {
        let [l, t, h] = solid(&f, e);
        let q = &walls[id];
        let gross = l * h;
        assert!(near(q["Length"], l) && near(q["Width"], t) && near(q["Height"], h), "{}: {q:?} beside {l} x {t} x {h}", word(&e.args[2]));
        assert!(near(q["GrossSideArea"], gross) && near(q["NetSideArea"], gross - cut.get(id).copied().unwrap_or(0.0)), "{}: {q:?} beside {gross}", word(&e.args[2]));
        seen += 1;
    }
    assert!(seen >= 16, "{seen}");
    // By hand (demos/ifcqto.md): 40 by 28 on the walls' middles, 6 in thick, 10 ft high, drawn south, east, north, west.
    for (called, body, outside) in [("south wall", 40.5, 40.5), ("east wall", 28.0, 28.5), ("north wall", 40.0, 40.5), ("west wall", 27.5, 28.5)] {
        let on_paper = f.entities.iter().filter(|(_, e)| e.name == "IFCWALL" && word(&e.args[2]) == called).filter(|(id, _)| near(walls[id]["Height"], 10.0)).count();
        assert!(on_paper >= 1, "{called}");
        for (id, _) in f.entities.iter().filter(|(_, e)| e.name == "IFCWALL" && word(&e.args[2]) == called) {
            assert!(near(walls[id]["Length"], body), "{called}: {:?}", walls[id]);
            // The estimate's own, beside it, by names that say which they are.
            assert!(near(ours[id]["Length, outside face"], outside), "{called}: {:?}", ours[id]);
            assert!(near(ours[id]["Area, outside face"], outside * walls[id]["Height"]), "{called}: {:?}", ours[id]);
        }
    }
}

#[test]
fn point_1_a_strip_footings_base_quantities_are_its_solids() {
    let mut job = Job::new("Footings (not a real job)", "test", "test");
    let l = ed::storey(&mut job, "foundation", "0 ft", "9 ft", MADE).unwrap();
    let t = ed::footing_type(&mut job, "footing 24 in", "24 in", MADE).unwrap();
    ed::footings(&mut job, &l, &t, &[[0.0, 0.0], [40.0, 0.0], [40.0, 28.0], [0.0, 28.0]], true, "12 in", MADE).unwrap();
    let f = parse(export(&mut job, "footings.ifc", WHEN).unwrap().text.as_bytes()).unwrap();
    let (footings, ours) = (sets(&f, "Qto_FootingBaseQuantities"), sets(&f, &format!("{}_Quantities", name::NAME)));
    let (mut lengths, mut volume, mut drawn) = (Vec::new(), 0.0, 0.0);
    for (id, e) in f.entities.iter().filter(|(_, e)| e.name == "IFCFOOTING") {
        let [l, w, d] = solid(&f, e);
        let q = &footings[id];
        assert!(near(q["Length"], l) && near(q["Width"], w) && near(q["Height"], d) && near(q["NetVolume"], l * w * d), "{q:?} beside {l} x {w} x {d}");
        lengths.push(l);
        volume += q["NetVolume"];
        drawn += ours[id]["Volume"];
    }
    // 24 in wide by 12 in deep, round 40 by 28: 40 + 2, 28, 40 and 28 - 2 long; 136 ft x 2 SF = 272 CF both ways.
    lengths.sort_by(f64::total_cmp);
    assert_eq!(lengths, [26.0, 28.0, 40.0, 42.0]);
    assert!(near(volume, 272.0) && near(drawn, 272.0), "{volume} {drawn}");
}

#[test]
fn point_1_a_slab_with_an_opening_has_its_gross_area_with_the_opening_in_it() {
    let mut job = Job::new("A slab (not a real job)", "test", "test");
    let l = ed::storey(&mut job, "first floor", "0 ft", "9 ft", MADE).unwrap();
    let w = ed::wall_type(&mut job, "wall 6 in", "6 in", MADE).unwrap();
    let t = ed::floor_type(&mut job, "House slab, 4 in", "4 in", MADE).unwrap();
    ed::walls(&mut job, &l, &w, &[[0.0, 0.0], [40.0, 0.0], [40.0, 40.0], [0.0, 40.0]], true, Top::Height("9 ft"), MADE).unwrap();
    ed::walls(&mut job, &l, &w, &[[15.0, 15.0], [25.0, 15.0], [25.0, 25.0], [15.0, 25.0]], true, Top::Height("9 ft"), MADE).unwrap();
    ed::floor(&mut job, &l, &t, FloorBy::WallsAs(ByWalls { open: &[[20.0, 20.0]], ..ByWalls::default() }), MADE).unwrap();
    let f = parse(export(&mut job, "slab.ifc", WHEN).unwrap().text.as_bytes()).unwrap();
    let profile = f.entities.values().find(|e| e.name == "IFCARBITRARYPROFILEDEFWITHVOIDS").unwrap();
    let round = |line: &V| -> Vec<[f64; 2]> { list(&get(&f, line).args[0]).iter().map(|p| list(&get(&f, p).args[0])).map(|c| [num(&c[0]), num(&c[1])]).collect() };
    let area = |r: &[[f64; 2]]| (r.windows(2).map(|w| w[0][0] * w[1][1] - w[1][0] * w[0][1]).sum::<f64>() / 2.0).abs();
    let (outer, hole) = (area(&round(&profile.args[2])), area(&round(&list(&profile.args[3])[0])));
    // 40 ft 6 in square to the outside of its walls: 1,640.25 SF, 162 LF round it; the opening is about 10 ft square.
    assert!(near(outer, 1640.25) && hole > 80.0, "{outer} {hole}");
    let q = sets(&f, "Qto_SlabBaseQuantities").into_values().next().unwrap();
    assert!(near(q["GrossArea"], outer) && near(q["NetArea"], outer - hole) && near(q["Perimeter"], 162.0), "{q:?} beside {outer} less {hole}");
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
    /// The first thing of a class with this name, in the order written: the first floor's stand before the second's.
    fn named(&self, class: &str, called: &str) -> u64 {
        *self.0.iter().find(|(_, t)| t.starts_with(&format!("{class}('")) && t.contains(&format!(",'{called}',"))).unwrap_or_else(|| panic!("no {class} {called}")).0
    }
    fn refs(&self, n: u64) -> Vec<u64> {
        self.0[&n].split('#').skip(1).map(|p| p.chars().take_while(char::is_ascii_digit).collect::<String>().parse().unwrap()).collect()
    }
    /// The first line of a class that a thing is made of, however far down.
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
    /// Take a line out, and its number out of every list; what is only about it goes too.
    fn gone(&mut self, n: u64) {
        self.0.remove(&n);
        let me = format!("#{n}");
        let is = |t: &str| t.match_indices(&me).any(|(at, _)| !t[at + me.len()..].starts_with(|c: char| c.is_ascii_digit()));
        let about: Vec<u64> = self.0.iter().filter(|(_, t)| is(t)).map(|(n, _)| *n).collect();
        for a in about {
            let t = self.0[&a].clone();
            if t.contains(&format!("({me})")) || t.starts_with("IFCRELFILLS") || t.starts_with("IFCRELVOIDS") {
                self.0.remove(&a);
            } else {
                self.0.insert(a, t.replace(&format!(",{me},"), ",").replace(&format!("({me},"), "(").replace(&format!(",{me})"), ")"));
            }
        }
    }
}

/// The judge's revision: the first floor's south wall 4 ft longer, its bath door taken out with the hole it stood in, and the second
/// floor's outline cut back 6 ft from the east.
fn revised(text: &str) -> String {
    let mut t = Text::of(text);
    let south = t.named("IFCWALL", "south wall");
    let rect = t.part(south, "IFCRECTANGLEPROFILEDEF");
    t.swap(rect, ",40.5,", ",44.5,");
    let middle = t.part(rect, "IFCCARTESIANPOINT");
    t.swap(middle, "((20.,0.))", "((22.,0.))");
    let line = t.part(south, "IFCPOLYLINE");
    let end = t.refs(line)[1];
    t.swap(end, "((40.,0.))", "((44.,0.))");
    let door = t.named("IFCDOOR", "bath door");
    let hole = *t.0.iter().find(|(_, l)| l.starts_with("IFCRELFILLS") && l.contains(&format!(",#{door})"))).unwrap().0;
    let hole = t.refs(hole)[0];
    t.gone(door);
    t.gone(hole);
    let slab = *t.0.iter().filter(|(_, l)| l.starts_with("IFCSLAB(") && l.contains(".FLOOR.")).map(|(n, _)| n).next().unwrap();
    let outline = t.part(slab, "IFCPOLYLINE");
    let mut moved = 0;
    for p in t.refs(outline) {
        if t.0[&p].contains("((40.25,") {
            t.swap(p, "((40.25,", "((34.25,");
            moved += 1;
        }
    }
    assert_eq!(moved, 2);
    t.text()
}

#[test]
fn point_2_a_revised_file_says_what_differs_and_changes_nothing() {
    let mut job = sample::house();
    let text = export(&mut job, "house.ifc", WHEN).unwrap().text;
    let before = file::save(&mut job);
    let why = import(&mut job, revised(&text).as_bytes(), "rev-b.ifc", REV_B).unwrap_err();
    println!("{why}");
    // 40 ft to 44 ft; 2 ft 6 in by 6 ft 8 in; 40.5 x 28.5 = 1,154.25 SF to 34.5 x 28.5 = 983.25, 171.00 less.
    assert!(why.contains("2 things differ"), "{why}");
    assert!(why.contains("south wall, first floor: 4 ft longer, 44 ft where the job has 40 ft"), "{why}");
    assert!(why.contains("In the job and not in the model, and it stays: bath door, first floor"), "{why}");
    assert!(why.contains("floor, second floor: 171.00 SF less, 983.25 SF where the job has 1,154.25 SF; 34 ft 6 in by 28 ft 6 in where the job has 40 ft 6 in by 28 ft 6 in"), "{why}");
    assert!(why.contains("Nothing in the job was changed"), "{why}");
    assert!(!why.contains("counted twice") && !why.contains("take out of the job"), "{why}");
    assert_eq!(file::save(&mut job), before, "nothing was changed");
}

#[test]
fn point_2_the_same_file_is_the_job_as_it_is() {
    let mut job = sample::house();
    let text = export(&mut job, "house.ifc", WHEN).unwrap().text;
    let before = file::save(&mut job);
    let why = import(&mut job, text.as_bytes(), "house.ifc", REV_B).unwrap_err();
    assert!(why.contains("this model is already in the job: nothing was brought in"), "{why}");
    assert_eq!(file::save(&mut job), before);
}

#[test]
fn point_2_a_levels_height_that_differs_is_said() {
    let mut job = sample::house();
    let text = export(&mut job, "house.ifc", WHEN).unwrap().text;
    let mut t = Text::of(&text);
    let level = t.named("IFCBUILDINGSTOREY", "first floor");
    let set = *t.0.iter().find(|(_, l)| l.starts_with("IFCRELDEFINESBYPROPERTIES(") && l.contains(&format!("(#{level})"))).unwrap().0;
    let height = t.part(set, "IFCQUANTITYLENGTH");
    t.swap(height, ",10.,", ",10.5,");
    let why = import(&mut job, t.text().as_bytes(), "rev-b.ifc", REV_B).unwrap_err();
    assert!(why.contains("1 thing differs") && why.contains("first floor: 10 ft 6 in high where the job has 10 ft"), "{why}");
}

fn path_of(job: &mut Job, called: &str, kind: Kind) -> Option<String> {
    let mut q = job.world.query::<(&Node, &Kind)>();
    q.iter(&job.world).filter(|(n, k)| n.name == called && **k == kind).map(|(n, _)| n.path.clone()).min()
}

/// The same thing taken: the wall is 44 ft and the second floor 983.25 SF, by the file's word. The bath door is not in the file: it stays
/// and is named, for the file cannot say who took it out, and goes only where that is asked for (the ruling on 533F).
#[test]
fn point_2_the_changes_taken_are_in_the_job_assumed_and_sourced() {
    let mut job = sample::house();
    let text = revised(&export(&mut job, "house.ifc", WHEN).unwrap().text);
    let (wall, door) = (path_of(&mut job, "south wall", Kind::Wall).unwrap(), path_of(&mut job, "bath door", Kind::Door).unwrap());
    let done = take_revised(&mut job, text.as_bytes(), "rev-b.ifc", REV_B, false).unwrap();
    assert_eq!((done.taken.len(), done.left.len(), done.stayed.clone(), done.out.len()), (2, 0, vec!["bath door, first floor".to_string()], 0), "{done:#?}");
    let e = job.find(&wall).unwrap();
    let line = job.world.get::<building::Wall>(e).unwrap().line.clone();
    assert_eq!((line.value, line.status), (Some([[0.0, 0.0], [44.0, 0.0]]), Status::Assumed));
    assert!(line.source.starts_with("revision B: rev-b.ifc, \"south wall\", wall #") && line.source.ends_with(" in the file"), "{}", line.source);
    assert!(job.find(&door).is_some());
    let areas: Vec<f64> = { let mut q = job.world.query::<(&Kind, &Measure)>(); q.iter(&job.world).filter(|(k, _)| **k == Kind::Floor).filter_map(|(_, m)| m.0["plan_area"].value).collect() };
    assert!(areas.iter().any(|a| near(*a, 983.25)) && areas.iter().any(|a| near(*a, 1154.25)), "{areas:?}");
    let left = read(&mut job, text.as_bytes()).unwrap().unwrap();
    // The south wall now runs 4 ft past the east wall, and the job meets the two by its own rule: 3 in of body each, on the same lines.
    assert_eq!(left.lines(), [
        "south wall, first floor: its body is 44 ft 6 in long where the job writes it 44 ft 3 in, on a line of the same length",
        "east wall, first floor: its body is 28 ft long where the job writes it 28 ft 3 in, on a line of the same length",
    ]);
    assert_eq!(left.stays_lines(), ["bath door, first floor"]);
    let done = take_revised(&mut job, text.as_bytes(), "rev-b.ifc", REV_B, true).unwrap();
    assert_eq!((done.taken.len(), done.stayed.len(), done.out), (0, 0, vec![("bath door, first floor".to_string(), door.clone())]));
    assert!(job.find(&door).is_none());
}

/// The model's west end of the south wall goes 4 ft further west. A door put in at 37 ft since stays at 37 ft on the plan, which is 41 ft
/// along the wall now.
#[test]
fn point_2_a_door_put_in_since_stays_where_it_stood_when_its_wall_changes() {
    let mut job = sample::house();
    let mut t = Text::of(&export(&mut job, "house.ifc", WHEN).unwrap().text);
    let south = t.named("IFCWALL", "south wall");
    let line = t.part(south, "IFCPOLYLINE");
    let start = t.refs(line)[0];
    let was = t.0[&start].clone();
    t.0.insert(start, was.replace("((0.,0.))", "((-4.,0.))"));
    assert_ne!(t.0[&start], was, "the line's first end");
    let wall = path_of(&mut job, "south wall", Kind::Wall).unwrap();
    let kind = path_of(&mut job, "Door 2.5 ft × 6 ft 8 in", Kind::Type).unwrap();
    let door = ed::opening(&mut job, &wall, Kind::Door, &kind, ed::OnWall::Offset("37 ft"), "0 ft", MADE).unwrap();
    let done = take_revised(&mut job, t.text().as_bytes(), "rev-b.ifc", REV_B, false).unwrap();
    println!("{done:#?}");
    let e = job.find(&door).unwrap();
    assert!(near(job.world.get::<Opening>(e).unwrap().offset.feet().unwrap(), 41.0), "{:?}", job.world.get::<Opening>(e).unwrap().offset);
}

/// Every kind of change there is to take: a copy of the job is changed, goes out, and is taken back into the job.
#[test]
fn point_2_each_kind_of_change_is_said_and_taken() {
    let mut job = sample::house();
    let copy = &mut file::load(&file::save(&mut job)).unwrap().0;
    let window = {
        let mut q = copy.world.query::<(&Node, &Kind)>();
        q.iter(&copy.world).filter(|(_, k)| **k == Kind::Window).map(|(n, _)| (n.path.clone(), n.name.clone())).min().unwrap()
    };
    let set = |job: &mut Job, path: &str, f: &dyn Fn(&mut Opening)| {
        let e = job.find(path).unwrap();
        let mut o = job.world.get::<Opening>(e).unwrap().clone();
        f(&mut o);
        job.put(path, o).unwrap();
    };
    let front = path_of(copy, "front door", Kind::Door).unwrap();
    // The front door 3 ft along its wall; a window's sill to 40 in and its size to 2 ft by 3 ft.
    set(copy, &front, &|o| o.offset.value = Some(Len::One(o.offset.feet().unwrap() + 3.0)));
    let small = ed::opening_type_for(copy, Kind::Window, "2 ft", "3 ft", MADE).unwrap();
    set(copy, &window.0, &|o| {
        o.sill.value = Some(Len::One(40.0 / 12.0));
        o.type_name.value = Some(small.clone());
    });
    // The hall partition 1 ft north; the second level up 1 ft and the first with it to 11 ft.
    let hall = path_of(copy, "hall partition", Kind::Wall).unwrap();
    ed::move_by(copy, &hall, 0.0, 1.0, MADE).unwrap();
    for (called, up, high) in [("first floor", 0.0, 11.0), ("second floor", 11.0, 0.0)] {
        let path = path_of(copy, called, Kind::Storey).unwrap();
        let e = copy.find(&path).unwrap();
        let mut level = copy.world.get::<building::Level>(e).unwrap().clone();
        level.elevation.value = Some(Len::One(up));
        if high > 0.0 {
            level.height.value = Some(Len::One(high));
        }
        copy.put(&path, level).unwrap();
    }
    copy.derive();
    let text = export(copy, "house.ifc", WHEN).unwrap().text;
    let rev = read(&mut job, text.as_bytes()).unwrap().unwrap();
    let said = rev.lines().join("\n");
    println!("{said}");
    for one in ["second floor: its floor at 11 ft where the job has 10 ft", "first floor: 11 ft high where the job has 10 ft", "front door, first floor: moved 3 ft", "2 ft by 3 ft where the job has", "3 ft 4 in over the floor at its foot where the job has", "hall partition, first floor: moved 1 ft north"] {
        assert!(said.contains(one), "it does not say {one:?}:\n{said}");
    }
    let done = take_revised(&mut job, text.as_bytes(), "rev-b.ifc", REV_B, false).unwrap();
    println!("{done:#?}");
    let after = read(&mut job, text.as_bytes()).unwrap().unwrap();
    println!("STILL {:#?}", after.lines());
    assert!(after.differs.is_empty(), "{:#?}", after.lines());
}

/// A partition with its door, a door in a wall the job has, and a pipe: in the file and not in the job.
#[test]
fn point_2_what_is_new_is_said_and_taken() {
    let mut job = sample::house();
    let text = export(&mut job, "house.ifc", WHEN).unwrap().text;
    for (called, kind) in [("front door", Kind::Door), ("partition at 14", Kind::Wall)] {
        let path = path_of(&mut job, called, kind).unwrap();
        ed::remove(&mut job, &path).unwrap();
    }
    let rev = read(&mut job, text.as_bytes()).unwrap().unwrap();
    let said = rev.lines().join("\n");
    println!("{said}");
    assert!(said.contains("front door, first floor: not in the job: a door, 3 ft by 6 ft 8 in"), "{said}");
    assert!(said.contains("partition at 14, first floor: not in the job: a wall, 12 ft long"), "{said}");
    let n = rev.differs.len();
    let done = take_revised(&mut job, text.as_bytes(), "rev-b.ifc", REV_B, false).unwrap();
    println!("{done:#?}");
    assert_eq!(done.taken.len() + done.left.len(), n, "each is taken or left: {done:#?}");
    let door = path_of(&mut job, "front door", Kind::Door).unwrap();
    let e = job.find(&door).unwrap();
    assert_eq!(job.world.get::<Opening>(e).unwrap().offset.status, Status::Assumed);
    assert!(path_of(&mut job, "partition at 14", Kind::Wall).is_some());
}

/// Another program's model, brought in, and its next revision: told by the names its things came in with.
#[test]
fn point_2_another_programs_next_revision_is_read_against_what_came_in() {
    let mut t = Text::of(&export(&mut sample::house(), "house.ifc", WHEN).unwrap().text);
    let notes: Vec<u64> = t.0.iter().filter(|(_, l)| l.starts_with("IFCPROPERTYSET(") && l.contains("_Values'")).map(|(n, _)| *n).collect();
    for n in notes {
        t.swap(n, "_Values'", "_Other'");
    }
    let first = t.text();
    let mut job = Job::new("The estimator's own (not a real job)", "test", "test");
    import(&mut job, first.as_bytes(), "a.ifc", MADE).unwrap();
    let same = read(&mut job, first.as_bytes()).unwrap().unwrap();
    assert!(same.differs.is_empty(), "{:#?}", same.lines());
    let rev = read(&mut job, revised(&first).as_bytes()).unwrap().unwrap();
    assert_eq!((rev.lines().len(), rev.stays_lines()), (2, vec!["bath door, first floor".to_string()]), "{:#?}", rev.lines());
    let said = rev.lines().join("\n");
    assert!(said.contains("south wall, first floor: 4 ft longer") && said.contains("171.00 SF less"), "{said}");
}

/// Another house altogether is no revision, and is brought in or refused as it always was.
#[test]
fn point_2_another_model_is_no_revision() {
    let text = export(&mut sample::house(), "house.ifc", WHEN).unwrap().text;
    let mut job = Job::new("Another (not a real job)", "test", "test");
    ed::storey(&mut job, "first floor", "0 ft", "10 ft", MADE).unwrap();
    assert_eq!(read(&mut job, text.as_bytes()).unwrap(), None);
    assert!(take_revised(&mut job, text.as_bytes(), "a.ifc", REV_B, false).unwrap_err().contains("does not hold what this model describes"));
}

#[test]
fn point_3_a_slab_on_grade_out_and_back_is_one_and_types_keep_their_names() {
    let text = export(&mut sample::house(), "house.ifc", WHEN).unwrap().text;
    let mut back = Job::new("read back (not a real job)", "test", "test");
    let brought = import(&mut back, text.as_bytes(), "house.ifc", REV_B).unwrap();
    let names: Vec<String> = { let mut q = back.world.query::<(&Node, &Kind)>(); q.iter(&back.world).filter(|(_, k)| **k == Kind::Type).map(|(n, _)| n.name.clone()).collect() };
    for kept in ["Slab on grade, 4 in", "Framed floor, 12 in", "Door 2.5 ft × 6 ft 8 in", "Outside wall, 6 in"] {
        assert!(names.iter().any(|n| n == kept), "{kept}: {names:?}");
    }
    assert!(!names.iter().any(|n| n.starts_with("floor ")), "{names:?}");
    assert!(brought.notes.iter().any(|n| n.contains("types came back by name and size")), "{:#?}", brought.notes);
    let again = export(&mut back, "back.ifc", WHEN).unwrap().text;
    assert_eq!((text.matches(".BASESLAB.").count(), again.matches(".BASESLAB.").count()), (1, 1));
    assert_eq!((text.matches(",.FLOOR.)").count(), again.matches(",.FLOOR.)").count()), (1, 1));
}

#[test]
fn point_3_another_programs_slab_on_grade_comes_in_as_one() {
    let mut t = Text::of(&export(&mut sample::house(), "house.ifc", WHEN).unwrap().text);
    // Its own notes taken off, as another program's file has none.
    let notes: Vec<u64> = t.0.iter().filter(|(_, l)| l.starts_with("IFCPROPERTYSET(") && l.contains("_Values'")).map(|(n, _)| *n).collect();
    for n in notes {
        t.swap(n, "_Values'", "_Other'");
    }
    let mut back = Job::new("read back (not a real job)", "test", "test");
    import(&mut back, t.text().as_bytes(), "theirs.ifc", REV_B).unwrap();
    assert_eq!(export(&mut back, "back.ifc", WHEN).unwrap().text.matches(".BASESLAB.").count(), 1);
}

#[test]
fn point_4_the_file_says_what_it_does_not_write() {
    let said = export(&mut sample::house(), "house.ifc", WHEN).unwrap().not_written_said().join("\n");
    for line in ["build-ups: ", "wall, door or window ratings: ", "wall, door, window or run types: "] {
        assert!(said.contains(line), "{line}:\n{said}");
    }
    // A room's number is written since call 538: it is its `Name` (`call538d.rs`), and is not said to be left out.
    assert!(!said.contains("room number"), "{said}");
}
