//! Each alternate's price stands in the compare (call 318), to the figures worked by hand
//! in `demos/options.md`: the price the estimate has, what it waits on where a percentage
//! was never entered, and no figure where the job has no job cost. The count of lines left
//! out stands under the price and names both (point 8); no other row moves.

#[allow(dead_code)]
mod common;
use common::addition_layout;
use buildos_world::view::{self, options, OptionFigure, PriceNeeds};
use buildos_world::*;

fn root(job: &mut Job) -> String {
    let mut q = job.world.query::<(&Node, &Kind)>();
    q.iter(&job.world).find(|(_, k)| **k == Kind::Job).map(|(n, _)| n.path.clone()).unwrap()
}

fn markup(job: &mut Job, overhead: Option<&str>, profit: Option<&str>) {
    let root = root(job);
    if let Some(x) = overhead {
        job.set(&root, "overhead", Some(x), Status::Known, "made-up markup").unwrap();
    }
    if let Some(x) = profit {
        job.set(&root, "profit", Some(x), Status::Known, "made-up markup").unwrap();
    }
}

fn price(table: &view::Options) -> &view::OptionRow {
    table.rows.iter().find(|r| r.label == "price").expect("the compare has a row named price")
}

#[test]
fn the_price_row_stands_under_the_job_cost_and_over_what_both_leave_out() {
    let (mut a, mut b) = (addition_layout("Addition 12 ft", 36.0), addition_layout("Addition 16 ft", 40.0));
    let table = options(&mut [&mut a, &mut b]);
    let labels: Vec<&str> = table.rows.iter().map(|r| r.label.as_str()).collect();
    let at = labels.iter().position(|l| *l == "job cost").unwrap();
    assert_eq!(&labels[at..at + 3], ["job cost", "price", "left out of job cost and price"]);
    assert_eq!(price(&table).group, view::OptionGroup::Cost);
    assert_eq!(price(&table).unit, "$");
}

#[test]
fn with_neither_percentage_entered_each_price_says_what_it_needs() {
    let (mut a, mut b) = (addition_layout("Addition 12 ft", 36.0), addition_layout("Addition 16 ft", 40.0));
    let table = options(&mut [&mut a, &mut b]);
    let row = price(&table);
    assert_eq!(row.figures, [OptionFigure::Needs(PriceNeeds::OverheadAndProfit), OptionFigure::Needs(PriceNeeds::OverheadAndProfit)]);
    assert_eq!(row.figures[0].said(row.unit), "needs overhead and profit");
    assert_eq!(row.difference, None);
    assert_eq!(row.difference_said(), "not worked");
}

#[test]
fn with_both_entered_the_prices_are_the_hand_figures() {
    let (mut a, mut b) = (addition_layout("Addition 12 ft", 36.0), addition_layout("Addition 16 ft", 40.0));
    markup(&mut a, Some("10"), Some("8"));
    markup(&mut b, Some("10"), Some("8"));
    let table = options(&mut [&mut a, &mut b]);
    let row = price(&table);
    // 5,885.00 + 588.50 + 517.88 and 7,245.00 + 724.50 + 637.56; Assumed, as the job costs are.
    // (The addition's walls are of their outside faces since call 511: 41 and 49 LF by 9 ft at $12, $108.00 more in each job cost.)
    assert_eq!(row.figures, [OptionFigure::Is(6991.38, Status::Assumed), OptionFigure::Is(8607.06, Status::Assumed)]);
    assert_eq!(row.figures[0].said(row.unit), "~$6,991.38");
    assert_eq!(row.figures[1].said(row.unit), "~$8,607.06");
    assert_eq!(row.difference_said(), "+$1,615.68");
    // Each is the estimate's own price: this adds up nothing of its own.
    assert_eq!(view::estimate(&mut a).price.value, Some(6991.38));
    assert_eq!(view::estimate(&mut b).price.value, Some(8607.06));
}

#[test]
fn entered_on_one_job_only_and_one_percentage_only() {
    let (mut a, mut b) = (addition_layout("Addition 12 ft", 36.0), addition_layout("Addition 16 ft", 40.0));
    markup(&mut a, Some("10"), Some("8"));
    let table = options(&mut [&mut a, &mut b]);
    let row = price(&table);
    assert_eq!(row.figures, [OptionFigure::Is(6991.38, Status::Assumed), OptionFigure::Needs(PriceNeeds::OverheadAndProfit)]);
    assert_eq!(row.difference_said(), "not worked");
    // Overhead entered on B and profit not.
    markup(&mut b, Some("10"), None);
    let table = options(&mut [&mut a, &mut b]);
    assert_eq!(price(&table).figures[1], OptionFigure::Needs(PriceNeeds::Profit));
    assert_eq!(price(&table).figures[1].said("$"), "needs profit");
    // Profit entered and overhead not, on a job of its own.
    let mut c = addition_layout("Addition 12 ft", 36.0);
    markup(&mut c, None, Some("8"));
    let table = options(&mut [&mut a, &mut c]);
    assert_eq!(price(&table).figures[1].said("$"), "needs overhead");
}

#[test]
fn a_percentage_entered_as_not_known_is_no_figure_and_waits_on_nothing() {
    let (mut a, mut b) = (addition_layout("Addition 12 ft", 36.0), addition_layout("Addition 16 ft", 40.0));
    markup(&mut a, Some("10"), Some("8"));
    markup(&mut b, Some("10"), None);
    let root = root(&mut b);
    b.set(&root, "profit", None, Status::Unknown, "the owner has not said").unwrap();
    let table = options(&mut [&mut a, &mut b]);
    assert_eq!(price(&table).figures[1], OptionFigure::NoFigure);
    assert_eq!(view::price_needs(&view::estimate(&mut b)), None);
}

#[test]
fn a_job_with_nothing_in_it_has_no_figure_for_a_price() {
    let (mut a, mut b, mut c) = (addition_layout("Addition 12 ft", 36.0), addition_layout("Addition 16 ft", 40.0), Job::new("Nothing drawn yet", "test", "2026-12-11"));
    c.derive();
    markup(&mut a, Some("10"), Some("8"));
    markup(&mut b, Some("10"), Some("8"));
    let table = options(&mut [&mut a, &mut b, &mut c]);
    let row = price(&table);
    assert_eq!(row.figures[2], OptionFigure::NoFigure);
    assert_eq!(row.figures[2].said(row.unit), "no figure");
    assert_eq!(row.difference_said(), "not worked");
}

#[test]
fn said_short_only_where_both_are_missing() {
    assert_eq!(PriceNeeds::OverheadAndProfit.said(true), "needs both");
    assert_eq!(PriceNeeds::OverheadAndProfit.said(false), "needs overhead and profit");
    assert_eq!(PriceNeeds::Overhead.said(true), "needs overhead");
    assert_eq!(PriceNeeds::Profit.said(true), "needs profit");
}

#[test]
fn no_other_row_of_the_compare_moves_and_no_job_is_changed() {
    let (mut a, mut b) = (addition_layout("Addition 12 ft", 36.0), addition_layout("Addition 16 ft", 40.0));
    let before = (file::save(&mut a), file::save(&mut b));
    let table = options(&mut [&mut a, &mut b]);
    let said: Vec<String> = table.rows.iter().filter(|r| r.label != "price").map(|r| format!("{} | {} | {} | {}", r.label.trim(), r.figures[0].said(r.unit), r.figures[1].said(r.unit), r.difference_said())).collect();
    // Outside walls at their outside face (call 505): each corner of two 6 in walls puts 3 in on each. New, 12 + 16 + 12 = 40 and two
    // corners, 41; existing, 24 + 16 + 24 = 64 and two corners, 65, as sure as the new walls they end on; the one to demolish has rooms on both sides.
    assert_eq!(
        said,
        [
            "Living | ~368.125 SF | ~368.125 SF | same",
            "Kitchen | ~182.125 SF | ~244.125 SF | +62 SF",
            "all rooms | ~550.25 SF | ~612.25 SF | +62 SF",
            "walls, new (with temporary) | ~41 LF | ~49 LF | +8 LF",
            "walls, existing to remain | ~65 LF | ~65 LF | same",
            "walls, to demolish | 16 LF | 16 LF | same",
            "job cost | ~$5,885.00 | ~$7,245.00 | +$1,360.00",
            "left out of job cost and price | none | none | same",
            "6 Wood and Plastics | ~$4,428.00 | ~$5,292.00 | +$864.00",
            "9 Finishes | ~$1,457.00 | ~$1,953.00 | +$496.00",
        ]
    );
    assert_eq!((file::save(&mut a), file::save(&mut b)), before);
}

#[test]
fn said_in_a_cell_the_two_together_are_the_markup() {
    assert_eq!(PriceNeeds::OverheadAndProfit.said_in_a_cell(), "needs markup");
    assert_eq!(PriceNeeds::Overhead.said_in_a_cell(), "needs overhead");
    assert_eq!(PriceNeeds::Profit.said_in_a_cell(), "needs profit");
}

/// A price over a job cost that leaves a line out is the price of the lines in it, not of the
/// job (call 318, point 8): the row right under the price counts what both leave out.
#[test]
fn what_a_price_leaves_out_is_counted_right_under_it() {
    let (mut a, mut b) = (addition_layout("Addition 12 ft", 36.0), addition_layout("Addition 12 ft, living floor open", 36.0));
    markup(&mut a, Some("10"), Some("8"));
    markup(&mut b, Some("10"), Some("8"));
    let living = {
        let mut q = b.world.query::<(&Node, &Kind)>();
        q.iter(&b.world).find(|(n, k)| **k == Kind::Room && n.name == "Living").map(|(n, _)| n.path.clone()).unwrap()
    };
    b.add_line(&living, "Flooring", "floor_area", Some(Class::Material), false).unwrap();
    b.derive();
    let table = options(&mut [&mut a, &mut b]);
    let labels: Vec<&str> = table.rows.iter().map(|r| r.label.as_str()).collect();
    let at = labels.iter().position(|l| *l == "price").unwrap();
    assert_eq!(labels[at + 1], "left out of job cost and price");
    let left = &table.rows[at + 1];
    assert_eq!(left.figures.iter().map(|f| f.said(left.unit)).collect::<Vec<_>>(), ["none", "1 line"]);
    assert_eq!(left.difference_said(), "+1 line");
    // The price is still the estimate's own figure for the lines that are in it: 5,885.00 x 1.10 x 1.08.
    let price = price(&table);
    assert_eq!(price.figures.iter().map(|f| f.said(price.unit)).collect::<Vec<_>>(), ["~$6,991.38", "~$6,991.38"]);
    assert!(!labels.contains(&"left out of the job cost"));
}
