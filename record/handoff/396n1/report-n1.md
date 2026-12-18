# Contract 396N1: the name through the code, as one script (worker; preparation only)

Clone: /tmp/claude-0/s/966883648747/scratchpad/n1, cloned from the lead's tree at 001509e0
("Call 399 and contract 399D: the sample house made as a job is made"). Nothing committed or
pushed. Read: CLAUDE.md, record/handoff/395n/report.md (whole), rename.sh, gate-name.sh,
DECISIONS.md calls 246, 396, 397, contract-395N.md (head).

Delivered: rename.sh, gate-name.sh, this report, notes.md, all in
/tmp/claude-0/s/966883648747/scratchpad/n1-out/.

## What rename.sh does, in order

1. One argument, the name as shown. No argument, two, or one that is not `^[A-Za-z][A-Za-z0-9]*$`:
   one line of usage, exit 2, nothing changed. A name whose lower form is `plumbline`: refused.
   From it: LOW (`tr A-Z a-z`), UP (`tr a-z A-Z`).
2. Refuses (exit 2, one line, nothing changed): not in a git tree; the current directory is not
   the tree's root; the script's own file lies inside that tree (call 397, what went wrong (1));
   no `crates/`, `record/`, `Cargo.toml` at the root; git still holds a folder `plumbline/`.
   Each refusal was tried in the clone (no arg, `9x`, two args, a copy inside the tree, run from
   `crates/`): all exit 2 with the tree untouched.
3. `git mv crates/bodies/src/bin/plumbline-body-reader.rs crates/bodies/src/bin/<low>-body-reader.rs`,
   only if the old file is there (call 396 ruling).
4. Python, on every tracked text file `git grep -Iil plumbline` names (and, when the shown name is
   not BuildOS, every file `git grep -Il BuildOS` names), except the skipped files:
   `record/**`; `demos/*-before.txt`; the four saved jobs kept as test input
   (crates/world/tests/call211m_item_before.json, crates/world/tests/data/call227m_before.json,
   crates/world/tests/data/job-with-connections-before-round-3.json, demos/words5a/before-329.json);
   `docs/manual/index.html` (step 7); `Cargo.lock` (step 6).
   In each, the KEEP places are held aside, then in order: `PLUMBLINE_` -> `<UP>_`;
   `plumbline` -> `<low>`; and, only when the name is not BuildOS, `BuildOS` -> `<Name>`. Any form
   of the word left that no rule covers stops the script (none is left today).
   KEEP (word for word): `Plumbline_Values`, `Plumbline_Roof`; `'plumbline','plumbline'` (FILE_NAME);
   `text_string("plumbline")` (PDF Producer); `format!("plumbline/{}"` (job id); a `Job::new(..,
   "plumbline"[ sample]` author; `"id"/"author": "plumbline` in a saved job; `/plumbline"` after
   `_OLD` (the older build, call 396); `a folder holding \`plumbline\`` (demos/sheetroad.sh:9, the
   same older build, said); `` `plumbline/` `` backticked (the folder the program stood in:
   CLAUDE.md:37, tools/index.sh:15); the kit's guard line.
   KEEP with another shown name only (written-file or settings words, see list 1b): `AUTHOR: &str =
   "BuildOS"`, `<CreationAuthor>BuildOS</CreationAuthor>`, `"generator": "BuildOS"`,
   `["generator"], "BuildOS"`, `"# BuildOS, as set on this computer.`, `.join("BuildOS")`.
5. demos/window.sh: the guard is put in before its `export VK_ICD_FILENAMES=` line, once (only if
   `compgen -v PLUMBLINE_` is not in the file yet), after the substitution so it keeps the old
   spelling; the KEEP rule holds it on a second run. With BuildOS it reads:

       # A script of before the rename sets a name of the old spelling, which nothing reads now: it stops here (call 396).
       for old in $(compgen -v PLUMBLINE_); do echo "window kit: $old is set; it is called BUILDOS_${old#PLUMBLINE_} now" >&2; exit 1; done

   Tried: sourced under `bash -eu` with nothing set, it passes silently; with `PLUMBLINE_BIN=/x`
   set it stops, printing `window kit: PLUMBLINE_BIN is set; it is called BUILDOS_BIN now`.
6. Cargo.lock as the old script did it: first proves that sorting its packages (by name, then
   version) and each dependency list gives the file as it is (else stops, lock untouched); then the
   one substitution in the package blocks and the same sort. Proof after: the sorted lines of the
   old lock with `s/plumbline/<low>/g` equal the sorted lines of the new; 611 `version` lines
   before and after.
7. `python3 tools/manual.py build` writes docs/manual/index.html again; `bash tools/index.sh`
   writes record/DECISIONS-index.md again (the record is not changed, so it comes out the same:
   the BuildOS run left `git diff --cached --stat -- record` empty).
8. Prints: files written; the count of each form changed; the lines and files where the word is
   left outside record/.

## The proofs

### BuildOS (in the clone at 001509e0)

- Head tree before: 5b2e4c674a085bc308273ff3609fa8a1a16ff1c6.
- Run 1: `rename: 399 files written`; `PLUMBLINE_ -> BUILDOS_ 878 places; plumbline -> buildos
  2881 places (and 28 in Cargo.lock); BuildOS -> BuildOS not asked`; left outside record/: 56
  lines in 31 files.
- `git add -A && git diff --cached --stat | tail -n 1`:
  ` 401 files changed, 3079 insertions(+), 3077 deletions(-)` (399 written + the manual's page
  + the moved program file; the two extra insertions are the guard). Nothing under record/.
- write-tree after run 1: 3b098d5a39cc1333beca8c82af220ac2b1b8c619. Run 2: `0 files written`,
  write-tree 3b098d5a39cc1333beca8c82af220ac2b1b8c619: the same. (After a reset, a third run gave
  the same tree again, the one the cargo check was run on.)
- No line holding Producer, FILE_NAME, Plumbline_, a saved job's "id"/"author" or a Job::new
  author word moved (the diff's -/+ lines grepped: only crate paths moved on the two Job::new
  lines, `plumbline_world::` to `buildos_world::`, with the author word kept).
- Without cargo, after it: `tools/index.sh --check` PASS; `python3 tools/manual.py build --check`
  PASS; `tools/gate-language.sh` PASS; `tools/gate-clientdata.sh --all` PASS (it says the
  fixtures' terms file is not in the clone, so names and job numbers were not checked).
- gate-name.sh (copied into the clone's tools/, untracked, for the test only): `--self-test` PASS
  (19 cases, 11 must fail); on the head 001509e0: FAIL, 2989 places (red); after the rename:
  PASS (green); one `// plumbline` added to crates/world/src/lib.rs: FAIL naming
  `crates/world/src/lib.rs:66: // plumbline`; taken out: PASS.
- cargo check, once, on the renamed tree 3b098d5a, in the clone with its own build folder:
  `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 tools/quiet.sh cargo check --workspace
  --all-targets -j2`: exit 0, `Finished dev profile ... in 6m 05s`, 0 errors. Warnings only:
  dead code (functions/constants never used, e.g. `buildos-world` test "formula_213" 9 warnings,
  "call206b" 1, `buildos-app` bin test 3) and a future-incompatibility note for proc-macro-error2
  2.0.1. I did not check the head for the same warnings (no other cargo run was allowed); they
  read as unused helpers, not as anything a name moves. Every `env!("CARGO_BIN_EXE_buildos...")`
  in the tests compiled, so the three programs exist under their new names. Cargo did not
  rewrite Cargo.lock (after the check, `git status` showed it staged only, no further change).

### Trestle (the clone reset to 001509e0 first)

- Reset: `git reset --hard HEAD && git clean -fd`; 0 changes; write-tree 5b2e4c67 (the head's).
- Run 1: `rename: 405 files written`; `PLUMBLINE_ -> TRESTLE_ 878 places; plumbline -> trestle
  2881 places (and 28 in Cargo.lock); BuildOS -> Trestle 63 places`; left outside record/: 56
  lines in 31 files (the same 56 as with BuildOS).
- `git diff --cached --stat | tail -n 1`: ` 407 files changed, 3142 insertions(+), 3140 deletions(-)`.
  The six more files than BuildOS are those that name BuildOS but not plumbline.
- write-tree run 1: 929136a327ea65d3c19626477f58c324810e2249; run 2 `0 files written`, the same.
- Nothing from the script itself brought buildos in: the diff's added lines naming `buildos`,
  `BuildOS` or `BUILDOS`: 0. Counts outside record/, head against after: `buildos` 11 lines and
  11; `BUILDOS` 16 and 16 (both already in the tree, list 3 item 2); `BuildOS` 72 and 7 (the 7
  are list 1b, kept on purpose). The manual's page reads `<title>Trestle Manual`. The guard reads
  `it is called TRESTLE_${old#PLUMBLINE_} now`.
- Cargo.lock: sorted lines of the old with `s/plumbline/trestle/g` equal the new's.
- `tools/index.sh --check` PASS; `python3 tools/manual.py build --check` PASS;
  `tools/gate-language.sh` PASS; `tools/gate-clientdata.sh --all` PASS; gate-name.sh PASS.
- Reset again after; the clone is at 001509e0 with no change, and its build folder (785 MB) was
  removed (`rm -rf /tmp/claude-0/s/966883648747/scratchpad/n1/target`).

## Where the gate goes, and its hook line (not installed)

`tools/gate-name.sh`. In `.githooks/pre-commit`, line 14 becomes:

    if ! { bash tools/gate-language.sh && bash tools/gate-egress.sh && bash tools/gate-name.sh; }; then

tools/check.sh line 48 runs the three gates; adding `gate-name.sh` there changes what check.sh
prints. That is the lead's call (as the old report said); not done.
The gate's let-throughs, each with its reason in the file: record/ whole; demos/*-before.txt
whole; Plumbline_Values/Plumbline_Roof anywhere; FILE_NAME words (crates/ifc/src/write.rs);
the PDF Producer (crates/world/src/paper/pdf.rs); the job id (crates/world/src/job.rs); a
Job::new author in crates/**/*.rs; "id"/"author" in a saved job .json under crates/*/tests and
demos; `$<ANY>_OLD/plumbline"` and `a folder holding \`plumbline\`` in demos/*.sh; the backticked
folder `` `plumbline/` `` in CLAUDE.md and tools/index.sh; the guard line in demos/window.sh; the
gate itself. It does not know the new name (it reads `$<ANY>_OLD`), so it is the same file
whatever name is chosen. The old gate's "before N2" folder rule is gone (git holds no plumbline/).

## List 1: format places the script leaves (file:line, as on the head 001509e0)

### 1a. The word plumbline (any name)
Program source:
- crates/ifc/src/write.rs:817 'Plumbline_Roof', :882 'Plumbline_Values', :1004 FILE_NAME 'plumbline','plumbline'; :11 (comment)
- crates/ifc/src/bringing.rs:63, :64 (Plumbline_Values), :474 (Plumbline_Roof); :421 (comment)
- crates/ifc/src/entry.rs:308 (Plumbline_Values); :304 (comment)
- crates/world/src/job.rs:122 id `plumbline/{}`
- crates/world/src/paper/pdf.rs:128 Producer
- crates/app/src/main.rs:178, crates/cli/src/drawing.rs:138 author "plumbline"
- crates/world/src/sample.rs:25, :233 author "plumbline sample" (the sample house's bytes)
Tests:
- crates/files/tests/readtwoways.rs:40, :47, :54; crates/world/src/plans.rs:730; crates/world/tests/call211m.rs:120 (Job::new author; call211m.rs:153's hash rests on it)
- crates/ifc/tests/call206.rs:135; whole.rs:230, :253, :301; write.rs:38 (Plumbline_Roof/Values)
- the four saved jobs, lines 3 (id) and 6 (author): crates/world/tests/call211m_item_before.json, crates/world/tests/data/call227m_before.json, crates/world/tests/data/job-with-connections-before-round-3.json, demos/words5a/before-329.json
Demonstrations and documents:
- demos/ifc-whole.sh:147, :151, :169; demos/judged-1125.sh:193; demos/sweep-money.sh:264, :265
- docs/SPEC.md:1085, :1095; docs/PORTMAP.md:321
Not format, also left on purpose:
- `$PLUMBLINE_OLD/plumbline` made `$BUILDOS_OLD/plumbline` (call 396): demos/madeof.sh:139; pricedas.sh:67, :69, :208; pricedas2.sh:149 (twice), :208; sheetroad.sh:20, :21; typed.sh:107; and sheetroad.sh:9 "a folder holding `plumbline`"
- the folder said as it was: CLAUDE.md:37, tools/index.sh:15
- the guard: demos/window.sh (its new line 14)
These are all 56 lines left outside record/ after the BuildOS run.

### 1b. The shown word, kept only when the name is not BuildOS
What a written file or the settings say of the program (call 246 point 5's kind):
- crates/ifc/src/bcf.rs:25 `AUTHOR: &str = "BuildOS"` (a BCF's CreationAuthor); its test crates/ifc/tests/call228m.rs:192
- crates/ifc/src/gltf.rs:271 `"generator": "BuildOS"`; its test crates/ifc/tests/call229m.rs:621
- crates/app/src/screen.rs:204 the settings file's first line `# BuildOS, as set on this computer...`
- crates/app/src/screen.rs:260, :262 the settings folder `BuildOS` (Windows APPDATA, macOS Application Support); changing it would lose a person's kept settings

## List 2: sentences for the lead to rewrite by hand after the real run (file:line on the head)

Each reads wrong after a plain substitution (shown here as the BuildOS run leaves them):
- CLAUDE.md:37 "its working name was plumbline, and the crates and the two commands are still called that until the name is settled ... the folder `plumbline/` the program stood in is gone": after the run, "its working name was buildos, and the crates ... are still called that" (false). The folder clause is kept and stays true.
- CLAUDE.md:315 heading "## Running plumbline" becomes "## Running buildos"; CLAUDE.md:499 names that heading ("Running plumbline" -> "Running buildos") and follows it, so the two stay matched; the wording is the lead's.
- CLAUDE.md:566 "a worker's older `plumbline-bodies`" (a story of 2026-12-12: the crate was then called plumbline-bodies) becomes `buildos-bodies`.
- README.md:14-15 "(The two commands and the crates are still named `plumbline`, the program's working name. `record/DECISIONS.md` call 396 says why that waits.)" becomes "still named `buildos`, the program's working name": false; to come out or be rewritten.
- STATUS.md:97-99 "**The name**: the crates and the commands are named plumbline, the repository roofnerd, the screen BuildOS; and the name BuildOS is in question (Q44 ...)": after, "named buildos"; the whole point is the lead's.
- NOTICE:1 "plumbline" becomes "buildos" (the product's name heading the notice, lower case); NOTICE:121 "the plumbline-app program" becomes "buildos-app" (correct as the program's name).
- LICENSE-MIT:3 "Copyright (c) 2026 the plumbline contributors" becomes "the buildos contributors": the copyright line is the lead's.
- docs/VISUAL.md:3 "What every screen of plumbline is held to" becomes "of buildos": the shown name is BuildOS.
With a name other than BuildOS, also (substituted into the new name, but they tell what was so):
- CLAUDE.md:18 "call 251: the name is BuildOS" (Patrick's ruling of 2026-11-28, as he gave it).
- CLAUDE.md:377 "mechanical changes (the rename to BuildOS, ...)".
- STATUS.md:98 "the name BuildOS is in question (Q44 ...)".
- crates/roofing/src/geom.rs:333, :472 "BuildOS call 140" (a comment naming the project's call; harmless).
Not touched at all, because record/ is left as written: record/QUESTIONS.md and record/PROPOSALS.md
are documents of what is so now (call 246 point 1 listed them as changed); under call 397 they live
in record/ and this contract says record/ is not touched. Lines there that name a command or the
working name are the lead's: `git grep -n -i plumbline -- record/QUESTIONS.md record/PROPOSALS.md` (3 and 2 lines; record/handoff/README.md has 4, its head line among them).

## List 3: what I was unsure of, and what I did

1. record/QUESTIONS.md and record/PROPOSALS.md (above): left, as the contract says; call 246
   point 1 would have changed them. The lead's call.
2. Lowercase `buildos` and upper `BUILDOS` already in the tree (written before any rename): the
   settings folder on Linux `.config/buildos` (crates/app/src/screen.rs:264, its tests :982, :983),
   temp folders `buildos-frames-`, `buildos-screen-` (crates/app/src/map.rs:500, screen.rs:776),
   the window lock `/tmp/buildos-window.lock` and `BUILDOS_LOCK` (tools/check.sh:21, quiet.sh:6,
   window-run.sh:15, window-lock-check.sh), `~/.cache/buildos-gltf-validator` (tools/gltf-check.sh),
   and a shell variable `BUILDOS=crates` (tools/gate-egress.sh:27-34). With another name, the
   script leaves all of them as they are (the contract asks only the shown word). If the name is
   not BuildOS, the lead decides whether these follow; the lock's name must not change while
   window runs are going.
3. With another name, the shown-word places of list 1b were kept (format-like). The window titles
   "BuildOS: model"/"BuildOS: sheet" are changed, with every demonstration that finds a window by
   that title (demos/*w.sh, window.sh), by the same substitution.
4. docs/LICENSES.md is written by tools/licenses_doc.py from cargo's metadata; the script changes
   its crate names by text (lines 23-29). Whether the tool writes it the same is proved only by
   `tools/licenses.sh` with cargo (the lead's run).
5. crates/world/src/taper.rs:254 (`place them with \`plumbline drains\``) is a formula refusal
   (old report item 6): if it is ever written into a workbook or CSV its bytes move. Not traced;
   the lead's before/after comparison of written files catches it.
6. Someone typing `PLUMBLINE_BIN=<folder>` after the rename: a window demonstration now stops
   at once with the guard's line. A command-line demonstration does not source the kit and is
   not guarded: it builds instead (old report item 8). Guarding those too would mean a line in
   each script or in a shared one; not done (the ruling names the kit).
7. The Cargo.lock order: proved by text as before; whether cargo writes it byte for byte the same
   is proved only by a cargo run with `--locked` (the cargo check below was run without it).
8. gate-name.sh's let-through for `$<ANY>_OLD/plumbline"` is wider than the old one
   (`$BUILDOS_OLD/` only), so the gate needs no edit whatever the name. It also lets through the
   head's `$PLUMBLINE_OLD/plumbline"`; the head is red on many other lines regardless.

## What failed

Nothing that was asked failed. A slip in order, in the clone only: I reset the clone after
proving the gate red on the head and before the cargo check; I ran the script again (same tree,
3b098d5a) and ran the check on that. Not verified (no cargo but the one check): `cargo test`,
the sample house's checksum 880d9fd3c364b5f7 unmoved, gate-egress (it runs cargo tree),
licenses.sh, portmap.sh, check.sh, committed.sh, any demonstration or window run, whether
`embedded://buildos_app/frost.wesl` (crates/app/src/glass.rs, follows the crate name) is found at
run time, and Cargo.lock under `--locked`. No test, gate, check or expectation was removed,
skipped or loosened; the expectations that move are those that hold a crate path, a command's
name, an environment name or (with another name) the shown word, each by the one substitution.
