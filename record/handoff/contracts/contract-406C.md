# Contract 406C: the card that says "Priced as", whole in every window (2026-12-19)

Call 406 has the finding and the four decisions; `demos/cardw.md` has the card's
rule (call 283) and its hand figures.

**The worker may touch**: `crates/app/src/panels.rs` (the card of the tool in
hand and its "Priced as" part only), and where the card's parts are measured or
named for the map, the smallest change in `crates/app/src/tools.rs`,
`theme.rs` or `map.rs` that the mend needs, each said; `demos/cardw.md` and
`demos/cardw.sh` (K4 for a card with "Priced as", K7's two boxes, by call 406
and nothing else; a line for "Priced as" being whole, like K2, added for Wall
and Door). No control's name changes (every script finds controls by name).

**Must not change**: any number of the model, any word on a screen, any other
expectation of any demonstration, any test. `pricedcardw`, `toolsw`, `quietw`,
`lettersw`, `screensw` and `firstw` pass as they do now.

**Order.** `demos/cardw.md` first: the parts of Wall and Door with "Priced as"
at the three windows, by hand, and where "Priced as" goes down a line. Then the
script's lines, red on the program as it is. Then the mend. Then
`tools/window-run.sh cardw`, and the others named above, each alone, and their
pictures read (every picture of `cardw`, the card in each).

**Hand back**: the diff, the hand figures beside what the map measured, each
run and its result with the pictures read, K7's new boxes, what is not right.
No commit, no push.
