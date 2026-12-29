//! Contract 495N: one count of what the price leaves out, in both windows and on paper; the price says what it leaves out. Every job is made
//! up, and every figure is worked by hand beside it.
use super::*;
use buildos_world::components::Class;
use buildos_world::editing as ed;
use buildos_world::sample;

const MADE_UP: ed::Entered = ed::Entered { status: Status::Known, source: "made-up" };

/// Both windows' resources for a job, read as the program reads them; the sheet on one tab is drawn.
fn drawn(mut job: Job, tab: Tab) -> World {
    job.derive();
    let mut doc = crate::build_doc("/nonexistent/495n.json".to_string(), None).expect("a new job");
    doc.job = job;
    doc.tab = tab;
    doc.revision += 1;
    let mut world = World::new();
    let ui = world.spawn_empty().id();
    let sheet = world.spawn_empty().id();
    world.insert_resource(doc);
    world.insert_resource(Snapshot::default());
    world.insert_resource(Fonts { regular: Handle::default(), medium: Handle::default(), semibold: Handle::default() });
    world.insert_resource(Cameras { ui, sheet });
    world.insert_resource(Scrolls::default());
    world.run_system_cached(crate::model::refresh).expect("the job is read");
    world.run_system_cached(rebuild).expect("the sheet is drawn");
    world.run_system_cached(crate::clusters::grow).expect("what has come to the job");
    world
}

/// The lettering below an entity, row by row.
fn said_on(world: &World, at: Entity) -> Vec<String> {
    let mut said: Vec<String> = world.get::<Text>(at).map(|t| t.0.clone()).into_iter().collect();
    for e in world.get::<Children>(at).map(|c| c.iter().collect::<Vec<_>>()).unwrap_or_default() {
        said.extend(said_on(world, e));
    }
    said
}

/// The table titled so: its lettering, and the row the map calls "Count of <title>: ...".
fn card(world: &mut World, title: &str) -> (Entity, String) {
    let start = format!("Count of {title}:");
    let (head, name) = world.query::<(Entity, &theme::Named)>().iter(world).find(|(_, n)| n.name.starts_with(&start)).map(|(e, n)| (e, n.name.clone())).expect("the card");
    (world.get::<ChildOf>(head).expect("in a card").parent(), name)
}

/// What the model window's price says, and the controls in it.
fn price_bar(world: &mut World) -> (Vec<String>, Vec<String>) {
    #[derive(Component)]
    struct Bar;
    world
        .run_system_cached(|mut c: Commands, fonts: Res<Fonts>, doc: Res<Doc>, snap: Res<Snapshot>| {
            c.spawn((Node::default(), Bar)).with_children(|p| crate::clusters::price_cluster(p, &fonts, &doc, &snap));
        })
        .expect("the price is drawn");
    let bar = world.query_filtered::<Entity, With<Bar>>().single(world).expect("one price");
    let said = said_on(world, bar);
    let mut names = Vec::new();
    let mut at = vec![bar];
    while let Some(e) = at.pop() {
        names.extend(world.get::<theme::Named>(e).map(|n| n.name.clone()));
        at.extend(world.get::<Children>(e).map(|c| c.iter().collect::<Vec<_>>()).unwrap_or_default());
    }
    world.despawn(bar);
    (said, names)
}

/// What the panel for one thing says.
fn panel(world: &mut World, path: &str) -> Vec<String> {
    #[derive(Component)]
    struct Panel;
    {
        let mut doc = world.resource_mut::<Doc>();
        doc.selected = Some(path.to_string());
        doc.revision += 1;
    }
    world.run_system_cached(crate::model::refresh).expect("the job is read");
    world
        .run_system_cached(|mut c: Commands, fonts: Res<Fonts>, doc: Res<Doc>, snap: Res<Snapshot>| {
            let el = snap.selected.as_ref().expect("a thing picked");
            c.spawn((Node::default(), Panel)).with_children(|p| crate::panels::selection(p, &fonts, &doc, &snap, el));
        })
        .expect("the panel is drawn");
    let at = world.query_filtered::<Entity, With<Panel>>().single(world).expect("one panel");
    let said = said_on(world, at);
    world.despawn(at);
    said
}

fn wall(job: &mut Job, level: &str, of: &str, y: f64, long: f64) -> String {
    ed::walls(job, level, of, &[[0.0, y], [long, y]], false, ed::Top::Height("9 ft"), MADE_UP).unwrap().remove(0)
}

/// A line on a thing, with its cost type and its price where it has them.
fn line(job: &mut Job, path: &str, what: &str, by: &str, class: Option<Class>, price: Option<&str>) {
    job.add_line(path, what, by, class, false).unwrap();
    if let Some(p) = price {
        job.set_on_line(path, "unit_cost", Some(what), Some(p), Status::Known, "made-up").unwrap();
    }
    job.derive();
}

fn begun() -> (Job, String, String) {
    let mut job = Job::new("Four walls (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "Ground", "0 ft", "9 ft", MADE_UP).unwrap();
    let of = ed::wall_type(&mut job, "Outside, 6 in", "6 in", MADE_UP).unwrap();
    (job, level, of)
}

/// Four walls 10 ft by 9 ft, 90 SF. Each has Siding at $2.00, $180.00, and Wrap and Hang with no price; wall 1 has a Trim by its own
/// typed quantity of 0 with no price, which waits for none. In all 4 x $180.00 = $720.00, and 8 lines left out.
fn four_walls() -> (Job, Vec<String>) {
    let (mut job, level, of) = begun();
    let walls: Vec<String> = (0..4).map(|n| wall(&mut job, &level, &of, 20.0 * f64::from(n), 10.0)).collect();
    for w in &walls {
        line(&mut job, w, "Siding", "net_area", Some(Class::Material), Some("2"));
        line(&mut job, w, "Wrap", "net_area", Some(Class::Material), None);
        line(&mut job, w, "Hang", "net_area", Some(Class::Subcontract), None);
    }
    line(&mut job, &walls[0], "Trim", "0", Some(Class::Material), None);
    (job, walls)
}

/// A room and the floor under it, both with Oak: the same floor twice; and a wall 20 ft by 9 ft at an allowance of $24.00/SF, $4,320.00,
/// over Siding at $6.00, $1,080.00, and Wrap with no price.
fn twice() -> (Job, String) {
    let (mut job, level, of) = begun();
    ed::walls(&mut job, &level, &of, &[[0.0, 0.0], [20.0, 0.0], [20.0, 10.0], [0.0, 10.0]], true, ed::Top::Height("9 ft"), MADE_UP).unwrap();
    let ft = ed::floor_type(&mut job, "Wood floor 12", "12 in", MADE_UP).unwrap();
    let floor = ed::floor(&mut job, &level, &ft, ed::FloorBy::Points(&[[0.0, 0.0], [20.0, 0.0], [20.0, 10.0], [0.0, 10.0]]), MADE_UP).unwrap().path;
    let den = ed::room(&mut job, &level, "Den", [6.0, 5.0], MADE_UP).unwrap();
    line(&mut job, &floor, "Oak", "plan_area", Some(Class::Material), Some("9"));
    line(&mut job, &den, "Oak", "floor_area", Some(Class::Material), Some("9"));
    let w = wall(&mut job, &level, &of, 30.0, 20.0);
    line(&mut job, &w, "Siding", "net_area", Some(Class::Material), Some("6"));
    line(&mut job, &w, "Wrap", "net_area", Some(Class::Material), None);
    job.set_division(&w, Some("Siding"), buildos_world::Division::ThermalAndMoistureProtection).unwrap();
    job.set_division(&w, Some("Wrap"), buildos_world::Division::ThermalAndMoistureProtection).unwrap();
    job.set(&w, "allowance", Some("24"), Status::Known, "made-up").unwrap();
    job.derive();
    (job, w)
}

/// The assembled sample with one material of it marked with no price.
fn assembled_short() -> Job {
    let mut job = sample::house_assembled();
    let lines: Vec<(String, String)> = view::estimate(&mut job).lines.iter().filter(|l| l.counts() && l.description == "Dampproofing, outside face").map(|l| (l.path.clone(), l.description.clone())).collect();
    assert!(lines.len() > 1, "the sample has dampproofing");
    for (path, what) in &lines {
        job.set_on_line(path, "unit_cost", Some(what), None, Status::Unknown, "no price entered").unwrap();
    }
    job.derive();
    job
}

fn lines_left(job: &mut Job) -> usize {
    let est = view::estimate(job);
    est.job_cost.left_out.len() - est.allowances.left_out.len()
}

/// Point 1: the price, Open items and the estimate as it is written out say one count, in the same words.
fn one_count(mut job: Job, by_hand: Option<usize>) {
    let n = lines_left(&mut job);
    assert_eq!(by_hand.unwrap_or(n), n, "by hand");
    let written: Vec<String> = buildos_world::export::values(&buildos_world::export::estimate_out(&mut job, true)[1..2]).into_iter().flatten().filter_map(|c| c.split_once("and of everything taken on it: ").map(|(_, what)| what.to_string())).filter(|what| what.contains("line")).collect();
    let mut world = drawn(job, Tab::Estimate);
    let count = |said: &[String]| said.iter().filter(|t| t.ends_with(", no price")).cloned().collect::<Vec<_>>();
    let want: Vec<String> = (n > 0).then(|| view::no_price_said(n)).into_iter().collect();
    assert_eq!(count(&price_bar(&mut world).0), want, "the price");
    let open = card(&mut world, "Open items").0;
    assert_eq!(count(&said_on(&world, open)), want, "Open items {:?}", said_on(&world, open));
    assert_eq!(written, want, "written out");
}

#[test]
fn a_first_job_of_four_walls_says_one_count() {
    one_count(four_walls().0, Some(8));
}

#[test]
fn an_allowance_carried_twice_says_one_count() {
    one_count(twice().0, Some(0));
}

#[test]
fn the_sample_says_one_count() {
    one_count(sample::house_priced(), None);
}

#[test]
fn the_assembled_sample_says_one_count() {
    one_count(assembled_short(), None);
}

/// Point 1: opened, the one count lists its lines, each by name with its reason, and no other line of Open items is of the same price.
#[test]
fn the_count_in_open_items_opens_to_its_lines() {
    let mut world = drawn(four_walls().0, Tab::Estimate);
    let shut = card(&mut world, "Open items").0;
    assert!(!said_on(&world, shut).iter().any(|t| t.contains("unit cost") || t.contains("Unit cost")), "said once: {:?}", said_on(&world, shut));
    world.resource_mut::<Doc>().open_folds.insert("lines left out".to_string());
    world.resource_mut::<Snapshot>().revision += 1;
    world.run_system_cached(rebuild).unwrap();
    let open = card(&mut world, "Open items").0;
    let said = said_on(&world, open);
    for n in 1..=4 {
        for what in ["Wrap", "Hang"] {
            assert_eq!(said.iter().filter(|t| **t == format!("{what} on wall {n}")).count(), 1, "{said:?}");
        }
    }
}

/// Points 1 and 7: what a message counts as not priced is what the price counts: a line of 0 waits for no price.
#[test]
fn a_message_counts_what_the_price_counts() {
    let bare = view::estimate(&mut Job::new("empty", "a test", "2026-12-26"));
    let mut job = four_walls().0;
    assert_eq!(added_bare(&bare, &mut job), 8, "Wrap and Hang on four walls; Trim comes to 0");
    // Under an allowance that stands a line is in no total, and the price does not wait for it.
    assert_eq!(added_bare(&bare, &mut twice().0), 0);
}

/// Point 2: a thing counted twice is said beside the price, and pressed it opens the estimate; a job with nothing twice says nothing.
#[test]
fn the_price_says_what_is_counted_twice() {
    let mut world = drawn(twice().0, Tab::Verify);
    let (said, names) = price_bar(&mut world);
    assert!(said.iter().any(|t| t == "1 counted twice"), "{said:?}");
    assert!(names.iter().any(|n| n == "Job price"), "it is pressed: {names:?}");
    open_not_priced(&mut world.resource_mut::<Doc>());
    world.resource_mut::<Snapshot>().revision += 1;
    world.run_system_cached(rebuild).unwrap();
    let all: Vec<String> = world.query::<&Text>().iter(&world).map(|t| t.0.clone()).collect();
    assert!(all.iter().any(|t| t.starts_with("Counted twice: Oak on")), "one press away: {all:?}");
    let mut world = drawn(four_walls().0, Tab::Estimate);
    let said = price_bar(&mut world).0;
    assert!(!said.iter().any(|t| t.contains("twice")), "{said:?}");
}

/// Point 2: an allowance with no price is not a line: it is said by its own name.
#[test]
fn an_allowance_with_no_price_is_not_called_a_line() {
    let (mut job, level, _) = begun();
    // No walls close round it: no floor area, and no figure for $5.00/SF.
    let yard = ed::room(&mut job, &level, "Yard", [50.0, 50.0], MADE_UP).unwrap();
    job.set(&yard, "allowance", Some("5"), Status::Known, "made-up").unwrap();
    let mut world = drawn(job, Tab::Estimate);
    let said = price_bar(&mut world).0;
    assert!(said.iter().any(|t| t == "1 allowance, no price") && !said.iter().any(|t| t.contains("1 line")), "{said:?}");
}

/// Point 3: a house with nothing priced shows its price, "Not priced", and what waits; an empty job shows none.
#[test]
fn a_house_with_nothing_priced_shows_its_price() {
    let mut world = drawn(sample::house(), Tab::Estimate);
    let (said, names) = price_bar(&mut world);
    assert!(said.iter().any(|t| t == "Not priced") && said.iter().any(|t| t.ends_with(" drawn, no line")), "{said:?}");
    assert!(names.iter().any(|n| n == "Job price"), "{names:?}");
    // With lines on it and none of them priced it reads the same, and not "Unknown".
    let (mut job, level, of) = begun();
    let w = wall(&mut job, &level, &of, 0.0, 10.0);
    line(&mut job, &w, "Wrap", "net_area", Some(Class::Material), None);
    let said = price_bar(&mut drawn(job, Tab::Estimate)).0;
    assert_eq!(said, ["Not priced", "1 line, no price"]);
    let mut world = drawn(Job::new("empty", "a test", "2026-12-26"), Tab::Estimate);
    assert_eq!(price_bar(&mut world).0, Vec::<String>::new(), "nothing is drawn: nothing to price");
}

/// Point 4: a wall with $180.00 of it priced and two lines not says both, marked; one whole says no more; one with nothing priced has no sum.
#[test]
fn a_things_cost_is_what_of_it_is_priced() {
    let (mut job, walls) = four_walls();
    line(&mut job, &walls[1], "Paint", "net_area", None, Some("1"));
    for what in ["Wrap", "Hang"] {
        job.set_on_line(&walls[2], "unit_cost", Some(what), Some("1"), Status::Known, "made-up").unwrap();
    }
    job.set_on_line(&walls[3], "unit_cost", Some("Siding"), None, Status::Unknown, "no price entered").unwrap();
    let mut world = drawn(job, Tab::Estimate);
    let after = |said: &[String]| {
        let at = said.iter().position(|t| t == "Cost").expect("its cost");
        said[at + 1..(at + 3).min(said.len())].to_vec()
    };
    assert_eq!(after(&panel(&mut world, &walls[0])), ["$180.00", "2 lines, no price"]);
    // Paint has a price and no cost type: $90.00 in no total, and not in the sum.
    assert_eq!(after(&panel(&mut world, &walls[1])), ["$180.00", "3 lines, no price or cost type"]);
    // 180 + 90 + 90.
    let whole = panel(&mut world, &walls[2]);
    assert_eq!(after(&whole)[0], "$360.00");
    assert!(!whole.iter().any(|t| t.ends_with(", no price")), "{whole:?}");
    assert_eq!(after(&panel(&mut world, &walls[3])), ["Unknown", "3 lines, no price"]);
}

/// Point 5: "By division" says how many line items have no division, and never "0 of 16 with work" while there are lines.
#[test]
fn by_division_says_what_has_no_division() {
    let count = |job: Job| card(&mut drawn(job, Tab::Estimate), "By division").1;
    // Four Siding, four Wrap, four Hang and a Trim of 0, which is in no count of what waits or is priced.
    assert_eq!(count(four_walls().0), "Count of By division: 12 line items have no division");
    let (mut job, walls) = four_walls();
    for w in &walls {
        for what in ["Siding", "Wrap", "Hang"] {
            if (w, what) != (&walls[0], "Hang") {
                job.set_division(w, Some(what), buildos_world::Division::ThermalAndMoistureProtection).unwrap();
            }
        }
    }
    assert_eq!(count(job), "Count of By division: 1 of 16 with work; 1 line item has no division");
}

/// Point 6: a division whose lines are all under an allowance says what they come to, in brackets as each of them does, and that it is in no
/// total. By hand: Siding 180 SF at $6.00 is $1,080.00, and Wrap has no price.
#[test]
fn a_heading_over_lines_in_no_total_is_not_unknown() {
    let mut world = drawn(twice().0, Tab::Estimate);
    let lines = card(&mut world, "Line items").0;
    let said = said_on(&world, lines);
    let at = said.iter().position(|t| t.starts_with("DIVISION 7")).expect("the heading");
    assert_eq!(said[at + 1..at + 3], ["2 lines under an allowance, in no total; 1 line, no price".to_string(), "($1,080.00)".to_string()], "{said:?}");
}

/// Points 5 and 6: where the only lines are under an allowance, By division says so at its head and on their row, and not that there are none.
#[test]
fn by_division_says_lines_that_are_in_no_total() {
    let (mut job, level, of) = begun();
    let w = wall(&mut job, &level, &of, 0.0, 20.0);
    line(&mut job, &w, "Siding", "net_area", Some(Class::Material), Some("6"));
    job.set_division(&w, Some("Siding"), buildos_world::Division::ThermalAndMoistureProtection).unwrap();
    job.set(&w, "allowance", Some("24"), Status::Known, "made-up").unwrap();
    let mut world = drawn(job, Tab::Estimate);
    let (at, count) = card(&mut world, "By division");
    assert_eq!(count, "Count of By division: 1 line under an allowance, in no total");
    let said = said_on(&world, at);
    let row = said.iter().position(|t| t == "Thermal and Moisture Protection").expect("Division 7");
    assert_eq!(said[row + 1..row + 3], ["1 line under an allowance, in no total", "($1,080.00)"]);
    assert_eq!(said.iter().filter(|t| *t == "No line items").count(), 15, "{said:?}");
}

/// Point 7: the estimate with nothing in the price ends the list of what lines carry with the model's one line.
#[test]
fn what_lines_carry_ends_with_all_of_them() {
    // Wall 1's lines carry it, and its one line is then taken off: nothing is in the price, and its allowance is in no total.
    let (mut job, level, of) = begun();
    let w = wall(&mut job, &level, &of, 0.0, 20.0);
    line(&mut job, &w, "Siding", "net_area", Some(Class::Material), Some("6"));
    job.set(&w, "allowance", Some("24"), Status::Known, "made-up").unwrap();
    job.set(&w, "carry", Some("lines"), Status::Known, "").unwrap();
    job.remove_line(&w, "Siding").unwrap();
    job.derive();
    let mut world = drawn(job, Tab::Estimate);
    let all: Vec<String> = world.query::<&Text>().iter(&world).map(|t| t.0.clone()).collect();
    assert!(all.iter().any(|t| t == "Nothing in this job is in the price."), "{all:?}");
    assert_eq!(all.iter().filter(|t| t.starts_with("Carried by lines, in all: 1 not counted: wall 1 has no line that is on")).count(), 1, "{all:?}");
}

/// Call 549: a roof plane the price carries an allowance on says the allowance and its amount on the Roof view, never "Not priced". A hip
/// roof 40 ft by 24 ft at 6:12; each plane carries $10.00/SF. A plane with no allowance still reads "Not priced".
#[test]
fn a_roof_plane_under_an_allowance_says_its_allowance() {
    use buildos_world::components::{Footprint, Rise};
    use buildos_world::{solve, units, Val};
    let known = |r: Rise| Val { value: Some(r), unit: "in/12".to_string(), status: Status::Known, source: "made-up".to_string() };
    let (len, unit) = units::parse_length("9 ft").expect("a height");
    let mut job = Job::new("A roof (not a real job)", "test", "test");
    let footprint = Footprint {
        overhang: None,
        height_above_plate: None,
        edges: (0..4).map(|_| known(Rise::Pitch(6.0))).collect(),
        points: Val { value: Some(vec![[0.0, 0.0], [40.0, 0.0], [40.0, 24.0], [0.0, 24.0]]), unit: units::FT.into(), status: Status::Known, source: "made-up".to_string() },
        eave_height: Val { value: Some(len), unit: unit.into(), status: Status::Known, source: "made-up".to_string() },
    };
    let (roof, _) = solve::new_roof(&mut job, "roof", footprint).expect("a roof");
    let mut planes: Vec<String> = job.children()[&roof].values().filter(|p| job.kind(p) == Some(Kind::RoofPlane)).cloned().collect();
    planes.sort();
    assert_eq!(planes.len(), 4);
    for plane in &planes[1..] {
        job.set(plane, "allowance", Some("10"), Status::Known, "made-up").expect("an allowance");
    }
    let mut world = drawn(job, Tab::Roof);
    world.resource_mut::<Doc>().roof = Some(roof);
    world.resource_mut::<Doc>().revision += 1;
    world.run_system_cached(crate::model::refresh).expect("the job is read");
    world.run_system_cached(rebuild).expect("the sheet is drawn");
    let said: Vec<String> = world.query::<&Text>().iter(&world).map(|t| t.0.clone()).collect();
    let allowances: Vec<&String> = said.iter().filter(|t| t.starts_with("Allowance $")).collect();
    assert_eq!(allowances.len(), 3, "{said:?}");
    assert_eq!(said.iter().filter(|t| *t == "Not priced").count(), 1, "{said:?}");
    // Two of the three are the long sides or the short ones: the amounts are the planes' own, to the cent.
    assert!(allowances.iter().any(|t| *t == "Allowance $3,756.59") && allowances.iter().any(|t| *t == "Allowance $1,609.97"), "{said:?}");
}
