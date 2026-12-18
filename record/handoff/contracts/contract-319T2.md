# Contract 319T2: every size the words name (call 330, points 1 to 4)

Four small mends to the reading of a trim line's size, after the second
judgment (`research/judgment-takeoff-1212b.md`). Nothing of the takeoff's
lines is touched.

## What you may touch

- `crates/world/src/trim/lay.rs`
- `crates/world/tests/call319.rs` (tests added; one expectation may move,
  below)
- `demos/structure-takeoff.sh` (points 11 to 14 added; points 1 to 10 as
  they are)

Nothing else. No quantity, price, meaning or file format moves. No test
that is there is removed, renamed or made easier. The page
`demos/structure-takeoff.md` is the lead's: if it is wrong, say so and stop
on that point.

## The check, written first

`demos/structure-takeoff.md` points 11 to 14, by hand. Show each red on the
program as it is, then green. Points 1 to 10, the 909 tests of
`plumbline-world` and `plumbline`, `demos/sixteen-trim.sh`, `demos/trim.sh`
and the sample house (its takeoff, estimate and `trim --pieces` to the
byte) stay as they are.

## What is ruled (call 330)

1. **Every size the words name is said.** The first size that is drawn is
   drawn, as today. Every other size written as lumber is (drawn or not; the
   rule of call 326, point 3, says which are) is named after "; the line
   also names", in the short form, in the order written, each once, joined
   by "and". Where none is drawn, the first is named by "... is not a size
   this draws" as today and the others after "; the line also names".
2. **A figure with more written on it is not a lumber size**: the second
   figure followed by a point and a digit, by a slash and a digit, or by a
   space or a hyphen and a fraction (digits, slash, digits); the first
   figure with a digit and a point straight before it. Such a writing names
   no size (it is not drawn from and not named). A full stop after the
   second figure is not a decimal.
3. **The marks a phone types**: U+2032 and U+2019 after a size are feet
   (as `'` is); U+2033 and U+201D are inches (as `"` is).
4. **"by" between two figures is x**, in any case, with spaces round it:
   "1 by 6", "5/4 by 6". Feet after it as point 8 has it.

**The one expectation that may move** (it is written here first): a test
that holds "1 x 5/4" or another writing of point 2 as a drawn size moves to
"the line names no size". Say which test and line, the words before and
after. If any other expectation would have to move, stop and say so.

## How it is handed back

As text: what you changed; the red and the green of points 11 to 14; the
tests' count; that the sample house's three outputs are the same to the
byte; what you saw that is not right and did not touch.

## The machine

Your own working copy and your own build folder, named by the lead in the
brief. Every cargo command through `tools/quiet.sh`. Never create, remove
or touch `/tmp/buildos-window.lock` or anything named after it. No window.
No git commit or push: the lead reads the diff and commits.
