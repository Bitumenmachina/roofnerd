# Contract 542G: a bid is what the bidder asked (2026-12-28)

Call 542. Found on dd061aa7 by the subcontractor's judge
(`record/research/judgment-subcontractor-1228c.md` findings 3, 4 and
5). Reproduce each first, by its commands. Read
`record/handoff/cloud-builder.md` first.

**Searched** (2026-12-28; bid leveling as the takeoff and bidding
programs' own pages describe it): bids are set on one scope to be
compared, each element marked in the base bid, excluded, an
alternate or unclear; an adjustment is entered beside the bid to
compare it and **does not change what the company submitted**; where
scope differs the bidder is asked to revise.

**Ruled.**
1. **"Their bid" is what they asked.** A row of the bidder's own,
   with a figure and not marked an alternate, is part of their price.
   Today a sheet whose rows come to $6,015.20 ($5,405.20 on our rows,
   $250.00 and $360.00 on two rows of their own) reads "their bid:
   $5,405.20, the sum of 94 rows", `award` puts $5,405.20 in the
   price, and the $610.00 is in no figure. Ruled: the bid's figure is
   $6,015.20 and is said with its parts ("their bid: $6,015.20:
   $5,405.20 on 94 rows of ours and $610.00 on 2 rows of their own");
   the comparison with our figure is still made on our rows alone and
   still reads not like for like, with the $610.00 named as theirs
   alone (calls 449 to 451 stand for the comparison); and `award`
   carries what they asked, $6,015.20, saying how much of it is on
   rows of their own that no line of ours answers. A deduct of their
   own is in, as today. An alternate is not, as today.
2. **A Total is set against every row they priced.** With rows of
   ours at $5,505.20, a row of their own at $250.00 and a Total of
   $6,000.00, the reply says "$494.80 of their Total is on no row";
   $244.80 is. Their own rows are counted before the remainder is
   said, and the bid's figure is their Total, as today.
3. **The foot of the sheet takes an alternate.** The foot has Total,
   Includes, Excludes, Bid by, Date, Good until. A row at the foot
   whose first cell is "Alternate" (or "Alt", "Add alternate",
   "Deduct alternate") with its words and a figure is read as an
   alternate, not in their bid, and said with its words and figure;
   the request the program writes has one empty "Alternate" row at
   the foot so a bidder sees where it goes. Say in your hand-back
   exactly what was added to the written request (it is a file other
   people fill: one row, no column).
4. **No stray marks.** "row 101: hose bibb: :" and "add: ,
   $1,200.00" (an empty cell printed between marks) are said without
   the empty part.
5. **A change's cost is said so it cannot be read backwards.**
   `compare` on a removal: "job cost with it $394,699.67, without
   $394,705.37", where "it" is the change and a reader takes it for
   the pipe. Ruled, for every change `compare` and `take` price: "job
   cost $394,705.37 now, $394,699.67 with this taken".

**Files.** `crates/world/src/bids.rs`, `crates/world/src/export.rs`
only where the request's foot is written, `crates/cli/src/
tables_cmd.rs` only where a bid's reply is printed,
`crates/world/src/copyback.rs` and `crates/world/src/view.rs` only
the one sentence of point 5 (another contract changes the counts of
open ends and unpriced things in `copyback.rs`: leave them). Not
`view/awarded.rs` beyond the figure an award carries, `lines.rs`,
`tables/`, `joints.rs`.

**Checks, red first.** `crates/world/tests/call542g.rs` and
`demos/bidasked.sh` with `demos/bidasked.md` worked by hand: the
judge's sheet (their bid $6,015.20 with its parts; awarded, the job
cost moves by $6,015.20 less our figure for the rows it carries,
worked by hand, and the price by that times the markups; declined,
back to the cent); the Total of $6,000.00 ($244.80 on no row); a
deduct row of their own; an alternate at the foot and one in the
Where column (both read, neither in the bid, no stray mark); a sheet
with no row of their own reads as today; the removal's sentence.
Every test and demonstration that checks "the sum of" or "of their
own" is searched (call 495's list) and each moved expectation is
listed with the old words and the new. The two samples save byte for
byte as before.
