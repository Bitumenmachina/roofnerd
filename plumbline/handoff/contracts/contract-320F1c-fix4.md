# Contract 320F1c-fix4: the DWG reader's words (call 327)

The judge's words, each ruled as a sentence in `DECISIONS.md` call 327. Do
not mend a sentence that is not named here, and do not reword one that is.

## What you may touch

- `crates/bodies/src/dwg.rs`, `crates/bodies/src/lib.rs`,
  `crates/bodies/tests/dwg.rs`
- `crates/files/src/body.rs`, `crates/files/src/kind.rs`,
  `crates/files/src/bring.rs` (the maker's-model branch only), and a test
  beside them in `crates/files/tests/` or `crates/cli/tests/makerdwg.rs`
- `crates/plans/src/dxf.rs`: the one sentence of `closed_format` for a DWG
- `demos/maker-dwg.sh` (steps 36 to 45 added; steps 1 to 35 as they are)
- `demos/dxf.sh` step 6: the three lines that hold the old DWG sentence
- `crates/cli/tests/makershape.rs` and `demos/maker-shape.sh`: read only,
  they must stay green as written (point 12 says why they do)

Nothing else. No number, meaning, file format or expectation of any other
part moves. No test that is there is removed, renamed or made easier. Two
expectations move, both named in call 327 and nowhere else: the Release 12
line of `crates/bodies/tests/dwg.rs` (point 4) and `demos/dxf.sh` step 6
(point 3). If another test or step holds a sentence this contract changes,
stop on that point and name it in your report; the lead moves it or does
not. The page `demos/maker-dwg.md` and the files in `demos/maker-dwg/` are
the lead's: if the page is wrong, say so and stop on that point.

## The check, written first

`demos/maker-dwg.md`, section "The words (call 327)", steps 36 to 45, with
nine files in `demos/maker-dwg/` and two the script makes. The lead read
today's sentence for each on the mended program of fix3; each step says it
after "Today". Write the script's steps, show them red, mend, show them
green. Steps 1 to 35 reply word for word as before, and the 207 tests of
the three crates stay green and unchanged but for the one line of point 4.

## What is ruled (the numbers are call 327's)

1. A file that begins as a DWG does (`written_as_dwg`) is a DWG under any
   ending and under none: `kind` says of it what it says of a `.dwg`, and
   `import maker-model` reads it as one. `kind` opens a file whose ending
   it does not know only to read its first six bytes; a file that cannot be
   opened or is shorter is answered as today.
2. `kind` of a DWG saved before Release 13 is refused in the import's
   sentence of point 4. `kind` reads no further than how the file begins: a
   drawing with no body and a file cut short stay "a maker's model".
3. `closed_format` for a DWG: "{name} is an AutoCAD drawing (DWG, AutoCAD
   2004). To trace over it, save it as a DXF in the CAD program (Save As,
   DXF) and bring that in". The year in brackets as today; a file only
   named `.dwg` keeps "(DWG)". `demos/dxf.sh` step 6 holds the new words
   in its three lines ("To trace over it, save it as a DXF" where it held
   "DWG is a closed format").
4. A DWG saved before Release 13: "the file is a DWG saved before AutoCAD
   Release 13, which is not read: save it as AutoCAD 2004 or later". A code
   the reader does not know at all keeps today's sentence.
5. Nothing in model space and at least one layout sheet: "nothing is in
   model space (1 layout sheet left out): put the body in model space in
   the CAD program and save" (2 layout sheets). With no sheet: today's
   sentence.
6. A drawing with no body in model space and a layout sheet: today's
   sentence, then " (1 layout sheet left out)".
7. A thing hidden in the CAD program (its own mark, not its layer) is
   counted apart and said "left out, hidden: 1 face" (2 faces; 1 block).
   What a layer leaves out keeps "left out, on layers not shown". Where
   every body is hidden or on such layers the refusal of call 322 stays,
   and names each list it has.
8. A mesh with no points is left out and said with the faces of no size:
   "left out of its sizes: 1 mesh of no size" (2 meshes of no size). No
   size goes Unknown for it. If it is the only thing in the file, the file
   is refused as today's "nothing in the file was read".
9. In a file where a mesh is not vouched for (AutoCAD 2000 or earlier):
   "1 mesh, not vouched for" (2 meshes, not vouched for) where the reply
   said "1 mesh read". In a later file the line is as today.
10. Where what is not read is only damaged parts of the file, the reason
    ends "save it again from the program that made it". With a thing of a
    kind not read beside it (a solid), today's advice stays.
11. Yards, decimetres and US survey feet are read: a yard 36 in, a
    decimetre 100/25.4 in, a US survey foot 12.000024 in, the figures of
    `units_of` in `crates/plans/src/dxf.rs` (Autodesk's table). A test
    holds the two readers to one figure for each unit both read (put it
    where both crates are seen; `crates/cli/tests/makerdwg.rs` sees both).
    The source of a size says the unit as the file states it: "the file
    states yards", "the file states decimetres", "the file states US
    survey feet". `--unit` takes what it takes today and no more. The
    other units stay not read, in today's words.
12. Where a body's extent in a direction is more than nothing and rounds
    to nothing at the four places sizes are held at: Unknown, "its body is
    under 0.0001 in in that direction (the file's x)". An extent of
    nothing stays "flat in that direction". This is on the road every
    model file takes; `makershape.rs` and `maker-shape.sh` hold "flat" for
    a body that is flat and must pass as written.

## How it is handed back

As text: what you changed, file by file; the red run and the green run of
steps 36 to 45; that steps 1 to 35 reply as before (compare the outputs);
the tests' count; `demos/dxf.sh`, `demos/maker-shape.sh` and
`demos/kind.sh` run (the lead's brief says how the plans example is
built); the gates, `tools/licenses.sh`, `tools/portmap.sh`; any test or
step you found holding a changed sentence and did not move; what you saw
that is not right and did not touch.
