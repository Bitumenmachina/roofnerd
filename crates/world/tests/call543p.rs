//! Contract 543P: a maker's sheet read as it is written, and an item with a price in the price when it is placed. Every
//! sheet, model, size and price is made up; the figures are worked by hand in `demos/sheetread.md`.

use buildos_world::editing::{self as ed, Entered};
use buildos_world::spec::{item_of, read, read_model, Found, Sheet};
use buildos_world::view::estimate;
use buildos_world::{file::save, tables, Job, Kind, Status};

fn lines(text: &[&str]) -> Vec<(String, f64)> {
    text.iter().map(|t| (t.to_string(), 0.0)).collect()
}

fn sheet(text: &[&str]) -> Sheet {
    read(&lines(text))
}

type Three = (Option<f64>, Option<f64>, Option<f64>);

/// Width, depth and height, to the ten-thousandth of an inch.
fn size(s: &Sheet) -> Three {
    let r = |f: &Option<Found<f64>>| f.as_ref().map(|f| (f.value * 1.0e4).round() / 1.0e4);
    (r(&s.width), r(&s.depth), r(&s.height))
}

fn all(w: f64, d: f64, h: f64) -> Three {
    (Some(w), Some(d), Some(h))
}

const NONE: Three = (None, None, None);

/// Of one line under a name.
fn one(line: &str) -> Three {
    size(&sheet(&["Unit A", line]))
}

#[test]
fn each_of_three_figures_has_the_name_that_stands_in_its_place() {
    for (line, want) in [
        ("Dimensions (W x D x H): 17-1/2 x 28 x 33 in", all(17.5, 28.0, 33.0)),
        ("Dimensions (H x W x D): 33 x 17-1/2 x 28 in", all(17.5, 28.0, 33.0)),
        ("Dimensions (W x H x D): 21 in x 33 in x 28 in", all(21.0, 28.0, 33.0)),
        ("Width x Depth x Height: 36 x 21 x 34 in", all(36.0, 21.0, 34.0)),
        ("Dimensions (W x D x H): 440 x 330 x 750 mm", all(17.3228, 12.9921, 29.5276)),
        ("Overall size HxWxD 34x36x21 in", all(36.0, 21.0, 34.0)),
        ("36 x 21 x 34 in (W x D x H)", all(36.0, 21.0, 34.0)),
        ("Dimensions, H/W/D: 34\" x 36\" x 21\"", all(36.0, 21.0, 34.0)),
        ("Width, Depth, Height: 36, 21, 34 in", all(36.0, 21.0, 34.0)),
        ("Dimensions in inches (W x D x H): 36 x 21 x 34", all(36.0, 21.0, 34.0)),
        ("Dimensions (W x D x H, mm): 440 x 330 x 750", all(17.3228, 12.9921, 29.5276)),
        ("Dimensions (W x D x H): 17-1/2 x 28 x 33 in (445 x 711 x 838 mm)", all(17.5, 28.0, 33.0)),
        ("Overall 36 in W x 21 in D x 34 in H", all(36.0, 21.0, 34.0)),
        ("W 36 in D 21 in H 34 in", all(36.0, 21.0, 34.0)),
    ] {
        assert_eq!(one(line), want, "{line}");
    }
    // Names and figures that do not pair up, a name twice, and no unit: none is taken, and the line is quoted.
    for line in ["Dimensions (W x D x H): 28 x 33 in", "Dimensions (W x D): 36 x 21 x 34 in", "Dimensions (W x W x H): 36 x 21 x 34 in", "Dimensions (W x D x H): 36 x 21 x 34", "Dimensions (W x D x H, in/mm): 36 x 21 x 34"] {
        let s = sheet(&["Unit A", line]);
        assert_eq!((size(&s), s.not_read.as_slice()), (NONE, &[line.to_string()][..]), "{line}");
    }
    // Each keeps the line it was read from; no order named is read by position, and says so.
    assert_eq!(sheet(&["Unit A", "Dimensions (H x W): 33 x 24 in"]).height.unwrap().line, "Dimensions (H x W): 33 x 24 in");
    let by_place = sheet(&["Unit A", "60\" x 30\" x 20\""]);
    assert_eq!(size(&by_place), all(60.0, 30.0, 20.0));
    assert!(by_place.depth.unwrap().note.unwrap().contains("in the order written"));
}

const BLOCKS: [&str; 9] = ["Heat Pump", "Model BX-060", "Width: 17 in", "Height: 33 in", "Depth: 28 in", "Model BX-100", "Width: 24 in", "Height: 40 in", "Depth: 30 in"];

#[test]
fn a_sheet_of_more_than_one_model_takes_none_by_itself() {
    let tables: [&[&str]; 6] = [
        &BLOCKS,
        &["Heat Pump", "Model Width Depth Height", "BX-060 17 in 28 in 33 in", "BX-100 24 in 30 in 40 in"],
        &["Heat Pump", "Model   Width (in)   Depth (in)   Height (in)", "BX-060   17   28   33", "BX-100   24   30   40"],
        &["Heat Pump", "Model   W x D x H", "BX-060   17 x 28 x 33 in", "BX-100   24 x 30 x 40 in"],
        &["Heat Pump", "Model   BX-060   BX-100", "Width   17 in   24 in", "Depth   28 in   30 in", "Height   33 in   40 in"],
        &["Heat Pump", "Model BX-060 BX-100", "Width 17 in 24 in", "Depth 28 in 30 in", "Height 33 in 40 in"],
    ];
    for text in tables {
        let s = sheet(text);
        assert_eq!(s.models, ["BX-060", "BX-100"], "{text:?}");
        assert_eq!((size(&s), &s.model, &s.name), (NONE, &None, &None), "nothing is read of either: {text:?}");
        for (model, want) in [("BX-060", all(17.0, 28.0, 33.0)), ("bx-100", all(24.0, 30.0, 40.0))] {
            let s = read_model(&lines(text), Some(model)).unwrap();
            assert_eq!(size(&s), want, "{model} of {text:?}");
            assert!(s.model.as_ref().unwrap().value.eq_ignore_ascii_case(model));
            assert_eq!(s.called().unwrap().to_lowercase(), format!("heat pump {}", model.to_lowercase()));
            // The line quoted is the sheet's own.
            assert!(text.contains(&s.width.as_ref().unwrap().line.as_str()), "{:?}", s.width);
        }
        assert!(read_model(&lines(text), Some("BX-900")).unwrap_err().contains("BX-060, BX-100"));
    }
    // One set of sizes under two models is both models'.
    let both = ["Heat Pump", "Models: BX-060, BX-100", "Width: 17 in"];
    assert_eq!(size(&read_model(&lines(&both), Some("BX-100")).unwrap()).0, Some(17.0));
    // A table of one model is that model; a model the sheet only speaks of is not one of its own.
    let single = sheet(&["Heat Pump", "Model Width Depth Height", "BX-060 17 in 28 in 33 in"]);
    assert_eq!((single.model.clone().unwrap().value.as_str(), size(&single)), ("BX-060", all(17.0, 28.0, 33.0)));
    let speaks = sheet(&["Heat Pump", "Model BX-060", "Replaces model BX-050", "Width: 17 in"]);
    assert_eq!((speaks.models.len(), size(&speaks).0), (1, Some(17.0)));
}

#[test]
fn a_size_is_the_units_own() {
    let hrv = sheet(&["Heat recovery ventilator HRV-7", "Duct collar width: 6 in", "Shipping width: 30 in", "Shipping height: 20 in", "Shipping depth: 18 in", "Cabinet width: 24 in", "Cabinet height: 14 in", "Cabinet depth: 16 in"]);
    assert_eq!(size(&hrv), all(24.0, 16.0, 14.0));
    assert_eq!(hrv.not_read, ["Duct collar width: 6 in", "Shipping width: 30 in", "Shipping height: 20 in", "Shipping depth: 18 in"]);
    for line in [
        "Rough opening width: 24 in", "Clearance width: 24 in", "Shipping: Width 30 in Depth 18 in Height 20 in", "Shipping dimensions: 30 W x 18 D x 20 H in", "Carton (W x D x H): 30 x 18 x 20 in",
        "Shipping carton: 30 x 18 x 20 in", "Rough opening: 24 in W x 48 in H", "6 in wide duct collar", "3 in dia. flue", "Vent diameter: 3 in", "Filter size: 16 x 25 x 1 in", "Power cord 6 ft long",
    ] {
        let s = sheet(&["Unit A", line]);
        assert_eq!((size(&s), s.not_read.as_slice()), (NONE, &[line.to_string()][..]), "{line}");
    }
    for own in ["Cabinet width: 24 in", "Unit width: 24 in", "Overall width: 24 in", "Product width: 24 in", "Net width: 24 in", "Width: 24 in", "Overall dimensions: 24 in W"] {
        assert_eq!(one(own).0, Some(24.0), "{own}");
    }
    // A title is the thing itself, and a gas range is no gas pipe.
    assert_eq!(one("Harbor Gas Range 30 in W x 28 in D x 36 in H"), all(30.0, 28.0, 36.0));
    // Two that differ: neither, and both quoted. Two that are the same (24 in is 609.6 mm) are one.
    let two = sheet(&["Unit A", "Width: 30 in", "Width: 36 in", "Depth: 20 in"]);
    assert_eq!(size(&two), (None, Some(20.0), None));
    assert_eq!((two.unsure[0].what, two.unsure[0].why.as_str(), two.unsure[0].lines.len()), ("width", "30 in and 36 in on the sheet: say which", 2));
    assert_eq!(size(&sheet(&["Unit A", "Width: 24 in", "Overall width: 610 mm"])).0, Some(24.0));
    // The item's weight before its weight in the carton; the carton's where there is no other.
    assert_eq!(sheet(&["Unit A", "Shipping weight: 120 lb", "Weight: 96 lb"]).weight.unwrap().value, 96.0);
    assert_eq!(sheet(&["Unit A", "Shipping weight: 120 lb"]).weight.unwrap().value, 120.0);
}

#[test]
fn a_range_is_unknown_and_quoted() {
    for (line, said) in [
        ("Width: 33 to 35 in", "33 to 35 in"), ("Width: 14-16 in", "14-16 in"), ("Width: 28 in - 32 in", "28 in - 32 in"), ("Width: 28 in-32 in", "28 in-32 in"), ("Width: 33\u{2013}35 in", "33-35 in"),
        ("Width: 33 in, 35 in or 37 in", "33 in, 35 in or 37 in"), ("33 to 35 in W x 21 in D", "33 to 35 in"), ("Width: 33 in min.", "33 in min"), ("Dimensions (W x D): 33 to 35 x 21 in", "33 to 35"),
    ] {
        let s = sheet(&["Unit A", line]);
        assert_eq!(s.width, None, "{line}");
        assert_eq!((s.unsure[0].what, s.unsure[0].why.as_str(), s.unsure[0].lines.as_slice()), ("width", format!("{said} on the sheet: say which").as_str(), &[line.to_string()][..]), "{line}");
        let made = item_of(&s, "a.pdf", 1, Kind::Equipment);
        assert_eq!((made.item.width.value.is_none(), made.item.width.status), (true, Status::Unknown));
        assert!(made.item.width.source.contains(&format!("{said} on the sheet: say which")) && made.item.width.source.contains(line), "{}", made.item.width.source);
        assert!(!made.missing.contains(&"width"));
    }
    // A fraction and a figure in both units are no range.
    assert_eq!((one("Width: 34-1/2 in").0, one("Width: 24 in (610 mm)").0, one("Width: 24 in / 610 mm").0), (Some(34.5), Some(24.0), Some(24.0)));
    let heavy = sheet(&["Unit A", "Weight: 120 to 135 lb"]);
    assert_eq!((heavy.weight, heavy.unsure[0].what), (None, "weight"));
    let both = sheet(&["Unit A", "Net/Shipping weight: 135 / 150 lb"]);
    assert_eq!((both.weight, both.unsure[0].why.as_str()), (None, "135 / 150 lb on the sheet: say which"));
}

#[test]
fn what_is_on_the_sheet_is_found() {
    let tank = sheet(&["Water heater WH-50", "Diameter: 22 in", "Height: 0.75 m"]);
    assert_eq!(size(&tank), all(22.0, 22.0, 29.5276));
    assert!(tank.width.unwrap().note.unwrap().contains("diameter"));
    assert_eq!(size(&sheet(&["Unit A", "Width (in): 21", "Depth (in): 28", "Height (in): 33"])), all(21.0, 28.0, 33.0));
    assert_eq!((one("Width in inches: 21").0, one("Width (in/mm): 21").0, one("Width in [mm]: 21 [533]").0), (Some(21.0), None, None));
    assert_eq!(sheet(&["Unit A", "Weight (lb): 96"]).weight.unwrap().value, 96.0);
    // A capital M is no meter.
    assert_eq!(one("Width: 3 M").0, None);
    let made = item_of(&sheet(&["Unit A", "Width: 21 in"]), "a.pdf", 1, Kind::Equipment);
    assert_eq!(made.item.depth.source, "depth was not found on a.pdf, page 1");
}

const FURNACE: [&str; 9] = ["Borealis Comfort", "Gas Furnace Model BX96-080", "Dimensions (W x D x H): 17-1/2 x 28 x 33 in", "Weight: 120 lb", "Supply opening: 16 x 18 in", "Return opening: 14 x 22 in", "Gas connection: 1/2 in", "Vent: 2 in", "Electrical: 120 V, 15 A"];

#[test]
fn the_sheets_own_word_says_the_kind_and_the_item_is_its_maker_and_model() {
    let s = sheet(&FURNACE);
    let called = s.called().unwrap();
    assert_eq!((called.as_str(), s.maker.clone().unwrap().value.as_str(), s.model.clone().unwrap().value.as_str()), ("Borealis Comfort BX96-080", "Borealis Comfort", "BX96-080"));
    let (kind, why) = s.what_it_is(&called).unwrap();
    assert_eq!((kind, why.as_str()), (Kind::Equipment, "the sheet says \u{201c}Gas Furnace\u{201d}"));
    assert_eq!(s.not_read, FURNACE[4..]);
    assert!(s.not_read_said().unwrap().starts_with("5 lines with a figure not read: \u{201c}Supply opening: 16 x 18 in\u{201d}; "));
    for (word, kind) in [("Water Heater", Kind::Equipment), ("Heat Pump", Kind::Equipment), ("Bath Vanity", Kind::Furnishing)] {
        assert_eq!(sheet(&["Borealis Comfort", word, "Model Q-7"]).kind, Some((kind, word.to_string())));
    }
    // What a line says of a part or a temperature is not what the thing is.
    for line in ["Painted steel cabinet", "Visible light transmittance: 0.52", "Temperature range 40 to 90 F"] {
        let s = sheet(&["Borealis Comfort", line, "Gas Furnace", "Model Q-7"]);
        assert_eq!(s.kind.unwrap().1, "Gas Furnace", "{line}");
    }
    // Called by its maker and model, it is still drawn as what it is.
    let tank = item_of(&sheet(&["Borealis Comfort", "Water Heater", "Model Q-7"]), "a.pdf", 1, Kind::Equipment);
    assert_eq!(tank.item.form.as_deref(), Some(buildos_world::building::forms::form_of("Water heater").unwrap().name()));
    // A title that says what the thing is and which keeps it; one that says only what it is does not name two models alike.
    assert_eq!(sheet(&["Harbor Vanity 36", "Manufacturer: Northfield Millwork", "Model: NV-3621"]).called().unwrap(), "Harbor Vanity 36");
    assert_eq!(sheet(&["Gas Furnace", "Manufacturer: Borealis", "Model: BX96-080"]).called().unwrap(), "Borealis BX96-080");
}

const HOW: Entered = Entered { status: Status::Assumed, source: "made-up" };

/// A job with the furnace's item and `n` of it placed.
fn job_with(n: usize) -> (Job, String, String, Vec<String>) {
    let mut job = Job::new("One furnace (not a real job)", "test", "2026-12-28");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", HOW).unwrap();
    let made = item_of(&sheet(&FURNACE), "furnace.pdf", 1, Kind::Equipment);
    let item = ed::item(&mut job, &made.name, made.item).unwrap();
    let placed = (0..n).map(|i| ed::place_item(&mut job, &level, &item, [5.0 * (i + 1) as f64, 5.0], "", HOW).unwrap()).collect();
    (job, level, item, placed)
}

fn cost(job: &mut Job) -> Option<f64> {
    job.derive();
    estimate(job).job_cost.value
}

fn cells(line: &str) -> Vec<String> {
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
}

fn starter(job: &mut Job) {
    // The starter library's rows for one assembly, with its headings.
    let rows: Vec<Vec<String>> = tables::STARTER_LIBRARY.lines().enumerate().filter(|(i, l)| *i == 0 || l.starts_with("Bought and set,")).map(|(_, l)| cells(l)).collect();
    tables::assemblies_in(job, &rows, None).unwrap();
}

#[test]
fn a_price_puts_the_line_that_buys_it_on_each_placed() {
    let (mut job, level, item, placed) = job_with(2);
    let done = ed::price_item(&mut job, "Borealis Comfort BX96-080", "$2,450", Status::Assumed, "made-up quote").unwrap();
    assert_eq!((done.priced.len(), done.bought.clone(), done.without.len(), done.kept), (2, placed.clone(), 0, true));
    // 2 EA at $2,450.00.
    assert_eq!(cost(&mut job), Some(4900.0));
    let line = estimate(&mut job).lines.into_iter().find(|l| l.path == placed[0]).unwrap();
    assert_eq!((line.description.as_str(), line.unit_cost.as_ref().unwrap().status, line.unit_cost.as_ref().unwrap().source.as_str()), ("Borealis Comfort BX96-080", Status::Assumed, "made-up quote"));
    // Again at $2,500, and a third placed: 3 at $2,500.00. No second line is put.
    assert!(ed::price_item(&mut job, &item, "$2,500", Status::Assumed, "made-up quote").unwrap().bought.is_empty());
    ed::place_item(&mut job, &level, &item, [20.0, 5.0], "", HOW).unwrap();
    assert_eq!(cost(&mut job), Some(7500.0));
    // The job saved and opened again is the same.
    let saved = save(&mut job);
    let (mut back, _) = buildos_world::file::load(&saved).unwrap();
    assert_eq!(cost(&mut back), Some(7500.0));
}

#[test]
fn a_thing_with_a_line_of_its_own_is_not_bought_twice() {
    let (mut job, _, item, placed) = job_with(3);
    job.add_line(&placed[0], "Furnace by the yard", "1", Some(buildos_world::Class::Material), false).unwrap();
    ed::mark(&mut job, &[placed[2].clone()], buildos_world::WorkStatus::Existing, ed::ItsLines::Ask, HOW).unwrap();
    let done = ed::price_item(&mut job, &item, "$2,450", Status::Assumed, "made-up quote").unwrap();
    assert_eq!((done.bought, done.without), (vec![placed[1].clone()], vec![placed[0].clone(), placed[2].clone()]));
    assert_eq!(cost(&mut job), Some(2450.0));
    // Where every one has its own, the item's price is not changed.
    let (mut job, _, item, placed) = job_with(1);
    job.add_line(&placed[0], "Furnace by the yard", "1", Some(buildos_world::Class::Material), false).unwrap();
    job.derive();
    let before = save(&mut job);
    let done = ed::price_item(&mut job, &item, "$2,450", Status::Assumed, "made-up quote").unwrap();
    assert_eq!((done.priced.len(), done.without.len(), done.kept), (0, 1, false));
    assert!(save(&mut job) == before, "the job changed");
}

#[test]
fn an_assembly_that_buys_the_item_takes_the_place_of_the_line() {
    // By the item's own rule, and by the assembly put on the thing: one line made of the item, 1 at $2,450.00.
    for by_the_item in [true, false] {
        let (mut job, _, item, placed) = job_with(1);
        starter(&mut job);
        ed::price_item(&mut job, &item, "$2,450", Status::Assumed, "made-up quote").unwrap();
        if by_the_item {
            ed::item_priced_as(&mut job, &item, Some("Bought and set")).unwrap();
        } else {
            job.apply_as(&placed[0], "Bought and set", Status::Known, "made-up").unwrap();
        }
        job.derive();
        let bought: Vec<_> = estimate(&mut job).lines.into_iter().filter(|l| l.path == placed[0] && l.material.is_some()).collect();
        assert_eq!(bought.len(), 1, "{by_the_item}: {:?}", bought.iter().map(|l| &l.description).collect::<Vec<_>>());
        assert_eq!(bought[0].amount.value, Some(2450.0));
    }
}

#[test]
fn the_line_that_buys_it_is_in_the_items_trade_when_the_trade_is_said_later() {
    use buildos_world::Division;
    let (mut job, _, item, placed) = job_with(1);
    ed::price_item(&mut job, &item, "$2,450", Status::Assumed, "made-up quote").unwrap();
    let followed = ed::item_trade_followed(&mut job, &item, Some(Division::Mechanical)).unwrap();
    assert_eq!((followed.lines, followed.things), (1, 1));
    let line = estimate(&mut job).lines.into_iter().find(|l| l.path == placed[0]).unwrap();
    assert_eq!((line.division, line.amount.value), (Some(Division::Mechanical), Some(2450.0)));
    // Its price still goes to it: $2,500.00.
    ed::price_item(&mut job, &item, "$2,500", Status::Assumed, "made-up quote").unwrap();
    assert_eq!(cost(&mut job), Some(2500.0));
}

#[test]
fn a_box_of_the_tool_chest_not_set_yet_takes_no_price() {
    let mut job = Job::new("One box (not a real job)", "test", "2026-12-28");
    let rows: Vec<Vec<String>> = tables::STARTER_ITEMS.lines().map(cells).collect();
    tables::items_in(&mut job, &rows, None).unwrap();
    let before = save(&mut job);
    assert!(!ed::price_item(&mut job, "B21", "$180", Status::Assumed, "made-up quote").unwrap().kept);
    assert!(save(&mut job) == before, "the job changed");
}
