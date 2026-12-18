# Contract 320F1c: a maker's DWG model imported as an item

Lane F, piece F1c (designed in call 320). The demonstration is written:
`demos/maker-dwg.md`, with its figures worked by hand and its files in
`demos/maker-dwg/`. Read it first, then `CLAUDE.md`, the trial
(`research/trial-dwg-1211.md`), `demos/maker-shape.md`, and calls 302, 307,
310, 312, 314, 316 and 320 in `DECISIONS.md` (`DECISIONS-index.md` finds a
call). The OBJ and STEP import is the pattern: this piece adds a third kind
of file to it and changes nothing of the two that are there.

## What is built

1. **The reader** (`crates/bodies`): `Format::Dwg`, read by `cadkit-dwg`
   0.5.8 (MIT OR Apache-2.0; it is in the machine's cargo registry from the
   trial, and every build here is offline) in the process that runs apart
   under the limits OBJ and STEP run under. The trial's program
   (`<scratch>/f1c/trial/`) shows the calls. It gives a `Body` as the two
   readers do:
   - **the model only**: what stands on a sheet for printing (a layout) is
     not read into the extent, and how many sheets held something is
     counted for the reply;
   - **what is a body**: a 3D face, a mesh of faces, and a block set in the
     model that holds either (a block in a block too). **The extent is of
     the bodies' points alone**, each moved as the drawing program moves
     it: the block's place, scale, turn and tilt (the page has AutoCAD's
     rule for a tilted block and a file's figures for each). **The
     reader's own box is not used**: it takes in lines, circles and texts
     (`box-with-notes.dwg`: 60 x 60 x 50 for a body 24 x 18 x 34.5). If the
     crate gives a block's placement as a matrix, use it; if you work it
     out, the four block files are its proof. Lines, arcs, circles,
     polylines, texts, dimensions, hatches, points and the like are
     counted by kind for the reply and left out;
   - **the unit** the file states: inches, feet, millimetres, centimetres,
     metres. No unit stated is `None`, as an OBJ file. Any other unit the
     file states is carried in `unit_unread` in words a person reads;
   - **what the reader names and does not read** is one of two things
     (the page's paragraph). **Could be part of the body**: 3DSOLID,
     REGION, BODY, every SURFACE kind, MESH, and any unknown kind not on
     the list of notes: where there is one, the body has no extent to give
     (the fields the two readers already use for "not to be vouched for")
     and the kind is carried for the reply. **A note**: ATTDEF, ATTRIB,
     SHAPE, ACAD_TABLE, OLE2FRAME, MLINE, RAY, XLINE, TOLERANCE, VIEWPORT,
     IMAGE, WIPEOUT: counted with the lines and left out. The list of
     notes is a table in one place, with this sentence over it;
   - **a mesh in a file saved as AutoCAD 2000 (AC1015)** is not vouched
     for: no extent, and the reason carried for the reply (page, step 12);
   - **lines, arcs, circles, text and no body at all**: an error in one
     line that says it is a drawing, not a model, with the count by kind
     (page, step 13);
   - **nothing read**: an error in one line;
   - **a file the reader refuses** (cut short, damaged, a year it does not
     read): one plain line, the reader's own words after it in brackets, no
     name of a crate.
   - the year the file was saved in, in AutoCAD's own name for it (AC1015:
     2000; AC1018: 2004; AC1021: 2007; AC1024: 2010; AC1027: 2013; AC1032:
     2018), for the reply.
2. **What a file is said to be** (`crates/files/src/kind.rs`): a `.dwg`
   whose first bytes are a DWG's ("AC10" and two digits) is "a maker's
   model"; a `.dwg` whose first bytes are not is "the file is not what its
   ending says", in the words that sentence has today.
3. **The import** (`crates/files/src/body.rs`, `crates/cli`): `import
   maker-model <job> <file>.dwg` with the flags OBJ and STEP take, each
   meaning what it means for a STEP file. Every reply is made of the
   sentences that are there today wherever one fits (the file states its
   unit; `--unit` on a file that states one; no unit; the extent of its
   body; 2 bodies; maker and model; no connection; drawn as a box); the
   new sentences are the page's steps 2 (saved as AutoCAD 2000), 10 (a
   sheet left out), 11 (a solid), 12 (a mesh of that year), 13, 14, 15 and
   20 (what was left out of the sizes, by count).
   **Short, a builder's words, one line each; no word of the program's
   insides, no name of a library, no "entity", "polyface", "layout",
   "parse".** Where you must choose a word, choose the one AutoCAD's own
   screens use for the thing ("solid", "mesh", "block", "sheet" is ours for
   a layout) and list each new sentence in your report: the lead rules on
   them.
4. **The demonstration** `demos/maker-dwg.sh`, from an empty job with the
   command line, every step of the page, each figure as the page has it;
   named in `README.md`'s list of demonstrations. Seen red at step 1 on the
   programs of before (`<scratch>/318/bin3`).
5. **Tests**: in `crates/bodies/tests/` for the reader (each file of
   `demos/maker-dwg/`, its extent to four places, its unit, what was
   counted, each refusal), and in `crates/files/tests/` or beside the
   import's own tests for the item (Assumed and its source for each size;
   Unknown and why; the job untouched on each refusal).

`<scratch>` is
`/tmp/claude-0/-home-user-roofnerd/ca6a484f-c0e5-523e-99ce-c9d574b09f03/scratchpad`.

## What moves, and nothing else

- A `.dwg` is read where it was "not a kind BuildOS reads". `plumbline`'s
  usage line for `import maker-model` names DWG beside OBJ and STEP.
- **Nothing of OBJ or STEP moves**: `demos/maker-shape.sh` passes step for
  step, and no test of `crates/bodies` or `crates/files` changes. If a
  sentence shared with them must change for DWG to say something true, stop
  and say so; do not change it.
- No figure of money, no quantity, no saved job, no written file, and the
  sample whole house's 880d9fd3c364b5f7 do not move. The saved job's format
  gains nothing.
- One new linked crate and what it brings: `tools/licenses.sh` must pass,
  and you list every crate the build gains with its licence. If any is not
  permissive, stop. `tools/gate-egress.sh` must pass: the reader opens no
  connection.
- The window's crate (`crates/app`) is not yours: it must still build, and
  you add nothing to it.

## Not this piece's

DXF. Writing a DWG. A DWG of plans as a plan. The window's entry under
Bring in. The files of `demos/maker-dwg/` (made already: do not remake or
add to them; if a step cannot be shown with them, say which and why).
`DECISIONS.md`, `STATUS.md`, the manual, the gates, `tools/`. No test is
removed, renamed, skipped or given an easier expectation. LibreDWG is GPL:
it is not added, linked, vendored or called, and nothing of its source is
copied.

## The machine's rules

- Every cargo command through `tools/quiet.sh`, with `CARGO_INCREMENTAL=0
  CARGO_PROFILE_DEV_DEBUG=0 CARGO_NET_OFFLINE=true
  CARGO_TARGET_DIR=<the scratch target the lead names>` and `--offline`.
- You run no window demonstration. Never create, remove or touch
  `/tmp/buildos-window.lock` or anything named after it.
- You do not commit or push. Every job and every name you make is made up.
- Another worker is changing `crates/app/` and `demos/*w.sh` in the same
  tree: touch none of those files, and if the tree does not build because
  of a file of theirs, wait and try again; do not mend it.

## Done when

`cargo test -p plumbline-bodies -p plumbline-files -p plumbline` passes
(say the counts, and the counts before); `cargo build -p plumbline-app`
passes; `demos/maker-dwg.sh`, `demos/maker-shape.sh` and the demonstration
of `plumbline kind` pass; the three gates, `tools/licenses.sh` and
`tools/portmap.sh` pass. Report: files changed; each crate the build
gained and its licence; each new sentence a person reads, word for word;
each step of the page that could not be built as written, and why;
anything you saw that is not right and did not touch.
