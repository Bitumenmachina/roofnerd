# Second judgment of piece T: how a trim line's lumber size is read (2026-12-12)

A judge that did not build the mend (contract 319T-fix, calls 326 and 328) and
did not judge the piece before, on the programs of c9e9435 frozen beside the
programs of before the mend. Seats: the finish carpenter, the siding man, the
estimator. It wrote only in its own folder and ran no build, no git and no
window. What is decided about it is call 330.

How it ran: one wall and one trim line a job (only the first priced line of a
figure on a thing is drawn): `new`, `level`, `type`, `wall`, then
`line <wall> "<words>" corner_board_length` and `trim --pieces`. For fascia,
soffit and casing, the `sixteen` house with the existing line taken off and
its own put on. No rake is drawn on that house; base and crown are not kinds
of their own.

## What held

- **Feet after a size** read as no size, in all seven forms asked ("2 x 4 ft",
  "2x4ft", "2 x 4 feet", "2 x 4 foot", "2 x 4'", "2 x 4 '", "2x4' panel"), and
  with "×", "X", "FT.", "Feet", "2 x 4 ft-long". Each draws 3 1/2 in by 3/4 in
  and says "the line names no size". The program of before drew a 2x4 on the
  first two.
- **Inches** as before: "1 x 6 in", `1x6"`, `1 x 6''`, "1 x 6 inch", "1 x 6
  in." all give 3/4 in by 5 1/2 in.
- **Feet before a size, a board's length after it, words that only begin like
  feet** are read as 1x6: "4 ft 1 x 6", "1 x 6 x 8 ft", "1x6x8'", "1 x 6, 8
  ft", "1x6 8'", "1x6 (8 ft)", "1 x 6 fir", "1 x 6 footing trim", "1x6 ftg",
  "2 x 4 ftg".
- **Second sizes** said in the order written: "1 x 4 over 1 x 8", "5/4x6 and
  5/4x4", three sizes ("also names 1x6 and 1x8"); the same size twice is said
  once; the same on fascia, soffit and casing.
- **Not drawn and named**: "1x2", "3x6", "4x12", "3/4x6", "6/4x6", "3x3" each
  say "is not a size this draws" and are drawn at the drawing size.
- **Names no size, rightly**: "4 x 13", "5 x 5", "0 x 6", "1 x 0", "1.5 x 6",
  "12 x 12", "6 x 6 post wrap", "24 x 36 window casing", "paint 2 x coats",
  "2 x", "x 6", "8 x 10 shed trim", "1 1/2 x 4", "A1x6B".
- **Marks and spacing**: "×", "X", "5/4X6", many spaces, "1x 6", "1 x6", a
  size at the start or the end. A tab is refused as a character that cannot be
  seen, which is right.
- **No money moves.** The `sixteen` house on both programs with eight priced
  lines replaced by oddly worded ones: `estimate`, `takeoff`, `lines`, `trim`
  and the estimate's CSV identical; the saved job byte for byte; `check` reads
  and saves back the same file; `trim --pieces` the same 114 lines, every
  length and place the same, only the sizes and their sources changed, as the
  page says.

## Findings (none moves a dollar)

1. **The finish carpenter, the estimator. Misleading.** A size the trade
   writes that is not drawn is not said when a drawn size is also in the
   words, wherever it stands. "1x6 over 1x2" draws the 1x6 and says nothing of
   the 1x2; "1x2 over 1x6" the same; "1x2 over 1x3" draws the 1x3 and says
   nothing of the 1x2; "1x6 1x2 1x8" ends "the line also names 1x8" and the
   1x2 is dropped; on casing, "1x4 and 1x2" the same.
2. **The finish carpenter. A size drawn that the words do not say, quoted as
   the line's own words. As before the mend.** A decimal or a fraction after
   the second figure is cut off, and a first figure is cut from its decimal:
   "1 x 6.5" and "1x6.5" draw 1x6; "2 x 4.5" draws 2x4; "1 x 6 1/2" and "1 x
   6-1/2" draw 1x6; "1 x 6/4" draws 1x6; "1 x 5/4" draws 1x5; "1.2 x 4" draws
   2x4 and "0.2 x 6" 2x6.
3. **The finish carpenter. Misleading, new with the mend.** "3/4 x 6 3/4" now
   says "3/4x6 is not a size this draws" (before: "the line names no size").
   The words say 6 3/4, not 6: finding 2's cut meeting the new sentence.
4. **The siding man. A wrong size without a word, low.** The foot mark a phone
   or a word processor types (′) is not read as feet: "2 x 4 ′" draws a 2x4.
5. **The finish carpenter. Words, low.** "1 by 6" says "the line names no
   size". "model 2x4-100" (a part number) draws a 2x4. "2x14", "4x13" and
   "5x5" name no size, as ruled.
6. **The estimator. Words.** "1x2 is not a size this draws, and a drawing size
   is in no quantity or price" is long for a line, and "is not a size this
   draws" reads like a refusal of a stock size. A line "Base 1 x 6" or "Crown
   3 x 3" on a window is priced and drawn as casing: the kind goes by the
   figure, not the word (as before).

## The judge's one line

Nothing stands in the way of accepting the mend: points 1 to 3 do what the
page says and no quantity, dollar, length, place or saved byte moved.
Findings 1 and 3 are worth a call before it is called done.
