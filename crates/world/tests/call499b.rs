//! Call 499 (contract 499B): a bid comes back, the sixth judgment's mends. The job and the sheets are the judge's
//! (`record/research/judgment-bid6-1226.md`), the figures worked by hand in `demos/bids.md`. Every name and price is made up.

use buildos_world::editing::{self as ed, Entered, Top};
use buildos_world::export::{self, Lens};
use buildos_world::value::Status;
use buildos_world::{bids, file, Bid, Class, Division, Job};

type Rows = Vec<Vec<String>>;

/// Two walls, 24 ft and 13 ft, 9 ft high: 216 SF and 117 SF. Division 9 is five lines, $1,234.46.
fn judges() -> Job {
    let how = Entered { status: Status::Assumed, source: "made-up" };
    let mut job = Job::new("Two made-up walls (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "Main", "0 ft", "9 ft", how).unwrap();
    let of = ed::wall_type(&mut job, "Six", "6 in", how).unwrap();
    let w1 = ed::walls(&mut job, &level, &of, &[[0.0, 0.0], [24.0, 0.0]], false, Top::Height("9 ft"), how).unwrap().remove(0);
    let w2 = ed::walls(&mut job, &level, &of, &[[0.0, 30.0], [13.0, 30.0]], false, Top::Height("9 ft"), how).unwrap().remove(0);
    for (w, line, quantity, class, price, rate) in [
        (&w1, "Gypsum board", "net_area", Class::Material, "$0.62/SF", None),
        (&w1, "Hang and tape", "net_area", Class::Labor, "$64/hr", Some("40 SF/hr")),
        (&w1, "Paint, two coats", "net_area", Class::Subcontract, "$1.15/SF", None),
        (&w2, "Gypsum board", "net_area", Class::Material, "$0.62/SF", None),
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

const REF: usize = 0;
const SCOPE: usize = 2;
const QUANTITY: usize = 3;
const UNIT: usize = 4;
const PRICE: usize = 7;
const AMOUNT: usize = 8;
const HONEST: [&str; 5] = ["0.70", "1.75", "1.20", "0.70", "33"];

fn request(job: &mut Job) -> (Rows, usize) {
    let rows = export::values(&export::lens_out_for(job, Lens::Subcontractor, Some("9"), None).unwrap());
    let at = rows.iter().position(|r| r.first().is_some_and(|c| c == "Ref")).unwrap() + 1;
    assert!(rows[at + 5].is_empty() && rows[at - 1][PRICE] == "Unit price" && rows[at - 1][AMOUNT] == "Amount");
    (rows, at)
}

/// The honest sheet: 151.20 + 378.00 + 259.20 + 81.90 + 462.00 = $1,332.30, $97.84 over; changed by `change`.
fn honest(change: impl Fn(&mut Rows, usize)) -> Said {
    sheet(|rows, at| {
        for (i, p) in HONEST.iter().enumerate() {
            rows[at + i][PRICE] = p.to_string();
        }
        change(rows, at);
    })
}

struct Said {
    /// The reply, or the refusal.
    reply: Result<String, String>,
    list: String,
    show: String,
    bid: Option<Bid>,
}

impl Said {
    fn all(&self) -> String {
        format!("{}\n{}\n{}", self.reply.clone().unwrap_or_else(|e| format!("REFUSED: {e}")), self.list, self.show)
    }
    fn taken(self) -> Said {
        assert!(self.reply.is_ok(), "{}", self.all());
        self
    }
    fn like(&self) -> bool {
        !self.list.contains("not like for like")
    }
    fn total(&self) -> Option<f64> {
        self.bid.as_ref().and_then(|b| b.total.as_ref()).and_then(|t| t.value)
    }
    /// What each of the reply, the list and the bid shown says.
    fn each(&self, want: &str) {
        for s in [self.reply.as_ref().unwrap(), &self.list, &self.show] {
            assert!(s.contains(want), "{want:?} is not in\n{s}\n----\n{}", self.all());
        }
    }
    fn none(&self, not: &str) {
        assert!(!self.all().contains(not), "{not:?} is in\n{}", self.all());
    }
}

fn sheet(change: impl Fn(&mut Rows, usize)) -> Said {
    let mut job = judges();
    let before = file::save(&mut job);
    let (mut rows, at) = request(&mut job);
    change(&mut rows, at);
    let numbers: Vec<usize> = (1..=rows.len()).collect();
    match bids::bring(&mut job, &rows, &numbers, &[], "Birch", "made up/back.csv") {
        Ok(b) => {
            // What is kept saves, loads and saves to the same bytes.
            let text = file::save(&mut job);
            assert_eq!(file::save(&mut file::load(&text).unwrap().0), text);
            let e = job.find(&b.path).unwrap();
            let bid = job.world.get::<Bid>(e).cloned();
            Said { reply: Ok(b.said.join("\n")), list: bids::listed(&mut job, None), show: bids::shown(&mut job, &b.path).join("\n"), bid }
        }
        Err(e) => {
            assert_eq!(file::save(&mut job), before);
            Said { reply: Err(e), list: String::new(), show: String::new(), bid: None }
        }
    }
}

fn own(words: &str, price: &str, amount: &str) -> Vec<String> {
    let mut r = vec![String::new(); 14];
    r[SCOPE] = words.into();
    r[PRICE] = price.into();
    r[AMOUNT] = amount.into();
    r
}

// ---- 1

#[test]
fn w_above_with_nothing_priced_above_it_is_not_priced() {
    // The first row: 1,332.30 - 151.20 = $1,181.10.
    let s = honest(|r, at| r[at][PRICE] = "w/ above".into()).taken();
    assert_eq!(s.total(), Some(1181.10));
    s.each("1 row Not priced");
    s.each("wall 1: Gypsum board: they wrote \"w/ above\": nothing priced above it");
    s.none("at no charge");
    s.none("in the row above");
    // Under a row left out, however it is left out: 1,332.30 - 259.20 - 81.90 = $991.20.
    for left in ["NIC", "", "TBD"] {
        let s = honest(|r, at| {
            r[at + 2][PRICE] = left.into();
            r[at + 3][PRICE] = "w/ above".into();
        })
        .taken();
        assert_eq!(s.total(), Some(991.20), "{left}");
        s.each("2 rows Not priced");
        s.each("wall 2: Gypsum board: they wrote \"w/ above\": nothing priced above it");
        s.none("at no charge");
    }
    // Alone, and on every row: no figure, and never $0.00.
    for n in [1, 5] {
        let s = sheet(|r, at| (0..n).for_each(|i| r[at + i][PRICE] = "w/ above".into())).taken();
        assert_eq!(s.total(), None, "{}", s.all());
        s.each("5 rows Not priced");
        s.none("their bid: $0.00");
        s.none("nothing is filled in");
    }
    // Under a priced row it is in that row, and so is one under it: 1,332.30 - 259.20 - 81.90.
    let s = honest(|r, at| {
        r[at + 2][PRICE] = "w/ above".into();
        r[at + 3][PRICE] = String::new();
        r[at + 3][AMOUNT] = "w/ above".into();
    })
    .taken();
    assert_eq!(s.total(), Some(991.20));
    s.each("2 rows at no charge");
    s.each("wall 1: Paint, two coats: they wrote \"w/ above\": in the row above");
    // "w/ hang" names the row it is in, above it or not.
    let s = honest(|r, at| r[at][PRICE] = "w/ hang".into()).taken();
    s.each("1 row at no charge");
    s.each("wall 1: Gypsum board: they wrote \"w/ hang\": in wall 1: Hang and tape");
}

// ---- 2

#[test]
fn a_sum_of_his_own_rows_is_not_a_row_of_his() {
    let plain = |s: Said, what: &str| {
        let s = s.taken();
        assert!(s.like() && s.total() == Some(1332.30) && s.list.contains("+$97.84; Submitted"), "{what}\n{}", s.all());
        assert!(s.bid.as_ref().unwrap().own.is_empty(), "{what}");
    };
    plain(honest(|r, at| r.insert(at + 5, own("", "Subtotal", "1332.30"))), "the word under Unit price");
    plain(honest(|r, at| r.insert(at + 5, own("", "", "1332.30"))), "a bare sum");
    for words in ["Subtotal", "SUBTOTAL:", "Sub-total", "Sub total", "Subtotal division 9"] {
        plain(honest(|r, at| r.insert(at + 5, own(words, "", "1,332.30"))), words);
    }
    plain(honest(|r, at| r.insert(at + 5, ["Subtotal", "1332.30"].map(String::from).to_vec())), "beside the word, as Total is laid out");
    // A sum after each wall, and one of the whole: 788.40, 543.90.
    plain(
        honest(|r, at| {
            r.insert(at + 5, own("Subtotal wall 2", "", "543.90"));
            r.insert(at + 3, own("Subtotal wall 1", "", "788.40"));
            r.insert(at + 7, own("", "", "1332.30"));
        }),
        "a sum a wall",
    );
    plain(
        honest(|r, at| {
            r.insert(at + 5, own("", "", "543.90"));
            r.insert(at + 3, own("", "", "788.40"));
        }),
        "a bare sum a wall",
    );
    // Not the sum: both figures, once in each place, and the bid stands.
    let s = honest(|r, at| r.insert(at + 5, own("Subtotal", "", "1,300"))).taken();
    let want = "Subtotal: their sheet says $1,300.00, and the rows above it come to $1,332.30";
    s.each(want);
    assert_eq!((s.list.matches("$1,300.00").count(), s.like(), s.total()), (1, true, Some(1332.30)), "{}", s.all());
    // A figure with no words that is no sum is still a row of his own.
    let s = honest(|r, at| r.insert(at + 5, own("", "", "300"))).taken();
    s.each("$300.00 on 1 row of their own: a row with no words");
    // What it leaves out is still his words.
    let s = honest(|r, at| r.insert(at + 5, own("Subtotal, paint excluded", "", "1332.30"))).taken();
    assert!(!s.like());
    s.each("Subtotal, paint excluded");
    // Only sums, and no row priced: never nothing.
    let s = sheet(|r, at| r.insert(at + 5, own("Subtotal", "", "1332.30"))).taken();
    s.each("Subtotal: their sheet says $1,332.30, and the rows above it come to $0.00");
}

// ---- 3 is on the sample house, whose south wall is on two floors (`crates/cli/tests/call499b.rs`).

// ---- 4

#[test]
fn nothing_is_filled_in_is_said_only_of_a_sheet_with_nothing_filled_in() {
    let refused = sheet(|_, _| ()).reply.unwrap_err();
    assert!(refused.contains("nothing is filled in"), "{refused}");
    // (a) one row, per another unit.
    for (unit, price, shown) in [("LS", "260", "$260.00"), ("RL", "120", "$120.00")] {
        let s = sheet(|r, at| {
            r[at + 2][UNIT] = unit.into();
            r[at + 2][PRICE] = price.into();
        })
        .taken();
        assert_eq!(s.total(), None);
        s.each(&format!("1 row priced per another unit: wall 1: Paint, two coats: their {shown} per {unit}, and the job has SF"));
        s.each("5 rows Not priced");
        s.none("nothing is filled in");
    }
}

#[test]
fn a_heading_he_renamed_is_read_where_it_stands_in_ours() {
    for name in ["Price", "Rate", "Unit cost", "UNIT COST ($)"] {
        let s = honest(|r, at| r[at - 1][PRICE] = name.into()).taken();
        assert!(s.like() && s.total() == Some(1332.30), "{name}\n{}", s.all());
        assert!(s.reply.as_ref().unwrap().contains(&format!("their heading \"{name}\" read as Unit price")), "{}", s.all());
    }
    for name in ["Total", "Extended", "Price"] {
        let amounts = ["151.20", "378.00", "259.20", "81.90", "462.00"];
        let s = sheet(|r, at| {
            r[at - 1][AMOUNT] = name.into();
            (0..5).for_each(|i| r[at + i][AMOUNT] = amounts[i].into());
        })
        .taken();
        assert!(s.like() && s.total() == Some(1332.30), "{name}\n{}", s.all());
    }
    // Two that are his, each in its place.
    let s = honest(|r, at| {
        r[at - 1][PRICE] = "Price".into();
        r[at - 1][AMOUNT] = "Total".into();
        r[at][AMOUNT] = "151.20".into();
    })
    .taken();
    assert!(s.like() && s.total() == Some(1332.30), "{}", s.all());
    // One the program does not know, and one that could be either: the heading is the trouble, and is named.
    let why = honest(|r, at| r[at - 1][PRICE] = "Birch".into()).reply.unwrap_err();
    assert!(why.contains("their figures stand under \"Birch\"") && !why.contains("nothing is filled in"), "{why}");
    let why = honest(|r, at| {
        r[at - 1][PRICE] = "Price".into();
        r.iter_mut().skip(at - 1).take(6).for_each(|r| drop(r.remove(AMOUNT)));
    })
    .reply
    .unwrap_err();
    assert!(why.contains("their figures stand under \"Price\"") && !why.contains("nothing is filled in"), "{why}");
}

#[test]
fn his_bid_is_never_a_figure_he_did_not_write() {
    // 200 typed on row 1 for 151.20: his column adds to 200 + 378 + 259.20 + 81.90 + 462 = $1,381.10.
    for name in ["Total", "Extended", "Price"] {
        let s = honest(|r, at| {
            r[at - 1][AMOUNT] = name.into();
            for (i, a) in ["200", "378", "259.20", "81.90", "462"].iter().enumerate() {
                r[at + i][AMOUNT] = a.to_string();
            }
        })
        .taken();
        assert!(!s.like() && s.total() == Some(1381.10), "{name}\n{}", s.all());
        s.each("wall 1: Gypsum board: 216 SF at $0.70 is $151.20, and they wrote $200.00");
        s.none("$1,332.30");
    }
}

// ---- 5

#[test]
fn money_prints_as_money() {
    let s = honest(|r, at| {
        r[at + 2][UNIT] = "SY".into();
        r[at + 2][PRICE] = "10.80".into();
    })
    .taken();
    s.each("their $10.80 per SY is $1.20 per SF");
    s.none("1.2000000");
    let s = honest(|r, at| {
        r[at + 2][UNIT] = "SQ".into();
        r[at + 2][PRICE] = "1337.77".into();
    })
    .taken();
    s.each("their $1,337.77 per SQ is $13.3777 per SF");
    // 100 / 9 = 11.1111 a SF.
    let s = honest(|r, at| {
        r[at + 2][UNIT] = "SY".into();
        r[at + 2][PRICE] = "100".into();
    })
    .taken();
    s.each("their $100.00 per SY is $11.1111 per SF");
}

// ---- 6

#[test]
fn one_price_per_unit_is_taken_one_way() {
    // By the Unit column changed, and in the price's own cell: the same bid, said the same way.
    let by_column = |unit: &str, price: &str| {
        honest(|r, at| {
            r[at + 2][UNIT] = unit.into();
            r[at + 2][PRICE] = price.into();
        })
        .taken()
    };
    let in_cell = |price: &str| honest(|r, at| r[at + 2][PRICE] = price.into()).taken();
    let square = by_column("SQ", "1200");
    square.each("their $1,200.00 per SQ is $12.00 per SF");
    for cell in ["1200/SQ", "$1,200/sq", "1200 per square", "1200 a square", "1200 SQ", "US$1,200/SQ"] {
        let s = in_cell(cell);
        assert_eq!((&s.list, &s.show), (&square.list, &square.show), "{cell}");
    }
    let yard = by_column("SY", "10.80");
    assert_eq!(yard.total(), Some(1332.30));
    for cell in ["10.80/SY", "10.80 SY", "$10.80 per sq yd", "10.80 a square yard"] {
        let s = in_cell(cell);
        assert_eq!((&s.list, &s.show), (&yard.list, &yard.show), "{cell}");
    }
    let roll = by_column("roll", "120");
    assert_eq!(in_cell("120/roll").list, roll.list);
    // A price per square on a quantity he changed: 100 SF at $12.00 is $1,200.00, never 100 x 1,200.
    let s = honest(|r, at| {
        r[at + 2][QUANTITY] = "100".into();
        r[at + 2][PRICE] = "1200/SQ".into();
    })
    .taken();
    assert_eq!(s.bid.as_ref().unwrap().rows[2].amount, Some(1200.0));
}

#[test]
fn dollars_said_in_words_a_deduction_and_the_words_of_a_row_left_open() {
    for cell in ["1.20 USD", "US$1.20", "USD 1.20", "1.20 USD/SF"] {
        let s = honest(|r, at| r[at + 2][PRICE] = cell.into()).taken();
        assert!(s.like() && s.total() == Some(1332.30), "{cell}\n{}", s.all());
    }
    // (1.20) on 216 SF is $259.20 off: 1,332.30 - 259.20 - 259.20 = $813.90, and the row has no price.
    for (price, amount) in [("(1.20)", ""), ("", "(259.20)"), ("(1.20)", "(259.20)")] {
        let s = honest(|r, at| {
            r[at + 2][PRICE] = price.into();
            r[at + 2][AMOUNT] = amount.into();
        })
        .taken();
        assert_eq!(s.total(), Some(813.90), "{price} {amount}\n{}", s.all());
        s.each("deduct of $259.20 on 1 row of their own: wall 1: Paint, two coats");
        s.each("1 row Not priced");
    }
    // 1,332.30 - 259.20 = $1,073.10.
    for (words, left) in [("see note", false), ("TBD", false), ("T.B.D.", false), ("furnished by owner", true), ("OFCI", true), ("by others", true), ("excl", true), ("Excl.", true), ("excluded", true)] {
        let s = honest(|r, at| r[at + 2][PRICE] = words.into()).taken();
        assert_eq!(s.total(), Some(1073.10), "{words}");
        s.each("1 row Not priced");
        s.each(&format!("wall 1: Paint, two coats: they wrote \"{words}\": {}", if left { "left out" } else { "Not priced" }));
        assert_eq!(s.bid.as_ref().unwrap().rows[2].excluded, left, "{words}");
        // The only thing on the sheet: taken, with no figure.
        let s = sheet(|r, at| r[at + 2][PRICE] = words.into()).taken();
        assert_eq!(s.total(), None);
        s.each(words);
    }
    // Words that say none of these still stop, with what to write.
    let why = honest(|r, at| r[at + 2][PRICE] = "by hand".into()).reply.unwrap_err();
    assert!(why.contains("write the number alone"), "{why}");
}

// ---- 7

#[test]
fn beside_the_name_anything_but_a_companys_ending_marks_the_bid() {
    let by = |words: &str| {
        sheet(|r, _| {
            let mut at = |what: &str, to: &str| r.iter_mut().find(|r| r.first().is_some_and(|c| c == what)).unwrap()[1] = to.into();
            at("Total", "890");
            at("Bid by", words);
        })
        .taken()
    };
    for words in ["Lee Dogwood, paint omitted", "Lee Dogwood, we skip paint", "we skip paint", "paint by painter", "Lee Dogwood, paint by painter", "walls but never ceilings", "Lee Dogwood, walls but never ceilings", "Lee Dogwood, estimator", "Lee Dogwood, Dogwood Interiors", "Lee Dogwood paint omitted"] {
        let s = by(words);
        assert!(!s.like(), "{words}\n{}", s.all());
        s.each(&format!("Bid by holds more than a name: {words}"));
    }
    for words in ["Dana Birch", "Dana Birch, Inc.", "Dana Birch LLC", "Birch Drywall Co, Inc", "Birch & Sons", "Birch and Sons, Ltd.", "Birch Finishes Corp.", "R. Oak", "dana birch"] {
        let s = by(words);
        assert!(s.like() && s.list.contains("-$344.46; Submitted"), "{words}\n{}", s.all());
    }
}

// ---- 8

#[test]
fn a_lump_under_the_names_subs_give_it() {
    for name in ["Total Bid Price", "Total (materials and labor)", "Total (labor and materials)", "Quote", "Our bid", "Contract price"] {
        let s = sheet(|r, _| r.push([name, "1100"].map(String::from).to_vec())).taken();
        assert!(s.like() && s.total() == Some(1100.0), "{name}\n{}", s.all());
        // 1,234.46 - 1,100 = $134.46.
        assert!(s.list.contains("-$134.46; Submitted"), "{}", s.all());
    }
    // The word with no figure beside it is his words.
    let s = honest(|r, _| r.push(["Quote", "good for the season"].map(String::from).to_vec())).taken();
    s.each("Quote good for the season");
    assert_eq!(s.total(), Some(1332.30));
}

#[test]
fn a_unit_emptied_a_total_to_the_dollar_and_a_quantity_with_its_unit() {
    let s = honest(|r, at| r[at + 2][UNIT] = String::new()).taken();
    s.each("1 row not in the job's unit: wall 1: Paint, two coats: the job has SF; their sheet has none");
    s.none("not at the job's quantity");
    assert_eq!(s.total(), Some(1332.30));
    let s = honest(|r, at| {
        r[at + 2][UNIT] = "LS".into();
        r[at + 2][PRICE] = String::new();
        r[at + 2][AMOUNT] = "250".into();
    })
    .taken();
    s.each("1 row not in the job's unit: wall 1: Paint, two coats: the job has SF; their sheet says LS");
    s.none("not at the job's quantity");
    // 1332 on 1,332.30 is said once.
    let s = honest(|r, _| r.iter_mut().find(|r| r.first().is_some_and(|c| c == "Total")).unwrap()[1] = "1332".into()).taken();
    let reply = s.reply.as_ref().unwrap();
    assert_eq!(reply.matches("their rows come to").count(), 1, "{reply}");
    s.each("their Total is $1,332.00; their rows come to $1,332.30");
    // The quantity with the row's own unit.
    for typed in ["216 SF", "216 sq ft", "216SF"] {
        let s = honest(|r, at| r[at + 2][QUANTITY] = typed.into()).taken();
        assert!(s.like() && s.total() == Some(1332.30), "{typed}\n{}", s.all());
    }
    let why = honest(|r, at| r[at + 2][QUANTITY] = "some".into()).reply.unwrap_err();
    assert!(why.contains("its Quantity, \"some\" is not a figure: write the number alone"), "{why}");
}

#[test]
fn next_to_nothing_is_a_row_a_line() {
    let s = honest(|r, at| (0..5).for_each(|i| r[at + i][PRICE] = "0.01".into())).taken();
    let lines: Vec<&str> = s.list.lines().filter(|l| l.contains("next to nothing")).collect();
    // A cent on 0.62, 1.60, 1.15, 0.62 a SF and $31.00 each: every one is under a twentieth of ours.
    assert_eq!(lines.len(), 5, "{}", s.list);
    assert_eq!(lines[4].trim(), "next to nothing: wall 2: Tile border, $0.14 against ~$434.00");
}

#[test]
fn a_ref_whose_quotes_his_spreadsheet_curled_is_the_same_ref() {
    let s = honest(|r, at| (0..5).for_each(|i| r[at + i][REF] = r[at + i][REF].replacen('"', "\u{201c}", 1).replace('"', "\u{201d}"))).taken();
    assert!(s.like() && s.total() == Some(1332.30), "{}", s.all());
}

#[test]
fn a_priced_sheet_whose_title_rows_are_gone_is_brought_in_by_its_rows() {
    let s = honest(|r, at| drop(r.drain(..at - 1))).taken();
    assert_eq!(s.total(), Some(1332.30));
    assert_eq!(s.bid.as_ref().unwrap().scope.said(), "Division 9, Finishes");
    assert!(s.reply.as_ref().unwrap().contains("the sheet does not say its scope: taken as Division 9, Finishes, by its rows"), "{}", s.all());
    // Nothing on it can be read as ours: what to do is still said.
    let why = honest(|r, at| {
        r.drain(..at - 1);
        (1..6).for_each(|i| r[i][REF] = format!("9{}", r[i][REF]));
    })
    .reply
    .unwrap_err();
    assert!(why.contains("does not say what the request was cut to"), "{why}");
}
