//! Call 440 (contract 440S1): the bid request, and a bid read back and kept on the job. The figures are worked by hand
//! in `demos/bids.md`. Every name and price is made up.

use buildos_world::export::{self, Lens};
use buildos_world::{bids, file, sample, view, Bid, BidRow, BidScope, BidStatus, Class, Division, Job, Kind, Val};

fn request(job: &mut Job, division: Option<&str>, system: Option<&str>) -> Vec<Vec<String>> {
    export::values(&export::lens_out_for(job, Lens::Subcontractor, division, system).unwrap())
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
    let mut job = sample::house_assembled();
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
    let mut job = sample::house_assembled();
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
    let mut job = sample::house_assembled();
    let rows = request(&mut job, Some("3"), None);
    // 27 Material, 9 Subcontract, 8 Labor.
    assert_eq!(body(&rows).len(), 44);
    let wall = body(&rows).iter().find(|r| r[1] == "wall 1" && r[2] == "Form and place the wall").unwrap();
    assert_eq!((wall[3].as_str(), wall[4].as_str()), ("320", "SF"));
    assert!(body(&rows).iter().all(|r| r[4] != "hr" && r[7].is_empty() && r[8].is_empty()));
    let under = head(&rows) + 46;
    assert_eq!(rows[under..under + 6].iter().map(|r| r[0].as_str()).collect::<Vec<_>>(), ["Total", "Includes", "Excludes", "Bid by", "Date", "Good until"]);
}

#[test]
fn a_ref_finds_its_line_after_another_is_added() {
    let mut job = sample::house_assembled();
    let was: Vec<String> = body(&request(&mut job, Some("3"), None)).iter().map(|r| r[0].clone()).collect();
    let on = was[0].split(' ').next().unwrap().to_string();
    job.add_line(&on, "Broom finish", "1", None, false).unwrap();
    job.set_division(&on, Some("Broom finish"), Division::Concrete).unwrap();
    job.derive();
    let now: Vec<String> = body(&request(&mut job, Some("3"), None)).iter().map(|r| r[0].clone()).collect();
    assert_eq!(now.len(), was.len() + 1);
    assert!(was.iter().all(|r| now.contains(r)));
}

#[test]
fn a_system_and_the_subcontract_lines_are_scopes_too() {
    let mut job = sample::house_assembled();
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
    let mut job = sample::house_assembled();
    let mut rows = request(&mut job, Some("4"), None);
    let at = head(&rows) + 1;
    rows[at][8] = "$2,000.00".into();
    let mut own = vec![String::new(); 12];
    own[2] = "Scaffold".into();
    own[8] = "300".into();
    rows.insert(at + 4, own);
    let said = bring(&mut job, &rows, "Ridge Masonry").unwrap().said.join("\n");
    assert!(said.contains("Scaffold") && said.contains("$300.00") && said.contains("not in his bid by the row"), "{said}");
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
        total: Some(Val::assumed(420.0, "$", "made up")),
        rows: vec![BidRow { on: "wall-0001".into(), line: "Forms".into(), quantity: Some(12.0), unit: "EA".into(), unit_price: Some(35.0), amount: Some(420.0), excluded: false }],
        own: vec![],
        unread: vec![],
        whole: false,
        includes: String::new(),
        excludes: String::new(),
        good_until: String::new(),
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
// sample's Division 4: four lines, $12,635.00.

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
    let mut job = sample::house_assembled();
    let before = file::save(&mut job);
    let (mut rows, at) = masonry(&mut job);
    for r in &mut rows[at..at + 4] {
        r[8] = "100".into();
    }
    let mut other = rows.clone();
    for r in &mut other[at..at + 4] {
        r[0] = r[0].replacen('-', "-9", 1);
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
    let mut job = sample::house_assembled();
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
    assert!(said.contains("not like for like") && said.contains("3 rows Not priced") && said.contains("$300.00 on 1 row of his own"), "{said}");
    let text = file::save(&mut job);
    assert_eq!(file::save(&mut file::load(&text).unwrap().0), text);
}

#[test]
fn a_bid_with_none_of_the_marks_saves_only_the_keys_it_had() {
    let mut job = sample::house_assembled();
    let (mut rows, at) = masonry(&mut job);
    for r in &mut rows[at..at + 4] {
        r[8] = "4000".into();
    }
    // 4 x 4,000 = 16,000, and 16,000 - 12,635 = 3,365.
    let path = bring(&mut job, &rows, "Ridge Masonry").unwrap().path;
    let text = serde_json::to_string(&kept(&mut job, &path)).unwrap();
    assert!(!text.contains("own") && !text.contains("excluded"), "{text}");
    let said = bids::listed(&mut job, None);
    assert!(said.contains("+$3,365.00; Submitted") && !said.contains("like for like"), "{said}");
}

#[test]
fn price_cells_read_as_subs_write_them() {
    let mut job = sample::house_assembled();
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
    for word in ["NIC", "n.i.c.", "Not included", "excluded", "By Others"] {
        let row = one(&mut job, word, "").unwrap();
        assert_eq!((row.amount, row.excluded), (None, true), "{word}");
    }
    for word in ["N/A", "na", "-", "$-", "$ -"] {
        let row = one(&mut job, word, word).unwrap();
        assert_eq!((row.amount, row.excluded), (None, false), "{word}");
    }
    assert!(one(&mut job, "NIC", "100").unwrap_err().contains("keep one"));
    assert!(one(&mut job, "incl.", "100").unwrap_err().contains("keep one"));
}

// Contract 440S1c (call 451): whole is decided at the reading, and nothing on his sheet goes unread in silence.

/// One Total of $12,000.00 on Division 4 ($12,635.00: $635.00 under), the sheet changed by `change`; the bid, and the list.
fn one_total(change: impl Fn(&mut Vec<Vec<String>>, usize)) -> (Bid, String) {
    let mut job = sample::house_assembled();
    let (mut rows, at) = masonry(&mut job);
    total(&mut rows, "12,000");
    change(&mut rows, at);
    let path = bring(&mut job, &rows, "Ridge Masonry").unwrap().path;
    (kept(&mut job, &path), bids::listed(&mut job, None))
}

#[test]
fn a_total_is_whole_only_when_the_reading_saw_every_row_untouched() {
    let (bid, said) = one_total(|_, _| ());
    assert!(bid.whole && bid.unread.is_empty() && said.contains("-$635.00; Submitted"), "{said}");
    // Row numbers down the left are no words of his.
    let (bid, said) = one_total(|rows, _| rows.iter_mut().enumerate().for_each(|(i, r)| r.insert(0, (i + 1).to_string())));
    assert!(bid.whole && said.contains("-$635.00; Submitted"), "{said}");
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
        assert!(!bid.whole && said.contains("not like for like") && said.contains("4 rows Not priced") && !said.contains("$635.00"), "{what}: {said}");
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
        for words in [&["Lump sum", "no lintels", "12,000"][..], &["Sales tax", "600"], &["Note: price excludes all caulking"], &["Alternate 1", "-250"]] {
            rows.push(words.iter().map(|w| w.to_string()).collect());
        }
    });
    assert!(!bid.whole);
    let ends = ["Ridge Masonry, 12 made-up Road", "no sealer", "two trips", "Cleaning by others", "Lump sum: no lintels", "Sales tax 600", "Note: price excludes all caulking", "Alternate 1 -250"];
    assert_eq!(bid.unread.len(), ends.len(), "{:?}", bid.unread);
    assert!(bid.unread.iter().zip(ends).all(|(u, e)| u.ends_with(e)), "{:?}", bid.unread);
    // Six named, two more.
    assert!(said.contains("8 things on his sheet not read: ") && said.contains("; and 2 more") && !said.contains("Alternate 1"), "{said}");
}

#[test]
fn a_total_of_nothing_alone_is_nothing_filled_in_and_a_whole_bid_saves_back() {
    let mut job = sample::house_assembled();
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
    assert!(text.contains("\"whole\": true") && bids::listed(&mut back, None).contains("-$635.00; Submitted"));
    // A line the job gains after the bid came in is not in his Total.
    let on = export::read_ref(&rows[at][0]).unwrap().0;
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
