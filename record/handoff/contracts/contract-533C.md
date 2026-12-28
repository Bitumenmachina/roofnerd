# Contract 533C: the dollars riding on a question are true (2026-12-28)

Call 533. Found by the builder's judge on b3975d51
(`record/research/judgment-builder-1228.md` findings 3, 8 and 9).
Reproduce each on the judge's cottage first (its commands are at the
foot of the notes). Read `record/handoff/cloud-builder.md` first.

**Ruled.**
1. **"No cost impact" and "no dollars" are said only where it is
   so.** The dollars riding on a value are the dollars of every line
   whose quantity or price rests on it, through whatever stands
   between (a partition's thickness moves the rooms' clear sizes and
   so their floor, base, board and paint; a roof's overhang moves its
   planes). The judge's two: a partition type's "wall thickness" said
   "no cost impact" and a taped 8 in moved the price $621.72; the
   overhang's row on the field's sheet said "no dollars" and a reading
   moved it $810.94. Where the program cannot work the dollars out it
   says "not worked out", with the reason in a few words, never "no".
   One arithmetic: `vif`, the field's sheet, the window's VIF list and
   the top bar's count read the same figure from the model.
2. **One thing listed twice says what tells the two apart** (a roof
   listed with two sums; a wall type "with floor 1" twice): the value
   asked is in the row's head ("Main roof: pitch", "Main roof:
   overhang"), or the two are one row.
3. **The field's sheet asks in a carpenter's words.** A wall's line is
   said by its length and where it is ("south wall, 31 ft 6 in"), not
   by coordinates; a roof's outline by its size; a pitch as 6:12. The
   sentence "0 of the 28 questions on the list to verify are not rows,
   and the sheet says why under its rows" is written so it can be
   read, or left out when the count is 0.

**Files.** `crates/world/src/vif.rs`, `riding.rs`, `fieldsheet.rs`,
`measured.rs`; `crates/cli/src/look.rs` for the printed list. Not
`lines.rs`, `rooms.rs`, `one_wall.rs`, `pricelist.rs`.

**Checks, red first.** `crates/world/tests/call533c.rs`: the cottage
built by the verbs; the dollars on the partition type's thickness and
on the overhang are each the difference of two prices, worked in the
test by changing the value by a stated step and reading the price (say
the step the list uses and hold to it); no row says "no cost impact"
whose value moves the price when changed. A demonstration
`demos/ridingtrue.md` and `.sh`, figures by hand.

**Does not move.** No price, no quantity. The VIF list's dollars and
order on the samples WILL move where a row said none and now has
some: list every figure before and after (the sample's "90 VIF,
$26,766.89 cost impact" is held in `demos/quietw.sh`, `quietw.md`,
`vocab4w.md`, tests of `vif`): call 495's list, every one brought with
it and listed. The job files' checksums do not move.

**Hand back** as `record/handoff/diffs/533C.diff` and `.md`.
