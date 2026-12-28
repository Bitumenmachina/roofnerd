//! The homeowner's page (contract 461H): the price shared out to the parts to the cent, and nothing of the
//! builder's own figures on the page or in its PDF. The shed's figures are worked by hand in `demos/proposal.md`.

use std::collections::BTreeSet;

use buildos_world::owner::{proposal, share_out, Proposal};
use buildos_world::value::Status;
use buildos_world::*;

const DAY: &str = "2026-12-25";

fn cents(x: f64) -> i64 {
    (x * 100.0).round() as i64
}

/// Every amount of money on a page, as it is written there.
fn amounts(text: &str) -> BTreeSet<String> {
    text.split_whitespace().filter(|w| w.contains('$')).map(|w| w.trim_matches(|c: char| !c.is_ascii_digit() && c != '$').to_string()).collect()
}

/// All the lettering of the PDF's page.
fn lettered(p: &Proposal) -> String {
    p.drawing().letters.iter().map(|l| l.text.clone()).collect::<Vec<_>>().join("\n")
}

fn marked_up(mut job: Job, overhead: &str, profit: &str) -> Job {
    let root = job.world.get::<Node>(job.root()).unwrap().path.clone();
    job.set(&root, "overhead", Some(overhead), Status::Known, "made up").unwrap();
    job.set(&root, "profit", Some(profit), Status::Known, "made up").unwrap();
    job.derive();
    job
}

fn rows_come_to_the_price(p: &Proposal) {
    let rows: i64 = p.parts.iter().filter_map(|x| x.amount).map(cents).sum();
    assert_eq!(rows, cents(p.price.expect("a price")), "{}", p.text());
}

#[test]
fn a_price_is_shared_out_to_the_cent_and_the_largest_remainders_take_the_odd_cents() {
    // demos/proposal.md, by hand: 2,796.70 over costs of 2,116.75.
    assert_eq!(share_out(2796.70, &[1000.00, 468.00, 211.50, 437.25]).unwrap(), [1321.22, 618.33, 279.44, 577.71]);
    // $1.00 over three equal costs: 33 cents each and one odd cent, to the first of the three.
    assert_eq!(share_out(1.00, &[5.0, 5.0, 5.0]).unwrap(), [0.34, 0.33, 0.33]);
    // A credit is a share below nothing, and the shares still come to the whole: 220 x 100/200, 220 x 150/200, 220 x -50/200.
    assert_eq!(share_out(220.00, &[100.0, 150.0, -50.0]).unwrap(), [110.0, 165.0, -55.0]);
    // A part at no cost has no share of the markup.
    assert_eq!(share_out(12.00, &[0.0, 10.0]).unwrap(), [0.0, 12.0]);
    // Nothing to share in proportion to.
    assert_eq!(share_out(10.00, &[]), None);
    assert_eq!(share_out(10.00, &[0.0]), None);
}

fn parts_come_to_the_estimates_price(mut job: Job) {
    let price = view::estimate(&mut job).price.value.expect("a price");
    let p = proposal(&mut job, DAY);
    assert_eq!(p.price, Some(price));
    rows_come_to_the_price(&p);
}

#[test]
fn the_sample_houses_parts_come_to_its_price() {
    parts_come_to_the_estimates_price(sample::house_priced());
}

#[test]
fn the_assembled_houses_parts_come_to_its_price() {
    parts_come_to_the_estimates_price(marked_up(sample::house_assembled(), "8", "10"));
}

#[test]
fn a_job_with_a_line_that_is_not_priced_has_parts_that_come_to_its_price() {
    parts_come_to_the_estimates_price(marked_up(sample::priced(), "10", "8"));
}

#[test]
fn no_figure_of_the_builders_own_is_on_the_page_or_in_the_pdf() {
    for mut job in [marked_up(sample::house_priced(), "9", "7"), marked_up(sample::priced(), "10", "8")] {
        let est = view::estimate(&mut job);
        let riding = vif::vif(&mut job).riding;
        let p = proposal(&mut job, DAY);
        // The page's own figures: the price, the parts, the allowances as the estimate carries them, what rests on the checks.
        let own: BTreeSet<String> = p.price.into_iter().chain(p.parts.iter().filter_map(|x| x.amount)).chain(p.allowances.iter().filter_map(|a| a.1)).chain(p.riding).map(|x| view::money(x).trim_start_matches('-').to_string()).collect();
        let mut builders: BTreeSet<String> = BTreeSet::new();
        let mut add = |x: Option<f64>| builders.extend(x.map(|x| view::money(x).trim_start_matches('-').to_string()));
        add(est.job_cost.value);
        add(est.overhead.value);
        add(est.profit.value);
        add(riding);
        est.divisions.iter().for_each(|d| add(d.total.value));
        est.classes.iter().for_each(|c| add(c.total.value));
        for l in &est.lines {
            add(l.amount.value);
            add(l.unit_cost.as_ref().and_then(|v| v.value));
        }
        for text in [p.text(), lettered(&p)] {
            let on = amounts(&text);
            assert!(!on.is_empty() && on.is_subset(&own), "on the page and none of its own: {:?}", on.difference(&own).collect::<Vec<_>>());
            let shown: Vec<&String> = on.intersection(&builders).collect();
            assert!(shown.is_empty(), "the builder's figures on the page: {shown:?}\n{text}");
            // The one sentence that names them: how allowances are said, by AIA A201 3.8.2.2 (call 469 point 4). And the one
            // that says what is still to check is nothing to pay for (call 499).
            let lower = text.replace("Overhead and profit are in the price, not in the allowances", "").replace("to check; no cost is tied to", "").to_lowercase();
            for word in ["overhead", "profit", "markup", "cost", "quantity", "labor", "division", "unknown"] {
                assert!(!lower.contains(word), "{word:?} is on the page:\n{text}");
            }
        }
    }
}

#[test]
fn the_pdf_says_what_the_page_says_on_one_page_that_can_be_read() {
    let mut job = marked_up(sample::house_priced(), "9", "7");
    let p = proposal(&mut job, DAY);
    let (d, page) = (p.drawing(), p.text());
    // Every sign is lettered as itself: a price that reads "?1,321.22" is no price.
    assert_eq!(d.unlettered, []);
    // Broken over lines the words are the same words; the rule and the blank to write in are drawn, not lettered.
    let words = |t: &str| t.split_whitespace().filter(|w| !w.contains("__") && !w.contains("--")).map(str::to_string).collect::<Vec<_>>();
    let mut said = words(&page);
    let mut drawn = words(&lettered(&p));
    said.sort();
    drawn.sort();
    assert_eq!(said, drawn);
    for (i, a) in d.letters.iter().enumerate() {
        assert!(a.height >= 9.0, "{:?} is {} points tall", a.text, a.height);
        assert!(a.within([0.0, 0.0, d.width, d.height]), "{:?} runs off the page", a.text);
        assert!(d.letters[i + 1..].iter().all(|b| !a.crosses(b)), "{:?} is lettered over", a.text);
    }
    let bytes = p.pdf();
    assert!(bytes.starts_with(b"%PDF") && String::from_utf8_lossy(&bytes).contains("/Count 1 "));
}

#[test]
fn a_list_too_long_for_the_sheet_makes_a_longer_page_and_drops_nothing() {
    let mut job = marked_up(sample::house_priced(), "9", "7");
    let mut p = proposal(&mut job, DAY);
    p.allowances = (1..=90).map(|i| (format!("Allowance number {i} with a name long enough to run past the end of one line of the page"), Some(f64::from(i)))).collect();
    let d = p.drawing();
    assert!(d.height > 792.0 && d.width == 612.0);
    assert!(d.letters.iter().all(|a| a.height >= 9.0 && a.within([0.0, 0.0, d.width, d.height])));
    assert!((1..=90).all(|i| d.letters.iter().any(|l| l.text.contains(&format!("Allowance number {i} ")))));
}

#[test]
fn with_no_price_nothing_is_zero_and_no_cost_is_given_in_its_place() {
    // The made-up priced job, with no overhead and no profit entered.
    let mut job = sample::priced();
    let p = proposal(&mut job, DAY);
    assert_eq!(p.price, None);
    assert!(p.parts.iter().all(|x| x.amount.is_none()) && !p.parts.is_empty());
    let text = p.text();
    assert!(!text.contains("$0.00") && text.contains("no price yet") && !text.contains("covers everything"), "{text}");
    assert!(amounts(&text).len() <= p.allowances.len(), "{text}");
    // A job with nothing in it: no part, no price, nothing claimed.
    let text = proposal(&mut Job::new("An empty job", "made up", "made up"), DAY).text();
    assert!(text.contains("no price yet") && !text.contains('$') && !text.contains("covers everything"), "{text}");
}

#[test]
fn a_price_of_allowances_alone_is_one_row_and_what_is_not_priced_is_counted() {
    let mut job = marked_up(sample::house(), "10", "10");
    let of = |job: &mut Job, kind: Kind| -> Vec<String> { view::elements(job).into_iter().filter(|e| e.kind == kind).map(|e| e.path).collect() };
    let (floor, windows) = (of(&mut job, Kind::Floor)[0].clone(), of(&mut job, Kind::Window));
    job.set(&floor, "allowance", Some("10"), Status::Known, "made up").unwrap();
    // A window with its one line switched off is in no list of things not priced, and in no total.
    job.add_line_in_hours(&windows[0], "Set the window", "1", Class::Labor, "2 hr/EA", Status::Known, "made up").unwrap();
    job.set_on_line(&windows[0], "unit_cost", Some("Set the window"), Some("400"), Status::Known, "made up").unwrap();
    job.set_off(&windows[0], Some("Set the window"), true).unwrap();
    job.derive();
    let p = proposal(&mut job, DAY);
    let allowance = view::estimate(&mut job).allowances.value.unwrap();
    // 10 % and 10 %: the allowance with a tenth, and a tenth of that.
    let overhead = lines::cents(allowance * 0.1);
    assert_eq!(p.price, Some(lines::cents(allowance + overhead + lines::cents((allowance + overhead) * 0.1))));
    assert_eq!(p.parts.iter().map(|x| x.amount).collect::<Vec<_>>(), [p.price]);
    assert_eq!(p.allowances.iter().map(|a| a.1).collect::<Vec<_>>(), [Some(allowance)]);
    let text = p.text();
    assert!(text.lines().any(|l| l.trim().starts_with("Leaves out: ") && l.contains(&format!(" {} windows, ", windows.len() - 1))), "{text}");
    assert!(text.contains("1 window is drawn and left out of this price"), "{text}");
    assert!(!text.contains("covers everything"), "{text}");
    // An eave and a rake are one word to a homeowner, and one count.
    let edges = of(&mut job, Kind::Eave).len() + of(&mut job, Kind::Rake).len();
    // The roof is the roof to a homeowner: its slopes and edges are not counted to them (call 469 point 3).
    assert!(edges > 1 && text.lines().any(|l| l.trim().starts_with("Leaves out: ") && l.contains("the roof") && l.ends_with(", not priced")) && !text.contains("roof edge") && !text.contains("roof slope"), "{text}");
}

/// What a page's content streams set as text: each run with its face, from the file as written.
fn set_in(pdf: &[u8]) -> Vec<(String, String)> {
    use std::io::Read as _;
    let mut runs = Vec::new();
    let mut rest = pdf;
    let find = |hay: &[u8], needle: &[u8]| hay.windows(needle.len()).position(|w| w == needle);
    while let Some(at) = find(rest, b"stream\n") {
        rest = &rest[at + 7..];
        let end = find(rest, b"\nendstream").unwrap();
        let mut s = String::new();
        flate2::read::ZlibDecoder::new(&rest[..end]).read_to_string(&mut s).unwrap();
        rest = &rest[end + 10..];
        for line in s.lines().filter(|l| l.starts_with("BT ")) {
            let hex = &line[line.find('<').unwrap() + 1..line.find('>').unwrap()];
            let text = (0..hex.len() / 2).map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap() as char).collect();
            runs.push((line.split(' ').nth(1).unwrap().to_string(), text));
        }
    }
    runs
}

#[test]
fn the_pdf_is_lettering_a_reader_can_search_in_a_face_every_reader_has() {
    let mut job = marked_up(sample::house_priced(), "9", "7");
    let p = proposal(&mut job, DAY);
    let bytes = p.pdf();
    let file = String::from_utf8_lossy(&bytes);
    assert!(file.contains("/BaseFont /Helvetica ") && file.contains("/BaseFont /Helvetica-Bold ") && !file.contains("/FontFile"));
    let runs = set_in(&bytes);
    let price = view::money(p.price.unwrap());
    // Mixed case, as written; the price in the bold face, and that it is not firm set in the bold face too.
    assert!(runs.iter().any(|(face, t)| face == "/F2" && *t == price), "{runs:?}");
    assert!(p.text().contains("Not firm yet") == runs.iter().any(|(face, t)| face == "/F2" && t.starts_with("Not firm yet")), "{runs:?}");
    assert!(runs.iter().any(|(_, t)| t == "The work, by part"), "{runs:?}");
}

#[test]
fn the_web_page_says_the_proposals_words_in_their_order() {
    let mut job = marked_up(sample::house_priced(), "9", "7");
    let mut p = proposal(&mut job, DAY);
    p.good_until("2027-01-31").unwrap();
    let web = page::page_good_until(&mut job, page::Party::Owner, None, Err("none"), DAY, Some("2027-01-31")).unwrap().html;
    let body = &web[web.find("<main>").unwrap()..web.find("<footer>").unwrap()];
    let mut said = String::new();
    let mut in_tag = false;
    for c in body.chars() {
        match c {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                said.push(' ');
            }
            c if !in_tag => said.push(c),
            _ => {}
        }
    }
    let words = |t: &str| t.split_whitespace().filter(|w| !w.starts_with("---")).map(str::to_string).collect::<Vec<_>>();
    // The title and the day are the page's head; the rest is the body, word for word.
    let printed: Vec<String> = words(&p.text().lines().filter(|l| !l.is_empty()).skip(2).collect::<Vec<_>>().join("\n"));
    assert_eq!(words(&said), printed);
}

#[test]
fn a_date_is_said_only_when_it_is_given_and_is_a_date() {
    let mut p = proposal(&mut marked_up(sample::house_priced(), "9", "7"), DAY);
    assert!(!p.text().contains("good until"));
    for no in ["", "soon", "2027-02-29", "2027-13-01", "2027-04-31", "31/01/2027", "2027-1-0", "+2027-01-31"] {
        assert!(p.good_until(no).is_err(), "{no:?} was taken");
    }
    p.good_until("2028-02-29").unwrap();
    assert!(p.text().contains("Price good until February 29, 2028"));
}
