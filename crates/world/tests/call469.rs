//! Call 469 point 1 (contract 469A): a row of a bid request is no surer than the thing it is on, and the request says how
//! many of its rows are on things to verify. The figures are in `demos/firm.md`. Every name and price is made up.

use buildos_world::export::{self, Lens};
use buildos_world::{bids, sample};

#[test]
fn a_bid_on_the_request_that_says_what_is_to_verify_stands_whole() {
    let mut job = sample::house_assembled();
    let mut rows = export::values(&export::lens_out_for(&mut job, Lens::Subcontractor, Some("15"), None).unwrap());
    // 64 before contract 488F2: the service conduit's elbow is Division 16's, and the three cold lines the water heater stood in are clear of it.
    let said = "60 rows are on things still to verify on site";
    assert_eq!(rows.iter().filter(|r| r.as_slice() == [said]).count(), 1);
    rows.iter_mut().find(|r| r.first().is_some_and(|c| c == "Total")).unwrap()[1] = "$90,000".into();
    let numbers: Vec<usize> = (1..=rows.len()).collect();
    let path = bids::bring(&mut job, &rows, &numbers, &[], "Made-up Plumbing", "made up/back.csv").unwrap().path;
    let e = job.find(&path).unwrap();
    let bid = job.world.get::<buildos_world::Bid>(e).unwrap();
    assert!(bid.unread.is_empty() && bid.whole, "{:?}", bid.unread);
}
