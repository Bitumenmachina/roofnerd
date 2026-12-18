# Piece S (contract 290S), first round: the builder's report as the lead took it down (2026-12-08)

The builder's tool would not write its report file, so it reported in words; this is that report, shortened by the lead. Ruled in DECISIONS.md call 296.

**Built** (checkpoint 2e37969; six files: `crates/app/src/panels.rs`, `theme.rs`, `sheet.rs` one line, `demos/saidw.sh`, `demos/saidw.md` one paragraph, `README.md` one line).
- `said_in_lines(message, per_line, most)`: a message needing more than `most` lines gives its first `most` less one and then "The rest is under What was said." The strip asks for 78 letters and four lines; the capital is given to the first line only.
- `strip_h(lines)` = the greater of 28 and 10 + 16 a line. `said_clear(doc)` raises the right panel's foot by the strip's height and 8 (and 36 where the pointer's chip can stand, 54 for a tool's card) when the strip, as wide as its longest line, would reach under the panel. The dock is unchanged.
- `theme::kinds_name`, `clash_pair` ("duct and pipe", "two pipes"), `clash_mark` (the pair and ", in {room}"). The Clashes tab's second line now reads the pair the same way ("two pipes" where it read "pipe and pipe"). The map name stays "Tag clash {words}".
- One test rewritten as the contract says (`a_message_is_broken_between_words_in_four_lines_and_never_cut_with_dots`; its old checks at 78, at 40 and the empty message kept); one added (`a_clash_mark_says_what_meets_what_and_in_which_room`). 136 tests pass. `tools/gate-language.sh` passes.

**Red proofs.** The test on the old body gave two lines where four were wanted. `saidw` on the programs of be71502 failed both runs with 22 red lines; there the strip lay under the right panel by 255 by 62 dots at 1024 by 696 x1.50, 84 by 54 at x1.30 and 133 by 42 at 720 by 520, and the marks read "in utility" and "outside any room".

**Window runs on the builder's frozen programs.** First run passed: `quietw`, `cardw` (65 lines), `screensw`, `lettersw`, `toolsw`, `clashw`, `moneyw`. Failed twice: `tradesw` (line 16 wants "clash in ..." or "clash outside any room" and got "clash duct and beam, in living room", "clash duct and pipe", "clash equipment and pipe, in utility"; not edited, the contract's stop) and `saidw` (36 lines, 5 red).

**The five red lines of `saidw`.**
- S3 on the bench: the tool chest is open there, so the strip stands aside and there is no strip while the message stands.
- S7 and its row check: marks that would stand on one another are not all drawn; of eleven clashes 5 marks stood from far and 7 from near, where the programs of before showed 6 and 9.
- S4 at x1.30, the dock: the foot row moves one dot (592 to 593) when the strip's height changes; the same one dot on the programs of before.
- S4 at x1.30, the height: a line measured 16.23 against 15.38 by the script's difference of two heights, 0.85 units where it allowed 0.82.

**Measured heights** of the strip with one, three and four lines: at x1.00 28.0, 58.0, 74.0; at x1.50 28.0, 57.3, 73.3; at x1.30 28.5, 58.5, 73.8.

**What read wrong to the builder as a first-time user.** At the two smaller windows an item's panel is left two or three rows and "more below" while a four-line message stands. From far, six of eleven crosses carry no words. A message's card can still lie under the right panel at small windows. The view's lists at small windows could reach over a long strip.

**Refused by the builder:** any change to `tradesw`, to the bench or to when the strip stands aside; thinning or shortening the marks; widening its own allowances; a commit or a push.
