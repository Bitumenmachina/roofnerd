# Contract 319T3: three writings more of a trim line's size (call 333)

Three small mends to the reading of a trim line's size, after the third
judgment (`research/judgment-takeoff-1212c.md`, findings 1, 2 and 5).
Nothing of the takeoff's lines is touched.

## What you may touch

- `crates/world/src/trim/lay.rs`
- `crates/world/tests/call319.rs` (tests added; expectations that may
  move, below)
- `demos/structure-takeoff.sh` (points 15 to 17 added; points 1 to 14 as
  they are)

Nothing else. No quantity, price, meaning or file format moves. No test
that is there is removed, renamed or made easier. The page
`demos/structure-takeoff.md` is the lead's: if it is wrong, say so and stop
on that point.

## The check, written first

`demos/structure-takeoff.md` points 15 to 17, by hand. Show each red on the
program as it is, then green. Points 1 to 14, the 915 tests of
`plumbline-world` and `plumbline`, `demos/sixteen-trim.sh`, `demos/trim.sh`
and the sample house (its takeoff, estimate and `trim --pieces` to the
byte) stay as they are.

## What is ruled (call 333)

1. **Of three figures in a row** joined by the sign of a size (x, ×, "by")
   the first two are the size; the third is no part of a size, and the
   second and third together are never read as one. What the line then
   says is what it says of the first two alone.
2. **A figure with more written on it**, added to call 330's rule: the
   second figure followed by a comma and a digit with no space between; by
   a hyphen with spaces round it, or a space and a hyphen, and then a
   fraction; by a slash with spaces round it and a digit; by a space and a
   fraction written with spaces round its slash. Such a writing names no
   size. A comma and a space, a hyphen and a whole number, and a slash and
   a word are not more written on the figure.
3. **A whole number written before the first figure**, with a hyphen or a
   space between ("1-1/4 x 6", "1 1/4 x 6"), makes the writing no size.

**Expectations that may move** (written in call 333 first): a line that
holds a size read from the last two of three figures; "1/4x6 is not a size
this draws" for "1-1/4 x 6" moves to "the line names no size". Say which
test and line, the words before and after. If any other expectation would
have to move, stop and say so.

## How it is handed back

As text: what you changed; the red and the green of points 15 to 17; the
tests' count; that the sample house's three outputs are the same to the
byte; what you saw that is not right and did not touch.

## The machine

Your own working copy and your own build folder, named by the lead in the
brief. Every cargo command through `tools/quiet.sh`. Never create, remove
or touch `/tmp/buildos-window.lock` or anything named after it. No window.
No git commit or push: the lead reads the diff and commits.
