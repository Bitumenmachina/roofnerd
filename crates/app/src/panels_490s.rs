//! Contract 490S (call 490; the runners on dd192515, call 495): one message, one line, and never two that disagree. Each test reads what the
//! window draws, or what it says, from a made-up job.
use super::*;
use crate::screen::Fit;
use crate::theme::{Fonts, Named};
use crate::tools::Tool;
use bevy::ecs::system::RunSystemOnce;
use buildos_world::editing as ed;

const HOW: ed::Entered = ed::Entered { status: Status::Assumed, source: "made-up plan" };

fn fonts() -> Fonts {
    Fonts { regular: Handle::default(), medium: Handle::default(), semibold: Handle::default() }
}

fn new_job(name: &str) -> Doc {
    crate::build_doc(format!("/nonexistent/{name}.json"), None).expect("a new job")
}

/// The job as the window reads it: what the panels are made from.
fn read(doc: Doc) -> (Doc, Snapshot) {
    let mut world = World::new();
    world.insert_resource(doc);
    world.insert_resource(Snapshot::default());
    world.run_system_once(crate::model::refresh).expect("the job is read");
    (world.remove_resource().unwrap(), world.remove_resource().unwrap())
}

/// What a piece of the window draws: its lettering and the names of its controls, in order, less what is not on show.
fn drawn(build: impl FnOnce(&mut ChildSpawnerCommands, &Fonts)) -> (Vec<String>, Vec<String>) {
    let mut world = World::new();
    let root = world.spawn(Node::default()).id();
    world.commands().entity(root).with_children(|p| build(p, &fonts()));
    world.flush();
    let (mut words, mut names) = (Vec::new(), Vec::new());
    let mut stack = vec![root];
    while let Some(e) = stack.pop() {
        if world.get::<Node>(e).is_some_and(|n| n.display == Display::None) || world.get::<Visibility>(e) == Some(&Visibility::Hidden) {
            continue;
        }
        words.extend(world.get::<Text>(e).map(|t| t.0.clone()));
        names.extend(world.get::<Named>(e).map(|n| n.name.clone()));
        if let Some(kids) = world.get::<Children>(e) {
            stack.extend(kids.iter().rev());
        }
    }
    (words, names)
}

fn foot_of(doc: &Doc, snap: &Snapshot) -> (Vec<String>, Vec<String>) {
    drawn(|p, f| bottom_stack(p, f, doc, snap, true))
}

fn window(doc: &mut Doc, width: f32, height: f32) {
    doc.fit = Fit { width, folded: crate::screen::folded(width), opened: [false; 2], lettering: 0, window: Some((width, height)) };
}

/// A foundation 4 ft down with its walls, and the ground over it with its own.
fn house(name: &str) -> (Doc, String, String) {
    let mut doc = new_job(name);
    let below = ed::storey(&mut doc.job, "foundation", "-4 ft", "4 ft", HOW).unwrap();
    let ground = ed::storey(&mut doc.job, "Ground", "0 ft", "9 ft", HOW).unwrap();
    let wt = ed::wall_type(&mut doc.job, "wall 6 in", "6 in", HOW).unwrap();
    let round = [[0.0, 0.0], [16.0, 0.0], [16.0, 12.0], [0.0, 12.0]];
    ed::walls(&mut doc.job, &below, &wt, &round, true, ed::Top::Height("4 ft"), HOW).unwrap();
    ed::walls(&mut doc.job, &ground, &wt, &round, true, ed::Top::Height("9 ft"), HOW).unwrap();
    doc.job.derive();
    doc.touch();
    (doc, below, ground)
}

/// Point 1: Cabinets with no boxes in the job is one card, with the one step that mends it.
#[test]
fn cabinets_with_no_boxes_is_one_card_and_the_one_step() {
    let (mut doc, _, ground) = house("s490-boxes");
    window(&mut doc, 1600.0, 960.0);
    doc.show.storey = Some(ground);
    crate::tools::start(&mut doc, Tool::Cabinets);
    doc.say(Tone::Refused, "Can't set the run: click on a wall's face, on the room's side of it");
    let (doc, snap) = read(doc);
    let (words, names) = foot_of(&doc, &snap);
    assert!(names.iter().any(|n| n == "Cabinets card"), "{names:?}");
    assert!(!words.iter().any(|w| w == "Countertop"), "the tool's own card stands with it: {words:?}");
    assert!(!names.iter().any(|n| n == "Put the message away"), "the message's card stands with it: {names:?}");
    assert!(names.iter().any(|n| n == "Last message"), "the message is in the line at the foot: {names:?}");
    assert!(names.iter().any(|n| n == "Import sample catalog"), "the step is a button on the card: {names:?}");
    assert!(words.iter().any(|w| w == "No cabinet boxes in this job."), "{words:?}");
}

/// Points 1 and contract 498S's 2 together: on a small window the card with its lists folds; the boxes taken away by Undo, the one card says so.
#[test]
fn a_folded_cabinets_card_gives_way_when_its_boxes_go() {
    let (mut doc, _, ground) = house("s490-fold");
    doc.show.storey = Some(ground);
    doc.draw.last_text = buildos_world::file::save(&mut doc.job);
    doc.draw.seen = doc.draw.edits;
    crate::bring::starter_items(&mut doc);
    crate::tools::start(&mut doc, Tool::Cabinets);
    window(&mut doc, 720.0, 520.0);
    doc.card_away = true;
    let (mut doc, _) = read(doc);
    doc.glass.tool_panel = Some(ToolPanel { tool: "Cabinets", width: 720.0, step: doc.fit.shown(), tall: 200.0 });
    let (doc, snap) = read(doc);
    let (words, names) = foot_of(&doc, &snap);
    assert!(names.iter().any(|n| n == TOOL_MORE) && !words.iter().any(|w| w == "Boxes" || w == "Countertop"), "folded, by its head: {words:?}");
    let mut world = World::new();
    world.insert_resource(doc);
    world.run_system_once(crate::tools::record).unwrap();
    let mut doc: Doc = world.remove_resource().unwrap();
    crate::tools::step(&mut doc, false);
    crate::tools::start(&mut doc, Tool::Cabinets);
    doc.card_away = true;
    let (doc, snap) = read(doc);
    let (words, names) = foot_of(&doc, &snap);
    assert!(names.iter().any(|n| n == "Import sample catalog") && !names.iter().any(|n| n == TOOL_MORE), "{words:?}");
}

/// Point 1: a tool taken up from All levels goes to the level last worked on, and never to the foundation unasked.
#[test]
fn a_tool_from_all_levels_goes_to_the_level_last_worked_on() {
    let (mut doc, below, ground) = house("s490-level");
    crate::tools::start(&mut doc, Tool::Wall);
    assert_eq!(doc.show.storey.as_ref(), Some(&ground), "nothing worked on yet: the ground, not the foundation");
    // Worked on the upper level, then All levels.
    let upper = ed::storey(&mut doc.job, "Upper", "9 ft", "9 ft", HOW).unwrap();
    doc.show.storey = Some(upper.clone());
    doc.redraw();
    doc.show.storey = None;
    doc.redraw();
    crate::tools::start(&mut doc, Tool::Wall);
    assert_eq!(doc.show.storey, Some(upper), "the level last worked on");
    // The foundation, where the person had it on show.
    doc.show.storey = Some(below.clone());
    doc.touch();
    doc.show.storey = None;
    doc.touch();
    crate::tools::start(&mut doc, Tool::Wall);
    assert_eq!(doc.show.storey, Some(below));
    // What was picked in the view of the whole house is let go for a tool that draws a new thing, and kept for the one that moves it.
    let wall = doc.job.order.iter().find_map(|e| doc.job.world.get::<buildos_world::Wall>(*e).and(doc.job.world.get::<buildos_world::Node>(*e)).map(|n| n.path.clone())).unwrap();
    for (tool, kept) in [(Tool::Wall, false), (Tool::Move, true)] {
        doc.show.storey = None;
        doc.selected = Some(wall.clone());
        crate::tools::start(&mut doc, tool);
        assert_eq!(doc.selected.is_some(), kept, "{tool:?}");
    }
}

/// Point 2: at 1024 by 768 one card at a time, the other in the status line; opened, the message is the one; in a big window both stand.
#[test]
fn one_card_at_a_time_in_a_small_window() {
    let cards = |doc: &Doc, snap: &Snapshot| {
        let (words, names) = foot_of(doc, snap);
        // The Wall tool's card has "Set by"; the message's has its mark.
        (words.iter().any(|w| w == "Set by"), names.iter().any(|n| n == "Put the message away"), names.iter().any(|n| n == "Last message"))
    };
    let (mut doc, _, ground) = house("s490-small");
    doc.show.storey = Some(ground);
    doc.draw.settings.insert("Wall", vec!["6 in".into(), "9 ft".into()]);
    doc.draw.tool = Some(Tool::Wall);
    doc.say(Tone::Refused, "Can't draw the wall: it lies along wall 1.\nMove it, or take wall 1 out of the way first.");
    let (mut doc, snap) = read(doc);
    window(&mut doc, 1600.0, 960.0);
    assert_eq!(cards(&doc, &snap), (true, true, false), "1600 by 960: both");
    window(&mut doc, 1024.0, 768.0);
    // As the window measures it before it is seen (contract 498S point 2): two lines, well under a third of 768.
    doc.glass.tool_panel = Some(ToolPanel { tool: "Wall", width: doc.fit.width, step: doc.fit.shown(), tall: 96.0 });
    assert_eq!(cards(&doc, &snap), (true, false, true), "1024 by 768: the tool's card, the message in the status line");
    doc.card_more = true;
    assert_eq!(cards(&doc, &snap), (false, true, false), "opened from the status line: the message's card, the tool's away");
    doc.card_more = false;
    doc.draw.tool = None;
    assert_eq!(cards(&doc, &snap), (false, true, false), "no tool in hand: the message's card");
}

/// Point 3: a refusal is one line, the reason behind More.
#[test]
fn a_refusal_is_one_line_and_its_reason_is_behind_more() {
    let mut doc = new_job("s490-refused");
    let why = "wall 2 would run into wall 4, a wall it does not meet, if moved 8 ft north: it can go 7' 5\" north. Move it that far or less, or take wall 4 out of the way first";
    crate::tools::cant(&mut doc, "move wall 2", why);
    let (head, rest) = said_split(&doc.message);
    assert_eq!(head, "Can't move wall 2: it would run into wall 4.");
    assert!(rest.join(" ").contains("a wall it does not meet, if moved 8 ft north: it can go 7' 5\" north. Move it that far or less"), "{rest:?}");
    // One that fits its line is as it was.
    crate::tools::cant(&mut doc, "delete", "nothing is selected");
    assert_eq!(doc.message, "Can't delete: nothing is selected");
    // One with nowhere to be cut says what could not be done, and why under More; never a line longer than it holds, never a part of a sentence.
    let long = "the thickness typed is one that the wall drawn before it on the same line and in the same run of walls does not have";
    crate::tools::cant(&mut doc, "draw the wall", long);
    let (head, rest) = said_split(&doc.message);
    assert_eq!(head, "Can't draw the wall.");
    assert_eq!(rest, vec![theme::capital(long)]);
    // A name in quotes with a colon or a semicolon in it is not cut in its middle.
    crate::tools::cant(&mut doc, "import the price list", "\"Yard: spring; summer\" is not a price list that this program can read, since it has no heading for a price");
    assert_eq!(said_split(&doc.message).0, "Can't import the price list.");
}

/// Point 4: the estimate window's strip has a way to open a message it does not hold whole.
#[test]
fn the_estimate_windows_strip_opens_what_it_does_not_hold() {
    let mut doc = new_job("s490-foot");
    doc.say(Tone::Warned, "Two rows were not used.\nRow 4: no price.\nRow 9: no unit.");
    doc.card_away = true;
    let foot = |doc: &Doc| drawn(|p, f| crate::sheet::foot(p, f, doc));
    let (words, names) = foot(&doc);
    assert!(words.iter().any(|w| w.starts_with("Two rows were not used.")) && !words.iter().any(|w| w.contains("Row 9")), "{words:?}");
    assert!(names.iter().any(|n| n == "Message More"), "no way to open it: {names:?} {words:?}");
    doc.glass.foot_open = true;
    let (words, names) = foot(&doc);
    assert!(words.iter().any(|w| w.contains("Row 4: no price.")) && words.iter().any(|w| w.contains("Row 9: no unit.")), "{words:?}");
    assert!(names.iter().any(|n| n == "Message Less"), "{names:?}");
    // The next message starts shut, and one that is held whole has no such button.
    doc.say(Tone::Done, "Saved.");
    assert!(!doc.glass.foot_open);
    doc.card_away = true;
    assert!(!foot(&doc).1.iter().any(|n| n.starts_with("Message ")));
}

/// Point 6, so on the tip already (contract 472F point 10): the pointer's key tag lies on none of the Next line's controls, nor on its own.
#[test]
fn the_key_tag_never_lies_on_the_next_line() {
    // Two controls of the job's cluster, 32 high from 12 down; the Next line 52 to 84 down, 12 to 370 across, and its close mark beside it.
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::new(x, y, x + w, y + h);
    let (next, mark, tag) = (at(12.0, 52.0, 358.0, 32.0), at(374.0, 52.0, 26.0, 32.0), Vec2::new(90.0, 24.0));
    for own in [at(16.0, 12.0, 60.0, 32.0), at(300.0, 12.0, 60.0, 32.0)] {
        let place = tip_place(own, tag, &[own, next, mark], Vec2::new(1600.0, 960.0)).expect("there is room for it");
        let lies = Rect::from_corners(place, place + tag);
        for other in [own, next, mark] {
            assert!(lies.intersect(other).is_empty(), "{lies:?} on {other:?}");
        }
    }
}

/// Points 7 and 10, so on the tip already (contract 473M): the line that stands is whole sentences, never "More in Activity log." after half of one;
/// and the strip is on the map under its own name.
#[test]
fn no_message_is_cut_in_its_middle_and_the_strip_has_its_name() {
    let mut doc = new_job("s490-whole");
    doc.say(Tone::Done, "wall-0001 is now \"Exterior wall, 2x6, brick veneer over a stone wainscot and a course of soldiers\": 9 line items added. Four of them have no price yet.");
    doc.card_away = true;
    let lines = strip_lines(&doc).join(" ");
    assert!(lines.ends_with("9 line items added."), "{lines}");
    let (doc, snap) = read(doc);
    assert!(foot_of(&doc, &snap).1.iter().any(|n| n == "Last message"));
}

/// Point 8: what an undo says of clashes is asked of the model after the undo.
#[test]
fn an_undo_says_what_is_so_after_it() {
    let (mut doc, _, ground) = house("s490-undo");
    let put = |doc: &mut Doc, name: &str, at: [f64; 2]| ed::place(&mut doc.job, &ground, Kind::Fixture, name, at, "0 ft", Some([3.0, 2.0, 3.0]), None, HOW).unwrap();
    let vanity = put(&mut doc, "Vanity", [5.0, 5.0]);
    put(&mut doc, "Water closet", [6.0, 5.0]);
    doc.job.derive();
    doc.draw.last_text = buildos_world::file::save(&mut doc.job);
    doc.draw.seen = doc.draw.edits;
    doc.selected = Some(vanity.clone());
    ed::move_by(&mut doc.job, &vanity, 0.0, 4.0, HOW).unwrap();
    doc.job.derive();
    assert_eq!(crate::scene::in_what_now(&mut doc, &vanity), None);
    doc.edit("moved it");
    doc.say(Tone::Done, "Moved Vanity 0' 0\" east, 4' 0\" north. It is clear of everything.");
    let mut world = World::new();
    world.insert_resource(doc);
    world.run_system_once(crate::tools::record).unwrap();
    let mut doc: Doc = world.remove_resource().unwrap();
    crate::tools::step(&mut doc, false);
    assert!(!doc.message.contains("clear of everything"), "{}", doc.message);
    assert!(doc.message.contains("It is in the same space as Water closet"), "{}", doc.message);
    crate::tools::step(&mut doc, true);
    assert!(doc.message.starts_with("Redone: Moved Vanity") && doc.message.contains("It is clear of everything."), "{}", doc.message);
}

/// Point 11: a thing carried by its lines answers in one line, the new figure and what changed it. A wall of 180 SF at $24.00 is $4,320.00
/// by its allowance; its siding at $8.00 is $1,440.00, $2,880.00 less.
#[test]
fn what_carries_a_thing_is_said_in_one_line_with_the_new_figure() {
    use buildos_world::components::Carry;
    let mut doc = new_job("s490-carry");
    let ground = ed::storey(&mut doc.job, "Ground", "0 ft", "9 ft", HOW).unwrap();
    let wt = ed::wall_type(&mut doc.job, "wall 6 in", "6 in", HOW).unwrap();
    let wall = ed::walls(&mut doc.job, &ground, &wt, &[[0.0, 0.0], [20.0, 0.0]], false, ed::Top::Height("9 ft"), HOW).unwrap().remove(0);
    doc.job.set(&wall, "allowance", Some("24"), Status::Known, "made-up").unwrap();
    doc.job.add_line(&wall, "Siding", "net_area", Some(buildos_world::Class::Material), false).unwrap();
    doc.job.set_on_line(&wall, "unit_cost", Some("Siding"), Some("8"), Status::Known, "made-up").unwrap();
    doc.job.derive();
    doc.carry_by(&wall, Carry::Allowance);
    doc.carry_by(&wall, Carry::Lines);
    let (head, rest) = said_split(&doc.message);
    assert_eq!(head, "Wall 1: carried by its lines. Job cost is now $1,440.00, down $2,880.00.");
    assert!(rest.iter().any(|l| l.contains("under its allowance of")), "the figures are under More: {rest:?}");
}

/// Point 12: a run of cabinets is said in feet and inches. B18 SB36 B24 is 18 + 36 + 24 = 78 in, 6' 6"; from 1' 0" it ends at 7' 6"; places
/// are along the wall's center line, and the room's face ends half of 6 in short of its 16 ft, at 15' 9", so 8' 3" is left.
#[test]
fn a_run_of_cabinets_is_said_in_feet_and_inches() {
    let (mut doc, _, ground) = house("s490-run");
    crate::bring::starter_items(&mut doc);
    let room = ed::room(&mut doc.job, &ground, "Kitchen", [8.0, 6.0], HOW).unwrap();
    doc.job.derive();
    let first = {
        let w = &doc.job.world;
        doc.job.order.iter().filter(|e| w.get::<Kind>(**e) == Some(&Kind::Wall)).filter_map(|e| w.get::<buildos_world::Node>(*e)).find(|n| n.parent.as_deref() == Some(&ground)).map(|n| n.path.clone()).unwrap()
    };
    doc.show.storey = Some(ground);
    doc.draw.cabinets = Some((first, room));
    crate::tools::cabinets_entered(&mut doc, &["1 ft".into(), "B18 SB36 B24".into()]);
    assert!(doc.message.contains("a run of 6' 6\", from 1' 0\" to 7' 6\" along the wall; 8' 3\" left to the corner."), "{}", doc.message);
    assert!(!doc.message.contains(" ft"), "{}", doc.message);
}

/// Point 13: an assembly changed for another answers in one line of what changed; no formula in it.
#[test]
fn an_assembly_changed_answers_with_no_formula() {
    let r = |line: &str, was: &str, now: &str| buildos_world::Rewritten { line: line.into(), was: was.into(), now: now.into(), was_written: "outside_net_area + gable_area".into(), now_written: "outside_net_area - outside_net_area_below_wainscot + gable_area, wainscot = 3 ft".into() };
    let changed = [r("Lap siding", "205.00 SF", "143.50 SF"), r("Corner boards", "20.00 LF", "14.00 LF")];
    let said = crate::shared_lines_said(&changed, &[]);
    assert!(said.contains("Lap siding: 205.00 SF to 143.50 SF") && said.contains("Corner boards: 20.00 LF to 14.00 LF"), "{said}");
    assert!(!said.contains("area") && !said.contains(" = "), "{said}");
    assert_eq!(crate::stops_said(&changed).as_deref(), Some("Lap siding now stops at a 3 ft wainscot."));
    // Taken off a wall that has it, or changed for one with none, it stops at nothing.
    assert_eq!(crate::stops_said(&[buildos_world::Rewritten { was_written: changed[0].now_written.clone(), now_written: "outside_net_area".into(), ..changed[0].clone() }]), None);
}

/// Point 15: a house built without a drawing is not asked for one.
#[test]
fn a_house_built_without_a_drawing_is_not_asked_for_one() {
    let said = |doc: &Doc, snap: &Snapshot| drawn(|p, f| drawings_block(p, f, doc, snap, &crate::plans::Plans::default())).0;
    let mut bare = new_job("s490-bare");
    let ground = ed::storey(&mut bare.job, "Ground", "0 ft", "9 ft", HOW).unwrap();
    bare.show.storey = Some(ground);
    bare.touch();
    let (doc, snap) = read(bare);
    assert!(said(&doc, &snap).iter().any(|w| w.contains("Import one")), "nothing drawn: a drawing is what comes next");
    let (mut doc, _, ground) = house("s490-built");
    doc.show.storey = Some(ground);
    doc.touch();
    let (doc, snap) = read(doc);
    let words = said(&doc, &snap);
    assert!(!words.iter().any(|w| w.contains("Import one")) && words.iter().any(|w| w == "No drawing under this level."), "{words:?}");
}

/// Point 16: a list of files says only what can be done from where it is.
#[test]
fn a_list_of_files_never_ends_in_a_dead_end() {
    let root = std::env::temp_dir().join(format!("s490-list-{}", std::process::id()));
    let empty = root.join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    let mut doc = crate::build_doc(root.join("house.json").to_string_lossy().into_owned(), None).expect("a new job");
    doc.entry = Some((Entry::Drawing, String::new()));
    let list = |doc: &Doc| drawn(|p, f| picker(p, f, doc));
    let (words, _) = list(&doc);
    assert!(words.iter().any(|w| w == "No drawing here. Look in a folder."), "a folder is listed: {words:?}");
    doc.browse = Some(empty.clone());
    let (words, names) = list(&doc);
    assert!(words.iter().any(|w| w == "No drawing here.") && names.iter().any(|n| n == "Up one folder"), "{words:?}");
    assert!(!words.iter().any(|w| w.contains("Look in a folder")), "{words:?}");
    assert!(words.iter().any(|w| w == "Or type its name"), "the field stays (call 98): {words:?}");
    std::fs::remove_dir_all(&root).ok();
    // With no folder and no way back it says where drawings are looked for, in the head's words.
    assert_eq!(nothing_here("drawing", "This job's folder", false, false), "No drawing in this job's folder.");
    assert_eq!(nothing_here("drawing", "In Plans", false, false), "No drawing in Plans.");
}

/// Point 17: the card for work not saved is written once, where it is drawn, and its two answers are Recover and Discard.
#[test]
fn the_card_for_work_not_saved_is_written_where_it_is_drawn() {
    let mut doc = new_job("s490-recover");
    doc.recovered = Some(crate::screen::Recovered { text: String::new(), age: 12 * 60, holds: "1 level, 4 walls".into() });
    let (words, names) = drawn(|p, f| recovered_card(p, f, &doc));
    assert_eq!(words, ["Not saved, 12 minutes ago: 1 level, 4 walls.", "Recover", "replaces this job", "Discard", "keeps this job as saved"]);
    assert!(names.iter().any(|n| n == "Recover") && names.iter().any(|n| n == "Discard"), "{names:?}");
}
