# Judgment of call 431: the bearing's mends (2026-12-20)

A second judge on Opus that did not build them, briefed cold as a framer, an estimator and a structural engineer, on the program of the lead's tree with call 431's mends in. Its notes as written, with the program's old working name replaced by "(the working name)". What is decided about each finding is call 434 in `record/DECISIONS.md`.

# Judge 431 notes

## Baseline (j)
- 40x28 rect, short way: hand 31 joists (marks 0..480 in at 16), 868 LF, longest 28, rim 80. Program: same. Held.
- wall at y=14 under it, bear on "wall 1": hand 62 x 14 ft = 868 LF. Program: 62, 868, 14. Held. Notes (g) print under priced line on estimate. Held.
- (b) single wall at y=3, 3.99, 24.01: no cut, 31/868/28 Known, note "no joist is cut at wall-0008: a piece there would be under 4 ft" on estimate. y=4, 24: cut, 62/868/24. Held.
- P3 (framer/estimator): `show` prints none of the floor's notes (unknown bearing, no cut, EA between bearings); only `estimate` under a line does. Note names the path (wall-0008) not "wall 1".
- (a) Unknown bearing -> ~31 ~868 ~28, note "what these bear on is not known", vif lists it with $. Assumed bearing on Known wall -> ~. Known bearing on Assumed wall (status or height) -> ~. Held.
- (b) two cuts 12/15 -> 12,3,13: drops cut at 12 (shorter neighbour), 62 EA, longest 15; reversed order same. Three cuts 10/13/16 and cascade 6..21 by 3: 93 / 124, longest 12 / 9, all pieces >=4 by hand, both orders same. Tie 12.5/15.5 same both orders. Held.
- diag wall (0,2)-(40,26): hand 31 + 25 cut = 56 EA, 868; program 56/868/28. Held. P3: 6 joists run on over the wall with no word (note only when none is cut).
- L (0,0 40,0 40,16 20,16 20,28 0,28) + wall y=14: hand 47 EA / 688 / 16 ; program same. Held.
- Outline-made: L with 2 ft jog (0,0 40,0 40,26 21,26 21,28 0,28): program counts a 2 ft edge joist along the jog as one EA (840 LF = 15x28+14x26+28+26+2 by hand). Framer seat P3: inside the jog the floor spans the full 28 ft, a framer runs a 28 ft joist there; a 2 ft "joist" is counted with no word. Also with 12 ft jog the edge joist is 12 ft though floor beside it is 28 ft deep. Pre-existing, outline-made.
- U (0,0 36,0 36,24 24,24 24,12 12,12 12,24 0,24): 29 EA / 576 / 24; + wall y=6: 57/576/18. Consistent with: x=12 line one 24 ft joist, but x=24 line two 12 ft pieces (0-12 and 12-24) butting at the notch corner with nothing under; same at x=20 of the L (16 + 12). Inferred from totals (19x24 + 10x12), not from a piece list (none printed). P3 framer: one joist more than he'd order, a butt over nothing; asymmetric left/right.
- (c) wall outside floor, running with joists, 1 ft outside, along edge joist at 39.9: "no joist crosses", ~ figures. Partial wall 0-10 at y=14: 39 EA (k=0..7 within 10.5 ft) hand=prog. Wall -10..0.4: 32 (6 in past end reaches x=0 joist) hand=prog. Held.
- (c) wall under joists' ends (y=0 or y=28): figures Known as before, BUT note says "no joist is cut at wall-0008: a piece there would be under 4 ft". Estimator/framer P3-P4: the common case (an outside wall named as bearing) prints a short-piece warning under the priced line, not "crossed at the ends". Claim (c) says "crossed, cuts nothing": numbers held, words misleading.
- (d) refusals: 9ft2in, 9ft1.1in refused ("tops out 0.09 ft above"); 9 ft 1 in accepted; 4 ft refused "stops 5.00 ft under"; 6ft11in, 6ft11.9in refused; 7 ft accepted; wall on the floor's own level refused. Refusal in a list ("wall 1, wall 2") refuses all; file md5 unchanged. Held.
- P2 engineer: wall 7 ft tall under a floor at 9 ft accepted, figures Known, and nothing anywhere (show/estimate/carries/check) says it stops 2 ft under the floor with nothing drawn between. "joists bear on it, as that floor says", Known.
- (d) after: `measure` wall height 4 ft -> ~93 (still cut at the wall), note "wall-0008 stops 5.00 ft under this floor"; beam measured 12 ft -> "tops out 3.00 ft above". Held as claimed. BUT P2 estimator: `vif` says "nothing ... Every value that can be measured is Known" and `check` is clean while ~$ rides on an Assumed count; and the count still cuts at a thing that no longer reaches (93 not 31).
- (d) level elevation changed by editing the file (upper to 12, ground height 12), wall 9 ft tall: ~62, "stops 3.00 ft under this floor". Held. (check says file figures disagree -- expected after hand edit.)
- (e) not bearing then named: refused "wall-0008 is said not bearing". Named then said not bearing: ~62/~868/~14, note, check caution "Wall 1 is said not bearing, and floor 1 [floor-0007] says its joists bear on it". Back to bearing: Known. Held.
- P3 engineer/framer: an Assumed "not bearing" (a guess) refuses a Known naming by the floor, and the refusal does not say the not-bearing is only Assumed or whose it is. Order-dependent: named first then Assumed not bearing is accepted with a caution.
- (f) demolish after naming: ~62, note "wall-0008 comes down", check caution, vif lists it. Demolish before naming: accepted, ~. Held.
- P2 engineer/framer: a wall marked `temporary` (shoring) named as the bearing: joists cut there, 62 EA Known, no word in show/estimate/check. Once it is gone the joists span 28 ft; same hazard as demolish, not flagged. (f2.json)
- (h) "WALL 1", "Wall-0008", "BEAM-0010", "beam 1", "wall 1,wall 2" all held by path. "  wall   1 " (inner double spaces) refused "wall   1 is not in the job" (P4: typo refused, not silently wrong). Two "wall 1"s (basement, ground) refused with both paths. Held.
- P2/P3 engineer: `carries` h2.json: ground wall 1 that floor 1's joists bear on is said "stands on the floor alone there, which is ordinary for a partition" in the same block that says joists bear on it.
- P3 (h): a wall whose name is "wall-0008" (file edited; wall-0009) - typing "wall-0008" takes the path wall-0008 silently, no "also what wall-0009 is called". Beam called "Wall 1" and wall called "wall 1": refused with both paths. Renamed after naming: held by path. Held mostly.
- (i) rim line under demolished and unknown bearing: 80 LF Known, no bearing note. Held. P4: rim's note says "not in this count" on an LF line.
- P3 (b) boundary: wall (0,0)-(40,30) crosses joist k at y=k exactly; by the stated rule cuts at k=4..24 = 21 -> 52 EA; program 51. Same with (0,24)-(40,-6). One exactly-4-ft piece is taken as under 4 ft (float), while a straight wall at y=4 is cut. Also 3 diagonal+straight walls: my sim 98, program 97 (likely same cause). Order independence held over all 24 permutations of 4 walls.
- Joist at outline edge sits 3/4 in inside (inferred from longest 19.9813 with wall (0,8)-(40,20)).
- P4 words: naming "floor 1" or "ground" as a bearing says "floor 1 is not in the job" / "ground is not in the job", though show calls them that; by path it says "floor-0007 is a floor: joists bear on a wall or a beam".
- Beam with top 6 ft 11 in on ground refused "stops 2.08 ft under"; flush beam on floor's own level (top 0) accepted, cuts 62/21. Held.
- **P1 (a)/(d) BROKEN** estimator+engineer: nat.json. Level "ground" made with --status Assumed (elevation 0 ft, height 9 ft, "guessed off a section"); upper Known at 9 ft; wall 1 on ground --height "9 ft" Known; floor names wall 1. Whether the wall reaches the floor rests on ground's Assumed elevation (the same thing (d) turns Assumed when changed), yet joists 62 EA, 868 LF, 14 ft all Known, estimate $775.00 Known, vif "Nothing priced rides on it". (A wall --top upper is fine.)
- P2 estimator: across (c) no-cross, (d) no-longer-reaches, (j) removed, span switched: recap says "$X of it rests on something assumed" while vif says "nothing. Every value that can be measured is Known". Only unknown bearing (a) and demolish (f) reach vif.
- P1 confirmed the other way: nat2.json, upper (the floor's level) made --status Assumed at 9 ft, wall 1 (9 ft) and beam 1 (top 9 ft) on Known ground: 93 EA / 868 / 14 all Known.
- Side (not bearing): a joist line whose words give no size/spacing ("J") has no joist figures at all, quantity unknown. Pre-existing, not judged.
- (j) long way 40x28: hand 22 / 880 / 40, rim 56; wall x=20 -> 44 / 880 / 20; moved -2 -> 22 ft longest; moved to x=3 -> no cut. Removed -> ~22, "wall-0008 is not in the job: say what these bear on". Copy reads back, check clean. base.json (no bearing said) has no "bear" in file. Held.
- (g) held: whole joists carry neither note; both notes print under priced line.

## Verdicts
(a) broke (level status) ; (b) held, except a float edge at exactly 4 ft (P3) ; (c) held, words P3 ; (d) held as stated ; (e) held ; (f) held ; (g) held ; (h) held, path-beats-name silently P3 ; (i) held ; (j) held.
