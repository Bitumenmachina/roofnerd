# Contract 440S1d: his sheet is the request, cell for cell (2026-12-24)

Call 454 (read it whole; calls 449, 450, 451 and 453 before it). The
third judge's findings: `record/research/judgment-440s1c-1224.md`.

## The one rule

At the reading, the request is laid out again from the job for the bid's
scope, exactly as `export subcontractor` writes it (the same function;
no second layout). His sheet is set against it:

1. **The request's own cells.** Every row above the headings, the
   headings, each row's cells other than Unit price and Amount, the line
   that counts what is not in the list, and the labels of the rows he
   fills. A cell of his sheet at that row (by `Ref` for a line's row, by
   its label or its place for the others) and heading that is not the
   request's cell is unread: kept in his words with where it stands
   ("wall 1, Gypsum board, Where: NOT INCLUDED"), and it marks the bid.
   Figures are compared as figures (a quantity keeps today's own reason
   and is not said twice); words without regard to letter case or spaces
   at the ends. A column moved, and cells formatted another way, are not
   differences.
2. **The cells he fills.** Unit price, Amount and Total as today.
   Beside Bid by: one cell, kept (`by`, saved only when written); more
   are unread. Date and Good until: a date in a common written form is
   kept; anything else is unread. Includes and Excludes: his words, as
   today.
3. **Everything else that is filled** is unread, as today; and so is any
   other tab of a workbook that holds a filled cell ("tab Exclusions:"
   and its first words).
4. **`bids` prints, under every bid that has them,** his Includes, his
   Excludes and his Good until, in his words, one short line each.
5. **`show` on a bid says every reason `bids` says**, from the one
   reading (`against`), with the row-against-row figures.
6. The reply to a workbook says, once: comments on cells, page footers
   and a tab's name are not read.

`whole` (call 451) follows: a lump sum stands whole only with nothing
unread under this rule.

## Checks, written first, figures by hand, each shown red first

`demos/bids.md` then `demos/bids.sh`, points c1 to c9 after n8: c1 a
lump sum with "NOT INCLUDED" typed over one row's Where; c2 over How
sure; c3 the count line rewritten ("7 other lines, painting excluded,
are not in this list"); c4 a second Bid by row with words; c5 Good until
"price subject to material escalation"; c6 Includes "labor only" (stands
whole, and `bids` prints it under the bid); c7 a workbook whose second
tab says "Excludes painting"; c8 `show` on three marked bids gives each
reason `bids` gives; c9 the request written out and brought straight
back with only prices filled, as CSV and as a workbook, stands whole
with nothing unread (the guard). Tests beside the others, as new
functions. The model's tests of a bid build the sample once and share
it: the file's run time is said before and after.

## Does not move

Every figure and printed word of every estimate; the saved job with no
bid; b1 to n8, except where a bid unmarked today is marked by this rule,
and the list's lines for a bid that has Includes, Excludes or Good until
(point 4): list each, before and after.

## May touch

`crates/world/src/bids.rs`, `export.rs` only to share the request's
layout, `components.rs` (the bid's own types), `check.rs`,
`crates/cli/src/show.rs`, `tables_cmd.rs`; the two test files;
`demos/bids.md`, `demos/bids.sh`; `docs/SPEC.md`, `docs/using.md`.

## Runs, and the hand-back

As contract 440S1c. Under 30 lines.
