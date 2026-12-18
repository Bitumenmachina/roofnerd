# Contract 395N, part 1: report (worker)

Clone: /home/user/buildos-work at e1fae889. No cargo, rustc, demo or window run.

## Step 0: read
Read CLAUDE.md, contract-395N.md, DECISIONS calls 115, 174 point 4, 246, 395.
Tracked files: 1075. Files naming plumbline (any case): 643 (4456 lines). roofnerd: 122 files.
Root: CLAUDE.md CONTRIBUTING.md LICENSE README.md .editorconfig .gitattributes .gitignore .githooks/ tools/ plumbline/.
plumbline/ also has its own .gitignore.

## Notes so far (step 1 in progress)
- Crates: 9 in the workspace: world plans sheets ifc bodies files cli app roofing. `bodies` is not in call 246's list; its crate is plumbline-bodies and it has a THIRD binary `plumbline-body-reader` (crates/bodies/Cargo.toml:24-25, file src/bin/plumbline-body-reader.rs; tests use CARGO_BIN_EXE_plumbline-body-reader). Working answer: renamed by the same rule (buildos-body-reader, file git mv'd).
- Env names in use: PLUMBLINE_BIN MAP SETTINGS GRAPHICS TRACE SHOTS FRAME RUN_DOTS FOG and PLUMBLINE_OLD (demos/madeof.sh, pricedas.sh: not in call 246's list).
- Format words found in source (point 2): ifc/src/write.rs:1004 FILE_NAME 'plumbline','plumbline'; world/src/job.rs:122 id "plumbline/{}"; world/src/paper/pdf.rs:128 Producer "plumbline"; Job::new author "plumbline" (app/src/main.rs:178, cli/src/drawing.rs:138) and "plumbline sample" (world/src/sample.rs:25, :233: in the sample house's bytes, checksum 880d9fd3c364b5f7); Plumbline_Values / Plumbline_Roof (ifc write/bringing/entry).
- Test data holding them: 4 JSON job files (id + author lines); tests with Job::new(.., "plumbline", ..): files/tests/readtwoways.rs:40,47,54; world/src/plans.rs:730 (test in src); world/tests/call211m.rs:120 (with a hash at :153).
- No binary tracked file holds the word.
- Only capitalised forms: Plumbline_Values, Plumbline_Roof, PLUMBLINE_*.

## Step 1 and 2 done (inventory written)
Files written by /tmp/claude-0/s/966883648747/scratchpad/395n/inventory.py (run from the root of the head, reads only):
- files.tsv: each of the 643 files naming the word, its class and its count. change 417, record 222, format 4 (the four saved jobs kept as test input).
- format.txt: 63 lines holding a format word; 43 live (not in a record), each file:line. 20 more are inside records.
- sentences.txt: 149 lines in crates/, demos/, tools/ that name a command (55 source, 4 tests, 86 demonstrations, 4 tools/assets).
- roofnerd.tsv: 122 files: 100 records, 22 live.

## Step 3: rename.sh (N1) written and dry-run
/tmp/claude-0/s/966883648747/scratchpad/395n/rename.sh. Dry run in the clone at e1fae889:
- "rename: 403 files written" + 1 git mv (bodies/src/bin/plumbline-body-reader.rs) + manual/index.html rewritten by its tool.
- `git add -A; git diff --cached --stat | tail -n 1`: ` 405 files changed, 3095 insertions(+), 3095 deletions(-)`; 405 files.
- Run twice: same tree (write-tree f168a228344bdd2fa6a04b99404975c37171bb51 both times).
- Cargo.lock: the sorted lines of the old lock with the one substitution equal the sorted lines of the new: no line, no version moved, only the 9 packages' place (now between bstr.. and bumpalo). The script first proves its sort gives the lock as it is.
- No format line in the diff (checked: Job::new author args, Plumbline_*, FILE_NAME, Producer, ids untouched).
- After it, without cargo: manual.py build --check PASS, index.sh --check PASS, gate-language PASS, gate-clientdata --all PASS. gate-egress not run (it runs cargo tree).
- Left in the files it changed: 152 places in 57 files, all format words, `plumbline/` folder paths (N2's), the bare folder refs, and "$BUILDOS_OLD/plumbline".

## Step 4: layout.sh (N2) written and dry-run
/tmp/claude-0/s/966883648747/scratchpad/395n/layout.sh, run after rename.sh on e1fae889:
- "layout: 38 files written" (text) plus the git mv/rm of every tracked file under plumbline/ and of README.md, LICENSE, CONTRIBUTING.md at the root.
- `git add -A; git diff --cached --stat <N1 tree> | tail -n 1`: ` 1072 files changed, 1149 insertions(+), 1184 deletions(-)`; 1072 files (most are pure renames).
- N1+N2 from the head (`git diff --cached --stat HEAD`): about 1074 files.
- Run twice: second run "0 files written", same tree (a374d57fddd4f03f59e7145500dd1cbd35573032).
- After it, without cargo: tools/index.sh --check PASS, tools/manual.py build --check PASS, gate-language PASS, gate-clientdata --all PASS.
- A slip of mine in the clone only (no commit, no push): one `rm -rf` of a literal path removed plumbline/tools after a reset; restored at once with `git reset --hard HEAD && git clean -fd`; the clone was then at e1fae889 with 0 changes.

## Step 5: tools/gate-name.sh
/tmp/claude-0/s/966883648747/scratchpad/395n/gate-name.sh (goes to tools/gate-name.sh). Reads every tracked file's text and every tracked path.
Places let through, each with its reason in the gate: the records (whole files, before and after N2); Plumbline_Values/Plumbline_Roof anywhere; FILE_NAME words (ifc/src/write.rs); PDF Producer (world/src/paper/pdf.rs); job id format (world/src/job.rs); Job::new author "plumbline"/"plumbline sample" in crates/**/*.rs; "id"/"author" in saved-job .json under crates/*/tests and demos; "$BUILDOS_OLD/plumbline" in demos/*.sh; the one head line of DECISIONS.md / tools/index.sh / handoff/README.md; the gate itself. Before N2 only (git holds files under plumbline/): the folder's name.
Tried in the clone (bash + python only):
- --self-test: PASS (10 cases, 6 must fail and do).
- head e1fae889: FAIL, 3015 places (red, as it must be).
- after N1: PASS (folder let through). One `// plumbline` put in crates/world/src/lib.rs: FAIL naming it; taken out: PASS.
- after N1+N2: FAIL on exactly 2 places, both the lead's hand edits: CLAUDE.md:37 and record/QUESTIONS.md:22.
Hook line (in .githooks/pre-commit, the first gate group):
    if ! { bash tools/gate-language.sh && bash tools/gate-egress.sh && bash tools/gate-name.sh; }; then
Not added to tools/check.sh's gate loop: that would change check.sh's output, which part 2 compares before and after.

## The three classes (step 1), in numbers
Files naming the word: 643. change 417 files (4005 occurrences); format 4 whole files (the saved jobs: crates/world/tests/call211m_item_before.json, crates/world/tests/data/call227m_before.json, crates/world/tests/data/job-with-connections-before-round-3.json, demos/words5a/before-329.json; lines 3 and 6 of each); record 222 files (1580 occurrences). No place fits none.
Format places by file and line: format.txt (63 lines; 43 live). The live ones in program source:
- crates/ifc/src/write.rs:817 'Plumbline_Roof', :882 'Plumbline_Values', :1004 FILE_NAME 'plumbline','plumbline'
- crates/ifc/src/bringing.rs:63, :64 (Plumbline_Values), :474 (Plumbline_Roof); crates/ifc/src/entry.rs:308 (Plumbline_Values)
- crates/world/src/job.rs:122 id "plumbline/{}"; crates/world/src/paper/pdf.rs:128 Producer
- crates/app/src/main.rs:178 and crates/cli/src/drawing.rs:138 author "plumbline"; crates/world/src/sample.rs:25, :233 author "plumbline sample"
- tests: crates/files/tests/readtwoways.rs:40,47,54; crates/world/src/plans.rs:730 (a test in src); crates/world/tests/call211m.rs:120 (its hash at :153 rests on it); ifc tests call206.rs:135, whole.rs:230,253,301, write.rs:38; demos ifc-whole.sh:147,151,169, judged-1125.sh:193, sweep-money.sh:264,265; docs SPEC.md:1085,1095, PORTMAP.md:321 (comments ifc write.rs:11, bringing.rs:421, entry.rs:304).
Records left: plumbline/DECISIONS.md, DECISIONS-index.md, STATUS-history.md, research/** (113+5), handoff/contracts/** (all, 395N too), handoff/briefs/**, handoff/judge-brief-299V4f.md, demos/{bandwalls,mends1,pricedas,pricedas2,wallruns}-before.txt (old program output).

roofnerd (not renamed by either script; it is the earlier program's and the GitHub repository's name): 122 files, 100 records. The 22 live, by what they are:
- the repository's name: README.md:40 (clone URL), :41 `cd roofnerd/plumbline` (N2 makes it `cd roofnerd`)
- lineage prose: CLAUDE.md:109, root README.md:14, tools/gate-egress.sh:15, tools/gate-language.sh:25, crates/roofing/Cargo.toml:3,6, crates/roofing/src/lib.rs:1,23 (line 23 says `cargo test -p roofnerd-core`: stale, the crate is plumbline-roofing), crates/world/src/taper.rs:3,175, crates/world/tests/world_later.rs:215, demos/taper.sh:5, PORTMAP.md:423,424, LICENSES.md:563, divisions/README.md:174
- licence: root LICENSE:3 (removed by N2), NOTICE:128-136 (kept: it is roofnerd's MIT notice)
- the earlier program's own files kept byte for byte as a test's reference: crates/roofing/tests/engine/README.md:3, model.ts:18
- data: library/sixteen-divisions.csv:173 (a source text naming research/roofnerd-...; in the shipped library, so in written bytes: never touch); demos/words5a/before-329.json:4525 (a saved job)
- a test: crates/ifc/tests/call228m.rs:202 ("roofnerd" as a word a written BCF must not hold)
- home paths of the lead's copy: handoff/judge-brief-command-line.md:16, judge-brief-window.md:16,28 (`/home/user/roofnerd`)

## List 2: sentences that name a command
sentences.txt, 149 lines (55 in source, 4 test expectations, 86 in demonstrations, 4 in tools/assets). The expectations that move by the one substitution and nothing else:
- tests: crates/cli/tests/cli.rs:136 ("plumbline measure"), :405 ("`plumbline estimate <file> by-item` is each item once"), crates/cli/tests/call229m.rs:100 ("plumbline export gltf <file> <out.glb>"); call211m.rs:153 is an assert message only.
- demonstrations: ifc-runs.sh:120, judged-1125.sh:361, planwalls.sh:833, scan-files.sh:92 (says/refused checks); devices.sh:181, loose-ends.sh:166, marks.sh:193 (labels of a check); the rest are echoes, prints and .md text.
- the program's error prefix: crates/cli/src/main.rs:63, :75 ("plumbline: ..."), crates/app/src/main.rs:87 ("plumbline-app: ..."); no test or demonstration checks the prefix; the -before.txt records hold it and are kept.

## Step 6: what I could not settle (each with what I would do)
1. demos/madeof.sh:139, pricedas.sh:67,69,208, pricedas2.sh:149 (twice),208, sheetroad.sh:20,21, typed.sh:107: "$PLUMBLINE_OLD/plumbline" runs a build of an OLDER commit, whose program is called plumbline. rename.sh makes it "$BUILDOS_OLD/plumbline" and the gate lets it through. Alternative: try "$BUILDOS_OLD/buildos" first and fall back. I would keep it as is.
2. crates/bodies: a ninth crate and a third program, plumbline-body-reader (Cargo.toml:24-25, src/bin/plumbline-body-reader.rs; tests use CARGO_BIN_EXE_plumbline-body-reader in dwg.rs:168, judged.rs:15, judged2.rs:16, readers.rs:20). Not in call 246's list. Renamed by the same rule (buildos-bodies, buildos-body-reader, git mv of the file). The lead's call.
3. PLUMBLINE_OLD (demos above) is not in call 246's list of environment names: renamed BUILDOS_OLD by the same rule.
4. handoff/contracts/contract-395N.md: kept as written (a substitution would make "`plumbline-world` to `buildos-world`" read "`buildos-world` to `buildos-world`").
5. Sentences that explain the working name, given the mechanical change only, for the lead to rewrite: CLAUDE.md:37 (gate red on it after N2), CLAUDE.md:314 heading "## Running plumbline" (becomes "Running buildos"; :499 names that heading), program README.md:3 and :47, root README.md:6-7 (the root README goes in N2), QUESTIONS.md:79 and :22 (gate red on :22 after N2), STATUS.md:365, VISUAL.md:3, NOTICE:1 (the product name, lowercase "buildos" after N1), LICENSE-MIT:3 ("Copyright (c) 2026 the plumbline contributors" becomes "the buildos contributors": the copyright line is the lead's).
6. A command-naming sentence that may be written INTO a file: crates/world/src/taper.rs:254 (`place them with \`plumbline drains\``) is a formula refusal from crates/world/src/lines.rs:94,129; if a refusal is kept on a line and a workbook or CSV writes it, its bytes move. I did not trace it to a writer. Part 2's byte comparisons of written files catch it; the sample house holds no such line if its checksum stays.
7. Cargo.lock: re-sorted by name then version by the script (proved to give the old lock back on the old names). Whether cargo writes it byte for byte the same is proved only by the lead's build (e.g. `cargo metadata --locked`).
8. Someone typing PLUMBLINE_BIN=<folder> after N1 is not heard: a demonstration then BUILDS (cargo build) instead of using the folder. Beside a timed window run that spoils it. Every hand command, brief and habit changes to BUILDOS_BIN at the same time.
9. N2 and what git does not hold: plumbline/target is left where it is (build again at the root); plumbline/refs and plumbline/plans are moved to refs and plans only if nothing is there yet, otherwise both are left and the script says so (the root's .gitignore already has refs/). demos/captured travels with `git mv plumbline/demos demos` (a directory rename) - not seen: my clone has none.
10. Documents in docs/ and record/ still name places by the program folder's names in plain text (SPEC.md "DECISIONS.md call 45", README rows "(research/x.md)" without backticks, STATUS.md "DECISIONS.md call N"). layout.sh moves only the paths scripts and tools hold, every `plumbline/X`, and the backticked names in README.md, CLAUDE.md and STATUS.md. I would leave prose names as names.
11. The index's head line (tools/index.sh) follows the paragraph above it with no blank line, so it reads as part of it in Markdown. Cosmetic.
12. tools/check.sh does not run gate-name.sh (see step 5). tools/committed.sh now archives the whole HEAD (record/ too) instead of the plumbline/ folder.
13. tools/landscape.sh: its User-Agent becomes "buildos-landscape-check" (it names the product to crates.io; no client data). Noted only.

## What the lead writes by hand (N2)
- The root README: the program's README.md stands; the root one is removed. Fold in from it: the title "# BuildOS" and its two-line description (the program's README already opens on BuildOS; check), the paragraph on tools/ and the three gates (now four), and the lineage paragraph (roofnerd on branch `main`, left 2026-11-26, call 237).
- LICENSE: root LICENSE (roofnerd's MIT) removed; NOTICE:128-150 holds it whole. LICENSE-MIT and LICENSE-APACHE stand. The copyright line of LICENSE-MIT (item 5).
- CLAUDE.md:37 and record/QUESTIONS.md:22 (the gate is red on these two after N2), and the other sentences of item 5.
- The commit hook line for gate-name.sh (step 5).

## Collisions in the target tree
- tools/: none. 24 program tools and 5 root files; no two names alike.
- README.md: two (root, program's): the program's stands.
- LICENSE: root LICENSE (roofnerd MIT) against LICENSE-MIT/LICENSE-APACHE: root's removed.
- .gitignore: two: merged into the root's (adds *.local.json and anchored /plans/; /target and /refs/ are already covered by target/ and refs/; plumbline/demos/captured/ becomes demos/captured/).
- CONTRIBUTING.md: one, moves to docs/.
- refs/ and plans/ on disk (untracked): may meet a root refs/ in the lead's copy (item 9).

## Not verified
Nothing was compiled or run with cargo: no proof that the renamed tree builds, that tests pass, that `embedded://buildos_app/frost.wesl` (crates/app/src/glass.rs:38, follows the crate name) is found at run time, that CARGO_BIN_EXE_buildos-body-reader exists, that the lock is cargo's, that the sample house stays 880d9fd3c364b5f7, or that gate-egress, licenses.sh --check, portmap.sh, check.sh, committed.sh and the demonstrations pass at the root. Checked only with bash/python: index.sh --check, manual.py build --check, gate-language, gate-clientdata --all, gate-name (states above).
The clone /home/user/buildos-work is back at e1fae889 with no change (git status empty).
