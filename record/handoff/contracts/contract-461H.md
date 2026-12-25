# Contract 461H: the homeowner's page (2026-12-25)

Call 461 point 8; `record/research/judgment-files-1225.md` H1;
`record/research/survey-homeowner-page-1225.md` (what the sources agree
on, and the words). The lead's reading of the survey, decided here: one
page a homeowner can read with the price, the parts of the work, the
allowances and what is not included; no cost, no quantity, no unit cost,
no overhead and no profit on it. It is a fourth reading of the one
estimate, beside the supplier's, the subcontractor's and the PM's.

## The page ("Proposal")

1. The job's name, the day, and **Contract price**: the estimate's
   price, the one figure the recap ends in.
2. **The work, by part**: one row for each division that has anything in
   it, in the sixteen's order, by a plain name a homeowner reads (Site
   work; Concrete; Masonry; Framing and carpentry; Roofing, siding and
   insulation; Doors and windows; Finishes; Plumbing, heating and
   cooling; Electrical; and so on: decide each name once, in one table,
   from the division's own title), each with one amount. Overhead and
   profit are folded into the parts in proportion to their cost, to the
   cent, so the rows add to the Contract price exactly (the largest
   remainder takes the odd cents; the arithmetic is one function in the
   model and is shown in the demonstration's page by hand).
3. **Allowances**: each allowance that stands in the price, by its
   thing's name, with its amount as the estimate carries it, under the
   words "Allowances in this price". None: the section is left out.
4. **Not included**: what the estimate itself says it leaves out, in the
   homeowner's words: each kind of thing drawn and not priced, with its
   count ("3 windows are drawn and not priced"), from the one list the
   estimate's own count of unpriced things uses. Nothing left out: "The
   price covers everything drawn."
5. **Still to be checked on site**: one line with the dollars of the
   price that rest on things not yet measured, from the verify list's
   own total, and how many things. None: left out.
6. **Price good until**: the job's date if it has one; otherwise a blank
   to write in.
7. A figure the estimate cannot give (no figure) is said in words, never
   shown as $0.00, and the Contract price then says what it leaves out.

## Where it comes out

`buildos proposal <job>` prints it; `buildos export owner <job>
<file.pdf>` writes it as one PDF page with the repository's own PDF
writer (`crates/world/src/paper/`), lettering large enough to read on a
phone. The window's Export gets its row in a later piece (another
contract is in those files now): say so in the hand-back.

## Checks, written first, by hand, red first

`demos/proposal.md` then `.sh`: a small made-up job with four divisions,
one allowance standing, two windows drawn and not priced, one thing
Assumed: every figure on the page by hand, the rows adding to the price
to the cent; then the sample (`sixteen <file>`): the rows add to its
price. A test that no cost, quantity, unit cost, overhead or profit
figure of the job appears anywhere on the page or in the PDF's text.

## Does not move

The estimate, the recap, the three other lenses, any sample or checksum.

## May touch

A new `crates/world/src/owner.rs` and its line in `lib.rs`;
`crates/world/src/paper/` for the page; `crates/cli/src/main.rs` and
`money.rs` for the verb; the checks named; `docs/using.md`,
`demos/README.md`.
