//! Call 440 (contract 440S1): the bid request, and a bid read back and kept on the job. The figures are worked by hand
//! in `demos/bids.md`. Every name and price is made up.

use buildos_world::export::{self, Lens};
use buildos_world::value::Status;
use buildos_world::{bids, file, sample, view, Bid, BidRow, BidScope, BidStatus, Class, Division, Job, Kind, Val};

/// The assembled sample, built once for this file and opened from its saved words by each test (contract 440S1d).
fn assembled() -> Job {
    static SAVED: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    file::load(SAVED.get_or_init(|| file::save(&mut sample::house_assembled()))).unwrap().0
}

fn request(job: &mut Job, division: Option<&str>, system: Option<&str>) -> Vec<Vec<String>> {
    export::values(&export::lens_out_for(job, Lens::Subcontractor, division, system).unwrap())
}

/// The thing a row's Ref names: by its number since call 464 part D.
fn on_of(job: &mut Job, reference: &str) -> String {
    let on = export::read_ref(reference).unwrap().0;
    buildos_world::names_out::Names::of(job).path(&on)
}

fn head(rows: &[Vec<String>]) -> usize {
    rows.iter().position(|r| r.first().is_some_and(|c| c == "Ref")).expect("a Ref column")
}

/// The rows of the request, down to the empty one under them.
fn body(rows: &[Vec<String>]) -> &[Vec<String>] {
    let from = head(rows) + 1;
    let n = rows[from..].iter().take_while(|r| !r.is_empty()).count();
    &rows[from..from + n]
}

fn bring(job: &mut Job, rows: &[Vec<String>], from: &str) -> Result<bids::Brought, String> {
    let numbers: Vec<usize> = (1..=rows.len()).collect();
    bids::bring(job, rows, &numbers, &[], from, "made up/back.csv")
}

fn total(rows: &mut [Vec<String>], figure: &str) {
    rows.iter_mut().find(|r| r.first().is_some_and(|c| c == "Total")).unwrap()[1] = figure.into();
}

#[test]
fn a_job_with_no_bid_saves_as_it_did_and_one_with_a_bid_saves_loads_and_saves() {
    let mut job = assembled();
    let before = file::save(&mut job);
    assert!(!before.contains("pl::bid"));
    let mut rows = request(&mut job, Some("3"), None);
    let at = head(&rows) + 1;
    rows[at][8] = "500".into();
    let path = bring(&mut job, &rows, "Granite Concrete").unwrap().path;
    let with = file::save(&mut job);
    assert!(with.contains("pl::bid"));
    let (mut back, report) = file::load(&with).unwrap();
    assert!(report.stale.is_empty(), "{:?}", report.stale);
    assert_eq!(file::save(&mut back), with);
    // The bid taken off, the job is the one it was but for the next number to give out.
    back.remove(&path).unwrap();
    let next = |text: &str| text.lines().filter(|l| !l.contains("next_id")).map(str::to_string).collect::<Vec<_>>();
    assert_eq!(next(&file::save(&mut back)), next(&before));
}

#[test]
fn a_bid_moves_no_figure_of_the_estimate() {
    let mut job = assembled();
    let was = export::values(&export::estimate_out(&mut job, false));
    let cost = view::estimate(&mut job).job_cost;
    let mut rows = request(&mut job, Some("3"), None);
    total(&mut rows, "$22,000");
    bring(&mut job, &rows, "Granite Concrete").unwrap();
    job.derive();
    assert_eq!(export::values(&export::estimate_out(&mut job, false)), was);
    assert_eq!(view::estimate(&mut job).job_cost, cost);
}

#[test]
fn a_request_cut_to_a_division_has_every_line_of_it_and_hours_read_as_the_work() {
    let mut job = assembled();
    let rows = request(&mut job, Some("3"), None);
    // 27 Material, 9 Subcontract, 8 Labor.
    assert_eq!(body(&rows).len(), 44);
    let wall = body(&rows).iter().find(|r| r[1] == "wall 1" && r[2] == "Place the wall concrete").unwrap();
    // 3.9506 CY, written to two places since contract 501F.
    assert_eq!((wall[3].as_str(), wall[4].as_str()), ("3.95", "CY"));
    assert!(body(&rows).iter().all(|r| r[4] != "hr" && r[7].is_empty() && r[8].is_empty()));
    let under = head(&rows) + 46;
    assert_eq!(rows[under..under + 6].iter().map(|r| r[0].as_str()).collect::<Vec<_>>(), ["Total", "Includes", "Excludes", "Bid by", "Date", "Good until"]);
}

#[test]
fn a_ref_finds_its_line_after_another_is_added() {
    let mut job = assembled();
    let was: Vec<String> = body(&request(&mut job, Some("3"), None)).iter().map(|r| r[0].clone()).collect();
    let on = on_of(&mut job, &was[0]);
    job.add_line(&on, "Broom finish", "1", None, false).unwrap();
    job.set_division(&on, Some("Broom finish"), Division::Concrete).unwrap();
    job.derive();
    let now: Vec<String> = body(&request(&mut job, Some("3"), None)).iter().map(|r| r[0].clone()).collect();
    assert_eq!(now.len(), was.len() + 1);
    assert!(was.iter().all(|r| now.contains(r)));
}

#[test]
fn a_system_and_the_subcontract_lines_are_scopes_too() {
    let mut job = assembled();
    let mut air = request(&mut job, None, Some("Supply air"));
    let lines = body(&air).len();
    assert!(lines > 0 && body(&air).iter().all(|r| r[11] == "Supply air"));
    total(&mut air, "9000");
    let path = bring(&mut job, &air, "Breeze Heating").unwrap().path;
    let mut all = request(&mut job, None, None);
    assert_eq!(body(&all).len(), 202);
    total(&mut all, "90,000");
    bring(&mut job, &all, "Breeze Heating").unwrap();
    let e = job.find(&path).unwrap();
    assert_eq!(job.world.get::<Bid>(e).unwrap().scope, BidScope::System("Supply air".into()));
    let said = bids::listed(&mut job, None);
    assert!(said.contains("system Supply air") && said.contains(&format!("{lines} lines")) && said.contains("cost type Subcontract") && said.contains("202 lines"), "{said}");
    // One request cut both ways has no one scope to stand on.
    let mut both = request(&mut job, Some("15"), Some("Supply air"));
    total(&mut both, "1");
    assert!(bring(&mut job, &both, "Breeze Heating").unwrap_err().contains("a division and a system"));
}

#[test]
fn what_he_writes_off_our_rows_is_said() {
    let mut job = assembled();
    let mut rows = request(&mut job, Some("4"), None);
    let at = head(&rows) + 1;
    rows[at][8] = "$2,000.00".into();
    let mut own = vec![String::new(); 12];
    own[2] = "Scaffold".into();
    own[8] = "300".into();
    rows.insert(at + 4, own);
    let said = bring(&mut job, &rows, "Ridge Masonry").unwrap().said.join("\n");
    assert!(said.contains("Scaffold") && said.contains("$300.00") && said.contains("on no line of ours, and in their bid"), "{said}");
    // The same row twice would be counted twice.
    let twice = rows[at].clone();
    rows.insert(at, twice);
    assert!(bring(&mut job, &rows, "Ridge Masonry").unwrap_err().contains("the same row"));
}

fn made(change: impl Fn(&mut Bid)) -> Result<(), String> {
    let mut job = Job::new("A made-up job", "test", "sample");
    let root = job.world.get::<buildos_world::Node>(job.root()).unwrap().path.clone();
    let mut bid = Bid {
        from: "Ames".into(),
        scope: BidScope::Division(Division::Concrete),
        status: BidStatus::Submitted,
        decided: None,
        carried: false,
        total: Some(Val::assumed(420.0, "$", "made up")),
        rows: vec![BidRow { on: "wall-0001".into(), line: "Forms".into(), quantity: Some(12.0), unit: "EA".into(), unit_price: Some(35.0), amount: Some(420.0), excluded: false, said: None, out: String::new() }],
        own: vec![],
        sums: vec![],
        unread: vec![],
        whole: false,
        words: vec![],
        lump: false,
        includes: String::new(),
        excludes: String::new(),
        good_until: String::new(),
        by: String::new(),
        dated: String::new(),
        sheet: "back.csv".into(),
    };
    change(&mut bid);
    for name in ["one", "two"] {
        let path = job.add(&root, Kind::Bid, name)?;
        job.put(&path, bid.clone())?;
        if bid.sheet != "twice" {
            break;
        }
    }
    let text = file::save(&mut job);
    file::load(&text).map(|_| ())
}

#[test]
fn a_bid_that_breaks_a_rule_is_refused_in_words() {
    made(|_| ()).unwrap();
    let why = |change: fn(&mut Bid)| made(change).unwrap_err();
    assert!(why(|b| b.from = " ".into()).contains("who it is from"));
    assert!(why(|b| b.rows[0].amount = None).contains("Amount"));
    assert!(why(|b| b.rows[0].amount = Some(400.0)).contains("$420.00"));
    assert!(why(|b| b.rows[0].amount = Some(-1.0)).contains("under zero"));
    assert!(why(|b| b.total = Some(Val::assumed(-1.0, "$", "made up"))).contains("under zero"));
    assert!(why(|b| b.scope = BidScope::Class(Class::Labor)).contains("Subcontract"));
    assert!(why(|b| b.sheet = "twice".into()).contains("two bids from Ames"));
}

// Contract 440S1b (call 449): what comes back is checked. The script's m1 to m13 have the small job's figures; these are the
// sample's Division 4: four lines, $12,825.00 (contract 464F: the stone on the outside faces).

/// The request of the sample's Division 4, and its four rows' places.
fn masonry(job: &mut Job) -> (Vec<Vec<String>>, usize) {
    let rows = request(job, Some("4"), None);
    assert_eq!(body(&rows).len(), 4);
    let at = head(&rows) + 1;
    (rows, at)
}

fn kept(job: &mut Job, path: &str) -> Bid {
    let e = job.find(path).unwrap();
    job.world.get::<Bid>(e).unwrap().clone()
}

#[test]
fn a_sheet_of_another_job_or_scope_is_refused_and_an_empty_request_is_not_written() {
    let mut job = assembled();
    let before = file::save(&mut job);
    let (mut rows, at) = masonry(&mut job);
    for r in &mut rows[at..at + 4] {
        r[8] = "100".into();
    }
    let mut other = rows.clone();
    for r in &mut other[at..at + 4] {
        // A thing this job does not have: its number with a 9 before it (its path was, before call 464).
        // The number is after "No. " since contract 501F.
        r[0] = r[0].replacen("No. ", "No. 9", 1);
        assert!(r[0].starts_with("No. 9"), "{r:?}");
    }
    assert!(bring(&mut job, &other, "Ames").unwrap_err().contains("no row of it names a line of this job"));
    let mut wrong = rows.clone();
    wrong[at - 2][0] = "Scope: Division 3, Concrete".into();
    let why = bring(&mut job, &wrong, "Ames").unwrap_err();
    assert!(why.contains("4 of its rows are not in Division 3, Concrete") && why.contains("and 1 more"), "{why}");
    wrong[at - 2][0] = "Scope: system Nope".into();
    assert!(bring(&mut job, &wrong, "Ames").unwrap_err().contains("no line in system Nope"));
    assert_eq!(file::save(&mut job), before);
    let mut empty = Job::new("A made-up job", "test", "sample");
    assert!(export::lens_out_for(&mut empty, Lens::Subcontractor, Some("4"), None).unwrap_err().contains("no line in Division 4, Masonry"));
}

#[test]
fn a_bid_holds_every_row_of_the_request_and_his_own() {
    let mut job = assembled();
    let (mut rows, at) = masonry(&mut job);
    let own = ["", "", "Scaffold", "2", "wk", "", "", "150", "", "", "", ""].map(String::from).to_vec();
    rows[at][8] = "2,000".into();
    rows[at + 1][7] = "By others".into();
    rows[at + 3] = own;
    let path = bring(&mut job, &rows, "Ridge Masonry").unwrap().path;
    let bid = kept(&mut job, &path);
    assert_eq!(bid.rows.len(), 4);
    assert_eq!(bid.rows.iter().map(|r| (r.amount, r.excluded)).collect::<Vec<_>>(), [(Some(2000.0), false), (None, true), (None, false), (None, false)]);
    // Two weeks at $150.00.
    assert_eq!(bid.own.iter().map(|o| (o.words.as_str(), o.amount)).collect::<Vec<_>>(), [("Scaffold", 300.0)]);
    let said = bids::listed(&mut job, None);
    assert!(said.contains("not like for like") && said.contains("3 rows Not priced") && said.contains("$300.00 on 1 row of their own"), "{said}");
    let text = file::save(&mut job);
    assert_eq!(file::save(&mut file::load(&text).unwrap().0), text);
}

#[test]
fn a_bid_with_none_of_the_marks_saves_only_the_keys_it_had() {
    let mut job = assembled();
    let (mut rows, at) = masonry(&mut job);
    for r in &mut rows[at..at + 4] {
        r[8] = "4000".into();
    }
    // 4 x 4,000 = 16,000, and 16,000 - 12,825 = 3,175.
    let path = bring(&mut job, &rows, "Ridge Masonry").unwrap().path;
    let text = serde_json::to_string(&kept(&mut job, &path)).unwrap();
    // The keys: a cell's own words ("Known") are kept now, and hold those letters (call 468 point 1).
    assert!(!text.contains("\"own\":") && !text.contains("\"excluded\":") && !text.contains("\"out\":"), "{text}");
    let said = bids::listed(&mut job, None);
    assert!(said.contains("+$3,175.00; Submitted") && !said.contains("like for like"), "{said}");
}

#[test]
fn price_cells_read_as_subs_write_them() {
    let mut job = assembled();
    let (clean, at) = masonry(&mut job);
    let one = |job: &mut Job, price: &str, amount: &str| {
        let mut rows = clean.clone();
        rows[at + 1][8] = "500".into();
        rows[at][7] = price.into();
        rows[at][8] = amount.into();
        bring(job, &rows, "Ridge Masonry").map(|b| kept(job, &b.path).rows[0].clone())
    };
    for word in ["incl", "Incl.", "INCLUDED", "inc.", "NC", "n.c.", "N/C", "No charge", "0", "$0.00"] {
        let row = one(&mut job, "", word).unwrap();
        assert_eq!((row.amount, row.excluded), (Some(0.0), false), "{word}");
    }
    for word in ["NIC", "n.i.c.", "Not included", "excluded", "By Others", "N/A", "na"] {
        let row = one(&mut job, word, "").unwrap();
        assert_eq!((row.amount, row.excluded), (None, true), "{word}");
    }
    for word in ["-", "$-", "$ -"] {
        let row = one(&mut job, word, word).unwrap();
        assert_eq!((row.amount, row.excluded), (None, false), "{word}");
    }
    assert!(one(&mut job, "NIC", "100").unwrap_err().contains("keep one"));
    assert!(one(&mut job, "incl.", "100").unwrap_err().contains("keep one"));
}

// Contract 440S1c (call 451): whole is decided at the reading, and nothing on his sheet goes unread in silence.

/// One Total of $12,000.00 on Division 4 ($12,825.00: $825.00 under), the sheet changed by `change`; the bid, and the list.
fn one_total(change: impl Fn(&mut Vec<Vec<String>>, usize)) -> (Bid, String) {
    let mut job = assembled();
    let (mut rows, at) = masonry(&mut job);
    total(&mut rows, "12,000");
    change(&mut rows, at);
    let path = bring(&mut job, &rows, "Ridge Masonry").unwrap().path;
    (kept(&mut job, &path), bids::listed(&mut job, None))
}

#[test]
fn a_total_is_whole_only_when_the_reading_saw_every_row_untouched() {
    let (bid, said) = one_total(|_, _| ());
    assert!(bid.whole && bid.unread.is_empty() && said.contains("-$825.00; Submitted"), "{said}");
    // Row numbers down the left are no words of his.
    let (bid, said) = one_total(|rows, _| rows.iter_mut().enumerate().for_each(|(i, r)| r.insert(0, (i + 1).to_string())));
    assert!(bid.whole && said.contains("-$825.00; Submitted"), "{said}");
    let marked: [(&str, fn(&mut Vec<Vec<String>>, usize)); 6] = [
        ("a row gone", |rows, at| drop(rows.remove(at))),
        ("a dash", |rows, at| rows[at][8] = "-".into()),
        ("N/A", |rows, at| rows[at][7] = "N/A".into()),
        ("NIC", |rows, at| rows[at][7] = "NIC".into()),
        ("a quantity", |rows, at| rows[at][3] = "1".into()),
        ("a row of his own", |rows, at| rows.insert(at, ["", "", "Scaffold", "", "", "", "", "", "300", "", "", ""].map(String::from).to_vec())),
    ];
    for (what, change) in marked {
        let (bid, said) = one_total(change);
        // Call 468 point 7: a lump sum is said once. A row gone from his sheet is the one not under his Total, and a quantity he
        // changed is said as that; where he wrote on a row's price cells, or his own row, it is no lump sum.
        let want = match what {
            "a row gone" => "1 row Not priced",
            "a quantity" => "1 row not at the job's quantity",
            _ => "4 rows Not priced",
        };
        assert!(!bid.whole && said.contains("not like for like") && said.contains(want) && !said.contains("$635.00"), "{what}: {said}");
    }
}

#[test]
fn what_is_not_read_is_kept_in_his_words_in_the_order_of_the_sheet() {
    let (bid, said) = one_total(|rows, at| {
        rows[0].push("Ridge Masonry, 12 made-up Road".into());
        let theirs = rows[at][6].clone();
        rows[at][6] = format!("{theirs} no sealer").trim().into();
        rows[at + 1].push("two trips".into());
        rows.insert(at + 4, ["", "", "Cleaning by others"].map(String::from).to_vec());
        for words in [&["Lump sum", "no lintels", "12,000"][..], &["Sales tax", "600"], &["Note: price excludes all caulking"], &["Alternate 1", "price to follow"], &["Alternate 2", "-250"]] {
            rows.push(words.iter().map(|w| w.to_string()).collect());
        }
    });
    assert!(!bid.whole);
    // Call 468 point 1: what stands above the headings and in a row's own cells is kept as he had it and set against the job
    // each time; the rest is kept unread.
    assert!(bid.words.iter().any(|w| w.words == "Ridge Masonry, 12 made-up Road"), "{:?}", bid.words);
    assert!(bid.rows.iter().any(|r| r.said.as_ref().is_some_and(|c| c["Note"].ends_with("no sealer"))));
    assert!(said.contains("differs from the job now: ") && said.contains("no sealer, the job "), "{said}");
    let ends = ["two trips", "Cleaning by others", "Lump sum: no lintels", "Sales tax 600", "Note: price excludes all caulking", "Alternate 1 price to follow"];
    assert_eq!(bid.unread.len(), ends.len(), "{:?}", bid.unread);
    assert!(bid.unread.iter().zip(ends).all(|(u, e)| u.ends_with(e)), "{:?}", bid.unread);
    // Call 542 point 3: an alternate at the foot with its figure is read, and is in no bid.
    assert_eq!(bid.own.iter().map(|o| (o.words.as_str(), o.amount)).collect::<Vec<_>>(), [("Alternate 2", -250.0)]);
    assert_eq!(bid.total.as_ref().and_then(|t| t.value), Some(12000.0));
    // Six named, two more.
    assert!(said.contains("7 things on their sheet not read: ") && said.contains("; and 1 more") && !said.contains("Alternate 1"), "{said}");
}

#[test]
fn a_total_of_nothing_alone_is_nothing_filled_in_and_a_whole_bid_saves_back() {
    let mut job = assembled();
    let (mut rows, at) = masonry(&mut job);
    let before = file::save(&mut job);
    for nothing in ["0", "$0.00", "0.001"] {
        total(&mut rows, nothing);
        assert!(bring(&mut job, &rows, "Ridge Masonry").unwrap_err().contains("nothing is filled in"), "{nothing}");
    }
    assert_eq!(file::save(&mut job), before);
    total(&mut rows, "12,000");
    bring(&mut job, &rows, "Ridge Masonry").unwrap();
    let text = file::save(&mut job);
    let mut back = file::load(&text).unwrap().0;
    assert_eq!(file::save(&mut back), text);
    assert!(text.contains("\"whole\": true") && bids::listed(&mut back, None).contains("-$825.00; Submitted"));
    // A line the job gains after the bid came in is not in his Total.
    let on = on_of(&mut back, &rows[at][0]);
    back.add_line(&on, "Wash down", "1", None, false).unwrap();
    back.set_division(&on, Some("Wash down"), Division::Masonry).unwrap();
    back.derive();
    let said = bids::listed(&mut back, None);
    assert!(said.contains("not like for like") && said.contains("1 row Not priced"), "{said}");
}

#[test]
fn a_whole_bid_with_a_figure_on_a_row_is_refused() {
    assert!(made(|b| b.whole = true).unwrap_err().contains("whole"));
    assert!(made(|b| b.unread = vec![" ".into()]).unwrap_err().contains("not read"));
}

// Contract 440S1d (call 454): his sheet is the request, cell for cell, but for the cells he was asked to fill.

/// One wall, 20 ft by 9 ft, 180 SF. Division 9: board at $0.50, $90.00, and paint at $1.10, $198.00: $288.00. Three
/// receptacles are in Division 16, the one line not in the list.
fn one_wall() -> Job {
    use buildos_world::editing::{self as ed, Entered, Top};
    let how = Entered { status: Status::Assumed, source: "scaled off a made-up plan" };
    let mut job = Job::new("One wall (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", how).unwrap();
    let of = ed::wall_type(&mut job, "Six", "6 in", how).unwrap();
    let w = ed::walls(&mut job, &level, &of, &[[0.0, 0.0], [20.0, 0.0]], false, Top::Height("9 ft"), how).unwrap().remove(0);
    for (line, quantity, class, division, price) in [
        ("Gypsum board", "net_area", Class::Material, Division::Finishes, "$0.50/SF"),
        ("Paint, two coats", "net_area", Class::Subcontract, Division::Finishes, "$1.10/SF"),
        ("Receptacles, set", "3", Class::Subcontract, Division::Electrical, "$85/EA"),
    ] {
        job.add_line(&w, line, quantity, Some(class), false).unwrap();
        job.set_division(&w, Some(line), division).unwrap();
        job.set_on_line(&w, "unit_cost", Some(line), Some(price), Status::Assumed, "made-up").unwrap();
    }
    job.derive();
    job
}

/// The request of the wall's Division 9 with one Total of $250.00 on it: 288 - 250 = $38.00 under.
fn wall_total(job: &mut Job) -> Vec<Vec<String>> {
    let mut rows = request(job, Some("9"), None);
    assert_eq!(body(&rows).len(), 2);
    total(&mut rows, "250");
    rows
}

/// Whether the one bid of the list stands whole, unmarked.
fn stands(job: &mut Job) -> bool {
    let said = bids::listed(job, None);
    let whole = said.contains("-$38.00; Submitted");
    assert_eq!(whole, !said.contains("not like for like"), "{said}");
    whole
}

#[test]
fn every_cell_of_the_request_he_was_not_asked_to_fill_marks_the_bid_when_it_is_not_ours() {
    let mut job = one_wall();
    let rows = wall_total(&mut job);
    bring(&mut job, &rows, "Bay Interiors").unwrap();
    assert!(stands(&mut job));
    let at = head(&rows);
    let (mut tried, mut emptied) = (0, 0);
    for i in 0..rows.len() {
        for k in 0..13 {
            // The cell to the right of the words under the rows is his; so are the two price columns, where words are refused.
            let his = i > at + 2 && k > 0 && rows[i].first().is_some_and(|w| export::BID_UNDER.contains(&w.as_str()));
            if his || (i > at && i < at + 3 && (k == 7 || k == 8)) {
                continue;
            }
            for words in ["NOT INCLUDED", ""] {
                let was = rows[i].get(k).cloned().unwrap_or_default();
                if was == words {
                    continue;
                }
                let mut sheet = rows.clone();
                if sheet[i].len() <= k {
                    sheet[i].resize(k + 1, String::new());
                }
                // Call 468 point 7: the line that counts the other divisions is not part of what is compared, there or not.
                if words.is_empty() && was.ends_with("not in this list") {
                    continue;
                }
                sheet[i][k] = words.into();
                tried += 1;
                // Refused in words, or taken and marked: never plain.
                if bring(&mut job, &sheet, "Bay Interiors").is_ok() {
                    // Contract 482E, as ruled: what is to verify is ours, and a Note with none of it is as the request was
                    // written before it said any. No other cell emptied is let by. Contract 501F: it says "verify on site".
                    if words.is_empty() && was == "verify on site" {
                        emptied += 1;
                        assert!(stands(&mut job), "row {i}, cell {k}, {was:?} made {words:?}");
                        continue;
                    }
                    // Call 542: a request sent before has no row for an alternate, so one with the word taken out reads as it did.
                    if words.is_empty() && was == export::BID_ALTERNATE {
                        assert!(stands(&mut job), "row {i}, cell {k}, {was:?} made {words:?}");
                        continue;
                    }
                    assert!(!stands(&mut job), "row {i}, cell {k}, {was:?} made {words:?}");
                }
            }
        }
    }
    assert!(tried > 150, "{tried}");
    assert_eq!(emptied, 2, "the two rows' Notes");
}

#[test]
fn what_is_not_the_requests_own_is_said_with_where_it_stands() {
    let mut job = one_wall();
    let clean = wall_total(&mut job);
    let at = head(&clean);
    // What `bids` says of the sheet: the cells that differ from the job, then what is not read (call 468 points 1 and 7).
    let mut one = |change: &dyn Fn(&mut Vec<Vec<String>>)| {
        let mut rows = clean.clone();
        change(&mut rows);
        bring(&mut job, &rows, "Bay Interiors").unwrap();
        let said = bids::listed(&mut job, None);
        let lines = said.lines().map(str::trim);
        let after = |l: &str, head: &str| l.split_once(head).map(|(_, rest)| rest.split("; ").map(str::to_string).collect::<Vec<_>>());
        lines.filter_map(|l| after(l, "differs from the job now: ").or_else(|| after(l, "on their sheet not read: "))).flatten().collect::<Vec<_>>()
    };
    let foot = clean.len() - 1;
    let row = |words: &[&str]| words.iter().map(|w| w.to_string()).collect::<Vec<_>>();
    assert_eq!(one(&|r| r[at + 1][1] = "NOT INCLUDED".into()), ["wall 1, Gypsum board, Where: their sheet NOT INCLUDED, the job wall 1"]);
    assert_eq!(one(&|r| r[at + 2][5] = "by others".into()), ["wall 1, Paint, two coats, How sure: their sheet by others, the job Assumed"]);
    assert_eq!(one(&|r| r[at + 2][10] = String::new()), ["wall 1, Paint, two coats, Division: their sheet blank, the job 9 Finishes"]);
    assert_eq!(one(&|r| r[foot][0] = "7 other lines, painting excluded, are not in this list".into()), ["7 other lines, painting excluded, are not in this list"]);
    // Call 468 point 7: the count of the other divisions' lines is no part of what is compared.
    assert_eq!(one(&|r| drop(r.pop())), [""; 0]);
    assert_eq!(one(&|r| r.push(row(&["Bid by", "Dana Cole", "price is labor only"]))), ["Bid by: price is labor only"]);
    // A second column under one of our headings is his own; so is the heading over a column of row numbers.
    let second = |r: &mut Vec<Vec<String>>| {
        r[at].push("Amount".into());
        r[at + 1].push("75".into());
    };
    assert_eq!(one(&second), ["wall 1, Gypsum board, Amount: 75"]);
    let numbered = |r: &mut Vec<Vec<String>>, words: &str| r.iter_mut().enumerate().for_each(|(i, c)| c.insert(0, if i == at { words.into() } else { (i + 1).to_string() }));
    assert_eq!(one(&|r| numbered(r, "Item")), [""; 0]);
    assert_eq!(one(&|r| numbered(r, "No paint")), ["No paint"]);
    // Neither a column moved, nor capitals, spaces and a figure written another way, is a difference.
    let moved = |r: &mut Vec<Vec<String>>| {
        for c in r[at..at + 3].iter_mut() {
            let where_ = c.remove(1);
            c.push(format!(" {} ", where_.to_uppercase()));
        }
        r[at + 1][2] = "180.00".into();
        r.swap(at + 1, at + 2);
    };
    assert_eq!(one(&moved), [""; 0]);
}

#[test]
fn a_date_is_a_date_and_anything_else_beside_it_is_not_read() {
    let mut job = one_wall();
    let clean = wall_total(&mut job);
    let mut until = |words: &str| {
        let mut rows = clean.clone();
        rows.iter_mut().find(|r| r.first().is_some_and(|c| c == "Good until")).unwrap()[1] = words.into();
        let path = bring(&mut job, &rows, "Bay Interiors").unwrap().path;
        let bid = kept(&mut job, &path);
        (bid.good_until.clone(), bid.unread.clone(), stands(&mut job))
    };
    for day in ["January 30", "Jan. 30, 2027", "30 January 2027", "30-Jan-27", "Friday, January 30th, 2026", "1/30/2027", "1/30/27", "1/30", "2027-01-30", "01.30.2027", "Sept 3"] {
        assert_eq!(until(day), (day.to_string(), vec![], true), "{day}");
    }
    // Call 468 point 8: the usual words for how long a price holds.
    for term in ["30 days", "60 days", "30 days from date", "end of January", "1/30/2027 5:00 PM"] {
        assert_eq!(until(term), (term.to_string(), vec![], true), "{term}");
    }
    // As a workbook keeps a day: its number, and with the day written out.
    assert_eq!(until("a date or a time (day 46417)").0, "2027-01-30");
    assert_eq!(until("a date or a time (2027-01-30T00:00:00)").0, "2027-01-30");
    for words in ["price subject to material escalation", "January 30, labor only", "February 30", "13/45/2027", "January", "2027", "TBD", "1/30/2027 or escalates"] {
        assert_eq!(until(words), (String::new(), vec![format!("Good until: {words}")], false), "{words}");
    }
}

#[test]
fn what_he_writes_under_includes_is_printed_under_his_bid_and_show_gives_the_lists_reasons() {
    let mut job = one_wall();
    let mut rows = wall_total(&mut job);
    let beside = |rows: &mut Vec<Vec<String>>, what: &str, words: &str| rows.iter_mut().find(|r| r.first().is_some_and(|c| c == what)).unwrap()[1] = words.into();
    beside(&mut rows, "Includes", "labor only");
    beside(&mut rows, "Excludes", "None.");
    beside(&mut rows, "Good until", "1/30/2027");
    beside(&mut rows, "Bid by", "Dana Cole");
    let path = bring(&mut job, &rows, "Bay Interiors").unwrap().path;
    assert!(stands(&mut job));
    let said = bids::listed(&mut job, None);
    assert!(said.ends_with("\n      includes: labor only\n      excludes: None.\n      good until: 1/30/2027\n"), "{said}");
    let text = file::save(&mut job);
    assert!(text.contains("\"by\": \"Dana Cole\""));
    assert_eq!(file::save(&mut file::load(&text).unwrap().0), text);
    // Two rows priced, one at the wrong quantity, a Total that is not theirs, something left out and something not read.
    let at = head(&rows);
    rows[at + 1][8] = "100".into();
    rows[at + 1][3] = "18".into();
    rows[at + 2][8] = "200".into();
    beside(&mut rows, "Excludes", "trim");
    rows.push(["Sales tax", "12"].map(String::from).to_vec());
    bring(&mut job, &rows, "Bay Interiors").unwrap();
    let said = bids::listed(&mut job, None);
    let shown = bids::shown(&mut job, &path).join("\n");
    let reasons: Vec<&str> = said.lines().filter_map(|l| l.strip_prefix("      ")).collect();
    assert!(reasons.len() >= 7 && reasons.iter().all(|r| shown.contains(r)), "{said}\n{shown}");
    // 300 against the Estimate's 288.
    assert!(shown.contains("not like for like") && shown.contains("$300.00, the Estimate for those same rows ~$288.00: $12.00 over"), "{shown}");
}

#[test]
fn a_row_the_job_no_longer_has_marks_the_bid_though_he_left_it_unpriced() {
    let mut job = one_wall();
    let mut rows = wall_total(&mut job);
    let at = head(&rows);
    total(&mut rows, "");
    rows[at + 1][8] = "100".into();
    let on = on_of(&mut job, &rows[at + 2][0]);
    job.remove_line(&on, "Paint, two coats").unwrap();
    job.derive();
    bring(&mut job, &rows, "Bay Interiors").unwrap();
    let said = bids::listed(&mut job, None);
    assert!(said.contains("not like for like") && said.contains("wall 1: Paint, two coats: a row the job no longer asks for"), "{said}");
}

/// Call 462 A9: a line under a standing allowance has a figure and is compared; a row with nothing of ours is said.
#[test]
fn a_bid_is_set_against_every_row_of_ours_that_has_a_figure() {
    let mut job = one_wall();
    let mut rows = wall_total(&mut job);
    let at = head(&rows);
    let on = on_of(&mut job, &rows[at + 1][0]);
    // The board, 180 SF at $0.50, $90.00, is under the allowance; the paint has no price any more.
    job.set(&on, "allowance", Some("24"), Status::Assumed, "made-up").unwrap();
    job.set_on_line(&on, "unit_cost", Some("Paint, two coats"), None, Status::Unknown, "made-up").unwrap();
    job.derive();
    total(&mut rows, "");
    rows[at + 1][8] = "80".into();
    rows[at + 2][8] = "900".into();
    let said = bring(&mut job, &rows, "Bay Interiors").unwrap().said.join("\n");
    let list = bids::listed(&mut job, None);
    for s in [&said, &list] {
        // 90 - 80 = $10.00 under on what we have priced.
        assert!(s.contains("2 lines, 1 not in that figure") && s.contains("1 row has nothing of ours to compare with: wall 1: Paint, two coats") && s.contains("$90.00: $10.00 under"), "{s}");
        assert!(s.contains("not like for like") && !s.contains("twice"), "{s}");
    }
}
