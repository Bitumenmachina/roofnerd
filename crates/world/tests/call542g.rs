//! Call 542 (contract 542G): a bid is what the bidder asked. The job is two made-up walls, Division 9 of five lines, $1,234.46
//! of ours; the honest sheet is 151.20 + 378.00 + 259.20 + 81.90 + 462.00 = $1,332.30, $97.84 over. Every price is made up.

use buildos_world::editing::{self as ed, Entered, Top};
use buildos_world::export::{self, Lens};
use buildos_world::value::Status;
use buildos_world::{bids, file, view, Bid, BidStatus, Class, Division, Job};

type Rows = Vec<Vec<String>>;

fn walls() -> Job {
    let how = Entered { status: Status::Assumed, source: "made-up" };
    let mut job = Job::new("Two made-up walls (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "Main", "0 ft", "9 ft", how).unwrap();
    let of = ed::wall_type(&mut job, "Six", "6 in", how).unwrap();
    let w1 = ed::walls(&mut job, &level, &of, &[[0.0, 0.0], [24.0, 0.0]], false, Top::Height("9 ft"), how).unwrap().remove(0);
    let w2 = ed::walls(&mut job, &level, &of, &[[0.0, 30.0], [13.0, 30.0]], false, Top::Height("9 ft"), how).unwrap().remove(0);
    for (w, line, quantity, class, price, rate) in [
        (&w1, "Drywall", "net_area", Class::Material, "$0.62/SF", None),
        (&w1, "Hang and tape", "net_area", Class::Labor, "$64/hr", Some("40 SF/hr")),
        (&w1, "Paint, two coats", "net_area", Class::Subcontract, "$1.15/SF", None),
        (&w2, "Drywall", "net_area", Class::Material, "$0.62/SF", None),
        (&w2, "Tile border", "14", Class::Subcontract, "$31/EA", None),
    ] {
        job.add_line(w, line, quantity, None, false).unwrap();
        job.set_division(w, Some(line), Division::Finishes).unwrap();
        if let Some(rate) = rate {
            job.set_on_line(w, "order", Some(line), Some(rate), Status::Assumed, "made-up").unwrap();
        }
        job.set_on_line(w, "unit_cost", Some(line), Some(price), Status::Assumed, "made-up").unwrap();
        job.set_class(w, Some(line), class).unwrap();
    }
    job.derive();
    job
}

const WHERE: usize = 1;
const SCOPE: usize = 2;
const PRICE: usize = 7;
const AMOUNT: usize = 8;

/// The honest sheet, and the place of its first row.
fn sheet(job: &mut Job) -> (Rows, usize) {
    let mut rows = export::values(&export::lens_out_for(job, Lens::Subcontractor, Some("9"), None).unwrap());
    let at = rows.iter().position(|r| r.first().is_some_and(|c| c == "Ref")).unwrap() + 1;
    for (i, p) in ["0.70", "1.75", "1.20", "0.70", "33"].iter().enumerate() {
        rows[at + i][PRICE] = p.to_string();
    }
    (rows, at)
}

/// A row of the bidder's own, with no Ref.
fn own(place: &str, scope: &str, amount: &str) -> Vec<String> {
    let mut r = vec![String::new(); 14];
    (r[WHERE], r[SCOPE], r[AMOUNT]) = (place.into(), scope.into(), amount.into());
    r
}

/// The words beside a word of the foot; a new row under the foot where it has none empty.
fn foot(rows: &mut Rows, word: &str, beside: &[&str]) {
    let row: Vec<String> = std::iter::once(&word).chain(beside).map(|c| c.to_string()).collect();
    match rows.iter().position(|r| r.first().is_some_and(|c| c == word) && r[1..].iter().all(String::is_empty)) {
        Some(i) => rows[i] = row,
        None => {
            let at = rows.iter().rposition(|r| r.first().is_some_and(|c| c == "Good until")).unwrap();
            rows.insert(at + 1, row);
        }
    }
}

struct Said {
    job: Job,
    path: String,
    reply: String,
    list: String,
    show: String,
}

impl Said {
    fn bid(&mut self) -> Bid {
        let e = self.job.find(&self.path).unwrap();
        self.job.world.get::<Bid>(e).cloned().unwrap()
    }
    fn total(&mut self) -> Option<f64> {
        self.bid().total.and_then(|t| t.value)
    }
    fn all(&self) -> String {
        format!("{}\n----\n{}\n----\n{}", self.reply, self.list, self.show)
    }
    fn each(&self, want: &str) {
        for s in [&self.reply, &self.list, &self.show] {
            assert!(s.contains(want), "{want:?} is not in\n{s}\n====\n{}", self.all());
        }
    }
    fn none(&self, not: &str) {
        assert!(!self.all().contains(not), "{not:?} is in\n{}", self.all());
    }
    fn like(&self) -> bool {
        !self.list.contains("not like for like")
    }
}

fn brought(change: impl Fn(&mut Rows, usize)) -> Said {
    let mut job = walls();
    let (mut rows, at) = sheet(&mut job);
    change(&mut rows, at);
    let numbers: Vec<usize> = (1..=rows.len()).collect();
    let b = bids::bring(&mut job, &rows, &numbers, &[], "Birch", "made up/back.csv").unwrap();
    let text = file::save(&mut job);
    assert_eq!(file::save(&mut file::load(&text).unwrap().0), text);
    let (list, show) = (bids::listed(&mut job, None), bids::shown(&mut job, &b.path).join("\n"));
    Said { job, path: b.path, reply: b.said.join("\n"), list, show }
}

fn decide(s: &mut Said, what: BidStatus) -> String {
    let path = s.path.clone();
    bids::decide(&mut s.job, &path, what, Status::Known, "signed").unwrap().join("\n")
}

#[test]
fn rows_of_their_own_are_in_what_they_asked_and_in_the_award() {
    let mut s = brought(|r, at| {
        r.insert(at + 5, own("", "Corner bead", "150"));
        r.insert(at + 6, own("", "Dumpster", "60"));
    });
    // 1,332.30 + 210.00.
    assert_eq!(s.total(), Some(1542.30), "{}", s.all());
    assert!(s.reply.contains("their bid: $1,542.30: $1,332.30 on 5 rows of ours and $210.00 on 2 rows of their own; Assumed"), "{}", s.reply);
    s.each("$210.00 on 2 rows of their own: Corner bead; Dumpster");
    s.each("their 5 priced rows come to $1,332.30, the Estimate for those same rows ~$1,234.46: $97.84 over");
    s.each("not like for like");
    s.none("not in their bid");
    let was = view::estimate(&mut s.job);
    let said = decide(&mut s, BidStatus::Awarded);
    assert!(said.contains("in the price: $1,542.30 in place of our ~$1,234.46, 5 lines"), "{said}");
    assert!(said.contains("$210.00 of it is on 2 rows of their own, on no line of ours"), "{said}");
    let is = view::estimate(&mut s.job);
    // 1,542.30 - 1,234.46 = $307.84.
    assert!((is.job_cost.value.unwrap() - was.job_cost.value.unwrap() - 307.84).abs() < 0.001);
    let said = decide(&mut s, BidStatus::Declined);
    assert!(!said.contains("of it is on"), "{said}");
    let back = view::estimate(&mut s.job);
    assert_eq!((back.job_cost.value, back.price.value), (was.job_cost.value, was.price.value));
}

#[test]
fn a_sheet_that_prices_only_a_row_of_their_own_asks_that() {
    let mut s = brought(|r, at| {
        (0..5).for_each(|i| r[at + i][PRICE] = String::new());
        r.insert(at + 5, own("", "Corner bead", "150"));
    });
    assert_eq!(s.total(), Some(150.0));
    assert!(s.reply.contains("their bid: $150.00: $150.00 on 1 row of their own; Assumed"), "{}", s.reply);
    s.each("5 rows Not priced");
}

#[test]
fn a_deduct_is_off_what_they_asked_and_is_said() {
    let mut s = brought(|r, at| r.insert(at + 5, own("", "Discount", "-50")));
    assert_eq!(s.total(), Some(1282.30));
    assert!(s.reply.contains("their bid: $1,282.30: $1,332.30 on 5 rows of ours, less $50.00 on 1 row of their own; Assumed"), "{}", s.reply);
    let mut s = brought(|r, at| {
        r.insert(at + 5, own("", "Discount", "-50"));
        r.insert(at + 6, own("", "Corner bead", "150"));
    });
    assert_eq!(s.total(), Some(1432.30));
    assert!(s.reply.contains("their bid: $1,432.30: $1,332.30 on 5 rows of ours and $150.00 on 1 row of their own, less $50.00 on 1 row of their own; Assumed"), "{}", s.reply);
}

#[test]
fn a_total_is_set_against_every_row_they_priced() {
    let with = |total: &'static str| {
        move |r: &mut Rows, at: usize| {
            r.insert(at + 5, own("Corner bead", "", "250"));
            foot(r, "Total", &[total]);
        }
    };
    // 2,000.00 - (1,332.30 + 250.00) = $417.70.
    let mut s = brought(with("2000"));
    assert_eq!(s.total(), Some(2000.0));
    assert!(s.reply.contains("their bid: $2,000.00, their Total; Assumed") && s.reply.contains("$417.70 of their Total is on no row"), "{}", s.reply);
    s.each("their Total is $2,000.00; their rows come to $1,582.30");
    let said = decide(&mut s, BidStatus::Awarded);
    assert!(said.contains("in the price: $2,000.00 in place of") && said.contains("$250.00 of it is on 1 row of their own, on no line of ours"), "{said}");
    // The Total that is all of their rows leaves nothing over.
    let s = brought(with("1582.30"));
    s.none("on no row");
    s.none("their rows come to");
}

#[test]
fn an_alternate_is_read_where_it_is_written_and_is_not_in_their_bid() {
    for (word, beside, want) in [
        ("Alternate", vec!["level 5 finish, add 1200"], "Alternate: level 5 finish, add 1200, $1,200.00"),
        ("Alternate", vec!["level 5 finish", "1,200"], "Alternate: level 5 finish, $1,200.00"),
        ("Alternate:", vec!["level 5 finish, deduct $400"], "Alternate: level 5 finish, deduct $400, -$400.00"),
        ("Alt", vec!["$850 for level 5 finish"], "Alt: $850 for level 5 finish, $850.00"),
        ("Alt. 2", vec!["level 5 finish", "", "850"], "Alt. 2: level 5 finish, $850.00"),
        ("Add alternate", vec!["level 5 finish", "850"], "Add alternate: level 5 finish, $850.00"),
        ("Deduct alternate", vec!["one coat of paint", "400"], "Deduct alternate: one coat of paint, -$400.00"),
        ("Deduct alternate", vec!["one coat of paint", "-400"], "Deduct alternate: one coat of paint, -$400.00"),
        ("Alternate 1: level 5 finish", vec!["1200"], "Alternate 1: level 5 finish, $1,200.00"),
    ] {
        let mut s = brought(|r, _| foot(r, word, &beside));
        s.each(&format!("alternate, not in their bid: {want}"));
        s.none("not read");
        assert!(s.like() && s.total() == Some(1332.30), "{word}\n{}", s.all());
        assert!(s.reply.contains("$1,332.30, the sum of 5 rows"), "{}", s.reply);
    }
    // Two of them, each on its row.
    let s = brought(|r, _| {
        foot(r, "Alternate", &["level 5 finish", "1200"]);
        foot(r, "Alternate", &["one coat of paint, deduct 400"]);
    });
    s.each("Alternate: level 5 finish, $1,200.00");
    s.each("Alternate: one coat of paint, deduct 400, -$400.00");
    // In the Where column, with the Scope empty.
    let mut s = brought(|r, at| r.insert(at + 5, own("Alternate: level 5 finish, add", "", "1200")));
    s.each("alternate, not in their bid: Alternate: level 5 finish, add, $1,200.00");
    s.none(": ,");
    assert!(s.like() && s.total() == Some(1332.30));
}

#[test]
fn an_alternates_figure_is_never_guessed() {
    for words in ["level 5 finish, add 1200 or 1400", "level 5 finish, add 2", "level 5 finish", "deduct 2 coats"] {
        let mut s = brought(|r, _| foot(r, "Alternate", &[words]));
        s.each(&format!("1 thing on their sheet not read: Alternate {words}"));
        s.none("alternate, not in their bid");
        assert!(!s.like() && s.total() == Some(1332.30) && s.bid().own.is_empty(), "{}", s.all());
    }
}

#[test]
fn the_request_has_one_row_for_an_alternate_and_one_sent_before_reads_the_same() {
    let mut job = walls();
    let (rows, at) = sheet(&mut job);
    let words: Vec<&str> = rows[at + 6..].iter().take(7).map(|r| r[0].as_str()).collect();
    assert_eq!(words, ["Total", "Includes", "Excludes", "Bid by", "Date", "Good until", "Alternate"]);
    assert_eq!(rows.iter().flatten().filter(|c| c.contains("lternate")).count(), 1);
    assert!(rows[at + 12][1..].iter().all(String::is_empty) && rows[at + 13..].first().is_none_or(Vec::is_empty));
    let now = brought(|_, _| {});
    let before = brought(|r, _| r.retain(|r| r.first().is_none_or(|c| c != "Alternate")));
    assert!(now.like() && before.like());
    assert_eq!(now.all(), before.all());
    assert!(now.reply.contains("their bid: $1,332.30, the sum of 5 rows; Assumed"), "{}", now.reply);
    // "None" beside it is none.
    let none = brought(|r, _| foot(r, "Alternate", &["None"]));
    assert_eq!(none.all(), now.all());
}

#[test]
fn a_bid_kept_before_with_rows_of_their_own_says_its_figure_is_without_them() {
    let mut s = brought(|r, at| r.insert(at + 5, own("", "Corner bead", "150")));
    let text = file::save(&mut s.job);
    // As the program kept it until now: the sum of the five rows of ours.
    let was = text.replace("1482.3", "1332.3").replace("$1,332.30 on 5 rows of ours and $150.00 on 1 row of their own", "the sum of 5 rows");
    assert_ne!(was, text);
    let mut job = file::load(&was).unwrap().0;
    let list = bids::listed(&mut job, None);
    assert!(list.contains("read before rows of their own were in a bid's figure: bring their sheet in again"), "{list}");
    s.none("read before");
}

/// Call 570: the award's own line on the estimate, on every view that prints it, says what is on rows of their own.
#[test]
fn the_awards_line_on_the_estimate_says_what_is_on_rows_of_their_own() {
    let mut s = brought(|r, at| {
        r.insert(at + 5, own("", "Corner bead", "150"));
        r.insert(at + 6, own("", "Dumpster", "60"));
    });
    decide(&mut s, BidStatus::Awarded);
    let est = view::estimate(&mut s.job);
    let line = est.awards[0].said();
    assert!(line.contains("awarded, in the price: $1,542.30; our estimate ~$1,234.46; $210.00 of it is on 2 rows of their own, on no line of ours"), "{line}");
    // A bid on our rows alone says nothing of it.
    let mut plain = brought(|_, _| {});
    decide(&mut plain, BidStatus::Awarded);
    let line = view::estimate(&mut plain.job).awards[0].said();
    assert!(!line.contains("of their own"), "{line}");
}

