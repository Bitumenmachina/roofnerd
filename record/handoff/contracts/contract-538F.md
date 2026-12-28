# Contract 538F: a subcontractor's request carries all of his work (2026-12-28)

Call 538. Found by the subcontractor's judge on a0682a87
(`record/research/judgment-subcontractor-1228b.md` findings 1, 2, 4,
5, 6, 7, 8 and the words of 11). Reproduce each first. Read
`record/handoff/cloud-builder.md` first. Contract 533E's rulings stand
(call 537). The award (finding 3) is contract 538G, not this one.

**Ruled.**
1. **Work drawn with no price is on every request it belongs on.**
   The plain request, the request by division or by system and the
   subcontractor's page carry the same rows for the same trade: a hose
   bibb, a pipe, a cable or a smoke alarm added with no line is a row
   "drawn with no price of ours" on each.
2. **A thing placed in no system is said and is listed.** `place` of
   a fixture or a device with no `--system` says it is in no system
   and on no trade's request, and how to give it one; the plain
   request lists it under "In no trade", and a request by division or
   system says how many such things it does not carry.
3. **What the rooms' rule counts and what is drawn are both said.**
   The sample's rooms count 50 receptacles by rule and 2 are drawn and
   priced: the electrician's request and the estimate say so in one
   line ("2 drawn and priced; the rooms' rule counts 50").
4. **A place where a run meets another with no fitting is on the
   request**: per system, how many and of what size, as the takeoff
   already counts them, Assumed. The request's "By size" adds its
   fittings.
5. **A resized run's elbow is resized or said.** `size` resizes an
   elbow that joins only pieces of the new size; where it cannot, the
   warning it gives is repeated by `compare`, by `take` and on the
   request's row.
6. **A fixture moved off its pipes says so.** `move` names the
   connections left behind ("its cold, hot and waste connections stayed
   behind: 3 open ends"), `compare` repeats it to the builder, and the
   request says the open ends of its system.
7. **The workbook and the project manager's export say what the
   estimate says is left out** ("Leaves out: 2 pipes, not priced"), at
   the price.
8. A company is "they" and "their", never "he" and "his", on every
   reply and sheet. `award` takes a bid by the company's name where it
   is the only bid of that name. `compare` does not print the same job
   cost with and without under a change that has no price.

**Files.** `crates/world/src/export/request.rs`, `bids.rs` only for
the words and the lookup, `export.rs` (the workbook's and the pm's
note), `crates/world/src/editing/stretch.rs` (move), `editing/
taped.rs` only for `size`, `crates/cli/src/drawing.rs` (`place`),
`crates/world/src/copyback/said.rs`. Not `lines.rs`, `view.rs`'s
price, `owner.rs`.

**Checks, red first.** `crates/cli/tests/call538f.rs` and
`demos/requestwhole.sh` with its `.md` by hand, on the sample: the
judge's hose bibb, 5 LF and 12 LF of pipe, smoke alarm and 19 LF of
cable on the plain request, the request by system and the page (one
row each, counted); a floor drain and a receptacle with no system said
by `place` and listed "In no trade"; "2 drawn and priced; the rooms'
rule counts 50"; cold 6, hot 3, sanitary and vent 4 places with no
fitting on the plumber's request; the 1 in main's elbow 1 in; the
lavatory moved 2 ft with its three open ends said three times; the
workbook's and the pm's note read with openpyxl.
