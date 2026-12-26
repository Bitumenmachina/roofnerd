# Contract 499Y: what a copy carries (2026-12-26)

Held until contract 499C is in (one file, `copyback.rs`).

The job's file is sent to a party and comes back (call 379). A judge
found that a copy made for a yard holds the builder's unit costs,
overhead, profit and price, and the other yards' quotes, line by line,
and that `copy` says nothing of it. To show one supplier's or
subcontractor's price to its competitor is bid shopping (the joint
statement of AGC, ASA and ASC, 1995; ASPE's code of ethics): call 499
rules that a copy made for a party carries none of that unless the
builder asks.

Read `record/handoff/cloud-builder.md` first, then
`record/research/judgment-parties-1226.md` finding 8, calls 379, 469,
470, 474 and 499 in `record/DECISIONS.md`, `docs/SPEC.md` on the saved
job, `demos/copyback.md`, and `crates/world/src/copyback.rs` as 499C
left it. Your files: `copyback.rs`, the `copy`, `compare` and `take`
arms at the command line, tests in files of their own
(`call499y.rs` in world and cli), a new `demos/copycarries.sh` and
`.md` with its figures by hand, and one row in `demos/README.md`.

**The saved job's format does not change.** A copy is a job file as
any other and opens in the program as one; what differs is what is in
it. Old copies still compare and are taken as now.

1. **What goes, by default.** Everything drawn and counted: every
   thing, its sizes, its lines with their names, quantities, units,
   materials and waste, the tables of items, shapes and assemblies,
   mounting heights, the clashes and what is to verify. What does not
   go: unit costs and labor rates on lines, crews' rates, allowances'
   dollars, overhead and profit, price lists and every supplier's
   prices, bids received. A line in the copy reads as a line with no
   price (Unknown, the source saying the builder kept it), so the
   party sees a takeoff, not an estimate. The party's own earlier
   prices, where the copy is made for a supplier or subcontractor the
   job already holds prices or a bid from, by that name, do go: they
   are that party's.

2. **`copy` says what went and what did not**, in three or four lines:
   how many things and lines, and "no costs, no markup, no other
   party's prices" or what the builder chose to send.

3. **The builder may send more, by saying so.** `--with costs` sends
   the builder's unit costs and rates; `--with price` sends overhead,
   profit and the price as well. No word sends another supplier's
   prices or another party's bid: that is not offered. A copy for the
   homeowner or the architect takes the same words. The words of the
   flag are yours to set right if the surveys in `record/research/`
   give the trade's own ("priced" and "unpriced" copies of a takeoff
   are common words); say which you used and from where.

4. **Coming back.** `compare` and `take` match the copy to the priced
   job as contract 499C's rows do. A price the builder kept is not a
   change: nothing is listed as "price removed", and `take --all`
   leaves the job's costs, markup, price lists and bids exactly as
   they were. A price the party typed on a line of an unpriced copy
   is that party's price: it is listed as such, by the party's name,
   and taken as a supplier's or subcontractor's price is taken, never
   over the builder's own figure without a word. After `take --all`
   of an untouched unpriced copy the job's bytes are as they were.

5. **The demonstration.** A made-up job with two yards' prices, a bid
   and a markup; a copy for one yard; by a plain search of the copy's
   file, the other yard's name and prices, the bid, the builder's unit
   costs, the overhead and the profit are not in it, and the first
   yard's own prices are; the yard changes one quantity and prices one
   line; `compare` lists exactly those two; `take --all`; the job's
   cost by hand. Then `--with costs` and `--with price`, each searched
   the same way.

Each point is a test first, red on the tip. No figure of the sample
house moves. Never weaken the client-data or egress gates; nothing
here opens a connection.

Hand back by `record/handoff/cloud-builder.md`.
