//! Contract 464X (call 464 part D): what is written out is in the names on the screen. The figures are worked by hand in
//! `demos/namesout.md` and beside each check here. Made-up jobs; every name, price and figure is invented.

use buildos_world::editing::{self as ed, Entered};
use buildos_world::export::{self, Lens};
use buildos_world::value::Status;
use buildos_world::*;

const DRAWN: Entered = Entered { status: Status::Assumed, source: "a made-up plan" };
const QUOTE: Entered = Entered { status: Status::Assumed, source: "a made-up quote" };

/// Four walls round 24 ft by 16 ft, 8 ft high; windows A, 3 ft by 4 ft, twice and B, 6 ft by 4 ft, once, each with a line
/// "Window unit" for one EA. The windows' paths, in that order: A, B, A.
fn small() -> (Job, Vec<String>) {
    let mut job = Job::new("a small house (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "Main floor", "0 ft", "8 ft", DRAWN).unwrap();
    let t = ed::wall_type(&mut job, "Outside, 6 in", "6 in", DRAWN).unwrap();
    let walls = ed::walls(&mut job, &level, &t, &[[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]], true, ed::Top::Height("8 ft"), DRAWN).unwrap();
    let a = ed::opening_type(&mut job, "Window A", Kind::Window, "3 ft", "4 ft", DRAWN).unwrap();
    let b = ed::opening_type(&mut job, "Window B", Kind::Window, "6 ft", "4 ft", DRAWN).unwrap();
    let windows: Vec<String> = [(&walls[0], &a), (&walls[1], &b), (&walls[2], &a)].iter().map(|(w, t)| ed::opening(&mut job, w, Kind::Window, t, ed::OnWall::Offset("4 ft"), "3 ft", DRAWN).unwrap()).collect();
    for w in &windows {
        job.add_line(w, "Window unit", "1", Some(Class::Material), false).unwrap();
        job.set_on_line(w, "quantity", Some("Window unit"), Some("1"), Status::Known, "test").unwrap();
    }
    job.derive();
    (job, windows)
}

/// The yard's sheet with a price typed on the rows of the sizes named, by the Note's first part.
fn quoted(job: &mut Job, prices: &[(&str, &str)]) -> Vec<Vec<String>> {
    let mut sheet = export::values(&export::lens_out(job, Lens::Supplier));
    for row in sheet.iter_mut().filter(|r| r.first().is_some_and(|c| c.starts_with("Window unit"))) {
        if let Some((_, p)) = prices.iter().find(|(size, _)| row[4].split(';').next() == Some(*size)) {
            row[5] = p.to_string();
        }
    }
    sheet
}

fn priced(job: &mut Job, windows: &[String]) -> Vec<Option<f64>> {
    let est = view::estimate(job);
    windows.iter().map(|w| est.lines.iter().find(|l| l.path == *w).unwrap().amount.value).collect()
}

const A: &str = "3'-0\" x 4'-0\", Window A";
const B: &str = "6'-0\" x 4'-0\", Window B";

/// Every inside name in a text: letters, a hyphen and four figures or more.
fn inside(text: &str) -> bool {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).any(|w| w.rsplit_once('-').is_some_and(|(k, n)| !k.is_empty() && k.chars().all(|c| c.is_ascii_lowercase() || c == '-') && n.len() >= 4 && n.chars().all(|c| c.is_ascii_digit())))
}

#[test]
fn no_sheet_of_the_sample_house_holds_an_inside_name() {
    assert!(inside("wall-0117: \"Studs\"") && inside("(type-0115)") && !inside("2x6-16"));
    for mut job in [sample::house(), sample::house_assembled()] {
        let mut sheets = export::estimate_out(&mut job, true);
        sheets.extend(export::estimate_out(&mut job, false));
        for lens in [Lens::Supplier, Lens::Subcontractor, Lens::Pm] {
            sheets.extend(export::lens_out(&mut job, lens));
        }
        let mut cells: Vec<String> = export::values(&sheets).concat();
        cells.extend(vif::field_list(&mut job).concat());
        cells.extend(fieldsheet::make(&mut job).table().concat());
        let found: Vec<&String> = cells.iter().filter(|c| inside(c)).collect();
        assert!(found.is_empty(), "{} of {}: {:?}", found.len(), cells.len(), &found[..found.len().min(5)]);
    }
}

#[test]
fn a_window_goes_to_the_yard_by_its_size_and_comes_back_by_it() {
    let (mut job, windows) = small();
    let sheet = quoted(&mut job, &[(A, "410"), (B, "760")]);
    let rows: Vec<String> = sheet.iter().filter(|r| r.first().is_some_and(|c| c == "Window unit")).map(|r| r[1..5].join("|")).collect();
    assert_eq!(rows, [format!("2|EA|Assumed|{A}; 2 of 2 to verify on site"), format!("1|EA|Assumed|{B}; 1 of 1 to verify on site")]);
    // 410 on each A and 760 on the B: 2 x 410 + 760 = 1,580.
    let b = tables::prices_in(&mut job, &sheet, None, None, false, Some(QUOTE)).unwrap();
    assert!(b.not_used.is_empty() && b.held.is_empty(), "{b:?}");
    assert_eq!(priced(&mut job, &windows), [Some(410.0), Some(760.0), Some(410.0)]);
    // A price twice the one its lines have is held, and nothing moves; said to be taken, it is.
    let far = quoted(&mut job, &[(A, "410"), (B, "7600")]);
    let b = tables::prices_in(&mut job, &far, None, None, false, Some(QUOTE)).unwrap();
    assert_eq!(b.held.len(), 1, "{b:?}");
    assert_eq!(priced(&mut job, &windows)[1], Some(760.0));
    tables::prices_in_taking(&mut job, &far, None, &[], None, false, Some(QUOTE), true).unwrap();
    assert_eq!(priced(&mut job, &windows)[1], Some(7600.0));
}

#[test]
fn a_yards_price_by_size_is_not_set_over_a_price_the_lines_have() {
    let (mut job, windows) = small();
    let north = quoted(&mut job, &[(A, "410"), (B, "760")]);
    tables::prices_in(&mut job, &north, None, Some("North Yard"), false, Some(QUOTE)).unwrap();
    assert_eq!(priced(&mut job, &windows), [Some(410.0), Some(760.0), Some(410.0)]);
    let est = view::estimate(&mut job);
    assert_eq!(est.lines.iter().find(|l| l.path == windows[0]).unwrap().unit_cost.as_ref().unwrap().source, "North Yard's price list: a made-up quote");
    let east = quoted(&mut job, &[(A, "395"), (B, "760")]);
    let b = tables::prices_in(&mut job, &east, None, Some("East Yard"), false, Some(QUOTE)).unwrap();
    // It is East Yard's quote for those lines (call 542 point 1); the lines keep North Yard's.
    assert!(b.not_used.is_empty(), "{b:?}");
    assert!(b.done.iter().any(|d| d.ends_with(": $395.00/EA, East Yard's quote, set on its 2 lines; ours stays")), "{b:?}");
    assert_eq!(priced(&mut job, &windows), [Some(410.0), Some(760.0), Some(410.0)]);
}

#[test]
fn a_size_the_job_has_none_of_is_not_set_on_another() {
    let (mut job, windows) = small();
    let mut sheet = quoted(&mut job, &[(A, "410"), (B, "760")]);
    // Window B is made 5 ft wide after the sheet went out.
    for row in sheet.iter_mut().filter(|r| r.len() > 4 && r[4].starts_with(B)) {
        row[4] = row[4].replace("6'-0\"", "5'-0\"");
    }
    let b = tables::prices_in(&mut job, &sheet, None, None, false, Some(QUOTE)).unwrap();
    assert!(b.not_used.iter().any(|(_, why)| why.contains("the job has none of that size")), "{b:?}");
    assert_eq!(priced(&mut job, &windows), [Some(410.0), None, Some(410.0)]);
}

#[test]
fn a_window_made_of_a_material_takes_its_sizes_price_as_its_own() {
    let (mut job, windows) = small();
    job.add_material("Window, vinyl", "EA").unwrap();
    for w in &windows {
        job.set_made_of(w, Some("Window unit"), "Window, vinyl").unwrap();
    }
    job.derive();
    // One price on both sizes is the material's.
    let mut one = job_copy(&mut job);
    let sheet = quoted_all(&mut one, "400", "400");
    let b = tables::prices_in(&mut one, &sheet, None, None, false, Some(QUOTE)).unwrap();
    assert!(b.notes.iter().all(|n| !n.contains("the quantity is the job's")), "neither row's quantity was changed: {b:?}");
    assert_eq!(priced(&mut one, &windows), [Some(400.0); 3]);
    assert_eq!(one.line_made_of(&windows[0], Some("Window unit")).as_deref(), Some("Window, vinyl"));
    // Two prices are each their size's, and the lines say whose they no longer are.
    let sheet = quoted_all(&mut job, "410", "760");
    let b = tables::prices_in(&mut job, &sheet, None, None, false, Some(QUOTE)).unwrap();
    assert!(b.done.iter().any(|d| d.ends_with("set on its 2 lines; priced by its size, no longer as Window, vinyl")), "{b:?}");
    assert_eq!(priced(&mut job, &windows), [Some(410.0), Some(760.0), Some(410.0)]);
    assert_eq!(job.line_made_of(&windows[0], Some("Window unit")), None);
    // A later sheet at one price on both is set on both sizes: 3 x 500.
    let sheet = quoted_all(&mut job, "500", "500");
    let b = tables::prices_in(&mut job, &sheet, None, None, false, Some(QUOTE)).unwrap();
    assert!(b.not_used.is_empty() && b.held.is_empty(), "{b:?}");
    assert_eq!(priced(&mut job, &windows), [Some(500.0); 3]);
}

fn job_copy(job: &mut Job) -> Job {
    file::load(&file::save(job)).unwrap().0
}

fn quoted_all(job: &mut Job, a: &str, b: &str) -> Vec<Vec<String>> {
    let mut sheet = export::values(&export::lens_out(job, Lens::Supplier));
    for row in sheet.iter_mut().filter(|r| r.len() == 6) {
        if row[4].starts_with(A) {
            row[5] = a.to_string();
        } else if row[4].starts_with(B) {
            row[5] = b.to_string();
        }
    }
    sheet
}

#[test]
fn a_reference_is_the_things_number_and_its_path_still_finds_it() {
    let (mut job, windows) = small();
    let names = names_out::Names::of(&mut job);
    let number = names.number(&windows[1]);
    assert_eq!(number.parse::<u32>().unwrap(), windows[1].rsplit('-').next().unwrap().parse::<u32>().unwrap());
    assert_eq!((names.path(&number), names.path(&windows[1])), (windows[1].clone(), windows[1].clone()));
    assert_eq!(names.path("999999"), "999999", "a number the job has no thing of finds nothing");
    assert_eq!(names.said(&format!("{}: \"Window unit\"", windows[1])), "window 2: \"Window unit\"");
    assert_eq!(names.said(&format!("window 2 ({}) and wall-9999", windows[1])), "window 2 and wall-9999", "a thing the job has not is left as it is");
}

/// The page a sub opens turns its house to the thing a row is of: by its place in the job, whatever the row's Ref reads.
#[test]
fn a_row_of_the_subs_page_still_finds_its_thing_in_the_house() {
    use buildos_world::page::{page, Party};
    let mut job = sample::house_assembled();
    let paths: Vec<String> = view::elements(&mut job).into_iter().map(|e| e.path).collect();
    let html = page(&mut job, Party::Subcontractor, Some("4"), Err("not drawn here"), "2026-01-31").unwrap().html;
    let at: Vec<&str> = html.split(" data-at=\"").skip(1).map(|s| s.split('"').next().unwrap()).collect();
    // A page handed out has each thing under its number, "n17", never its tag (call 482 point 6).
    let keys: Vec<String> = paths.iter().filter_map(|p| p.rsplit_once('-')).map(|(_, n)| format!("n{}", n.trim_start_matches('0'))).collect();
    assert!(!at.is_empty() && at.iter().all(|a| keys.iter().any(|k| k == a)), "{at:?}");
}

#[test]
fn the_recaps_rows_for_what_is_bought_whole_are_the_workbooks() {
    let mut job = sample::house_assembled();
    let est = view::estimate(&mut job);
    let rows = export::whole_adds(&est).recap();
    assert!(rows.len() > 2, "{rows:?}");
    let book = export::estimate_out(&mut job, true);
    let recap = export::values(&book[1..2]);
    let at = recap.iter().position(|r| r.first().is_some_and(|c| c == "Bought whole")).unwrap();
    for (row, (what, dollars, _, said)) in recap[at..].iter().zip(&rows) {
        assert_eq!(row[0].trim(), what);
        assert_eq!(row[1], dollars.map(|x| format!("{x:.2}")).unwrap_or_else(|| "no figure".to_string()));
        assert!(row[4].starts_with(said.as_str()), "{row:?} {said}");
    }
}
