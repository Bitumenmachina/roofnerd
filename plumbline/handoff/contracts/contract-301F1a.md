# Contract 301F1a: makers' own files, fetched and a trial written (no build yet)

Call 302 put lane F1 in this order: first a trial of permissive readers on
makers' own published files, kept in the scratch folder and never in the
repository. This piece is its first half and needs no build: the files are
found and fetched, and the trial program is written from the crates' own
documentation. The lead builds and runs it in a gap between window runs.

Read first: `CLAUDE.md` (the fixed rules: permissive licences only; nothing of
a client's; a claim about another product is checked at its source),
`DECISIONS.md` calls 301 and 302, `research/study-files-and-kernels-1208.md`.

## What is done

1. **Files.** From makers' own public download pages (products a house holds:
   a window or door, a plumbing fixture, an appliance, a water heater or air
   handler, a light fixture, a structural connector), fetch into the scratch
   folder the brief names, each file in a new empty folder of its own: two DWG
   (2D or 3D), one DXF, two Revit families (.rfa), two OBJ (or a zip that holds
   one), one glTF or GLB if any maker offers it, two STEP from a hardware or
   connector maker. A file behind a sign-in, a form or a licence that bars
   automated download is not taken: the page is noted and the next maker tried.
   Nothing fetched is opened by a program, unpacked outside its folder, or
   copied into the repository.
2. **The record**, `research/trial-makers-files-1211.md`, written as the work
   goes: for each file the maker, the product, the page it came from, the kind
   and size of the file, and the page's words on its use; for each maker tried
   and not taken, why.
3. **The trial program**, as source in the scratch folder (a Cargo project of
   its own, not a member of the workspace, not built by the worker): one small
   command per reader, `cadkit-dwg` on a DWG, `rvt` on a Revit family, `tobj`
   on an OBJ, `gltf` on a glTF, `monstertruck` (its STEP reader) on a STEP.
   Each prints what the reader gives that an item needs: its box (three sizes,
   with the unit the file states or "unit not stated"), a count of what it read
   (solids, faces, triangles, lines), and the reader's own error in its own
   words; it never falls back to another reading. Each crate's version, licence
   and the calls used are taken from its page on docs.rs or crates.io and noted
   in the record with the address; a crate whose licence is not MIT, Apache-2.0,
   BSD, ISC, Zlib or the like is not used and is noted.

## The machine's rules

No cargo command, no build, no test, no script of `demos/` or `tools/`, no
window: timed runs are going on this machine. Only fetches, reading, and
writing files in the scratch folder and the one record. No name of a person,
of this project or of its owner goes into a search or a request. Nothing is
committed or pushed.

## The report

The files taken (where each lies), the makers not taken and why, the crates
and their licences, where the trial's source lies and what the lead runs to
build and run it, and anything a reader's documentation says it cannot do.
