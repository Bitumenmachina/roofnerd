# joined-6, re-based: 485D, 485D2, 440S1f, 472K2, 482E (464D's words standing), 440S1g

Base: the tip c5325c6 (code the same through 85df81e), then 452B2.diff, then 473L2.diff, both clean with `git apply --3way`. Apply joined-6-steps/01..06 in order over that. Each tree is not checked alone; the final one is.

## Steps
- 01 485D: by hand `cli/main.rs` usage (both), `export.rs` (yard Note: size first, hand last; bid row: 464's names and the hand), `view.rs` (both). `call233m.rs` and `pricedas2.sh` conflicted with 464F's lines. Mended: `doorhand.sh` check 5 finds a row by the thing's number (464).
- 02 485D2: clean.
- 03 440S1f: `cli/main.rs` usage (both; the pick of a tab is its `--tab`). A defect of the join, mended: `bids.rs` looked a row's unit up by path where the Ref is now a number, so a price per SY or SQ was read as per SF (`bids.sh` r3). Now `things.path()`.
- 04 472K2: clean.
- 05 482E, as ruled: marks, `sure.rs`, to-verify Notes, head counts joined; 464D's named line kept. `laid_out_for(.., with_nothing)` stays, so an older request's row of 0 is matched. `view.rs` `total_of` stays `pub(crate)` for crews; the unused `stands` map is gone. Its one line in `record/handoff/cloud-builder.md` (the estimate's checksum) is left out: the tip's brief no longer names one.
- 06 440S1g: clean.

## 482E's expectations dropped (never on the branch)
"N rows of 0 left off", at: `cli/tests/call389.rs`, `cli/tests/call410.rs` (and its 3 asserts), `world/tests/call389.rs` (both), `world/tests/call411.rs`, `demos/yard.sh` (y0a, y12a/b, y17b), `yard.md`, `unitprice.sh` u19a (19), `unitprice.md`. The tip's expectations in those stand. `linesure.sh`, `.md`, `check.py` 4a/4b expect the named line. `export.rs` `nothing_left_off`, `is_left_off_said` and their uses are gone.

## Figures where pieces meet: tip > step's old > joined (who moved it)
- Job file `sixteen`: 4ef18e97639121c1 > 945f47204b9a39b0 > 4ef18e97639121c1 (464F). `doorhand.sh` 7.
- Printed estimate: a725434ae45676b0 > 86f84087f34a32d9 > 9cad1d90dcab7a82 (464F; 482E's marks). Lines: `call233m.rs`, `crew.sh` c6, `devices.sh`, `firm.sh` f8, `structure-takeoff.sh`, `yard.sh` y21b, `yard.md`, `samplejob.md`, `trim-before.sha256` (and a note in `trim.sh`), `doorhand.sh` 7.
- Verify list: f2f9e668a7bb0a34 > 3f7245a43711f4d0 (485D's 24a2db0e530cee92, then 482E's `~`) > 3f7245a43711f4d0. 464F did not move it. `call233m.rs`, `devices.sh`.
- Job cost: $394,010.35 > ~$393,981.66 > ~$394,010.35; price $468,084.30 > ~$468,050.22 > ~$468,084.30 (464F; 482E's mark). `cli.rs`, `ifc-runs.sh`, `page/check.py` s1, `sixteen-trim.sh` (also overhead ~$39,401.04, profit ~$34,672.91, Subcontract ~$142,733.73 from $142,543.73), `call482e.rs` (394_010.35, 468_084.30).
- `pricedas2.sh` m5c cottage: 1b31faf8c3ae2938 > f35e8ef8ce85461e > e298318b0949848a (464F/452B2; 485D's words). Without them fb6b4085357f6fc4, the tip's; sample abe1c2cbba0c2bb0 unmoved. Its EDGE counts are the tip's.
- `linesure/check.py` h, h2 printed estimate less marks: 96f21a0f2fec9b9f, 0d292a8c5fbb4ec6 > 82f1897630c70cc4, 117df238df8f1265 (464F, 452B2; the step-04 program, without 482E, gives the same two, so 482E adds marks only). h2 rests $340,974.19 > $349,541.77 (452B2, 464F); h rests $20,146.70 unmoved.
- Unmoved: clashes b5f7aca26cc3bb20; `namesout.sh` n6 as before (485D, 482E).

## Sums on `sixteen`
job file 4ef18e97639121c1 | printed estimate 9cad1d90dcab7a82 | clashes b5f7aca26cc3bb20 | verify list 3f7245a43711f4d0.

## For you
- A door with no hand: its bid request row reads `Known`, Note `hand not said; to verify on site: Check its hand.` The mark is as ruled; the hand is said twice: your wording.
- `tools/check.sh --window` runs none of the window crate's tests and reports FAIL. Use `cargo test -p buildos-app`.

## Checks on the final tree (base plus 01..06)
- `JOBS=4 tools/check.sh` whole, optimised test build: PASS. world 1184/0, cli 190/0, sheets 12/0, files 11/0, ifc 150/0, plans 241/0, roofing 122/0, bodies 84/0 (passed/failed). Command-line demonstrations 116 passed, none failed (`bids.sh` 103 PASS). Gates language, egress, name, clientdata --all, licences, window lock: pass. Port map not run (no BIMCraft source).
- `cargo test -p buildos-app`: 213 passed, 0 failed (run on the tree before the last three figure lines, which are outside that crate).
- Window: quietw, vocab4w, clashw, moneyw, fieldw: PASS, each on its first run, on the final tree.
- Not run: the other window demonstrations.
