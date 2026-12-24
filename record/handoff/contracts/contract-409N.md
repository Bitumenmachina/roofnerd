# Contract 409N: one name, in one place (2026-12-24)

Calls 409 and 455 (Patrick: "not having a million different names in the
code"; the program will be given another name whole, later). Call 409 is
the decision for what written files say; this contract does it now and
adds the one place.

## The work

1. **One place.** The program's name as a person reads it and as a file
   carries it is two constants in one module of the model's crate (the
   name, `BuildOS`; the lower-case word for a job's id and author,
   `buildos`). Every string the program writes or shows that holds the
   name is built from them: window titles, the command line's usage and
   replies, the workbook, the CSV, the PDF's Producer, the BIM file's
   FILE_NAME and property sets, the 3D file, a new job's id and author,
   the sheets for the yard, a subcontractor, the PM and the field, the
   database workbook. After this, changing the two constants changes
   every one of them; a test holds that by reading each written file for
   the constant's value. (Crate and command names are the build's and
   are not part of this contract.)
2. **No written file carries the name of before** (call 409 points 1
   and 2): the property sets are written `BuildOS_Values` and
   `BuildOS_Roof`; FILE_NAME and the PDF's Producer say the name; a new
   job's id and author take the lower-case word. Every file already
   written still reads, whole: the BIM reader takes the property sets
   under either name, and a test holds one file of each; a saved job
   opens as it is and keeps the id and author it has.
3. **The gate follows.** `tools/gate-name.sh` keeps only the places
   still true after this: the record, the BIM reader's two old property
   set names (read, never written), a job saved before and kept as a
   test's input, the program of an older commit called by its name of
   then, this gate. Each place taken off the list is shown failing the
   gate's self-test if the old word comes back. No place is added.

## What moves, and only this

The sample houses' checksums, for the two words of a job's header and
nothing else: show the difference of the saved job before and after
(two lines), then move each checksum in every demonstration and test
that holds one (`grep -l sha256 demos/*.sh`, and the tests), window
scripts included (name them for the lead to run). A BIM file's or a
PDF's expected text where it held the old word. No figure, no quantity,
no line of any estimate. No test is removed, renamed or switched off.

## May touch

Any source file, for the name's strings only; `tools/gate-name.sh`; the
tests and demonstrations holding a checksum or one of those words;
`docs/SPEC.md` where it gives the property sets' names. Not the record.

## Runs, and the hand-back

Through `tools/quiet.sh`: `cargo test --workspace`; every command-line
demonstration holding a checksum; the BIM file through
`tools/ifc-check.py` if it runs here; the four gates and the name gate's
self-test. Under 30 lines: the constants and where they live; how many
strings now come from them, by file; the two-line difference; each
checksum before and after; what is not done. The diff against the
commit named in the brief.
