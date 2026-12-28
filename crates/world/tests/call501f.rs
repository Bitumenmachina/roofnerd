//! Contract 501F: the bid request a subcontractor is sent. A fixture is priced on one request, no working note of ours goes
//! out, quantities are as a trade writes them, a Ref lives through a spreadsheet, a roof's rows say slope and pitch. The figures
//! are worked by hand in `demos/bids.md` (b25). Every name and price is made up.

use buildos_world::editing::{self as ed, Entered, Top};
use buildos_world::export::{self, Lens};
use buildos_world::value::Status;
use buildos_world::{bids, file, sample, view, Bid, Class, Division, Job};

type Rows = Vec<Vec<String>>;

const REF: usize = 0;
const WHERE: usize = 1;
const SCOPE: usize = 2;
const QUANTITY: usize = 3;
const UNIT: usize = 4;
const NOTE: usize = 6;
const PRICE: usize = 7;
const LEVEL: usize = 12;
const SIZE: usize = 13;

fn request(job: &mut Job, division: Option<&str>, system: Option<&str>) -> Rows {
    export::values(&export::lens_out_for(job, Lens::Subcontractor, division, system).unwrap())
}

fn head(rows: &Rows) -> usize {
    rows.iter().position(|r| r.first().is_some_and(|c| c == "Ref")).unwrap()
}

/// The rows to price.
fn body(rows: &Rows) -> Vec<&Vec<String>> {
    rows[head(rows) + 1..].iter().take_while(|r| !r.is_empty()).collect()
}

fn bring(job: &mut Job, rows: &Rows, from: &str) -> Result<(String, Bid), String> {
    let numbers: Vec<usize> = (1..=rows.len()).collect();
    let b = bids::bring(job, rows, &numbers, &[], from, "made up/back.csv")?;
    let e = job.find(&b.path).unwrap();
    Ok((b.said.join("\n"), job.world.get::<Bid>(e).unwrap().clone()))
}

/// Every row at one price.
fn at(mut rows: Rows, price: &str) -> Rows {
    let (first, n) = (head(&rows) + 1, body(&rows).len());
    rows[first..first + n].iter_mut().for_each(|r| r[PRICE] = price.into());
    rows
}

/// Two walls 9 ft high, 24 ft and 13 ft: 216 SF and 117 SF. The lines are (wall, name, unit price).
fn walls(lines: &[(usize, &str, &str)]) -> Job {
    let how = Entered { status: Status::Assumed, source: "made-up" };
    let mut job = Job::new("Peña cottage \u{2013} 2½ story (made up)", "test", "test");
    let level = ed::storey(&mut job, "Main", "0 ft", "9 ft", how).unwrap();
    let of = ed::wall_type(&mut job, "Six", "6 in", how).unwrap();
    let on: Vec<String> = [(24.0, 0.0), (13.0, 30.0)].iter().map(|(x, y)| ed::walls(&mut job, &level, &of, &[[0.0, *y], [*x, *y]], false, Top::Height("9 ft"), how).unwrap().remove(0)).collect();
    for (w, line, price) in lines {
        job.add_line(&on[*w], line, "net_area", None, false).unwrap();
        job.set_division(&on[*w], Some(line), Division::Finishes).unwrap();
        job.set_on_line(&on[*w], "unit_cost", Some(line), Some(price), Status::Assumed, "made-up").unwrap();
        job.set_class(&on[*w], Some(line), Class::Subcontract).unwrap();
    }
    job.derive();
    job
}

/// The sample house with its assemblies, made once and read for each test.
fn assembled() -> Job {
    static SAVED: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    file::load(SAVED.get_or_init(|| file::save(&mut sample::house_assembled()))).unwrap().0
}

const BACKER: &str = "Backer board ½ in × 3 ft";

fn board() -> Job {
    walls(&[(0, BACKER, "$2.00/SF"), (0, "Gypsum board", "$0.62/SF"), (1, "Gypsum board", "$0.62/SF")])
}

// ---- 1: a fixture is priced on one request

#[test]
fn a_fixture_has_a_row_to_price_on_the_first_of_its_systems_only() {
    let mut job = sample::house_priced();
    // A sink, two lavatories, two tubs, two closets and the water heater: eight, every one on cold water.
    for (system, to_price, named) in [("Cold water", 8, 0), ("Hot water", 0, 6), ("Sanitary", 0, 7)] {
        let rows = request(&mut job, None, Some(system));
        assert_eq!(body(&rows).iter().filter(|r| r[SCOPE] == "Set and connected").count(), to_price, "{system}");
        let at = rows.iter().position(|r| r.first().is_some_and(|c| c == "Priced on the request for Cold water, not here:"));
        assert_eq!(at.is_some(), named > 0, "{system}: {:#?}", &rows[head(&rows)..]);
        if let Some(at) = at {
            let list: Vec<&Vec<String>> = rows[at + 1..].iter().take_while(|r| !r.is_empty()).collect();
            assert_eq!(list.len(), named, "{list:?}");
            // One cell: there is no place on it for a price.
            assert!(list.iter().all(|r| r.len() == 1 && r[0].contains("Set and connected")), "{list:?}");
            assert!(list.iter().any(|r| r[0].starts_with("kitchen sink")));
        }
    }
    let all = request(&mut job, Some("15"), None);
    assert_eq!(body(&all).iter().filter(|r| r[SCOPE] == "Set and connected" && r[WHERE] == "kitchen sink").count(), 1);
    assert!(!all.iter().any(|r| r.first().is_some_and(|c| c.starts_with("Priced on the request"))));
}

#[test]
fn two_requests_priced_whole_hold_a_fixtures_dollars_once() {
    let mut job = sample::house_priced();
    let sink = view::estimate(&mut job).lines.iter().find(|l| l.element == "kitchen sink" && l.description == "Set and connected").unwrap().path.clone();
    let mut on_it = Vec::new();
    for system in ["Cold water", "Hot water", "Sanitary"] {
        let rows = at(request(&mut job, None, Some(system)), "10");
        let (said, bid) = bring(&mut job, &rows, "Made-up Plumbing").unwrap();
        assert!(!said.contains("not like for like"), "{system}: {said}");
        on_it.extend(bid.rows.iter().filter(|r| r.on == sink).filter_map(|r| r.amount));
    }
    assert_eq!(on_it, [10.0]);
}

/// A price typed beside a fixture named under the rows is his words, never dollars; and a sheet written before this, with the
/// fixture on Hot water too, is taken with that row marked.
#[test]
fn a_fixture_priced_where_it_is_not_asked_is_said() {
    let mut job = sample::house_priced();
    let mut rows = at(request(&mut job, None, Some("Hot water")), "10");
    let i = rows.iter().position(|r| r.first().is_some_and(|c| c.starts_with("kitchen sink"))).unwrap();
    rows[i].resize(9, String::new());
    rows[i][8] = "900".into();
    let (said, bid) = bring(&mut job, &rows, "Made-up Plumbing").unwrap();
    assert!(said.contains("not like for like") && said.contains("900"), "{said}");
    let n = body(&rows).len();
    assert_eq!(bid.total.unwrap().value.unwrap(), bid.rows.iter().filter_map(|r| r.amount).sum::<f64>());
    // The row of the request for cold water, on a sheet for hot.
    let cold = request(&mut job, None, Some("Cold water"));
    let sink = body(&cold).into_iter().find(|r| r[WHERE] == "kitchen sink").unwrap().clone();
    let mut old = at(request(&mut job, None, Some("Hot water")), "10");
    let first = head(&old) + 1;
    old.insert(first + n, sink);
    old[first + n][PRICE] = "10".into();
    let (said, _) = bring(&mut job, &old, "Made-up Plumbing").unwrap();
    assert!(said.contains("not like for like") && said.contains("kitchen sink: Set and connected: priced on the request for Cold water; $10.00 of their bid is on it"), "{said}");
}

// ---- 2: none of our working notes

#[test]
fn the_note_has_what_a_sub_prices_by_and_no_note_of_ours() {
    let mut job = assembled();
    let (mut to_verify, mut rows_in_all) = (0, 0);
    for division in 1..=16 {
        let Ok(sheet) = export::lens_out_for(&mut job, Lens::Subcontractor, Some(&division.to_string()), None) else { continue };
        for r in body(&export::values(&sheet)) {
            rows_in_all += 1;
            to_verify += usize::from(r[NOTE] == "verify on site" || r[NOTE].ends_with("; verify on site"));
            for ours in ["passes through", "to verify.", "Measure", "its quantity:", "With ", "Check ", "in the way", "Assumed:"] {
                assert!(!r[NOTE].contains(ours), "{}: {}", r[REF], r[NOTE]);
            }
            assert!(r[NOTE].len() < 90, "{}", r[NOTE]);
        }
    }
    assert!(rows_in_all > 700 && to_verify > 100, "{rows_in_all}, {to_verify}");
}

#[test]
fn a_thing_hung_on_a_wall_says_how_high() {
    let mut job = assembled();
    let rows = request(&mut job, Some("16"), None);
    let high: Vec<(&String, &String)> = body(&rows).into_iter().filter(|r| r[WHERE].contains("receptacle")).map(|r| (&r[WHERE], &r[NOTE])).collect();
    assert!(!high.is_empty() && high.iter().all(|n| n.1.contains(" in AFF")), "{high:?}");
}

/// A sheet written before this, with our old words in its Notes and its heading, and four places in its quantities, is like for
/// like still.
#[test]
fn a_request_sent_before_is_read_as_it_was() {
    let mut job = assembled();
    let list = buildos_world::vif::vif(&mut job);
    let est = view::estimate(&mut job);
    let mut rows = at(request(&mut job, Some("15"), None), "1.00");
    rows[1][0] = "Scope and quantities. Price each row, or write one Total. None of our prices or hours are in this list.".into();
    let (first, n) = (head(&rows) + 1, body(&rows).len());
    let mut long = 0;
    for r in &mut rows[first..first + n] {
        let (on, _) = export::read_ref(&r[REF]).unwrap();
        let l = est.lines.iter().find(|l| l.path.rsplit_once('-').unwrap().1.parse::<u32>().ok() == on.parse().ok() && l.description == r[SCOPE]).unwrap();
        r[REF] = format!("{on} \"{}\"", l.description);
        if l.rate.is_none() && l.priced.unit == "LF" {
            r[QUANTITY] = view::num(l.priced.value.unwrap());
            long += usize::from(r[QUANTITY].split_once('.').is_some_and(|q| q.1.len() > 2));
        }
        if let Some(said) = list.to_verify_on(&l.path) {
            r[NOTE] = [r[NOTE].trim_end_matches("verify on site").trim_end_matches("; ").to_string(), format!("to verify on site: {said}")].into_iter().filter(|s| !s.is_empty() && !s.ends_with(" AFF")).collect::<Vec<_>>().join("; ");
        }
    }
    assert!(long > 0);
    let (said, bid) = bring(&mut job, &rows, "Made-up Mechanical").unwrap();
    assert!(!said.contains("not at the job's quantity") && !said.contains("differs from the job") && !said.contains("not read"), "{said}");
    assert_eq!(bid.rows.iter().filter(|r| r.amount.is_some()).count(), n);
}

// ---- 3: quantities as a trade writes them

#[test]
fn a_row_is_to_two_places_or_whole_and_stands_by_its_line() {
    let mut job = assembled();
    let est = view::estimate(&mut job);
    let mut whole = 0;
    for division in 1..=16 {
        let Ok(sheet) = export::lens_out_for(&mut job, Lens::Subcontractor, Some(&division.to_string()), None) else { continue };
        let sheet = export::values(&sheet);
        for r in body(&sheet) {
            let (on, _) = export::read_ref(&r[REF]).unwrap();
            let l = est.lines.iter().find(|l| l.path.rsplit_once('-').unwrap().1.parse::<u32>().ok() == on.parse().ok() && l.description == r[SCOPE]).unwrap();
            let worked = if l.rate.is_some() || l.priced.unit == "hr" { l.quantity.value } else { l.priced.value };
            let (Ok(q), Some(worked)) = (r[QUANTITY].parse::<f64>(), worked) else { continue };
            // Concrete is no count and no counter's roll: a pour is to two places, as an area is.
            if export::sold_whole(&r[UNIT]) && r[UNIT] != "CY" {
                assert!(q.fract() == 0.0 && q >= worked - 1e-4 && q < worked + 1.0, "{r:?} {worked}");
                whole += usize::from(q > worked + 1e-4);
            } else {
                assert!((q * 100.0 - (q * 100.0).round()).abs() < 1e-6 && (q - worked).abs() <= 0.005 + 1e-9, "{r:?} {worked}");
            }
        }
    }
    assert!(whole > 0);
}

// ---- 4: the Ref

#[test]
fn a_ref_has_nothing_a_spreadsheet_changes_and_still_names_its_line() {
    let mut job = board();
    let rows = request(&mut job, Some("9"), None);
    assert!(rows[1][0].ends_with("Ref: our line; leave as is."), "{}", rows[1][0]);
    let refs: Vec<&str> = body(&rows).iter().map(|r| r[REF].as_str()).collect();
    assert!(refs[0].starts_with("No. ") && refs[0].ends_with(": Backer board 1/2 in x 3 ft"), "{refs:?}");
    assert!(refs.iter().all(|r| r.is_ascii() && !r.contains('"') && r.trim() == *r && !r.contains("  ")), "{refs:?}");
    assert_eq!(rows[head(&rows) + 1][SCOPE], BACKER);
}

/// 216 at 1.00, 216 at 1.00 and 117 at 1.00: $549.00, whichever way the Ref comes back.
#[test]
fn a_ref_is_the_same_ref_however_its_quotes_and_spaces_come_back() {
    let clean = at(request(&mut board(), Some("9"), None), "1.00");
    let (first, n) = (head(&clean) + 1, 3);
    let number = |i: usize| export::read_ref(&clean[first + i][REF]).unwrap().0;
    let name = |i: usize| clean[first + i][SCOPE].clone();
    let ways: [(&str, &dyn Fn(usize) -> String); 11] = [
        ("as sent", &|i| clean[first + i][REF].clone()),
        ("spaces", &|i| format!("  {}  ", clean[first + i][REF].replace(' ', "  "))),
        ("small letters", &|i| clean[first + i][REF].to_lowercase()),
        ("no space", &|i| clean[first + i][REF].replace(". ", ".").replace(": ", ":")),
        ("before", &|i| format!("{} \"{}\"", number(i), name(i))),
        ("by its place", &|i| format!("wall-{:0>4} \"{}\"", number(i), name(i))),
        ("curled", &|i| format!("{} \u{201c}{}\u{201d}", number(i), name(i))),
        ("doubled", &|i| format!("{} \"\"{}\"\"", number(i), name(i))),
        ("all doubled", &|i| format!("\"{} \"\"{}\"\"\"", number(i), name(i))),
        ("gone", &|i| format!("{} {}", number(i), name(i))),
        ("one gone", &|i| format!(" {} \"{} ", number(i), name(i))),
    ];
    for (way, write) in ways {
        let mut rows = clean.clone();
        (0..n).for_each(|i| rows[first + i][REF] = write(i));
        let (said, bid) = bring(&mut board(), &rows, "Birch").unwrap_or_else(|e| panic!("{way}: {e}"));
        assert_eq!(bid.total.unwrap().value, Some(549.0), "{way}: {said}");
        assert!(!said.contains("not like for like") && !said.contains("in transit"), "{way}: {said}");
    }
}

/// A row of his own whose words begin with a number is no Ref of ours.
#[test]
fn a_number_and_words_that_are_no_line_of_ours_are_not_taken_for_one() {
    let mut rows = at(request(&mut board(), Some("9"), None), "1.00");
    let first = head(&rows) + 1;
    rows[first][REF] = "4 extra boxes".into();
    let said = bring(&mut board(), &rows, "Birch").unwrap_err();
    assert!(said.contains("4 extra boxes") && said.contains("is not one this program wrote"), "{said}");
}

// ---- 5: a roof's row

#[test]
fn a_roofs_row_says_the_slope_its_pitch_and_the_floor_it_is_over() {
    let mut job = assembled();
    let rows = request(&mut job, Some("7"), None);
    let est = view::estimate(&mut job);
    let mut on_the_roof = 0;
    let of = |r: &Vec<String>| export::read_ref(&r[REF]).unwrap().0.parse::<u32>().ok();
    for r in body(&rows) {
        let l = est.lines.iter().find(|l| l.path.rsplit_once('-').unwrap().1.parse::<u32>().ok() == of(r)).unwrap();
        if !(l.kind.is_area() || l.kind.is_run()) {
            continue;
        }
        on_the_roof += 1;
        assert!(r[SIZE].contains(":12 pitch"), "{r:?}");
        assert!(r[LEVEL].starts_with("over "), "{r:?}");
        let own = |w: &str| r[WHERE].split([' ', ',']).any(|x| x == w);
        assert!(!own("plane") && !r[WHERE].contains("1-2"), "{r:?}");
        if l.kind.is_area() {
            assert!(r[WHERE].contains(" slope"), "{r:?}");
        }
    }
    assert!(on_the_roof >= 8, "{on_the_roof}");
    // No two things of the roof are said alike.
    let mut said: Vec<(String, Option<u32>)> = body(&rows).iter().filter(|r| r[SIZE].contains(":12 pitch")).map(|r| (r[WHERE].clone(), of(r))).collect();
    said.sort();
    said.dedup();
    assert!(said.windows(2).all(|w| w[0].0 != w[1].0), "{said:?}");
}

// ---- 6: a line at 0

#[test]
fn a_line_of_nothing_is_said_in_a_sentence() {
    let mut job = board();
    let on = |job: &mut Job, n: usize| view::estimate(job).lines.iter().map(|l| l.path.clone()).collect::<Vec<_>>()[n].clone();
    let (one, two) = (on(&mut job, 0), on(&mut job, 2));
    for (w, line) in [(&one, "Corner bead"), (&two, "Touch up")] {
        job.add_line(w, line, "0", None, false).unwrap();
        job.set_division(w, Some(line), Division::Finishes).unwrap();
        job.derive();
        let rows = request(&mut job, Some("9"), None);
        let said: Vec<&String> = rows.iter().filter(|r| r.len() == 1 && r[0].contains("Corner bead")).map(|r| &r[0]).collect();
        let want = if line == "Corner bead" { "There is no Corner bead on wall 1, so it has no row to price." } else { "There is none of these on the job, so they have no row to price: Corner bead on wall 1; Touch up on wall 2." };
        assert_eq!(said, [want]);
        // It comes back as ours, and so do the words a request had for it before.
        for words in [want.to_string(), if line == "Corner bead" { "Not in this list: none on the job: wall 1: Corner bead".into() } else { "Not in this list: none on the job: wall 1: Corner bead; wall 2: Touch up".into() }] {
            let mut back = at(rows.clone(), "1.00");
            back.iter_mut().filter(|r| r.len() == 1 && r[0] == want).for_each(|r| r[0] = words.clone());
            let (reply, _) = bring(&mut job, &back, "Birch").unwrap();
            assert!(!reply.contains("not like for like"), "{reply}");
        }
    }
}

// ---- 7: letters a Macintosh spreadsheet cannot keep

/// As the judge did: every letter Mac Roman has none of written "?".
fn through_a_macintosh(rows: &Rows) -> Rows {
    rows.iter().map(|r| r.iter().map(|c| c.replace(['½', '×', '¼'], "?")).collect()).collect()
}

/// 216 SF at 2 and 216 SF and 117 SF at 0.70: 432 + 151.20 + 81.90 = $665.10.
#[test]
fn a_name_changed_in_transit_finds_its_row_and_is_said_so() {
    let mut job = board();
    let mut rows = at(request(&mut job, Some("9"), None), "0.70");
    let first = head(&rows) + 1;
    rows[first][PRICE] = "2".into();
    for old in [false, true] {
        let mut sent = rows.clone();
        if old {
            // The Ref as it was written before.
            for r in &mut sent[first..first + 3] {
                r[REF] = format!("{} \"{}\"", export::read_ref(&r[REF]).unwrap().0, r[SCOPE]);
            }
        }
        let back = through_a_macintosh(&sent);
        assert!(back[first][SCOPE] == "Backer board ? in ? 3 ft" && back[0][0].contains("2? story"));
        let (said, bid) = bring(&mut job, &back, "Birch").unwrap();
        assert_eq!(bid.total.unwrap().value, Some(665.10), "{said}");
        assert!(said.contains("1 row's name was changed in transit, and is read as ours: wall 1: Backer board ½ in × 3 ft"), "{said}");
        for not in ["no longer", "not like for like", "Backer board ?"] {
            assert!(!said.contains(not), "{not}: {said}");
        }
    }
    // With that as the only row.
    let mut one = through_a_macintosh(&rows);
    one.drain(first + 1..first + 3);
    let (said, _) = bring(&mut job, &one, "Birch").unwrap();
    assert!(said.contains("rows priced: 1; Not priced: 2"), "{said}");
}

/// Two lines of one wall that lose the same letter read alike: which is his is not ours to pick.
#[test]
fn two_lines_that_come_back_alike_are_not_guessed() {
    let lines = [(0, "Backer board ½ in", "$2.00/SF"), (0, "Backer board ¼ in", "$1.50/SF")];
    let rows = at(request(&mut walls(&lines), Some("9"), None), "2");
    let first = head(&rows) + 1;
    // As it is written now the Ref keeps the two apart.
    let (said, _) = bring(&mut walls(&lines), &through_a_macintosh(&rows), "Birch").unwrap();
    assert!(said.contains("2 rows' names were changed in transit") && !said.contains("not like for like"), "{said}");
    // As it was written before it does not.
    let mut old = rows.clone();
    for r in &mut old[first..first + 2] {
        r[REF] = format!("{} \"{}\"", export::read_ref(&r[REF]).unwrap().0, r[SCOPE]);
    }
    let said = bring(&mut walls(&lines), &through_a_macintosh(&old), "Birch").unwrap_err();
    assert!(said.contains("was changed in transit and fits 2 lines of wall 1") && said.contains("½") && said.contains("¼"), "{said}");
}

/// A question mark he wrote where the job has an ordinary letter is his change, and is said.
#[test]
fn a_question_mark_for_an_ordinary_letter_is_his_change() {
    let mut rows = at(request(&mut board(), Some("9"), None), "1.00");
    let first = head(&rows) + 1;
    rows[first + 1][SCOPE] = "Gypsum board?".into();
    let (said, _) = bring(&mut board(), &rows, "Birch").unwrap();
    assert!(said.contains("Scope: their sheet Gypsum board?, the job Gypsum board") && !said.contains("in transit"), "{said}");
}
