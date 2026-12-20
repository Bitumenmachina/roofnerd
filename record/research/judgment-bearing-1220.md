# Judgment of call 428: joists bearing between their ends (2026-12-20)

A judge on Opus that did not build it, briefed cold as a framer, an estimator and a structural engineer, on the program frozen at commit 7de795d4. Its notes as written, with the program's old working name replaced by "(the working name)". What is decided about each finding is call 431 in `record/DECISIONS.md`.


Seats: (1) framer, (2) estimator, (3) structural engineer.
All jobs made up, in this folder.

## Base case (40 x 28, wall down the middle) -- a.json
Commands: new/level/level/type floor/type wall/type beam; floor level-0003 type-0004 0,0 40,0 40,28 0,28; line "Floor joists, 2x10 at 16 in" joists;
set joists_span "the short way"; wall level-0002 0,14 40,14 top level-0003; set joists_bear_on wall-0008.
By hand: 40*12/16=30 spaces -> 31 joists x 28 = 868 LF; cut at 14 -> 62 pieces, 14 ft.
Program: joists 62, joist length 868, longest 14, rim 80. HELD.
Before the span was said, figures were ~ Assumed (good).

F0 (P4, all seats, high): `show` heads the job "(the working name)/made-up-job-a" -- the old folder name the program left (call 403 says (the working name) is gone).
Also: `floor` given a wrong type name says "floor-type-0004 is not a floor type" - fine.

## 1. Claims on other sizes
- b.json 36x26, wall at y=11 (off centre): by hand 28 joists x 26 = 728 LF; pieces 11 and 15 -> 56, longest 15. Program 56 / 728 / 15. HELD.
- c.json 32x30, wall y=10 + beam y=20: 25 x 30 = 750; 75 pieces of 10. Program 75/750/10. HELD.
- Same named twice ("wall-0008, wall-0008, beam-0009"): taken once, figures same; the set line echoes the doubled text as said while show lists it once. P4 low.
- "wall-0008,,beam-0009" (an empty name between commas) accepted without a word. P4 low.
- F1 (P3, framer/estimator, high): "WALL-0008" refused ("is not in the job"); and the wall's own name as `show` prints it, "wall 1", is refused: "buildos: wall 1 is not in the job". `show c.json wall-0008` heads it "wall-0008  wall 1  [wall]". The brief says "by name"; only the path is taken. A framer reading `show` would type "wall 1". Words of the refusal are also wrong: there IS a wall 1 in the job.

- d.json 40x32, three bearings (walls y=8, y=16, beam y=24): 31 x 32 = 992; 124 of 8. Program 124/992/8. HELD.
- e.json 40x28 skewed wall (0,10)-(40,18): by hand joists lie at x=3/4 in .. 40 ft-3/4 in (first and last inside the edge by half a 1 1/2 in joist; inferred); longest = 28-10.0125 = 17.9875. Program: 62 / 868 / "17.9875 ft". Count HELD.
  F2 (P4, framer, high): "joist longest 17.9875 ft" -- a framer reads feet and inches (17' 11 7/8"); four places of a foot is a machine's figure.
  F3 (P2, framer/estimator, high): on the skewed bearing every piece is a different length (about 10 to 18 ft) but all the program gives is 62 EA and longest 17.9875. The order he would write from it is 62 x 18 ft; what he would buy is a spread of 10s to 18s. Same on b.json (off centre at 11 of 26): 56 EA, longest 15 -> 56 x 16 ft from the figures, where he would buy 28 x 12 + 28 x 16. No figure gives the pieces by length.
- f.json bearing that stops partway (wall 0,14-20,14 on 40x28): by hand joists left of 20 ft + 6 in = 16, so 31+16 = 47 pieces, 868 LF, longest 28. Program 47/868/28. HELD.
- g.json bearing end 5/5.9/6/6.1/7 in short of a joist line (joist at x=20.0625 ft): 47,47,47,46,46. Rule (c) HELD as stated, exactly at 6 in.
  F4 (P2, engineer/framer, medium-high): the 6 in run-on past a wall's end means a joist that lies up to 6 in beyond the end of the wall is cut there and its two pieces butt over nothing. Nothing is said of it. An engineer would read the count as "these joists bear"; a framer would not end a joist in the air -- he would run it through or put a header/flush beam there.
- Bearing 5/6/7/0 in from the joists' end (wall parallel to the 40 ft edge, y = 5 in etc.):
  5 in -> 31 EA, Assumed, flagged "wall-0008 cuts none of these joists; ..." (HELD c, d)
  6 in -> 62 EA, longest 27.5, joist length 868, all Known.
  7 in -> 62 EA, longest 27.4167, Known.
  0 in (wall on the floor's edge) -> 31, Assumed, flagged cuts none. HELD.
  F5 (P1, framer/estimator, high): a bearing wall 6 or 7 in in from the edge doubles the count: 62 EA (31 of them 6 or 7 in long stubs) said as Known, priced as 31 more full joists. A framer buys 31 joists that run over the wall to the rim. The "under 6 in is not made" rule lets through a 6 in "joist". Anything a few inches long is a block, not a joist; an estimator ordering from `joists` buys 31 extra 2x10s. Also the program says "joist longest 27.5" which, with 62 EA, sends a 28 ft order of 62.

- h.json two walls (y=14 and y=14+d) both named: d=4 in second wall refused at drawing (walls overlap) -- not this feature. d=5: 62 EA, longest 14.4167, Assumed, flagged "wall-0008 cuts none of these joists" (the 5 in piece not made; HELD c). d=6 and d=7: 93 EA, longest 14 -- 31 stubs of 6/7 in counted as joists, Known. Same as F5 (P1).
  F6 (P3, framer/engineer, medium): at d=5 the flag says wall-0008 "cuts none of these joists", though every joist crosses it and bears on it; it was the 5 in piece that was not made. Which of the two walls is said to cut nothing depends on the order the cuts are made, not on which one the joists sit on.

## 2. Shapes
- L.json L floor 0,0 40,0 40,16 20,16 20,28 0,28, short way (along y). No bearing: 32 EA, 688 LF, longest 28, rim 80. Probing with partial walls: 15 joists of 28 (x<20), 16 of 16 ft (x 20..40), one 12 ft at the notch's edge (x=19.94, y 16..28) -> 420+256+12 = 688. Rim 40+20+20 = 80. Sensible.
  Wall 0,8-40,8 named: 63 = 32 + 31 crossing. HELD. Wall 0,20-40,20 (in the notch past x=20): 48 = 32+16. HELD (the line through the notch, where there is no floor, cuts nothing there).

- U.json U floor 0,0 36,0 36,30 24,30 24,12 12,12 12,30 0,30, short way (along y): 29 EA, 696 LF, longest 30, rim 72. By hand (9 of 30 + 1 of 18 at the notch edge + 9 of 12 + 10 of 30) = 270+18+108+300 = 696. Wall y=20 across all, through the notch: 49 = 29 + 20 legs' joists. HELD.
- k.json long way, 40x28, wall x=20: 22 of 40 = 880; named 44 / 880 / 20; rim 56. HELD.
  F7 (P2, framer, high; not new in 428 but met here): with no bearing named, "joist longest 40 ft" (long way) and 28 ft (short) are said Known with no word that no yard stocks a 2x10 that long (2x10 is commonly stocked to 20 or 24 ft). A floor that plainly needs a bearing is figured as one stick end to end.
- n.json way not said, wall named: 62 EA ~ Assumed, flag "joists usually span the short way: say which way these run". HELD (d).
- p.json wall parallel to the joists (x=20) and parallel exactly on a joist line (x=20.0625): 31, Assumed, "wall-0008 cuts none of these joists". HELD (d).
- q.json beam on the floor's edge (y=28): 31, Assumed, (cuts none). HELD.
- s.json a 1 ft wall (10,14-11,14): cuts the one joist at x=10.73 -> 32 EA, Known. HELD (c). Framer: a 28 ft joist cut in two over a 1 ft stub wall, said Known -- with a 2 ft run (1 ft + 6 in each end) it is barely true; fine.

## (b) moving
- a.json: `move a.json wall-0008 --by "0,-2" --alone` -> pieces 12 and 16: joists 62, 868 LF, longest 16. Nothing set on the floor. HELD.

## 5. Money -- m.json (40x28, wall y=14, line priced $12.50/EA)
- Before naming: 31 EA x $12.50 = $387.50. After `joists_bear_on wall-0008`: 62.00 EA x $12.50/EA = $775.00. `estimate` shows only "62.00 EA $12.50/EA $775.00" and "! its quantity: blocking, hangers and doubled members are not in this count".
  F8 (P1, estimator, high): naming a bearing doubled the line's dollars at the same price per EA, with not a word. The price per EA was put on when one EA was a 28 ft stick; now one EA is a 14 ft stick, and the line, the estimate and the job cost carry $775 as Known. Nothing on the line, the estimate or the flagged values says the piece the price is for changed length, and the line's name ("2x10 at 16 in") names no length. The EA price is not tied to a length anywhere. An estimator who priced 28s is out $387.50 on this floor; one who priced 14s and then removes the wall is short by the same.
- Line priced by joist_length ("Floor joists by the foot, 2x10", $1.10/LF): 868 LF, $954.80, unchanged by naming or removing the bearing. HELD (a: cutting adds and loses nothing). That is the honest line; but see F10 on lap.
- F9 (P1, estimator/engineer, high) -- BREAKS (d): `set m.json floor-0007 joists_bear_on unknown --status Unknown --source "made up"`: the figures go back to 31 EA, 28 ft, $387.50, and are shown KNOWN (no mark: "=   joists 31 EA", "=   extension ... 387.5 $"). Only the field itself is listed flagged ("? floor-0007 floor 1 joists bear on: unknown"). The brief's (d): "as sure as the least sure of ... the bearing as said". Said Unknown, the count and the money should be Unknown or at best Assumed. Set Assumed, they do go ~ (checked). So "I do not know what they bear on" gives a sure 28 ft one-piece count and sure dollars.
  Also: set with --status Unknown but a value ("wall-0008") is refused: "floor-0007 joists bear on: marked Unknown but carries a value" -- fine, but the words "carries a value" are a program's (P4).
- With the bearing Assumed, `rim length` also goes ~ Assumed though the band does not depend on what the joists bear on (P4, claims too little; low cost).

## 6. The record -- m.json (wall-0008 named)
- `carries m.json`: "wall 1 [wall-0008], 40.00 LF, bearing not said / carries: the joists of floor 1 [floor-0007] bear on it, as that floor says / stands on: nothing found under it for 40.00 LF (no footing)" and "Walls whose bearing is not said, with something standing on them: 1".
  F11 (P2, engineer, high): the wall is called "bearing not said" on the same screen that says joists bear on it. The floor's say is not taken as the wall's.
- `set m.json wall-0008 bearing "not bearing" --status Known` is taken ("no measure changed"). Then carries says "said not bearing (Known)" AND "the joists of floor 1 bear on it, as that floor says"; the floor still cuts its joists at it, 62 EA / $775 all Known; no flag; `check` says "its figures agree with what is drawn".
  F12 (P1, engineer/estimator, high): two Known statements that contradict each other stand side by side, and the count and dollars rest on the one the wall denies. Nothing is flagged, check passes, vif is empty.
- `vif m.json` and `vif c.json`: "Verify in field: nothing." -- a wall said to carry a floor, standing on nothing (no footing), and a 32 ft beam carrying joists with no post under it, give no field question. (P2, engineer, medium: the claim (g) is that nothing is found structurally, so this may be by design; but a framer would want "what does this bear on" asked.)
- `structure c.json`: lists Beam 1 with its typed size; says nothing of the floor's joists bearing on it, and nothing of what holds the beam up. (P3, engineer.) "Beam 1" capital, "wall 1" lower case on the next verb (P4).
- `show m.json wall-0008` "thickness 0.375 ft" for a 4 1/2 in wall (P4, pre-existing).

## 7. Changing things after
- r.json remove the named wall: figures go ~ Assumed, 31 EA, flagged "wall-0008 is not in the job: say what these bear on"; estimate shows ~31.00 EA ~$387.50 with the same words. HELD (d). `remove` itself says only "removed wall-0008", not that a floor's joists named it (P3, estimator).
- Drawing a wall again gives a new name (wall-0009 / wall-0010); a removed name is not reused, so a new wall does not silently take the old bearing. HELD.
- dm.json `mark dm.json wall-0008 demolish --status Known --source "made up"`: the floor still cuts its joists at the wall coming down: 62 EA, longest 14, $775, all Known, no flag on the floor. `vif` does ask it: "The joists of the floor above cross it: once it is down, nothing is found under them for 40.00 LF" but heads it "no dollars riding on it" -- $387.50 of the joist line rides on it. `carries` still says "said bearing (Known) / carries: the joists ... bear on it" without "comes down".
  F13 (P1/P2, engineer/estimator, high): a floor's joists counted as bearing on a wall the job demolishes, said Known; and the VIF list says no dollars ride on it. The money sorting of the VIF list puts it last.
  (P4) vif prints "check: ?in the wall" -- garbled.
  Note: `mark` without --status refused; the usage line for mark does not show --status (P4).

- Floor boundary: no verb changes it (`move` refuses a floor; `set ... boundary` is read as a line's field). Done by editing a copy of the file (bd2.json, boundary 40x20): `check` says "figures in the file do not agree with what is drawn for: floor-0007"; `show` works them again: 31 x 20 = 620 LF, pieces 14 + 6 -> 62, longest 14. Right by hand. (P3: a framer cannot change the floor's outline without redrawing it, which loses its lines and its bearing.)
- Save, copy, read back: cp m.json cp1.json; `check cp1.json` "reads, ... saving it back writes the same file"; bearing and 62 EA read back. plain.json (no bearing said): no "joists_bear" anywhere in the file. (f) HELD as far as I can test (I have no older program to compare a byte-for-byte save with).
  (P4) the file's own keys are keys that begin with the old working name's two letters -- the old (the working name) prefix in a format the brief holds to a person's standard.

## (e) Refusals -- e1.json; each checked with cmp against a copy: file unchanged every time
- "wall-0099" -> "wall-0099 is not in the job"; "level-0002" -> "is a level: joists bear on a wall or a beam"; type, floor likewise; "wall-0008, wall-0099" refused whole; "" -> "name the wall or the beam the joists bear on"; field on a wall -> "not a field that can be set on wall-0008; ..." (a long machine's sentence, P4); wall of the floor's own level -> "wall-0009 stands on this level: joists bear on a wall of a level below, or on a beam". HELD.
- F14 (P1/P2, engineer, high): what is NOT refused:
  * a wall two levels down that stops a level short: floor-0011 at 18 ft named wall-0008 (ground, top at the 9 ft level): taken, 62 EA Known, no flag. The joists are cut over a wall 9 ft below them.
  * bt.json a beam whose top is 5 ft above the ground level, under a floor at 9 ft: taken, 62 EA Known.
  * a beam ON the floor's own level (beam-0009 on upper, top 8 ft above that floor -- a beam in the room above): taken, 62 EA, longest 18, Known. A wall of the floor's own level is refused for exactly this reason, a beam is not.
  The program never asks whether what is named reaches the underside of the joists.

## 4. What a framer would order (lap and band)
- 40x28 one centre bearing: pieces 14. With a 1 1/2 in band each end and a 3 in lap over the wall (IRC R502.6.1 asks joists from opposite sides to lap at least 3 in -- from memory, not checked here), one piece = 14 ft - 1 1/2 + 1 1/2 = 14 ft 0. Leaving out lap and leaving in band cancel: 14s, right, by luck, with no slack. A double band or a 1 3/4 in LVL rim and a 4 1/2 in lap over the whole wall top -> 14 ft 1 in -> 16s. 
- b.json 11 / 15: 12s and 16s -- right sticks, but the figures say only 56 EA longest 15 (F3).
- F10 (P1, framer/estimator, high): c.json 30 ft with bearings at 10 and 20: program says longest 10, 75 EA. The middle piece has no band to give back and laps at BOTH ends: 10 ft + 1 1/2 + 1 1/2 = 10 ft 3 in -> a 12 ft stick. Ordering 10s from "joist longest 10" leaves the middle 25 short. Same on d.json (8 ft between bearings at 8, 16, 24): 8 ft 3 in -> 10s, program says 8. Between two bearings, leaving out the lap is wrong.
- F5 stubs (6 in pieces) and F7 (40 ft one-piece, long way) send wrong lumber outright.
- Joist length LF leaves out the lap: 31 x 3 in = 7.75 LF a bearing on the 40 ft floor; small, and said nowhere except "blocking, hangers and doubled members are not in this count" (lap is not named).

## 8. Words (all seats)
- "joist longest" (P4): a framer says "longest joist". "17.9875 ft", "27.4167 ft", "14.4167 ft" (P4, F2).
- "rim length" while the brief and a framer say band / rim joist: acceptable; one word should hold.
- "figures worked out again on: floor-0007" after every set (P4, a machine's line).
- "wall-0008 cuts none of these joists" -- true only in the program's sense (F6); a framer reads "these joists do not sit on it", which is false at 5 in from the end.
- "say what these bear on" -- short, good. "joists usually span the short way: say which way these run" -- good.
- The note on every figure "blocking, hangers and doubled members are not in this count" -- good, but lap and stubs are not named.
- The names a person sees ("wall 1", "Beam 1"/"beam 1") are not the names the field takes (F1).
- (g) Nothing claims adequacy: carries/structure/vif say "it is not an engineer's finding", "nothing in this program sizes a beam". HELD.

## SHORT LIST, costliest first
1. P1 (estimator) F8: naming a bearing doubles the EA count at the same $/EA; line dollars double ($387.50 -> $775.00), Known, nothing said that the EA is now a shorter stick.
2. P1 (estimator/engineer) F9: bearing set `unknown` (Unknown) -> 31 EA, 28 ft, $387.50 shown KNOWN. Breaks (d).
3. P1 (framer/estimator) F5: a bearing 6-7 in from the joists' end (or two bearings 6 in apart) makes 31 more "joists" 6-7 in long, Known; 62 or 93 EA.
4. P1 (engineer/estimator) F12: wall set "not bearing" (Known) still cuts the joists, Known; carries prints both; check passes.
5. P1/P2 (engineer) F14: a wall or beam that does not reach the floor (wall two levels down; beam topping 4 ft low; beam on the floor's own level) is taken and cuts, Known.
6. P1 (framer) F10: between two bearings the piece needs lap at both ends and has no band: 10 ft said where a 12 is bought (8 where a 10).
7. P1/P2 (engineer/estimator) F13: a wall marked demolish still carries the count, Known; VIF asks it but says "no dollars riding".
8. P2 (framer/estimator) F3: no pieces by length; off-centre or skewed bearing gives one count and one longest -> wrong order.
9. P2 F4: a joist up to 6 in past a wall's end is cut and butts over nothing; F11 carries calls the named wall "bearing not said"; F7 40 ft one-piece joists said with no word.
10. P3 F1: the name `show` prints ("wall 1") is refused; only the path is taken. F6 "cuts none" says the wrong wall. No verb changes a floor's boundary.
11. P4: "(the working name)/" in show's heading and the old two-letter prefix in the file; "17.9875 ft"; "figures worked out again on"; "check: ?in the wall".

Claims: (a) held (figures right in every case worked; LF unchanged) -- but see stubs F5 and lap F10. (b) held. (c) held as stated, exactly at 6 in (but F4, F5 show the rule itself misleads). (d) BROKE (F9 Unknown bearing gives Known figures; also F12, F13, F14 Known on a contradicted, demolished or out-of-reach bearing). (e) held for every case named (file unchanged), but does not refuse things out of reach (F14). (f) held as far as testable. (g) held.
