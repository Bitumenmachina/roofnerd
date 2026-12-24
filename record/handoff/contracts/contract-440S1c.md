# Contract 440S1c: nothing on a bid goes unread in silence (2026-12-24)

Call 451's three rulings, alone (read call 451 whole; calls 449 and 450
before it). The second judge's sheets are described in
`record/research/judgment-440s1b-1222.md` (findings new 1 to 6); the
review of 2026-12-24 found the same three ways (W6 of
`record/research/review-378cd42e-1224.md`). Make your own sheets, made up.

## The three

1. **Whole is decided at the reading and kept.** A bid is a lump sum for
   the whole request only when the reading saw all of this: every row of
   the request on his sheet; each at the job's quantity and unit; nothing
   written in a price cell of any row (no figure, no word, no dash); no
   row of his own; nothing unread (point 2); nothing under Excludes
   (call 450's "none" words are nothing); a Total over one cent. The bid
   keeps that as one word of its saved form, written only when it is so.
   Only such a bid stands whole against the Estimate with nothing priced
   on a row. Any other Total with rows Not priced is marked for them, as
   call 449 point 3. A job changed after the bid came in still marks it
   through the quantities, as today.
2. **Unread is kept and marks.** A filled cell the reading has no place
   for (a row with a figure it does not know: "Grand Total", tax, a
   deduct, an alternate; a word in a price cell it does not know; a row
   of words with no figure below the rows, such as "Exclusions: painting"
   or "Note: price excludes all painting") is kept on the bid, his words
   and his figure as written, in the order of the sheet. A bid with any
   is not like for like: `bids` and `show` say "N things on his sheet not
   read:" and name six at most. Cells the request itself wrote, blank
   rows, and a column of row numbers are not unread.
3. **A Total of nothing with nothing else is nothing filled in**: refused
   in the words that refusal has today.

## Checks, written first, figures by hand, each shown red first

`demos/bids.md` then `demos/bids.sh`, points n1 to n8 after m15: n1 one
Total, half the rows deleted (marked, the count by hand); n2 one Total
and `N/A` on one row (marked); n3 one Total, every row there and
untouched (stands whole; and m14 still passes); n4 a Total and a "Grand
Total" that differ (kept, marked, both figures said by `bids`); n5 a
sales tax row and a deduct row; n6 "Exclusions: painting" in his own
words (kept, marked, said); n7 a Total of 0 alone (refused, the job byte
for byte); n8 a saved job with a whole lump sum, opened and saved again,
is byte for byte the same and still stands whole. Tests beside the
others in the two `call440.rs` files, as new functions.

## Does not move

Every figure and printed word of every estimate; the saved job with no
bid; the saved form and the list's line of any bid that is unmarked today
and is still unmarked under these rules, except the one new word of a
whole lump sum. Expectations of b1 to m15 may move only where a bid
unmarked today is marked under point 1 or 2; list each, before and after.

## May touch

`crates/world/src/bids.rs`, `components.rs` (the bid's own types),
`check.rs` (a bid's own checks), `crates/cli/src/show.rs`,
`tables_cmd.rs`; the two test files; `demos/bids.md`, `demos/bids.sh`;
`docs/SPEC.md` and `docs/using.md` where they describe a bid. Nothing
else. Not the labels and units of call 451's table: they come after.

## Runs, and the hand-back

Through `tools/quiet.sh`: the two `call440` test files, `bids`, `export`,
`lists`, the four gates; the plain house's checksums. Under 30 lines:
what changed by file, n1 to n8 with the hand figure beside the
program's, the red run, moved expectations, what is not right. The diff
against the commit named in the brief, new files included.
