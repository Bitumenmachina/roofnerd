# Hand-back: contract 472H, points 9 to 12, in part. Base f6e6a5b (472H on it as 19dc4f9b)

The lead's additions were read after a024d63 went back, and built before call 475 and 472H2 were seen.
Changed: `crates/app/src/scene.rs` only. Nothing in `crates/world`; no expectation edited; no script changed.

Built (tests red first in `marked_tests`; the door's test was rewritten when the swing came out):
- 10. A picked thing keeps its own color, no glow (`chosen_look`); red still where it stands in something. A picked door or window is one rectangle on its outside face, not a box through the wall (`opening_outline`).
- 12. A door on a plan: jambs, one leaf line on the wall's line, NO swing (call 118). The wall's outline stops at each jamb (`opened`). A window on a plan is as it was.

Not built, still owed under 472H2:
- 11 (window frame on all four sides). I tried a frame lapping the wall 3/4 in, 1/2 in proud: `trimw` (3) then FAILED twice (80 dots round the window where 100 are asked), because an unpriced window looked cased (call 193 A). Taken out. The sashes-by-type part was not tried.
- 9 (fascia at an outside corner): nothing changed. A new test shows two eave boards already cover the corner square, unmitred; 472H2 asks for a mitre. In lightw 03 the corner now reads closed behind 472H's mitred gutter.

Red first: `a_selected_thing_keeps_its_own_colour`, `a_selected_door_has_one_outline_on_its_outside_face`, `a_walls_outline_is_open_across_a_door`, and the door test as first written (with a swing). The door test as it now stands was not seen red. The fascia test passed on its first run.

Checks: `cargo test -p buildos-app` on the base with this diff: 173 pass, 1 fails (`w452c_tests::walls_traced_by_their_faces_...`, which failed alike on 0a2daeee without any of this).
Window, this code over a024d63 (before the later checkpoints): toolsw, glassw, trimw PASS, each first run. dressw, builtw, tradesw, clashw, shinglew, lightw, checksum demos and a judge NOT run on it. Gates language, egress, name, clientdata --all: 0 (over a024d63).

Pictures read from that last run: tools 02, 04; glass 08, 09; trimw 06. From earlier runs, before the swing and the lap came out: glass 01, 08; tools 04, 06; light 03.
Seen: the door is a gap in the wall with its leaf; the picked door stays brown in one outline.
Cannot trust: framer: no hand or swing on any door. Carpenter: the window's head and left frame are faint white on white. Architect: a pale floor fill still crosses the door's opening, and two small ticks show mid-leaf (tools 02).
