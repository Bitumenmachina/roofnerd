//! Contract 473M: what a message says, how much of it, and when it goes; and the steps of the first job (calls 487, 490).
use super::*;
use crate::tools::Tool;
use buildos_world::editing as ed;

fn new_job(name: &str) -> Doc {
    crate::build_doc(format!("/nonexistent/{name}.json"), None).expect("a new job")
}

/// Point 3: one line of whole sentences, the rest under More, and nothing lost between the two.
#[test]
fn a_message_is_one_line_of_whole_sentences_and_the_rest_is_under_more() {
    let (head, rest) = said_split("Added the item \"Base cabinet\". Its sizes are Assumed, as typed, until they are checked against its spec sheet. Its trade is not said yet: pick it under Trade.");
    assert_eq!(head, "Added the item \"Base cabinet\".");
    assert_eq!(rest, vec!["Its sizes are Assumed, as typed, until they are checked against its spec sheet. Its trade is not said yet: pick it under Trade.".to_string()]);
    // 38 + 1 + 39 = 78 holds both; one letter more does not.
    let (a, b) = (format!("{}.", "A".repeat(37)), format!("{}.", "B".repeat(38)));
    assert_eq!(said_split(&format!("{a} {b}")), (format!("{a} {b}"), vec![]));
    assert_eq!(said_split(&format!("{a} C{b}")), (a.clone(), vec![format!("C{b}")]));
    // A second line of the message is under More; a point in a figure ends no sentence; one letter ends none either.
    assert_eq!(said_split("Saved.\nBeside the job."), ("Saved.".to_string(), vec!["Beside the job.".to_string()]));
    assert_eq!(said_split("The wall is 216.50 SF, 1/2 in. thick. Done."), ("The wall is 216.50 SF, 1/2 in. thick. Done.".to_string(), vec![]));
    // A first sentence longer than the line is whole, never cut.
    let long = format!("Added the item \"{}\".", "n".repeat(90));
    assert_eq!(said_split(&long), (long.clone(), vec![]));
    assert_eq!(said_split(""), (String::new(), vec![]));
}

/// Point 3: every message the window writes has a first sentence that fits the line, names left out. The words are read from the source,
/// so that one written tomorrow is held to it too.
#[test]
fn every_message_the_window_writes_fits_its_line() {
    let mut long = Vec::new();
    let mut read = 0;
    for (file, source) in [("bench", include_str!("bench.rs")), ("bring", include_str!("bring.rs")), ("clusters", include_str!("clusters.rs")), ("main", include_str!("main.rs")), ("panels", include_str!("panels.rs")), ("plans", include_str!("plans.rs")), ("scene", include_str!("scene.rs")), ("screen", include_str!("screen.rs")), ("second", include_str!("second.rs")), ("sheet", include_str!("sheet.rs")), ("tools", include_str!("tools.rs"))] {
        for line in source.lines() {
            let Some((_, after)) = line.split_once(".say(Tone::") else { continue };
            let Some((_, words)) = after.split_once('"') else { continue };
            let words = words.replace("\\\"", "\u{201d}");
            let Some((words, _)) = words.split_once('"') else { continue };
            // What stands in the braces is a name or a figure of the job's.
            let mut bare = String::new();
            let mut inside = false;
            for c in words.chars() {
                match c {
                    '{' => inside = true,
                    '}' => {
                        inside = false;
                        // (One that follows a period is a sentence of its own, or nothing.)
                        if !bare.trim_end().ends_with('.') {
                            bare.push_str("xx");
                        }
                    }
                    c if !inside => bare.push(c),
                    _ => {}
                }
            }
            read += 1;
            let first = bare.split("\\n").next().unwrap_or("").to_string();
            let head = said_split(&first).0;
            if head.chars().count() > SAID_HOLDS {
                long.push(format!("{file}: {head}"));
            }
        }
    }
    assert!(read > 100, "only {read} messages were found in the source");
    assert!(long.is_empty(), "longer than {SAID_HOLDS}:\n{}", long.join("\n"));
}

/// Point 1: what a message names, and when it is no longer so.
#[test]
fn a_message_goes_when_what_it_names_is_no_longer_so() {
    let mut doc = new_job("said-goes");
    let now = |doc: &Doc, yaw: f32| About::of(doc, Some(crate::nav::Pose { target: Vec3::ZERO, yaw, pitch: 0.5, distance: 50.0 }));
    // The thing it names is unpicked; another picked beside it does nothing.
    doc.selected = Some("wall-0012".into());
    doc.say(Tone::Done, "wall-0012 moved 2 ft.");
    let was = now(&doc, 0.0);
    assert!(!no_longer_so(&doc, &was, &now(&doc, 1.0)), "still picked; the view is no matter");
    doc.selected = None;
    assert!(no_longer_so(&doc, &was, &now(&doc, 0.0)), "unpicked");
    doc.selected = Some("wall-0001".into());
    doc.message = "wall-00012 moved 2 ft.".into();
    let was = now(&doc, 0.0);
    doc.selected = None;
    assert!(!no_longer_so(&doc, &was, &now(&doc, 0.0)), "it names another");
    // The tool it speaks of is put away.
    doc.draw.tool = Some(Tool::Wall);
    doc.say(Tone::Done, "Click the wall's first corner.");
    let was = now(&doc, 0.0);
    assert!(!no_longer_so(&doc, &was, &now(&doc, 0.0)));
    doc.draw.tool = None;
    assert!(no_longer_so(&doc, &was, &now(&doc, 0.0)), "the tool is put away");
    // The step is done; what was done stays said.
    doc.say(Tone::Done, "A new job, not yet saved. Next, at the top left, says where to start.");
    let was = now(&doc, 0.0);
    doc.draw.edits += 1;
    assert!(no_longer_so(&doc, &was, &now(&doc, 0.0)), "the step is done");
    doc.say(Tone::Done, "Saved.");
    let was = now(&doc, 0.0);
    doc.draw.edits += 1;
    assert!(!no_longer_so(&doc, &was, &now(&doc, 0.0)), "it was saved, whatever is drawn since");
    // The view has moved from where it says it is.
    doc.say(Tone::Done, "The whole job, in view.");
    let was = now(&doc, 0.0);
    assert!(!no_longer_so(&doc, &was, &now(&doc, 0.001)), "at rest");
    assert!(no_longer_so(&doc, &was, &now(&doc, 0.4)), "turned away");
}

/// Point 2: a message that was not read and gave way to another is counted; one that is no longer so, or that would have gone, is not.
#[test]
fn a_message_that_gives_way_is_counted() {
    let mut doc = new_job("said-waits");
    doc.say(Tone::Warned, "Two rows were not used.");
    doc.glass.about = Some(About::of(&doc, None));
    assert_eq!(doc.glass.waiting, 0);
    doc.say(Tone::Warned, "The sheet has no scale.");
    doc.glass.about = Some(About::of(&doc, None));
    assert_eq!((doc.glass.waiting, earlier_said(doc.glass.waiting).as_str()), (1, "1 earlier"));
    doc.say(Tone::Refused, "Cannot do a third thing.");
    doc.glass.about = Some(About::of(&doc, None));
    assert_eq!(doc.glass.waiting, 2);
    // Something is done after it was said: it was seen, and nothing waits.
    doc.draw.edits += 1;
    doc.say(Tone::Done, "Saved.");
    assert_eq!(doc.glass.waiting, 0);
    // A plain word goes by itself and is not waited for.
    doc.glass.about = Some(About::of(&doc, None));
    doc.say(Tone::Done, "Redone.");
    assert_eq!(doc.glass.waiting, 0);
    assert!(doc.glass.said.iter().any(|s| s.contains("Two rows were not used.")), "and each is in the Activity log");
}

/// Point 5: a file written says its name with its ending and the folder it is in, and nothing else, on its line.
#[test]
fn a_file_written_says_what_and_where_on_one_line() {
    let folder = std::env::temp_dir().join(format!("said-473m-{}", std::process::id())).join("Downloads");
    std::fs::create_dir_all(&folder).unwrap();
    let mut doc = crate::build_doc(folder.join("house.json").to_string_lossy().into_owned(), None).expect("a new job");
    ed::storey(&mut doc.job, "Ground", "0 ft", "9 ft", ed::Entered { status: Status::Known, source: "made up" }).unwrap();
    for (what, name) in [(crate::model::WriteOut::Items, "house items.csv"), (crate::model::WriteOut::Model, "house.ifc")] {
        crate::bring::write_out(&mut doc, what);
        assert_eq!(said_split(&doc.message).0, format!("{name} written to Downloads."), "{}", doc.message);
        assert!(folder.join(name).exists());
    }
    crate::bring::write_out(&mut doc, crate::model::WriteOut::Workbook);
    let (head, _) = said_split(&doc.message);
    assert!(head.ends_with("written to Downloads. No line items yet: headings only."), "{head}");
    for handed in crate::bring::HANDED {
        crate::bring::hand_out(&mut doc, handed);
        if doc.tone == Tone::Done {
            let head = said_split(&doc.message).0;
            assert!(head.starts_with("house") && head.ends_with(" written to Downloads.") && !doc.message.contains("wrote") && !doc.message.contains("Wrote"), "{}", doc.message);
        }
    }
    std::fs::remove_dir_all(folder.parent().unwrap()).ok();
}

/// Point 6: a reason once, and a scale as a drawing says it: 1/4 in to the foot is 48 to 1, so 540 of a page's points (7.5 in) are 30 ft.
#[test]
fn a_reason_is_said_once_and_a_scale_as_a_drawing_says_it() {
    assert_eq!(theme::spoken("the line has no price (no price entered)"), "the line has no price");
    assert_eq!((pretty("my_house.ifc written to Downloads."), pretty("a wall written to nothing")), ("my_house.ifc written to Downloads.".to_string(), "A wall written to nothing".to_string()));
    let how = ed::Entered { status: Status::Known, source: "made-up plan" };
    let mut doc = new_job("said-scale");
    let ground = ed::storey(&mut doc.job, "Ground", "0 ft", "9 ft", how).unwrap();
    let read = buildos_world::plans::Read { file: "plan.pdf", page: 1, bytes: 1, checksum: "0123456789abcdef", size: [792.0, 612.0] };
    buildos_world::plans::add(&mut doc.job, &ground, "plan", read, how).unwrap();
    doc.show.storey = Some(ground);
    let laid = crate::plans::laid(&mut doc.job).remove(0);
    // Two places on the plan that are 540 points apart on the page.
    let (a, b) = ([0.0, 0.0], [1.0, 0.0]);
    let per = laid.on_page(b)[0] - laid.on_page(a)[0];
    let at = |x: f64| [(x - laid.on_page(a)[0]) / per, (300.0 - laid.on_page(a)[1]) / (laid.on_page([0.0, 1.0])[1] - laid.on_page(a)[1])];
    doc.draw.picked = vec![at(100.0), at(640.0)];
    crate::tools::scale_entered(&mut doc, "30 ft");
    assert_eq!(said_split(&doc.message).0, "Scale set: 1/4\" = 1'-0\".", "{}", doc.message);
    assert!(doc.message.contains("Measured 30 ft between the two points on plan; the drawing is 44' 0\" wide."), "{}", doc.message);
}

/// Call 487, point 6: each of the steps names a control that is on the map, in view or with a way to it.
#[test]
fn each_step_names_a_control_that_is_in_view_or_has_a_way() {
    let how = ed::Entered { status: Status::Assumed, source: "made up" };
    for drawn in [false, true] {
        let mut doc = new_job("steps");
        doc.fit = crate::screen::Fit { width: 1366.0, folded: crate::screen::folded(1366.0), opened: [false; 2], lettering: 0, window: None };
        if drawn {
            let ground = ed::storey(&mut doc.job, "Ground", "0 ft", "9 ft", how).unwrap();
            let wt = ed::wall_type(&mut doc.job, "wall 6 in", "6 in", how).unwrap();
            ed::walls(&mut doc.job, &ground, &wt, &[[0.0, 0.0], [20.0, 0.0]], false, ed::Top::Height("9 ft"), how).unwrap();
            doc.glass.came.more = true;
        }
        let snap = Snapshot { storeys: buildos_world::building::storey_totals(&mut doc.job), ..default() };
        let steps = steps_of(&snap);
        assert_eq!(steps.len(), 9);
        let ways = crate::clusters::ways(&doc, &snap);
        // The next step's control stands beside it on a new job, whose levels are folded away, and not where the dock has it already.
        let next = steps.iter().find(|s| !s.done).map(|s| s.control);
        let beside = crate::clusters::beside_next(&doc, &snap);
        assert!(if drawn { beside.is_none_or(|c| !BUILDING_SIX.iter().any(|t| t.name() == c)) } else { beside == next && next == Some("Add level") }, "drawn {drawn}: next {next:?}, beside it {beside:?}");
        let dock: Vec<&str> = BUILDING_SIX[..dock_plan(&doc).building].iter().map(|t| t.name()).collect();
        for step in &steps {
            // In view always: the tools on the dock, the price while a line waits, the tabs of the estimate window.
            // The Assembly of a thing is on its panel, which the step opens.
            let seen = dock.contains(&step.control) || matches!(step.control, "VIF list" | "Job price" | "Assembly");
            assert!(seen || ways.iter().any(|w| w.0 == step.control), "drawn {drawn}: \"{}\" names {}, which is nowhere", step.what, step.control);
            assert!(step.control == "Job price" || step.control == "VIF list" || steps_words(step).contains(step.control) || step.done, "\"{}\" does not say {}: {}", step.what, step.control, step.how);
        }
    }
}

/// The job as the window reads it: what the panels are made from.
fn read_as_the_window_does(doc: Doc) -> (Doc, Snapshot) {
    use bevy::ecs::system::RunSystemOnce;
    let mut world = World::new();
    world.insert_resource(doc);
    world.insert_resource(Snapshot::default());
    world.run_system_once(crate::model::refresh).expect("the job is read");
    (world.remove_resource().unwrap(), world.remove_resource().unwrap())
}

fn steps_done(doc: Doc) -> (Doc, usize, Vec<Step>) {
    let (mut doc, snap) = read_as_the_window_does(doc);
    doc.redraw();
    let steps = steps_of(&snap);
    (doc, steps.iter().filter(|s| s.done).count(), steps)
}

/// Call 490 (a): the count of steps does not go down when something is added to a saved job. Saving is no step: nine are left.
#[test]
fn the_count_of_steps_does_not_go_down_when_work_is_added() {
    let how = ed::Entered { status: Status::Assumed, source: "made up" };
    let mut doc = new_job("count");
    let ground = ed::storey(&mut doc.job, "Ground", "0 ft", "9 ft", how).unwrap();
    let wt = ed::wall_type(&mut doc.job, "wall 6 in", "6 in", how).unwrap();
    ed::walls(&mut doc.job, &ground, &wt, &[[0.0, 0.0], [20.0, 0.0], [20.0, 12.0], [0.0, 12.0]], true, ed::Top::Height("9 ft"), how).unwrap();
    doc.edited = false;
    // By hand: the level, the drawing (walls are drawn without one) and the walls.
    let (mut doc, saved, steps) = steps_done(doc);
    assert_eq!((saved, steps.len()), (3, 9), "{:?}", steps.iter().map(|s| (s.what, s.done)).collect::<Vec<_>>());
    assert!(!steps.iter().any(|s| s.what == "Save"));
    let ft = ed::floor_type(&mut doc.job, "slab 4 in", "4 in", how).unwrap();
    ed::floor(&mut doc.job, &ground, &ft, ed::FloorBy::WallsAs(ed::ByWalls::default()), how).unwrap();
    doc.edit("drew a floor");
    assert!(doc.edited);
    let (mut doc, after, _) = steps_done(doc);
    assert_eq!(after, 3, "a floor drawn, its rooms still to name");
    // A drawing brought in under walls that are drawn takes nothing back.
    let read = buildos_world::plans::Read { file: "plan.pdf", page: 1, bytes: 1, checksum: "0123456789abcdef", size: [792.0, 612.0] };
    buildos_world::plans::add(&mut doc.job, &ground, "plan", read, how).unwrap();
    assert_eq!(steps_done(doc).1, 3, "a drawing brought in");
}

/// Call 490 (b): with only a foundation drawn the next step is the walls over it, on a level that is made first, and not doors.
#[test]
fn a_foundation_alone_is_not_told_to_add_doors() {
    let how = ed::Entered { status: Status::Assumed, source: "made up" };
    let mut doc = new_job("foundation");
    let below = ed::storey(&mut doc.job, "foundation", "-4 ft", "4 ft", how).unwrap();
    let wt = ed::wall_type(&mut doc.job, "foundation wall, 8 in", "8 in", how).unwrap();
    let round = [[0.0, 0.0], [40.0, 0.0], [40.0, 28.0], [0.0, 28.0]];
    ed::walls(&mut doc.job, &below, &wt, &round, true, ed::Top::Height("4 ft"), how).unwrap();
    let next = |steps: Vec<Step>| steps.into_iter().find(|s| !s.done).map(|s| (s.what, s.control)).unwrap();
    let (mut doc, _, steps) = steps_done(doc);
    assert_eq!(next(steps), ("Draw the walls", "Add level"));
    let ground = ed::storey(&mut doc.job, "Ground", "0 ft", "9 ft", how).unwrap();
    let (mut doc, _, steps) = steps_done(doc);
    assert_eq!(next(steps), ("Draw the walls", "Wall"));
    ed::walls(&mut doc.job, &ground, &wt, &round, true, ed::Top::Height("9 ft"), how).unwrap();
    assert_eq!(next(steps_done(doc).2), ("Add doors and windows", "Door"));
}

fn steps_words(step: &Step) -> String {
    format!("{} {}", step.what, step.how)
}
