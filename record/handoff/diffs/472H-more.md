# Hand-back: contract 472H, points 9 to 12, in part. Apply on the tip (472H already on it)

The lead's additions were read after a024d63 went back, and built before call 475 and 472H2 were seen.
Changed: `crates/app/src/scene.rs` only. Nothing in `crates/world`; no expectation edited; no script changed.

Built (tests red first in `marked_tests`; the door's test was rewritten when the swing came out):
- 10. A picked thing keeps its own color, no glow (`chosen_look`); red still where it stands in something. A picked door or window is one rectangle on its outside face, not a box through the wall (`opening_outline`).
- 12. A door on a plan: jambs, one leaf line on the wall's line, NO swing (call 118). The wall's outline stops at each jamb (`opened`). A window on a plan is as it was.

Not built, still owed under 472H2:
- 11 (window frame on all four sides). I tried a frame lapping the wall 3/4 in, 1/2 in proud: `trimw` (3) then FAILED twice (80 dots round the window where 100 are asked), because an unpriced window looked cased (call 193 A). Taken out. The sashes-by-type part was not tried.
- 9 (fascia at an outside corner): nothing changed. A new test shows two eave boards already cover the corner square, unmitred; 472H2 asks for a mitre. In lightw 03 the corner now reads closed behind 472H's mitred gutter.

Checks: `cargo test -p buildos-app`: 168 pass, 1 fails (`w452c_tests::walls_traced_by_their_faces_...`, fails alike on base 0a2daeee).
Window, on this diff's code over a024d63: toolsw, glassw, trimw PASS, each first run.
`dressw`, `builtw`, `tradesw`, `clashw`, `shinglew`, `lightw` NOT run on this diff's final code. Gates language, egress, name, clientdata --all: 0. Checksum demos and a judge not run. The tip moved after the runs; `git apply --check` passes on bafdd4e.

Pictures (tools 06, glass 08): the door reads as an opening with its leaf; the picked door stays brown.
Cannot trust: framer: no hand or swing on any door. Carpenter: the window still reads as a frame on two sides. Architect: the pale floor fill still crosses the door's opening on the plan.
