//! Contract 543Q (call 543 point 9): a prior estimate as an estimator keeps it. The sheets and their figures are worked by hand in
//! `demos/priorkept.md` and beside each check here. Made-up jobs; every name, price and figure is invented.

use buildos_world::editing::Entered;
use buildos_world::file::{load, save};
use buildos_world::tables::{self, Brought, Compared};
use buildos_world::value::Status;
use buildos_world::*;

const OLD: Entered = Entered { status: Status::Assumed, source: "a made-up old sheet" };

fn cells(rows: &[&[&str]]) -> Vec<Vec<String>> {
    rows.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect()
}

fn brought(rows: &[&[&str]]) -> (Job, Brought, Compared) {
    let mut job = Job::new("A prior estimate (not a real job)", "test", "test");
    let (_, b) = tables::prior_in(&mut job, "before", &cells(rows), None, OLD).unwrap();
    let c = tables::compare(&mut job).remove(0);
    (job, b, c)
}

/// The lines kept: each one's name, quantity, unit, what it comes to and division.
fn kept(c: &Compared) -> Vec<(&str, Option<f64>, &str, Option<f64>, &str)> {
    c.lines.iter().map(|l| (l.prior.description.as_str(), l.prior.quantity, l.prior.unit.as_str(), l.prior_amount, l.prior.division.as_str())).collect()
}

fn says(b: &Brought, row: usize, words: &str) {
    assert!(b.not_used.iter().any(|(n, why)| *n == row && why.contains(words)), "row {row}: {words}: {:?}", b.not_used);
}

fn notes(b: &Brought, words: &str) {
    assert!(b.notes.iter().any(|n| n.contains(words)), "{words}: {:?}", b.notes);
}

#[test]
fn a_quantity_with_its_unit_in_the_cell_is_read() {
    let (_, b, c) = brought(&[
        &["Description", "Qty", "Unit", "Unit Cost", "Total"],
        &["Footing", "12 CY", "", "$185.00", "$2,220.00"],
        &["Slab", "1,450 SF", "sq ft", "$6.25", "$9,062.50"],
        &["Framing", "320 LF", "SF", "$28.50", "$9,120.00"],
        &["Shingles", "28 SQ", "", "325", ""],
        &["Dumpster", "1 LS", "", "", "$450.00"],
        &["Door", "1 EA", "each", "$1,240.00", "$1,240.00"],
        &["Carpet", "40 SY", "", "30", "1,200"],
        &["Hauling", "12k", "", "", "$80.00"],
    ]);
    assert_eq!(
        kept(&c),
        [
            ("Footing", Some(12.0), "CY", Some(2220.0), ""),
            // Its own column says the same unit, and stands as it was written.
            ("Slab", Some(1450.0), "sq ft", Some(9062.5), ""),
            ("Framing", Some(320.0), "LF", Some(9120.0), ""),
            // No amount: 28 x 325.
            ("Shingles", Some(28.0), "SQ", Some(9100.0), ""),
            ("Dumpster", Some(1.0), "LS", Some(450.0), ""),
            ("Door", Some(1.0), "each", Some(1240.0), ""),
            // A unit no line is typed in, kept as it was written.
            ("Carpet", Some(40.0), "SY", Some(1200.0), ""),
            // No quantity can be read, and its money is not lost with it.
            ("Hauling", None, "", Some(80.0), ""),
        ]
    );
    assert!(b.not_used.is_empty(), "{:?}", b.not_used);
    notes(&b, "row 4: Framing: its quantity is \"320 LF\" and its unit column says SF; LF was kept");
    notes(&b, "row 9: Hauling: its quantity, \"12k\", was not read; kept at its amount");
    assert_eq!(b.notes.len(), 2, "{:?}", b.notes);
}

#[test]
fn markups_are_kept_apart_and_are_no_lines() {
    let (mut job, b, c) = brought(&[&["Description", "Total"], &["Framing", "1000"], &["Subtotal", "1000"], &["Overhead", "100"], &["Profit", "80"], &["Grand Total", "1180"]]);
    assert_eq!(kept(&c), [("Framing", None, "", Some(1000.0), "")]);
    assert_eq!(c.prior_total, 1000.0);
    assert_eq!(c.markups.iter().map(|m| (m.description.as_str(), m.amount)).collect::<Vec<_>>(), [("Overhead", Some(100.0)), ("Profit", Some(80.0))]);
    says(&b, 4, "a markup of $100.00");
    assert_eq!(b.count_said().unwrap(), "5 lines read, 1 kept to compare: 4 not used");
    // Saved, opened and saved again: the markups with it, byte for byte.
    let text = save(&mut job);
    let (mut back, _) = load(&text).unwrap();
    assert_eq!(save(&mut back), text);
    assert_eq!(tables::compare(&mut back)[0].markups.len(), 2);

    // Each of these is a markup on the job: and its percentage is said with it, wherever it is written.
    for name in ["O&P", "Overhead & Profit", "Contractor's fee", "General contractor fee 5%", "Margin", "Markup", "Mark-up", "Contingency (5%)", "Design contingency", "Sales tax", "State and local sales tax", "Performance bond", "Bond", "General liability insurance", "Builder's risk insurance", "Insurance on the job", "Commission", "Total overhead and profit"] {
        let (_, _, c) = brought(&[&["Description", "Total"], &["Framing", "1000"], &["Roofing", "500"], &[name, "77"]]);
        assert_eq!((c.lines.len(), c.markups.len()), (2, 1), "{name}");
    }
    // And these are work, or a cost of the job.
    for name in ["Overhead garage door", "Overhead door", "Permit fee", "Bond beam", "Bonding plaster", "Property tax search", "Insurance inspection", "Profile trim", "Architect's fee", "General conditions", "Tax parcel survey"] {
        let (_, _, c) = brought(&[&["Description", "Total"], &["Framing", "1000"], &["Roofing", "500"], &[name, "77"]]);
        assert_eq!((c.lines.len(), c.markups.len()), (3, 0), "{name}");
    }
    let (_, b, c) = brought(&[&["Description", "Qty", "Unit Cost", "Total"], &["Framing", "", "", "1000"], &["Overhead", "10%", "", "100"], &["Profit", "8%", "", ""]]);
    assert_eq!(c.markups.iter().map(|m| (m.description.as_str(), m.amount)).collect::<Vec<_>>(), [("Overhead 10%", Some(100.0)), ("Profit 8%", None)]);
    says(&b, 4, "Profit 8%: a markup with no amount");
}

#[test]
fn a_total_is_told_by_its_sum() {
    let (_, b, c) = brought(&[&["Description", "Total"], &["Demolition by hand", "1200"], &["Total demolition", "5000"], &["Total station rental", "300"], &["Concrete"], &["Footings", "2000"], &["Slab", "3000"], &["Concrete Total", "5000"]]);
    assert_eq!((c.lines.len(), c.prior_total), (5, 11_500.0));
    notes(&b, "row 3: Total demolition: named like a total, kept as a line");
    notes(&b, "row 4: Total station rental: named like a total, kept as a line");
    says(&b, 8, "a total of rows above it");

    // Worded as a line, and the sum of two rows: not counted twice. Of one row, it is a line.
    let (_, b, c) = brought(&[&["Description", "Total"], &["Footings", "2000"], &["Slab", "3000"], &["Concrete", "5000"], &["Dumpster", "450"], &["Toilet", "450"]]);
    assert_eq!(c.prior_total, 5900.0);
    says(&b, 4, "is the sum of the 2 rows above it");
    // The price to the owner, under any name, is not a line either: 5,000 + 500.
    let (_, _, c) = brought(&[&["Description", "Total"], &["Footings", "2000"], &["Slab", "3000"], &["Subtotal", "5000"], &["Overhead", "500"], &["Contract price", "5500"]]);
    assert_eq!((c.lines.len(), c.prior_total, c.markups.len()), (2, 5000.0, 1));

    // Totals of parts, of a division of two parts, and of the whole.
    let (_, b, c) = brought(&[
        &["Description", "Total"],
        &["DIVISION 3 - CONCRETE"], &["Footings"], &["Pour", "100"], &["Rebar", "50"], &["Subtotal", "150"], &["Slabs"], &["Place", "200"], &["Subtotal", "200"], &["Division 3 total", "350"],
        &["DIVISION 9 - FINISHES"], &["Paint", "75"], &["Total Finishes", "75"], &["Total with 10% overhead", "467.50"], &["Overhead", "42.50"], &["Grand total", "467.50"],
    ]);
    // 100 + 50 + 200 + 75 = 425; 10 % is 42.50; 467.50. The row that gives the total ahead of its overhead is a total all the same.
    assert_eq!((c.lines.len(), c.prior_total, c.markups.len()), (4, 425.0, 1), "{:?}", b.not_used);
    notes(&b, "Grand total says $467.50, what the 4 lines and the 1 markup come to");

    // A bare TOTAL that is no such sum names no work: said, never a line.
    let (_, b, c) = brought(&[&["Description", "Total"], &["Footings", "2000"], &["TOTAL", "9000"]]);
    assert_eq!(c.prior_total, 2000.0);
    notes(&b, "row 3: TOTAL says $9,000.00, and the 1 line read add to $2,000.00: $7,000.00 apart");
    // To the dollar: a sheet that rounds its totals.
    let (_, _, c) = brought(&[&["Description", "Total"], &["Footings", "2000.30"], &["Slab", "3000.40"], &["Concrete Total", "5001"]]);
    assert_eq!(c.lines.len(), 2);
}

#[test]
fn a_credit_is_read_as_a_spreadsheet_writes_it() {
    for (typed, is) in [("($500.00)", -500.0), ("-$500", -500.0), ("$(500.00)", -500.0), (" $ (1,500.00) ", -1500.0), ("$-500", -500.0), ("- $500.00", -500.0), ("(500)", -500.0), ("\u{2212}$500.00", -500.0), ("$ -", 0.0), ("$1,204.50", 1204.5)] {
        let (_, _, c) = brought(&[&["Description", "Total"], &["Ok", "1"], &["X", typed]]);
        assert_eq!(c.lines[1].prior_amount, Some(is), "{typed}");
    }
}

#[test]
fn a_sheet_with_no_row_read_says_why_and_quotes_its_cells() {
    let mut job = Job::new("A prior estimate (not a real job)", "test", "test");
    let sheet = cells(&[&["Description", "Total"], &["FLOORS"], &["Carpet", "3,20"], &["Tile", "1,450 SF"], &["Stone", "1.204,50"], &["Paint", "12k"], &["Trim", "about 9"]]);
    let why = tables::prior_in(&mut job, "before", &sheet, None, OLD).unwrap_err();
    assert_eq!(
        why,
        "no row of the estimate could be read as a line: \
         row 3: Carpet: \"3,20\" has a comma that does not part thousands; if it is the decimal mark, write a point (3.20); \
         row 4: Tile: \"1,450 SF\" has \"SF\" after its figure; write the figure alone; \
         row 5: Stone: \"1.204,50\" has a comma that does not part thousands; if it is the decimal mark, write a point (1204.50); and 2 more"
    );
    // Headings alone: what each was taken for.
    let why = tables::prior_in(&mut job, "before", &cells(&[&["Description", "Total"], &["FLOORS"]]), None, OLD).unwrap_err();
    assert!(why.contains("row 2: FLOORS: it has no figure at all"), "{why}");
}

#[test]
fn a_heading_or_a_column_gives_a_line_its_division() {
    let of = |rows: &[&[&str]]| kept(&brought(rows).2).iter().map(|l| l.4.to_string()).collect::<Vec<_>>();
    // A heading of a division, in whatever column it stands, holds until the next; a heading under it is a part of it.
    let (_, b, c) = brought(&[
        &["Item", "Description", "Total"],
        &["", "Permit", "10"],
        &["DIVISION 03 - CONCRETE"],
        &["1", "Footings", "20"],
        &["", "Slabs"],
        &["2", "Slab", "35"],
        &["07", "THERMAL & MOISTURE PROTECTION"],
        &["3", "Shingles", "40"],
        &["DIVISION 26 - POWER"],
        &["4", "Panel", "50"],
    ]);
    assert_eq!(kept(&c).iter().map(|l| l.4).collect::<Vec<_>>(), ["", "3 Concrete", "3 Concrete", "7 Thermal and Moisture Protection", ""]);
    says(&b, 3, "DIVISION 03 - CONCRETE: a heading; the lines under it are in Division 3, Concrete");
    says(&b, 9, "none of the sixteen divisions");
    // A title alone, and then a heading that is no division: the lines under the second are not said to be in the first.
    assert_eq!(of(&[&["Description", "Total"], &["Concrete"], &["Footings", "20"], &["Roofing"], &["Shingles", "45"]]), ["3 Concrete", ""]);
    // An estimator's own numbers are no divisions.
    assert_eq!(of(&[&["Description", "Total"], &["3. Framing"], &["Studs", "20"]]), [""]);

    // A column, however it is written; the row's own word stands over the heading's.
    let (_, b, c) = brought(&[
        &["Description", "Division", "Total"],
        &["DIVISION 1"],
        &["A", "03", "1"], &["B", "3", "10"], &["C", "Wood and Plastics", "100"], &["D", "15 Mechanical", "1000"], &["E", "09 29 00", "10000"], &["F", "Div. 16", "20000"], &["G", "03300", "40000"],
        &["H", "26 05 00", "80000"], &["I", "Misc", "160000"], &["J", "3 Masonry", "320000"], &["K", "", "640000"],
    ]);
    assert_eq!(kept(&c).iter().map(|l| l.4).collect::<Vec<_>>(), ["3 Concrete", "3 Concrete", "6 Wood and Plastics", "15 Mechanical", "9 Finishes", "16 Electrical", "3 Concrete", "26 05 00", "Misc", "3 Masonry", "1 General Requirements"]);
    notes(&b, "row 10: H: its division, \"26 05 00\", is none of the sixteen; kept as written");
    notes(&b, "row 11: I: its division, \"Misc\", is none of the sixteen; kept as written");
    notes(&b, "row 12: J: its division, \"3 Masonry\", has the number of Concrete and the name of Masonry; kept as written");
}

#[test]
fn a_row_with_no_figure_yet_is_a_line_and_is_said() {
    let (_, b, c) = brought(&[&["Description", "Qty", "Total"], &["Framing", "", "1000"], &["Windows", "1 LS", "TBD"], &["Description", "Qty", "Total"], &["Paint", "", "by owner"]]);
    assert_eq!(kept(&c), [("Framing", None, "", Some(1000.0), ""), ("Windows", Some(1.0), "LS", None, ""), ("Paint", None, "", None, "")]);
    assert_eq!((c.prior_total, c.prior_left_out), (1000.0, 2));
    notes(&b, "row 3: Windows: its amount is \"TBD\"; kept with no figure for it");
    says(&b, 4, "the headings again");
}

#[test]
fn an_estimate_this_program_wrote_is_read_as_it_was() {
    // Its own columns say of every row what it is: a cost line called Insurance is a line, and one that is the sum of two above it too.
    let (_, b, c) = brought(&[&["Line", "Amount", "How sure", "Division", "In the price"], &["Studs", "100", "Known", "6 Wood and Plastics", "yes"], &["Plates", "50", "Known", "", "yes"], &["Insurance", "150", "Known", "", "yes"]]);
    assert_eq!((c.lines.len(), c.prior_total, c.markups.len()), (3, 300.0, 0));
    assert!(b.notes.is_empty() && b.not_used.is_empty(), "{b:?}");
}
