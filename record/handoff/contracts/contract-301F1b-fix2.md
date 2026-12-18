# Contract 301F1b-fix2: what the second judge found in the OBJ and STEP import

`research/judgment-makershape-1211b.md` (no finding that blocks; two that
should be fixed, ten small), ruled in `DECISIONS.md` call 312. The page is
`demos/maker-shape.md`, steps 14 to 18, written first: do not edit it. Same
rules as `contract-301F1b.md` and `contract-301F1b-fix.md`.

## Files you may touch

`crates/bodies/**`, `crates/files/src/body.rs`, `crates/files/src/bring.rs`,
`crates/files/tests/kind.rs`, `crates/cli/tests/makershape.rs`,
`demos/maker-shape.sh`, one new made-up file
`demos/maker-shape/hinge-leaf-m.step`. Nothing else. No test is removed,
renamed or made easier; an expected string of your own earlier tests moves
only where a point below changes the words, and you list each.

## What is built

1. **N1. Every length unit a context lists is followed.** One context that
   lists two length units that differ leaves the three sizes Unknown, the
   reply saying the file names two different length units and naming both, as
   two contexts do today. Two that are the same unit are one. Step 14.
2. **N4. The three bytes a Windows editor writes first (EF BB BF) are not
   part of the file**: an OBJ file and a STEP file read the same with them as
   without. Step 15. `kind` says the same of both.
3. **N5. A point's fourth number is not used.** In an OBJ file it is a weight
   for curves; a face does not use it. The point is read as its first three
   numbers, and where any point carries a fourth number that is not 1 the
   reply says how many do and that the weight is not used. Numbers after the
   third on a point's line (a colour, with or without a fourth) are not read
   and do not refuse the file. Step 16.
4. **N8. A STEP file's curves are read to within 0.1 mm of the thing,
   whatever unit the file states**: the reader is given 0.1 mm in the file's
   own unit. Each size's source says "curves read to within 0.1 mm". A file
   whose unit is not read has no sizes, as now. New made-up file
   `hinge-leaf-m.step`: `hinge-leaf.step` stated in metres, every length a
   thousandth. Step 17.
5. **N7. A file whose ending is obj, step or stp and which is not written as
   its ending says is refused by `import` in the words `kind` gives it**, and
   is never sent down the IFC road. Step 18.
6. **N2.** A unit named INCHES or FEET is the inch or the foot, checked
   against its measure as INCH and FOOT are.
7. **N3.** A context that lists no length unit, in a file that states none,
   is a file that states no unit: the reply says so and `--unit` is taken, as
   for an OBJ file. A context that names a unit that is not in the file
   stays as it is ("could not be found").
8. **N6.** `--unit` and `--up` take their word in any letter case, and
   `--unit` takes inch, inches, foot, feet beside in and ft.
9. **N9.** A body more than a job can hold (1,000,000 ft) in the unit read
   or said is refused naming the file, saying its body is that large in that
   unit and to check the unit.

Left, by call 312: N10 (the reader's words in brackets: the command line's
pass of words, V5), N11 (a point called flat), N0 (the judge's brief).

## Checks, each seen red on the program of before

A test for each of 1 to 9 in `crates/bodies/tests/` or
`crates/cli/tests/makershape.rs`; steps 14 to 18 in `demos/maker-shape.sh`.
"Before" is `/tmp/claude-0/-home-user-roofnerd/ca6a484f-c0e5-523e-99ce-c9d574b09f03/scratchpad/312/bin/plumbline`
for the script (`PLUMBLINE_BIN` names its folder) and your tests run before
your change for the rest. Say which were red.

## The machine

Every cargo command through `tools/quiet.sh`, with
`CARGO_TARGET_DIR=/tmp/claude-0/-home-user-roofnerd/ca6a484f-c0e5-523e-99ce-c9d574b09f03/scratchpad/tgt-mine CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_NET_OFFLINE=true`,
one package a call (`-p plumbline-bodies`, `-p plumbline-files`,
`-p plumbline`), never the whole workspace and never `plumbline-app`. Window
demonstrations are running: a call waits its turn, and that is right. Never
touch `/tmp/buildos-window.lock` or anything beside it. Delete nothing in
the shared build folder. No commit, no push: leave the work in your working
copy and write your report to
`/tmp/claude-0/-home-user-roofnerd/ca6a484f-c0e5-523e-99ce-c9d574b09f03/scratchpad/312/fix2-report.md`
with a patch of it at `.../312/fix2.diff` (`git diff` with new files
included). No real maker's file enters the repository; made-up numbers only.
