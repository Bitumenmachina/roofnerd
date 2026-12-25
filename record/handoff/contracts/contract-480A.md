# Contract 480A: an allowance never puts a wrong figure in a price unsaid (2026-12-25)

Call 480, points 1 to 11, in that order of weight. Base: the branch's
tip (462A and 462R are on it). Read `record/handoff/cloud-builder.md`,
`record/research/judgment-allowance-1225.md` whole (its setup and each
finding's commands are the checks' recipes), calls 462, 464 part B,
476 and 480, and `docs/SPEC.md` 5.7.

**May touch:** `crates/world/src` (the allowance, what is counted
twice, the estimate, the price, the written sheets, the prior
estimate, the owner's rows), `crates/cli/src`, `crates/sheets`,
`docs/SPEC.md`, `docs/using.md`, `demos/`. Not the window
(`crates/app`). The saved job keeps its form; if a point needs it
changed, stop and say so with what `docs/SPEC.md` has.

**The rule that governs every point** (flag, never fabricate): nothing
is taken out of a total silently and nothing is counted twice
silently. What may be the same work twice is named, with its dollars,
and left for the estimator to take off; only what a ruling says is in
no total (point 2) leaves it, and the reply says so.

**Checks first, red first**, in `demos/allowsaid.md` and `.sh`, from an
empty job on the command line, every figure by hand first, one section
a point, using the judge's recipes (W1, ROOF, BOX) with your own
made-up numbers:
1. Oak on the floor and on the room over it: named counted twice on
   the estimate, the price and in the reply; floor at an allowance and
   room by lines, and the reverse, and both at allowances: named.
2. An allowance of $24/SF on a 180 SF wall, then `mark demolish`, and
   again with `existing`: job cost 0.00 for it, said in the reply with
   $4,320.00, listed as left out, absent from the proposal; with lines
   under it and `--keep`: "kept, in no total".
3. The same roof drawn twice: refused, in a floor's words.
4. Hip to gable and back with $10 on each plane: the reply names the
   plane's allowance that went, the dollars, the job cost before and
   after, and the new plane as not priced.
5. Planes at $10 and a roof line typed 10.73 SQ at $450: named.
6. For points 1 and 5: the word is in the reply that causes it, in the
   CSV, the workbook and the PM's sheet; `proposal` and `export page
   --for owner` reply to the builder that the price counts something
   twice, and the owner's page itself does not say it.
7. Floor at an allowance, room by lines: the workbook out, brought
   back as a prior estimate, compared: the same total, no difference;
   and the CSV the same.
8. A wall with a material at two yards and an allowance: the
   side-by-side shows both yards under "not in the price".
9. `show` on that wall says which carries; `price`'s allowances are
   the estimate's.
10. A light fixture set down three times with an allowance of $450:
   $1,350.00, Assumed, on the estimate under Allowances and on the
   owner's page by what it buys.
11. One check each for the smaller points.

Then `cargo test` for world, cli, sheets and ifc; `demos/carry.sh`,
`allowance.sh`, `rooftwice.sh`, `roofwhole.sh`, `proposal.sh`,
`page.sh`, `firm.sh`, `recalc.sh`, every demonstration that holds a
checksum (`grep -l sha256 demos/*.sh`), the four gates.

**Does not move:** either sample's checksum or printed estimate (say
if one does, with the lines: then it is the lead's). An expectation of
an existing test or script moves only where a point above says the
words or the figure change; list each, old and new, against its point.

Hand back as `cloud-builder.md` says: `record/handoff/diffs/480A.diff`
and `480A.md`, first line `Hand-back, not applied: contract 480A`,
then ten lines to the lead. Say plainly what is not done.
