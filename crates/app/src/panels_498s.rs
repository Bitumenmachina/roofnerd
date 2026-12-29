//! Contract 498S: the window at a small size (the figures by hand: demos/quietw.md F1 to F3, demos/cardw.md P1 to P4).
use super::*;
use crate::tools::Tool;

/// The priced sample house in a window this many dots wide and high, at a step of lettering, with everything a drawn job brings.
fn at(dots: (f32, f32), lettering: u8) -> Doc {
    let mut doc = crate::build_doc("/nonexistent/498s.json".to_string(), None).expect("a new job");
    doc.job = buildos_world::sample::house_priced();
    doc.job.derive();
    let k = crate::screen::lettering_scale(lettering);
    doc.fit = crate::screen::Fit { width: dots.0 / k, folded: crate::screen::folded(dots.0 / k), opened: [false; 2], lettering, window: Some(dots) };
    doc.glass.came = crate::clusters::Came { price: true, more: true, ..doc.glass.came.clone() };
    doc
}

/// Every word of what `build` spawns.
fn words_of(doc: Doc, build: impl Fn(&mut ChildSpawnerCommands, &Fonts, &Doc, &Snapshot) + Send + Sync + 'static) -> Vec<String> {
    let mut world = World::new();
    world.insert_resource(doc);
    world.insert_resource(Snapshot::default());
    world.insert_resource(Fonts { regular: Handle::default(), medium: Handle::default(), semibold: Handle::default() });
    world.run_system_cached(crate::model::refresh).expect("the job is read");
    let draw = move |mut commands: Commands, doc: Res<Doc>, snap: Res<Snapshot>, fonts: Res<Fonts>| {
        commands.spawn(Node::default()).with_children(|p| build(p, &fonts, &doc, &snap));
    };
    world.run_system_cached(draw).expect("it is drawn");
    world.query::<&Text>().iter(&world).map(|t| t.0.clone()).collect()
}

/// Point 1, by hand: 40 of clusters and 32 of next step with their gaps end at 104; the tools are 64 on a margin of 16 with 8 clear, 88; the plan keeps
/// 104 and 8 for the card of a tool's fields, with a tool in hand or not.
#[test]
fn the_room_the_panels_leave_is_what_is_worked_by_hand() {
    let mut doc = at((1024.0, 720.0), 0);
    assert_eq!(free_room(&doc, 93, false), [16.0, 104.0, 1008.0, 632.0]);
    assert_eq!(free_room(&doc, 93, true), [16.0, 104.0, 1008.0, 520.0]);
    crate::tools::start(&mut doc, Tool::Wall);
    assert_eq!(free_room(&doc, 93, true), [16.0, 104.0, 1008.0, 520.0], "nothing moves when a tool is taken");
    assert_eq!(free_room(&at((720.0, 720.0), 0), 93, false), [16.0, 104.0, 704.0, 632.0]);
    // The next step put away, the price's cluster on its two lines (62) is what ends the top.
    let mut doc = at((720.0, 720.0), 0);
    doc.glass.guide_away = true;
    assert_eq!(free_room(&doc, 93, false)[1], 86.0);
    assert_eq!(free_room(&doc, 0, false)[1], 64.0);
}

/// Point 2: a panel over a third of the window's height folds, one of a third stands; More opens it, and what it holds has its way there.
#[test]
fn a_tools_panel_over_a_third_of_the_window_folds_and_its_more_opens_it() {
    let mut doc = at((720.0, 720.0), 0);
    crate::tools::start(&mut doc, Tool::Cabinets);
    let measured = |tall: f32, width: f32| Some(ToolPanel { tool: "Cabinets", width, step: 0, tall });
    assert!(!tool_folds(&doc), "not measured yet");
    doc.glass.tool_panel = measured(240.0, 720.0);
    assert!(!tool_folds(&doc) && tool_ways(&doc).is_empty(), "a third stands");
    doc.glass.tool_panel = measured(241.0, 720.0);
    assert!(tool_folded(&doc));
    assert_eq!(tool_ways(&doc), vec![("Countertop".to_string(), "Tool more".to_string())]);
    doc.glass.tool_more = true;
    assert!(tool_folds(&doc) && !tool_folded(&doc) && tool_ways(&doc).is_empty(), "opened");
    // Measured at another width, it is measured again.
    doc.glass.tool_more = false;
    doc.glass.tool_panel = measured(241.0, 900.0);
    assert!(!tool_folds(&doc));
}

/// Point 2: folded, the panel has its name, its hint and More, and neither its lists nor its switch; open, all of them and Less.
#[test]
fn a_folded_panel_keeps_its_head_and_its_hint() {
    let said = |more: bool| {
        let mut doc = at((720.0, 720.0), 0);
        crate::tools::start(&mut doc, Tool::Cabinets);
        doc.glass.tool_panel = Some(ToolPanel { tool: "Cabinets", width: 720.0, step: 0, tall: 300.0 });
        doc.glass.tool_more = more;
        words_of(doc, |p, fonts, doc, snap| build_bar(p, fonts, doc, snap, true))
    };
    let has = |words: &[String], w: &str| words.iter().any(|x| x == w);
    let shut = said(false);
    assert!(has(&shut, "Cabinets") && has(&shut, "More") && has(&shut, Tool::Cabinets.how()) && !has(&shut, "Countertop"), "{shut:?}");
    let open = said(true);
    assert!(has(&open, "Cabinets") && has(&open, "Less") && has(&open, "Countertop") && open.len() > shut.len(), "{open:?}");
}

/// Point 3: the price has its name at every width. And its cents (call 545, ruling 1; call 548): under 900 units the figure was in whole
/// dollars, and "$468,910" in one window beside "$468,909.98" in the other read as two prices.
#[test]
fn the_price_keeps_its_word_and_its_cents() {
    let mut job = buildos_world::sample::house_priced();
    let est = view::estimate(&mut job);
    let price = est.price.value.expect("the sample house has a price");
    let (cents, whole) = (view::money(price), format!("${}", view::figure(price, 0)));
    assert_ne!(cents, whole);
    for (dots, step, figure) in [((1600.0, 960.0), 0, &cents), ((1024.0, 720.0), 0, &cents), ((899.0, 720.0), 0, &cents), ((720.0, 520.0), 0, &cents), ((1024.0, 720.0), 3, &cents)] {
        let said = words_of(at(dots, step), |p, fonts, doc, snap| crate::clusters::price_cluster(p, fonts, doc, snap));
        assert!(said.iter().any(|w| w == "Price" || w == "Price so far"), "{dots:?} at {step}: {said:?}");
        assert_eq!(said.iter().filter(|w| w.starts_with('$')).collect::<Vec<_>>(), vec![figure], "{dots:?} at {step}: {said:?}");
    }
}

/// The strip of what was said: a line of it with its mark, its padding and "More" is no wider than its room, in the narrowest window with the tool
/// chest open beside it and in a wide one (benchw 02 and 07 and jobcountsw 03 read "Mo").
#[test]
fn the_strips_more_has_its_room() {
    let first = "Added the item \"Base cabinet, 36 in, with two doors and a drawer over them\".";
    for (dots, chest) in [((720.0, 520.0), true), ((720.0, 520.0), false), ((1600.0, 960.0), true), ((1600.0, 960.0), false)] {
        let mut doc = at(dots, 0);
        doc.message = format!("{first} Its sizes are Assumed.");
        if chest {
            doc.glass.menu = Some(crate::clusters::Menu::Items);
        }
        let lines = strip_lines(&doc);
        let longest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as f32;
        assert!(STRIP_SIDES + 6.5 * longest + STRIP_MORE <= strip_room(&doc), "{dots:?}, the chest open {chest}: {lines:?}");
        assert_eq!(lines.join(" "), first, "no word is lost");
    }
}
