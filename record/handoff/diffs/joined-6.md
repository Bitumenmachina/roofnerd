# joined-6: 485D, 485D2, 440S1f, 472K2, 482E (464D's words standing), 440S1g

Start commit: 9e24065. Apply joined-6-steps/01..06 in order. Each tree is not checked alone; the final one is.

## Steps
- 01 485D: joined by hand `cli/main.rs` usage (both), `export.rs` (yard Note: size first, hand last; bid row: 464's names and the hand), `view.rs` (both). Mended: `doorhand.sh` check 5 finds a row by the thing's number (464).
- 02 485D2: clean.
- 03 440S1f: `cli/main.rs` usage (both). **A defect of the join, mended:** `bids.rs` looked a row's unit up by path where the Ref is now a number, so a price per SY or SQ was read as per SF (`bids.sh` r3 red). Now `things.path()`.
- 04 472K2: clean.
- 05 482E, as ruled: marks, `sure.rs`, to-verify Notes, head counts joined; 464D's named line kept. `laid_out_for(.., with_nothing)` stays, so an older request's row of 0 is matched; the named line is written either way. `view.rs` `total_of` stays `pub(crate)` for crews; the unused `stands` map is gone.
- 06 440S1g: clean.

## 482E's expectations dropped (never on the branch)
"N rows of 0 left off", at: `cli/tests/call389.rs`, `cli/tests/call410.rs` (and its 3 asserts), `world/tests/call389.rs` (both), `world/tests/call411.rs`, `demos/yard.sh` (y0a, y12a/b, y17b), `yard.md`, `unitprice.sh` u19a (19), `unitprice.md`. The tip's expectations in all of those stand. `linesure.sh`, `.md`, `check.py` 4a/4b now expect the named line. `export.rs` `nothing_left_off`, `is_left_off_said` and their uses are gone.

## Expectations moved where pieces meet (old > new)
- `call233m.rs`, `devices.sh` verify list: 24a2db0e530cee92 (485D) / 30db99b6e6222556 (482E) > 3f7245a43711f4d0. With `~` off the dollars it is 24a2.. to the letter.
- `doorhand.sh` 7 and `crew.sh` c6, printed estimate: f4e624b8646cd803 > 86f84087f34a32d9 (482E's marks).
- `pricedas2.sh` m5c cottage: f15f8929d7f70fbb > f35e8ef8ce85461e (485D's words). Without them still c5ab61aa651ebf27; sample house abe1c2cbba0c2bb0 unmoved.
- `namesout.sh` n6 Door hardware: ("1", "", Known) > ("1", "door 1: hand not said", Assumed): 485D's words, 482E's mark of an Assumed door.
- `linesure` h2 (starter's later waste): ab795b3cd8f6ec7a > 0d292a8c5fbb4ec6 (the same from step 04's program, so 482E adds marks only); rests $345,513.13 > $340,974.19 (less the $4,538.94 `bids.sh` b0s already moved).
- `world/tests/call482e.rs`: finds a row's line by the thing's number (464).

## Sums on `sixteen`
job file 945f47204b9a39b0 | printed estimate 86f84087f34a32d9 | clashes b5f7aca26cc3bb20 | verify list 3f7245a43711f4d0: 93 questions, $27,003.44 (485D's nine doors; 482E's `~`).
452C4b was on the start commit; it moves none. 464F is yours to apply; no checksum retaken for it.

## For you
- A door with no hand: its bid request row reads `Known`, Note `hand not said; to verify on site: Check its hand.` The mark is as ruled; the hand is said twice: your wording.
- `tools/check.sh --window` runs none of the window crate's tests (`--lib` errors, no library target, and the error is filtered out): it reports 0 passed and FAIL. Run them as `cargo test -p buildos-app`.
- One warning in the earlier base's build (`app/map.rs` unused import) is gone on 9e24065.

## Checks on the final tree
All on 9e24065 plus steps 01-06 (same tree as these diffs give). Tests in an optimised test build (debug assertions on).
- `JOBS=4 tools/check.sh` whole: PASS. world 1172/0, cli 190/0, sheets 12/0, files 11/0, ifc 150/0, plans 241/0, roofing 122/0, bodies 84/0 (passed/failed).
- Command-line demonstrations: 115 passed, none failed (`bids.sh`: 103 PASS, 0 FAIL).
- Gates language, egress, name, clientdata --all: pass. Licences, window lock: pass. Sample house 945f47204b9a39b0.
- `cargo test -p buildos-app`: 199 passed, 0 failed. The known red test is green on 9e24065.
- Window: quietw, vocab4w, clashw, moneyw, fieldw: PASS, each on its first run.
- Not run: port map (no BIMCraft source here); the other window demonstrations.

## 440S1g against its own notes
`bids.sh` moved lines: 482E's h2 (now like for like, +$97.84) and a1q (no longer says How sure); 440S1g moved "Dana Lee Ann May Oak Elm" marked > whole.

## The tip since 9e24065
Through 59a5a3c, step 01 does not apply clean: `cli/main.rs`, `cli/tests/call233m.rs`, `demos/pricedas2.sh` conflict (464F's lines, yours to join). Later steps not tried there; nothing here was run on that tip.
