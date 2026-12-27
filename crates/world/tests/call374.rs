//! Call 374: the estimate's unpriced line, by type and by kind. The groups' counts are the sentence's count, kind by kind.
//! A made-up cottage; every name and figure is invented.

use buildos_world::editing as ed;
use buildos_world::tables;
use buildos_world::value::{Status, Val};
use buildos_world::*;

fn assumed() -> ed::Entered<'static> {
    ed::Entered { status: Status::Assumed, source: "made-up" }
}

fn rows(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .map(|line| {
            let (mut out, mut cell, mut quoted) = (Vec::new(), String::new(), false);
            for c in line.chars() {
                match (c, quoted) {
                    ('"', _) => quoted = !quoted,
                    (',', false) => out.push(std::mem::take(&mut cell)),
                    (c, _) => cell.push(c),
                }
            }
            out.push(cell);
            out
        })
        .collect()
}

/// The cottage of demos/pricedas.md: 26 things, the starter's assemblies, no prices.
fn cottage() -> Job {
    cottage_and_level().0
}

/// The cottage and its storey's path.
fn cottage_and_level() -> (Job, String) {
    let mut job = Job::new("A made-up cottage (not a real job)", "test", "2026-12-16");
    tables::assemblies_in(&mut job, &rows(tables::STARTER_LIBRARY), None).unwrap();
    let level = ed::storey(&mut job, "Main", "0 ft", "9 ft", assumed()).unwrap();
    let outside = ed::wall_type(&mut job, "Outside, 6 in", "6 in", assumed()).unwrap();
    let partition = ed::wall_type(&mut job, "Partition, 4 in", "4 in", assumed()).unwrap();
    let walls = ed::walls(&mut job, &level, &outside, &[[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [0.0, 20.0]], true, ed::Top::Height("9 ft"), assumed()).unwrap();
    let part = ed::walls(&mut job, &level, &partition, &[[18.0, 0.0], [18.0, 20.0]], false, ed::Top::Height("9 ft"), assumed()).unwrap().remove(0);
    let door = ed::opening_type(&mut job, "Door, 3 ft", Kind::Door, "3 ft", "6 ft 8 in", assumed()).unwrap();
    let win = ed::opening_type(&mut job, "Window, 3 ft", Kind::Window, "3 ft", "4 ft", assumed()).unwrap();
    ed::opening(&mut job, &walls[0], Kind::Door, &door, ed::OnWall::Offset("5 ft"), "0 ft", assumed()).unwrap();
    ed::opening(&mut job, &part, Kind::Door, &door, ed::OnWall::Offset("8 ft"), "0 ft", assumed()).unwrap();
    for (w, at) in [(0, "12 ft"), (0, "20 ft"), (2, "10 ft")] {
        ed::opening(&mut job, &walls[w], Kind::Window, &win, ed::OnWall::Offset(at), "3 ft", assumed()).unwrap();
    }
    let floor_type = ed::floor_type(&mut job, "Floor, 12 in", "12 in", assumed()).unwrap();
    ed::floor(&mut job, &level, &floor_type, ed::FloorBy::Walls, assumed()).unwrap();
    ed::room(&mut job, &level, "Living", [8.0, 10.0], assumed()).unwrap();
    ed::room(&mut job, &level, "Bath", [24.0, 10.0], assumed()).unwrap();
    let footprint = Footprint {
        overhang: None,
        height_above_plate: None,
        edges: (0..4).map(|_| Val { value: Some(Rise::Pitch(6.0)), unit: "in/12".into(), status: Status::Known, source: "made-up plan".into() }).collect(),
        points: Val::known(vec![[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [0.0, 20.0]], "ft", "made-up plan"),
        eave_height: Val::known(Len::One(9.0), "ft", "made-up plan"),
    };
    solve::new_roof(&mut job, "Main roof", footprint).unwrap();
    job.derive();
    (job, level)
}

/// The sentence's count, kind by kind, and the groups'.
fn sums_agree(job: &mut Job) -> usize {
    let pricing = view::pricing(job);
    let groups = view::not_priced_groups(job);
    for (kind, n) in &pricing.not_priced {
        let in_groups: usize = groups.iter().filter(|g| g.kind == *kind).map(|g| g.count).sum();
        assert_eq!(in_groups, *n, "{kind:?}");
    }
    let total: usize = groups.iter().map(|g| g.count).sum();
    assert_eq!(total, pricing.not_priced.iter().map(|x| x.1).sum::<usize>());
    total
}

#[test]
fn the_cottage_is_twenty_six_in_ten_groups() {
    let mut job = cottage();
    assert_eq!(sums_agree(&mut job), 26);
    let groups = view::not_priced_groups(&mut job);
    let said: Vec<String> = groups.iter().map(|g| format!("{} {}", g.kind.so_many(g.count), g.type_name.clone().unwrap_or_default())).collect();
    assert_eq!(groups.len(), 10, "{said:?}");
    let typed: Vec<(usize, &str)> = groups.iter().filter_map(|g| g.type_name.as_deref().map(|n| (g.count, n))).collect();
    assert_eq!(typed, [(4, "Outside, 6 in"), (1, "Partition, 4 in"), (2, "Door, 3 ft"), (3, "Window, 3 ft"), (1, "Floor, 12 in")]);
    assert!(groups.iter().all(|g| g.can_rule && g.rule.is_none()));
    // Rooms and roof parts are groups by their kind.
    assert_eq!(groups.iter().filter(|g| g.type_path.is_none()).map(|g| g.count).sum::<usize>(), 2 + 4 + 4 + 4 + 1);
}

#[test]
fn a_rule_said_takes_a_group_out_and_a_miss_leaves_it_with_its_rule() {
    let mut job = cottage();
    ed::type_priced_as(&mut job, "Outside, 6 in", Some("Exterior wall, 2x6, lap siding")).unwrap();
    job.derive();
    assert_eq!(sums_agree(&mut job), 22);
    let groups = view::not_priced_groups(&mut job);
    assert!(!groups.iter().any(|g| g.type_name.as_deref() == Some("Outside, 6 in")));
    // One of them set back to new with no assembly: the group is there with the rule it already has.
    ed::kind_priced_as(&mut job, Kind::Room, Some("Room, hardwood floor")).unwrap();
    job.derive();
    assert_eq!(sums_agree(&mut job), 20);
}

#[test]
fn the_sample_house_agrees() {
    let mut house = sample::house();
    sums_agree(&mut house);
    let mut priced = sample::house_priced();
    sums_agree(&mut priced);
}

/// A group stands with its kind (call 376, P6): a wall of a second type drawn last is listed with the walls, not after the roof.
#[test]
fn a_wall_drawn_last_is_listed_with_the_walls() {
    let (mut job, level) = cottage_and_level();
    let wing = ed::wall_type(&mut job, "Wing, 8 in", "8 in", assumed()).unwrap();
    ed::walls(&mut job, &level, &wing, &[[40.0, 0.0], [40.0, 10.0]], false, ed::Top::Height("9 ft"), assumed()).unwrap();
    job.derive();
    let groups = view::not_priced_groups(&mut job);
    let kinds: Vec<Kind> = groups.iter().map(|g| g.kind).collect();
    let walls: Vec<usize> = kinds.iter().enumerate().filter(|(_, k)| **k == Kind::Wall).map(|(i, _)| i).collect();
    assert_eq!(walls, vec![0, 1, 2], "{kinds:?}");
    assert_eq!(groups[2].type_name.as_deref(), Some("Wing, 8 in"));
    // Each kind's groups are together, in the order the kinds first come.
    let mut seen: Vec<Kind> = Vec::new();
    for k in &kinds {
        if seen.last() != Some(k) {
            assert!(!seen.contains(k), "{kinds:?}");
            seen.push(*k);
        }
    }
    sums_agree(&mut job);
}

#[test]
fn what_is_on_a_roof_priced_whole_is_not_asked_for_again() {
    // Call 452, W5. The cottage's hip roof: 4 planes, 4 eaves, 4 hips and a ridge, 13 of its 26 things.
    let mut job = cottage();
    let count = |job: &mut Job| view::pricing(job).not_priced.iter().map(|x| x.1).sum::<usize>();
    assert_eq!(count(&mut job), 26);
    let roof = job.order.clone().into_iter().find_map(|e| job.world.get::<Node>(e).filter(|_| job.world.get::<Kind>(e) == Some(&Kind::Roof)).map(|n| n.path.clone())).unwrap();
    // Its edges alone cover none of its planes. Its drip edge is worked from the length of its eaves, and buys the 4 of
    // them: 22 (26 before call 462, B3: a line buys what it is worked from).
    job.apply(&roof, "Roof edges and flashing", "made-up").unwrap();
    job.derive();
    assert_eq!(count(&mut job), 22);
    // The area buys the 4 planes, and no hip and no ridge: 18 (13 before).
    job.add_line(&roof, "Shingles, whole roof", "squares", Some(Class::Material), false).unwrap();
    job.derive();
    assert_eq!(count(&mut job), 18);
    // The cap, by their length, buys the 4 hips and the ridge.
    job.add_line(&roof, "Hip and ridge cap", "hip_length + ridge_length", Some(Class::Material), false).unwrap();
    job.derive();
    assert_eq!(count(&mut job), 13);
    // The three ways it is asked agree.
    assert_eq!(view::not_priced_groups(&mut job).iter().map(|g| g.count).sum::<usize>(), 13);
    let paths = view::not_priced_paths(&mut job);
    assert!(paths.len() == 13 && !paths.iter().any(|p| ["plane", "eave", "hip", "ridge"].iter().any(|k| p.starts_with(k))), "{paths:?}");
}
