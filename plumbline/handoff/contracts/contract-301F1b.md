# Contract 301F1b: a maker's OBJ or STEP model imported as an item

Lane F, the piece after the trial (call 307). The command line and the model's
side only; the window's entry is a later piece. A maker's model is imported as
an item today from IFC alone (call 214, `crates/ifc/src/maker.rs`, `import
maker-model`). This piece gives the same door to an OBJ file and to a STEP file
that is not an IFC model. The saved job's format does not change; no number of
the sample house moves; no test's expectation moves.

Read first: `CLAUDE.md` (the fixed rules: permissive licences only; flag,
never fabricate; one arithmetic for one number), `DECISIONS.md` calls 214 (the
design this follows, clause by clause), 302 and 308, `demos/maker-shape.md`
(the demonstration: every reply, with its figures worked by hand),
`demos/maker-model.sh` (the form a demonstration of this door has),
`research/trial-makers-files-1211.md` (what each reader gave on makers' own
files, and the calls used: the trial's source is in the scratch folder the
brief names).

## What is built

1. **A crate of its own for reading a body**, `crates/bodies` (package
   `plumbline-bodies`): from an OBJ file by `tobj` 4.0.5, from a STEP file by
   `monstertruck-io` 0.4.3 (feature `step`) with `monstertruck-meshing`,
   `-topology` and `-mesh` as the trial used them. It gives the extent of the
   body along the file's three axes in the file's own numbers, the unit the
   file states (STEP: its length unit; OBJ: none), counts of what was read
   (triangles; solids and faces), and the reader's own words where it fails.
   It never tries a second reading. Versions are pinned as in the trial. Every
   crate it links passes `tools/licenses.sh`.
2. **A limit on the reader** (call 302): the reading runs apart from the
   program's own memory, with a limit on time (60 s) and on memory (2 GB), and
   a reader stopped at a limit is said in one line that names the limit. How
   it is run apart is the builder's choice among what the standard library and
   a permissive crate give; a test in the crate proves a stopped reader is
   said so (with the limit set small for the test).
3. **What a file is said to be** (`crates/files/src/kind.rs`): a file ending
   `.obj`, and a file ending `.step` or `.stp` or written the way a STEP file
   is whose schema is not IFC, is "a maker's model". An IFC file is said to be
   what it is said to be today.
4. **The door** (`import maker-model <job> <file>`, `crates/cli`,
   `crates/files/src/bring.rs`): for these two kinds it takes `--as fixture |
   equipment | furnishing` (needed: without it the file is refused, the reply
   of step 4 of the page), `--unit in | ft | mm | cm | m` (OBJ only; refused
   with a reason on a file that states its unit), `--up y` (the file stands on
   y: across x, up y, front to back z; without it across x, front to back y,
   up z, and the reply says which was taken), `--name "<name>"` (without it
   the file's name less its ending).
5. **The item** is made by the road call 214 uses (the item table's own
   import), so that an item from OBJ or STEP is in the saved job exactly what
   an item from an IFC maker's model is: its three sizes Assumed, each source
   naming the file and "the extent of its body" (and, where the person said
   the unit, that the unit was said by the person and not by the file); with
   no unit, the three sizes Unknown, saying why; maker and model Unknown, "not
   said in the model"; no connection rows. The reply says what
   `demos/maker-shape.md` gives for each step.
6. **Not in this piece**: DWG (call 307: after a made-up DWG can be written
   for its demonstration); a Revit family; the body kept as the item's shape
   (F3); the window.

## The check

`demos/maker-shape.sh`, written to `demos/maker-shape.md` step by step and
figure by figure, in the form of `demos/maker-model.sh`; named in `README.md`
and in `tools/check.sh` wherever the command-line demonstrations are listed.
It is seen red on steps 1, 2, 3, 5, 6 with the program as it is before the
piece. Tests in the new crate for each reader on the made-up files (the extent
to 0.01 of the file's unit, the counts, the unit, the broken file's refusal).
`cargo test --workspace` passes with no test removed, renamed or eased;
`tools/portmap.sh`, `tools/licenses.sh` and the three gates pass. If a length
is shown otherwise than the page's "shown" column says, the difference is
reported with the program's own rule for showing a length, and no expectation
is changed to fit.

## The machine's rules

The work is done in the worker's own copy of the tree. Every cargo command and
every run of a demonstration goes through `tools/quiet.sh` (the main tree's:
`/home/user/roofnerd/plumbline/tools/quiet.sh`), with the target folder the
brief names and `--offline` once the new crates are fetched: timed window runs
are going on this machine and nothing heavy runs beside one. No window is
opened. Nothing is committed or pushed. Nothing of a maker's is copied into
the tree: the made-up files of `demos/maker-shape/` are the only models in it.

## The report

Files changed and added; what was run and what it showed (the red run, the
green run, the workspace's tests by count, each gate); the crates added with
their licences as `tools/licenses.sh` prints them; how the reader is run apart
and its limits; any reply that differs from the page, with the reason; where
the patch of the whole change lies (the brief names the file).
