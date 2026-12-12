# Contract 320F1c-fix5: what the second judge found (call 331)

A third, smaller mend of the maker's-model readers. Part A is the DWG
reader's (the page `demos/maker-dwg.md`, steps 46 to 50); part B is one
number's width on the OBJ road (`demos/maker-shape.md`, step 22). Read
`research/judgment-dwg-1212b.md` and `DECISIONS.md` call 331 first.

## What you may touch

- `crates/bodies/src/dwg.rs`, `lib.rs`, `obj.rs`, `crates/bodies/Cargo.toml`
  (part B's one feature of the OBJ library, nothing else)
- `crates/files/src/kind.rs`, `body.rs`, `bring.rs`
- `crates/plans/src/dxf.rs` (the DWG sentence of `closed_format` only)
- tests added in `crates/bodies/tests/`, `crates/files/tests/`,
  `crates/cli/tests/makerdwg.rs`
- `demos/maker-dwg.sh` (steps 46 to 50 added), `demos/maker-shape.sh` (step
  22 added), and the expectations named below

Nothing else. No test that is there is removed, renamed or made easier. No
size any step of either page gives today moves. The pages are the lead's:
if one is wrong, say so and stop on that point.

## Part A: the DWG reader (call 331, points 2 to 5)

1. **A face is of no size as it stands in the model**, after every block it
   is in is set (scale, turn, place): step 46. It is left out of the sizes
   and of the count of bodies and said by "left out of its sizes: 1 face of
   no size", as a loose one is.
2. **A mesh set more than once is a body each time** (a block set twice, a
   row or a grid of a block): step 47. The count of bodies and the "box
   round all of them" line follow what stands in the model.
3. **A mesh with a face that names a point it does not hold is a damaged
   part** (call 327, point 10's sentence; no size is given from the file):
   step 48.
4. **`kind` says of every DWG the reader refuses by its first six bytes
   what the import says** (a year not read, as well as before Release 13),
   **and the year advised is 2004** in every sentence: step 49.
5. **The plan's road** (`closed_format`) asks the same question of the
   first bytes as `kind` (a file named `.dwg` that is not written as one is
   "not what its ending says: it is not written as a DWG file"), names a
   year as the reader does ("Release 13", "Release 14"), and says "(DWG,
   before Release 13)" in place of a code: step 50.

## Part B: the OBJ road (call 331, point 1)

6. **A point of an OBJ file is kept in double width from the file to the
   size** (the library's `use_f64` feature, or a reading that never passes
   through single width): step 22. Say what you did and that no other
   step's size moved. If the library's feature changes anything else it
   reads, stop and say so.

## Expectations that may move (written here first, and in call 331)

- A test or a demonstration line that holds "save it as AutoCAD 2000 or
  later" moves to "2004".
- `demos/dxf.sh` step 6 and tests of `crates/plans` that hold "AutoCAD
  R13", "AutoCAD R14" or "(DWG, version AC...)" in the DWG sentence move to
  "Release 13", "Release 14", "(DWG, before Release 13)".

List each (file, line, before, after). If any other expectation would have
to move, stop and say so.

## The check

Steps 46 to 50 and step 22 red on the programs of before
(the folder the lead names), then green. `cargo test --no-fail-fast -p
plumbline-bodies -p plumbline-files -p plumbline -p plumbline-plans`
green. `demos/maker-dwg.sh` (50 steps), `demos/maker-shape.sh` (22),
`demos/dxf.sh`, `demos/kind.sh` on your build. The real files in scratch:
no size changed (say the count). The three gates, `tools/licenses.sh`.

## How it is handed back

As text: each file changed; the red and the green; the counts; each
expectation moved; what you saw that is not right and did not touch. No git
commit or push.

## The machine

Your own working copy and build folder, named in the brief. Every cargo
command through `tools/quiet.sh`. Never create, remove or touch
`/tmp/buildos-window.lock` or anything named after it. No window.
