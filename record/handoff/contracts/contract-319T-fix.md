# Contract 319T-fix: how a lumber size is read (call 326, points 1 to 3)

Three small mends to the reading of a trim line's size. Nothing of the
takeoff's lines is touched.

## What you may touch

- `crates/world/src/trim/lay.rs`
- `crates/world/tests/call319.rs` (tests added; none there is changed)
- `demos/structure-takeoff.sh` (points 8 to 10 added; points 1 to 7 as they
  are)

Nothing else. No quantity, price, meaning, file format or expectation
moves. No test that is there is removed, renamed or made easier. The page
`demos/structure-takeoff.md` is the lead's: if it is wrong, say so and stop
on that point.

## The check, written first

`demos/structure-takeoff.md` points 8 to 10, by hand. Show each red on the
program as it is, then green. Points 1 to 7, the 905 tests of
`plumbline-world` and `plumbline`, `demos/sixteen-trim.sh`, `demos/trim.sh`
and the sample house (880d9fd3c364b5f7; its takeoff, estimate and `trim
--pieces` to the byte) stay as they are.

## What is ruled

1. A size with feet after its second figure ("ft", "feet", "foot", or the
   mark `'`, with or without a space before it) is not a lumber size: the
   words name no size, written "2 x 4 ft" or "2x4 ft". Inches after it are
   read as today.
2. Where the words hold more than one lumber size, the first is drawn as
   today and the piece's source ends "; the line also names 5/4x6" (each
   other size, in the short form, in the order written, joined by "and").
3. Where the words hold no size that is drawn and do hold something
   written as one (figure, x, figure; the first 4 or less, the second 12 or
   less; not followed by feet), the piece says "1x2 is not a size this
   draws" in place of "the line names no size" (the first such, in the
   short form). The table of sizes drawn is not added to.

## How it is handed back

As text: what you changed; the red and the green of points 8 to 10; the
tests' count; that the sample house's three outputs are the same to the
byte; what you saw that is not right and did not touch.
