# Contract 538G: an awarded bid is in the price (2026-12-28)

Call 538; this is the part call 440 item 6 left owed (440S2). Found by
the subcontractor's judge on a0682a87
(`record/research/judgment-subcontractor-1228b.md` finding 3): a
plumber's $18,500.00 awarded, the estimate still at our $9,453.94, and
no reply or sheet saying so. Read `record/handoff/cloud-builder.md`
and `record/research/survey-subbid-1220.md` first (a builder's program
either pushes the awarded figure onto the cost lines or awards without
pushing, and keeps the builder's own figure beside the
subcontractor's, restorable: lines 43, 73, 74, 102 of the survey).

**Ruled.**
1. **`award` carries the bid in the price.** The awarded Total stands
   in the job cost in place of our own figures for the lines the bid's
   request covered, as one Subcontract amount under the division those
   lines are in (by division where the bid is by line), with the job's
   overhead and profit on it. Our own figures are kept beside it ("our
   estimate $9,453.94") and nothing of them is erased. The reply says
   "the price was X and is Y". Its certainty is the award's (`--status
   Known --source "signed"`), and the price reads Assumed while any
   part of it does.
2. **`award ... --beside` awards without carrying it** (a builder who
   is still deciding): no figure moves, and the reply, the estimate's
   head, the project manager's export and page say "awarded, not in
   the price: $18,500.00 against our $9,453.94".
3. **What the bid left out stays ours and is said**: a row the
   subcontractor left blank or excluded keeps our figure, and the
   reply and the estimate name it.
4. **`decline`, or a new sheet from them, puts our figures back** and
   says the two prices.
5. **One award to a piece of work.** A second award on work an
   awarded bid already carries is refused, naming the first, until
   that one is declined.
6. **The saved job.** A bid gains one optional key, `carried`, absent
   unless the award was carried. A job saved before this, with a bid
   Awarded, opens with the price it had and says at the estimate's
   head that the award is not in the price. `docs/SPEC.md` is the
   lead's to write from your hand-back's description.
7. One arithmetic: the carried figure reaches the price in the model
   (`view::estimate` and what it is worked from), and the workbook,
   CSV, pages and the window read it from there. The workbook's
   formulas stay live and add to the program's price.

**Files.** `crates/world/src/bids.rs`, `view.rs` and `derive.rs` only
where a carried bid stands in for its lines, `export.rs` for the
workbook's row and the pm's note, `crates/cli/src/tables_cmd.rs`
(`award`), `crates/files/src/said.rs`. Not `lines.rs`, `pricelist.rs`,
`owner.rs` beyond the price it reads.

**Checks, red first.** `crates/world/tests/call538g.rs`,
`crates/cli/tests/call538g.rs` and `demos/awardcarried.sh` with its
`.md` by hand, on the sample: the plumbing request's lines summed by
hand (our $9,453.94), a lump sum of $18,500.00 awarded: the job cost
moves by 18,500.00 - 9,453.94 = 9,046.06 and the price by that with
10 % and 8 % on it, to the cent; `--beside` moves nothing and says the
two figures; a bid by line with one row left out carries its rows and
keeps ours for the one; `decline` restores the first price to the
cent; a second award on the plumbing is refused; a job file saved with
an old award opens at its old price; the workbook's Price cell,
recalculated from its formulas, is the program's.
