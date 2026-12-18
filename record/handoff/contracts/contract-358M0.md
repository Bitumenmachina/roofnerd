# Contract 358M0: walls drawn as solid bands are found as the walls they are

Call 358 (read it first, then `demos/bandwalls.md`, which is the check and is not
changed without asking the lead). One worker. The lead accepts on the diff, the
demonstration's lines, and the picture.

## What is wrong

`crates/plans/src/lib.rs` keeps a filled shape's edges as loose lines and forgets
that it was filled and in what shade. The finder (`crates/plans/src/drawn.rs`,
`drawn/`) pairs lines that lie alongside. On a sheet that draws its walls as solid
grey bands the walls found look nothing like the walls drawn.

## What is built, in this order

1. **The sheet and the red run, before any change to the program.**
   `demos/bandwalls.py` draws the made-up sheet of `demos/bandwalls.md` (Python 3,
   standard library, as `demos/wallruns.py` does). `demos/bandwalls.sh` brings it
   into an empty job, sets its scale, asks for its walls, checks lines b1 to b7 and
   writes b8's picture. Run it on the programs as they are
   (`PLUMBLINE_BIN=<the frozen programs>`) and keep the finder's reply as
   `demos/bandwalls-before.txt`. Line b0 says what must be red. Stop and tell the
   lead if it cannot be made red.
2. **The reader keeps a filled shape.** A page holds, beside its lines, its filled
   shapes: each one's outline in the page's units, its shade, and that it is solid
   (not a pattern). White shapes are treated as they are today. The edges stay
   lines to snap to, exactly as now: `lines`, `dashed` and `cuts` do not change for
   any file. Where a page is built in code or in a test, the new field is added
   empty and nothing else is touched.
3. **A solid band is a wall** (call 358, points 2 and 3). Shapes of one shade that
   touch or overlap are one body. A body is cut into the straight runs it is made
   of (an L is two, a T is three); a run is a wall where it is long and of even
   width and its width is a wall's thickness at the sheet's scale (the limits the
   finder already holds for a wall's thickness are used, not new ones). Runs in one
   line with a gap between them are one wall with an opening where the gap is a
   door's or a window's width and no wall turns off at the gap's ends; where walls
   turn off at both ends (a bay's mouth) they are two walls and the gap is said as
   no opening. A found wall says it was read from a filled band, Assumed, sourced
   to the sheet.
4. **Bands first, pairs after.** Where a sheet's bands make walls, the pairing is
   run only on the lines that are not a band's edges, a pair that lies on a band is
   not said twice, and a pair inside a room the bands enclose is in doubt, with the
   reason in plain words. A sheet with no solid bands is found exactly as today.
5. **The words** of `find-walls` (`crates/cli/src/found.rs`): one line more where it
   applies, saying how many walls were read from solid bands. Construction's words,
   short (CLAUDE.md, "Speak construction").
6. `README.md`: one line for the demonstration.

## What does not change

- No test, assertion, threshold or expectation of the workspace is removed, renamed
  or eased. A sheet with no filled walls gives the reply it gives today, to the
  letter: `demos/wallruns.sh`, `demos/findwalls.sh`, `demos/planwalls.sh`,
  `demos/planset.sh`, `demos/plan.sh`, `demos/dxf.sh` and `demos/scan-files.sh` pass
  unchanged.
- The saved job. If a job keeps a page's lines in it, the filled shapes are not put
  in the job: they are read again from the drawing's file. Say in the notes which
  it is.
- Hatched as standing and dashed as to come down is `PROPOSALS.md` 48 and is not
  built.
- The window (`crates/app`), beyond adding the new field where a page is built.

## Files

`crates/plans/src/lib.rs`, `crates/plans/src/drawn.rs`, `crates/plans/src/drawn/*.rs`,
`crates/plans/src/drawn_tests.rs` (tests added only), `crates/cli/src/found.rs`,
`demos/bandwalls.py`, `demos/bandwalls.sh`, `demos/bandwalls-before.txt` (new),
`README.md`; any other file only where it builds a page and must name the new
field, each one listed in the notes.

## Runs owed at hand-back

`cargo test -p plumbline-plans` (231 pass before, none moved); `cargo test -p
plumbline`; `cargo check --workspace`; `demos/bandwalls.sh` red on the old programs
and green on the new; the seven demonstrations named above; the three gates from the
repository root; `tools/portmap.sh` (say where in BIMCraft you looked for a reader
of filled walls before calling the code ours). Every cargo command through
`tools/quiet.sh`.

## The reference sheet, privately

A real plan sheet drawn this way is at `plumbline/refs/plans/addition-a.pdf` (page
1). It is a real job's: nothing of it (a name, a dimension, a coordinate, a
picture) goes into the repository, a commit or any outside request. In scratch
only: run the finder before and after on it and draw the found walls over the
sheet as a picture, before and after. The lead reads both pictures; they are the
acceptance Patrick asked for ("wall structure looks nothing like what is drawn").
Report it in counts and plain words.
