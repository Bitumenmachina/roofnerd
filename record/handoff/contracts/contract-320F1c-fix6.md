# Contract 320F1c-fix6: faces before their points, lines, and a thing set at a scale of 0 (call 335)

A fourth, smaller mend after the third judgment
(`research/judgment-dwg-1212c.md`, F1, F2, F3 and F6). The first of them is
a wrong size the last mend made on a road that was right before it.

## What you may touch

- `crates/bodies/src/obj.rs`, `crates/bodies/src/dwg.rs`
- tests added in `crates/bodies/tests/` and `crates/cli/tests/` (none
  removed, renamed or made easier)
- `demos/maker-shape.sh` (steps 23 to 27 added), `demos/maker-dwg.sh` (step
  51 added); the steps before them as they are

Nothing else. The pages (`demos/maker-shape.md`, `demos/maker-dwg.md`) are
the lead's: if one is wrong, say so and stop on that point.

## The check, written first

`demos/maker-shape.md` steps 23 to 27 and `demos/maker-dwg.md` step 51, by
hand, with the six made-up files beside them. Show each red on the program
as it is, then green. Everything that passes today stays: the 1,239 tests
of the five crates, `maker-dwg.sh` steps 1 to 50, `maker-shape.sh` steps 1
to 22, `dxf.sh`, `kind.sh`, and every made-up and real file's reply, word
for word, but for the six new files.

## What is ruled (call 335)

1. **Faces before their points.** The size in double width is taken over
   the points the reader's own faces use: a face may name a point written
   after it (as the reader allows: say exactly what the reader allows,
   from its source, and follow that). "Points no face uses" is counted the
   same way, so the two never disagree.
2. **The two readings are held against each other.** Where the extent in
   double width and the reader's own do not agree to what single width
   holds at that place, in any direction, that direction's size is Unknown
   with "the file's points were read two ways and do not agree". Never a
   size from one of two readings that differ. A test shows it on two
   extents that differ; no file has to.
3. **Lines are not faces.** An `l` line and a `p` point give no face, no
   size and no count of triangles. A file with no `f` face of three or
   more corners is refused in the words a file with no faces is refused in
   today.
4. **A thing set at a scale of 0.** A face or a mesh set by a block (or a
   block of blocks) at a scale of 0 in any direction is of no size as it
   stands: left out of the sizes, counted as "N face(s) of no size", no
   body.

**No expectation that is there moves.** If one would have to, stop and say
which, with the words before and after.

## How it is handed back

As text: what you changed; the red and the green of the six steps; the
tests' count; that every other file's reply is the same word for word
(say how you compared); what you saw that is not right and did not touch.

## The machine

Your own working copy and your own build folder, named by the lead in the
brief. Every cargo command through `tools/quiet.sh`. Never create, remove
or touch `/tmp/buildos-window.lock` or anything named after it. No window.
No git commit or push: the lead reads the diff and commits.
