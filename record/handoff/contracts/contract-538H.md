# Contract 538H: an allowance stands in for what it is for, and no more (2026-12-28)

Call 539. Found by the homeowner's judge on a0682a87
(`record/research/judgment-homeowner-1228b.md` H7, H9, H8 and H10).
Reproduce each first on `sixteen --assembled`. Read
`record/handoff/cloud-builder.md` first. Contract 533E's rulings stand
(call 537). This contract moves what is in the price where a room
carries an allowance, and nowhere else: every sample's price with no
allowance on a room is exactly what it is today.

**Ruled.**
1. **A rate on a room stands in for the lines worked out from the
   room's own size**: its floor area, its perimeter, its ceiling, its
   wall faces (the page's own words: "for its floor, base and
   ceiling"). **A line with a quantity of its own** (so many cabinets,
   a counter by the foot, one set of appliances, a fixture) **is not
   under it**: it stays in the price, stays under "What you are
   buying", and is never listed as "Chosen" against the allowance.
   The judge's: $8.00/SF on the kitchen took cabinets, countertops and
   appliances out of the price, $422,152.46 to $386,840.07. An
   allowance in the trade is for a named piece of work (a flooring
   allowance); it does not take the kitchen with it.
   One arithmetic: the split is made where a thing's price is worked
   (`lines::priced` and what reads it); the over and under, `carry`,
   the estimate, the workbook, the pages and the window read it from
   there.
2. **Over and under read the way the money goes.** "Over the
   allowance: $X more than the price, if what is chosen stays" and
   "Under the allowance: $X less than the price, if what is chosen
   stays"; where the lines are carried, "what is chosen is in the
   price; it is $X under its allowance". Never "Under the allowance,
   not in this price yet", which reads as money to be added. Where
   what is chosen is over an allowance the head of the page says so
   beside the price ("$5,234.08 over an allowance: see below").
3. **Why the other parts moved is said once.** An allowance carries
   no overhead and profit of its own (as now): where setting one
   moves every other part's share, the page says in one line that the
   job's overhead and profit are shared over the rest.

**Files.** `crates/world/src/lines.rs` (`priced` only: name what you
change), `crates/world/src/view.rs` only in the functions that read an
allowance (`allowance_stands`, `under_allowance`, the over and out
sentences), `crates/world/src/owner.rs` only in `Against` and what
prints it. Builder 538G is in `view.rs` for an awarded bid carried in
the price and builder 538I is in `owner.rs` for other sentences: keep
to the functions above and name each you change. Not `derive.rs`,
`pricelist.rs`, `components.rs`.

**Checks, red first.** `crates/world/tests/call538h.rs` and
`demos/allowancefor.sh` with its `.md` by hand, on `sixteen
--assembled`: $8.00/SF on the kitchen (156.816 SF): the cabinets,
countertops and appliances stay in the price, to the cent, worked by
hand from the room's own-size lines alone (their cost less 8.00 x
156.816, with 10 % and 8 % on it, is the over); the price with the
allowance carried and with the lines carried; $30.00/SF on the living
room reads "less than the price"; a room with only own-size lines
gives the figures it gives today (name the test that shows it). Every
expectation that moves is listed with its figure before and after.
