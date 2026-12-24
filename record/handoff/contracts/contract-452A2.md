# Contract 452A2: every sum that takes a line takes it by `counts` (2026-12-24)

Call 456. Contract 452A gave a line one answer to "is it in the totals"
(`SheetLine::counts`). Its worker found sums that still ask only whether
the line is switched on. Each is mended here, with a check.

1. **The list to verify in the field** (`vif.rs`, where it takes the
   estimate's lines): a line under a standing allowance does not ride
   beside the allowance. By hand on two walls, one under its allowance:
   what rides is the allowance, not the allowance and its lines.
2. **Each other sum the worker named** (the price list's reply in
   `pricelist.rs`; a bid's Estimate for a system in `bids.rs`; a prior
   estimate's comparison in `tables/prior.rs`; the amounts said when a
   thing is changed, an item removed or a pricing replaced, in
   `editing/`): read each; where it adds lines into a figure a person
   reads as part of the job cost, it takes them by `counts`; where it
   lists lines as lines it is left. Say which is which.
3. **The words:** the two sentences that say an allowance is carried
   "until given" cost lines say "until every line is priced".
4. **The CSV carries every allowance that is in the job cost**, whether
   or not lines stand under it, so the CSV's rows add to its job cost.
   If a sample's CSV or a checksum moves by this, list the rows added
   and nothing else may move; a CSV brought back in reads as before
   (the round trip's test holds).

Checks first, by hand, red first: points added to `demos/allowance.sh`
(the verify list; the CSV on allowances alone) and tests beside the
nearest ones. No test removed, renamed or switched off; an expectation
moves only where it held the double count or the CSV with no allowance
row, each listed before and after.

May touch: the files named, `crates/world/src/view.rs` and `export.rs`
for the CSV's rows, `crates/app/src/main.rs` for the sentence, the
checks named. Runs and hand-back as contract 452A, under 25 lines; the
diff against the commit named in the brief.
