# A floor by its walls and a wall typed by its face, judged again (cloud judge, 2026-12-25)

As it arrived, whole. The judge applied the hand-backs 452C2 and 452C3 to its own copy on c4199a5d. What is decided is call 466.

```
JUDGMENT: 452C2 and 452C3, a floor by its walls and a wall typed by its face (one part, complete)

COMMIT AND HOW IT WAS SET UP
On c4199a5d. Command line only.
- 452C2.diff, git apply --3way: one conflict not on your list, crates/world/src/vif.rs, where the estimate's lines are gathered. HEAD has call 456's allowance comment there; the diff has the by_walls / on_walls block. I kept the block and HEAD's comment.
- 452C3.diff: conflicts only in the usage text of crates/cli/src/main.rs (wall row from 452C3, floor and field rows from 452C2) and in demos/README.md (both kept). Nothing else met.
- README: apt and rustup lines not run (cargo was already on the machine), clone line not run. `pip install ifcopenshell` ran (0.9.0.post1). `tools/quiet.sh cargo build -p buildos`: 4 min 58 s, passes.
- Demonstrations run on this merged tree: slabfollows 69 PASS, slabedge 23 PASS, wallface 38 PASS, 0 FAIL.
- NOT run: cargo test, the gates, the other demonstrations, the window. The command line's verb list has no undo, no copy of a wall to another level, and no change of a drawn wall's type, so those three were not judged.

THE 18, RUN AGAIN (hand | program)
1. Mended. Walls taped 10 in: 815.3611 SF, 115.3333 LF, concrete 10.5695 CY | same; the reply says before and after. Assumed wall taped 8 in: 805.7778, 114.6667 | 805.7777, 114.6667, then Known.
2. Mended. (a) wall replaced by 12 in: 802.375, 114.5 | same. (b) addition: 1,090.25, 138 | same. Still no verb changes a drawn wall's type.
3. Mended when laid: 1,640.25 with a NOTE of 90.25 SF; with --open 1,550, 200 | same. Not when the floor FOLLOWS (new 7), nor when a court wall is replaced (new 5).
4. Mended by the type's name: all seven 796.25, 114 | same. Not mended for an assembly applied to the floor itself (new 6). Trade abbreviations fall the wrong way (new 8).
5. Mended: all four 768, 112 | same.
6. Mostly mended: floor's reply, show, takeoff, estimate, and the estimate, supplier, subcontractor and PM files (csv and xlsx) say it. `estimate by-item` does not.
7. Mended: 40 x 28 with --face outside, 1,120, 136 | same. Without --face, 1,154.25, 138, and the reply now says "on its center line".
8. Mended: 848.84, 116.57 | same; check blames no wall.
9. Mended: 502.25, 90, with "wall 1 and wall 3 run on 12 ft past the floor". The figure is still Known.
10. Mended for buildings apart: 420.25, 82 | same. Not for two that touch at a corner (new 4).
11. Not mended, as the builders say. See THE SAMPLES.
12. Mended: gaps of 6 in, 3 in and 1 in each named, with the two walls.
13. Not mended (listed in call 460): brick as its own wall is "a courtyard, 740.25 SF".
14. Half mended. It now says "rename one of them", and there is no way to: `rename "House slab, 4 in" "X"` answers "is not an item of the job".
15. Not mended (listed): 6 in slab with "Slab on grade, 4 in": hand 15.48 CY | 10.32 CY; no edge form line.
16. Not mended (listed). The takeoff does say a room's area is "the floor inside the walls".
17. Mended for types called a slab: BASESLAB. "SOG 4" on the lowest level is written FLOOR.
18. STATUS.md lines 65 to 69 still list the slab as not following; right until these differences are committed.

NEW FINDINGS, WORST FIRST
Start for each, unless said:
  B=target/debug/buildos; K="--status Known --source plan"
  $B new j.json "Made up"
  $B level j.json ground --elevation "0 ft" --height "9 ft" $K        (level-0002)
  $B type j.json wall "2x6 wall" --thickness "6 in" $K                (type-0003)
  $B type j.json floor "House slab, 4 in" --thickness "4 in" $K       (type-0004)
HOUSE = $B wall j.json level-0002 type-0003 --points "0,0 32,0 32,24 0,24" --closed --height "9 ft" $K   (wall-0005 to 0008)
LAY = $B floor j.json level-0002 type-0004 --walls $K                 (floor-0009 after HOUSE)

1. WRONG CERTAINTY. A floor laid as a guess becomes Known the first time it is worked again.
   HOUSE; $B floor j.json level-0002 type-0004 --walls --status Assumed --source "not on the plan, my guess"   (796.25, Assumed: right)
   $B measure j.json type-0003 "wall thickness" "8 in" --source tape
   Program: "805.78 SF ... now Known". The saved boundary reads status Known, source "the outside face of the walls on ground (not on the plan, my guess)". With a $2.00/SF line on it, $1,611.56 shows with no Assumed mark.
   Three more roads to the same: a wall moved, Known; a wall removed and drawn again; and `$B set j.json floor-0009 edge center --status Assumed --source guess`, whose reply ends "now Known", so an entry marked Assumed raises the floor to Known.
   By hand the floor is no surer than the worse of its walls and how it was laid. When laid the code takes that worse one; when it follows it takes only the walls' (follow_their_walls, `let status = s.status`).
   Misled: a guess arrives on the bid as a measured figure.

2. WRONG FIGURE. A house typed to the plan's outside dimensions grows when its wall is taped.
   $B wall j.json level-0002 type-0003 --points "0,0 40,0 40,28 0,28" --closed --face outside --height "9 ft" $K
   LAY (1,120 SF, 136 LF: right)
   $B measure j.json type-0003 "wall thickness" "8 in" --source tape
   Hand: the plan still says 40 x 28 outside, 1,120, 136. Program: 1,131.36 SF, 136.67 LF, Known. The slab's change is said; that the house is no longer 40 x 28 is not. The wall's source still reads "plan; points on its outside face", no longer so (line at 0.25, face now at -0.0833). check and vif have nothing to say.
   With the wall type Assumed: after the tape vif asks for the four wall lines, whose only doubt was that thickness; answering "same" makes 1,131.36 Known.
   Inside the same way: a room typed 14 x 12 with --face inside, 168.00 SF, reads 163.69 SF once the wall is taped 8 in.
   Misled: he typed the dimension the plan gives, and the program keeps the one he never typed.

3. WRONG FIGURE, half silent. A house in two parts, the link taken out: the floor goes to the smaller part and the house has no slab.
   HOUSE; walls "32,0 40,0" (wall-0009) and "32,24 40,24"; walls "40,0 60,0 60,24 40,24" --closed; LAY (1,482.25, 170: right)
   $B remove j.json wall-0009
   Hand: two outlines now, 796.25 SF and 502.25 SF, 1,298.50 in all. Program: 502.25 SF, 90 LF, Known. It does not say the walls enclose another outline of 796.25 SF with no floor, though LAY has that very note. check: clean. vif: "nothing". At a made-up $2.00/SF the line goes from $2,964.50 to $1,004.50; by hand $2,597.00.
   It chose the 20 x 24 part over the 32 x 24 one. `floor --walls --at "10,10"` does lay the other, if he knows to.

4. REFUSED, with false notes. A garage attached at a corner cannot have its slab.
   HOUSE; $B wall j.json level-0002 type-0003 --points "32,24 54,24 54,46 32,46" --closed --height "9 ft" $K; LAY
   Hand: house 796.25, garage 22.5 x 22.5 = 506.25; the two outside corners share 0.5 x 0.5 = 0.25 SF.
   Program lays the house, then $B floor j.json level-0002 type-0004 --walls --at "45,35" $K gives "cover the same ground on one level: two floors in one place would be counted twice". Garage first, and the house is refused. The garage by its outside corners is refused too. The outside-face rule makes the overlap; the program then refuses its own outline and does not say it is 0.25 SF at a corner.
   LAY's reply also says "wall 5 and wall 8 run on 22 ft past the floor: ... a wall is missing there". No wall is missing; those are the garage's.

5. WRONG FIGURE. One wall of an open courtyard replaced: the courtyard is poured, for good.
   Walls "0,0 40,0 40,40 0,40" --closed; "15,15 25,15 25,25 15,25" --closed; floor --walls --open "20,20" (1,550, 200: right)
   $B remove j.json wall-0010, then the same wall "25,15 25,25" in an 8 in type.
   Hand: court 9.41667 x 9.5; 1,550.79 SF, 199.83 LF. Program: 1,640.25 SF, 162 LF, Known. The removal says the space "is in the floor again"; drawing the wall says nothing, and check is clean. An outside wall replaced the same way comes back right.

6. WRONG FIGURE, silent. A slab assembly applied to the floor does not move it to the outside (the second half of old finding 4).
   HOUSE; $B import assemblies j.json starter; a floor type "Lower level floor", 6 in; floor --walls (768, center lines); $B apply j.json <floor> "Slab on grade, by its thickness" --source me
   Hand, to the outside: 796.25 SF, concrete 15.4826 CY. Program: 768 SF, 14.9333 CY, Known; the apply reply and check say nothing. The same assembly set on the TYPE (priced_as) does move it, for both starter slabs. Call 460 says "its pricing"; an estimator prices the floor.

7. SILENT. A wall that closes a second space pours it with no word that it has no room.
   Walls "0,0 50,0 50,30 35,30 35,14 15,14 15,30 0,30" --closed; room "hall" at "5,5"; LAY (1,228.25, 194); then wall "15,30 35,30".
   Program: 1,540.25 SF, 162 LF, Known, which is right if the space is indoors. Laid fresh, the same walls give "302.25 SF inside wall 4, wall 5, wall 6 and wall 9 has no room: it is in the floor". Following, that note is not given. With no room drawn on the level it is not given even when laid. A garden wall across a U makes 302 SF of slab.

8. WRONG FIGURE, said but easy to miss. The words that decide the line miss the trade's own short forms.
   Taken to center lines, 768 for 796.25: "SOG 4 in", "S.O.G. 4"", "Conc. 4 in", "4in conc.", "Flatwork, 4 in", "Monolithic pour", "Basement floor", "Garage, 4 in", "Garage".
   Taken to the outside face, 796.25 for 768: "Lightweight concrete topping on 2x10 joists", "Concrete tile on 2x10 joists", "Plank floor on concrete beams", "Joist floor, walk-off mat", "Non-slab wood floor".
   The line is in the reply each time. "SOG" also goes out as FLOOR in the BIM file.

9. WRONG CERTAINTY, for the lead (452C2 left it to you). An area whose line was guessed from a word is Known.
   Floor type "SOG, 4 in", LAY: 768 SF, Known; vif "nothing"; check clean; `show` marks only the edge "~". The area is 28.25 SF out because the Assumed line is wrong. As I read the fixed rule, a value is not Known when it rests on something that is not. vif never asks which line.

10. HARD TO FIND. A house and its attached garage cannot each have a floor by the walls.
   HOUSE; LAY; walls "32,0 54,0 54,24 32,24". The house slab takes the garage in: 1,335.25 SF, 158 LF, Known (said). The garage slab, --at "45,10": "already on this outline".
   House laid again with --open "45,10": 830 SF, 248 LF, Known. Hand for the house alone: 796.25, 114. The 830 is right for what was asked (1,335.25 less 21.5 x 23.5), but it leaves a rim under the garage's walls, and the garage is still refused ("cover the same ground"). For a framed house floor --open is refused there: "give the floor by its corners". So a framed floor or a slab runs under the garage unless both are typed by corners, which then do not follow.

11. WRONG FIGURE, unlikely. What a floor follows is read from the words of its source.
   HOUSE; $B floor j.json level-0002 type-0004 --points "0,0 32,0 32,24 0,24" --status Known --source "the outside face of the walls on ground, per plan"
   The reply says "768 SF ... to the outside face of the walls", which it is not. Tape the wall 10 in and the typed corners are replaced: 815.36 SF, Known.

12. SMALL.
   - An outside wall gone from a house with a partition at x = 12: the floor drops to 502.25, Known, with the run-on note in the reply only; check is clean and vif says "nothing". The same house without the partition reads Assumed and check names it.
   - An outside wall marked to demolish, same partition house: floor stays 796.25 Known, laid again the same; nothing said.
   - One move says the floor twice: "floor 1 followed: its edge on wall 1 went with it" and "floor 1 follows its walls".
   - --points takes only decimal feet: "40'6\"" is "not a plain number". With --face the dimensions are the plan's own, and 38'-5" x 27'-9 1/2" must be typed 38.4167,27.7917: 1,067.6654 SF against 1,067.6632 by hand.
   - `try wall --face outside` is refused: "--face is not something wall takes".
   - The floor's reply does not say when its figure is Assumed.
   - "Garage slab" with a basement below is FLOOR in the BIM file; the code sends "garage floor" to BASESLAB (read, not run).
   - Outside corners sharper than about 53 degrees are cut square, as the code says the walls end, so --face outside on such a plan comes out a little under: a 30 ft, 45 degree wedge, 318.20 typed | 318.07 SF, 82.96 | 82.22 LF.

THE SAMPLES
`sixteen` and `sixteen --assembled`: floor-0009 and floor-0044 are each 1,120 SF, 136 LF, Known, by corners (0,0 to 40,28), source "sample plan A-101"; the outside walls are on the same lines, 6 in thick. To the outside: 1,154.25 SF, 138 LF. The builders' statement is confirmed. A person opening it is not told: the reply is "wrote ...", and show, takeoff, check, vif and estimate do not say the slab stops at the walls' center lines. `house` has the same slab figures and source.

THE BIM FILE
IfcOpenShell, no fault in 6 files. Outline worked from the file's points: 815.36, 1,550 (40.5 x 40.5 less the 9.5 x 9.5 opening), 796.25, 768: each as the estimate. Kinds: slab on the lowest level BASESLAB, framed FLOOR, basement slab BASESLAB. The edge goes out with its mark.
Read back by BuildOS into another job: 815.365 (four places of a foot), 796.25, 768, all Assumed, with the model named as their source, so they no longer follow walls (by the code; not tried). The slab with an opening is NOT brought back ("this program has no floor with a hole yet"), and that is said; the program does have one now.

WHAT HELD (hand = program)
- After laying: one wall replaced by two, 6 in and 10 in: 799.625, 114.3333; east wall moved 6 ft: 947.625, 126.3333; moved --alone: last outline, Assumed, and Known again when put back; partition house with an outside wall replaced 8 in: 798.2917, 114.1667; a U closed: 1,540.25, 162.
- Two floors joined by link walls: both keep their outlines, Assumed, check names both; link out, both Known again; second floor removed, the first takes the whole: 1,482.25, 170.
- Walls of 4, 6, 8 and 12 in on a U: 1,234.0833, 195.1667; on a leaning four-sided house: 639.5067, 102.9456.
- An Assumed copied wall, or a wall moved as Assumed, makes the floor Assumed; an Assumed partition inside does not.
- The edge set outside, center, and back; "inside", "middle", empty and unknown refused.
- By outside face: rectangle both ways round; closed by its first point; L 928, 136; U with 8 in walls 1,180, 192; bay 1,147, 138.4853; front wall 12 in as two open runs 1,120, 136; four walls typed singly 1,120, 136; garage with 4 in walls 1,604, 180. 13 made-up eight-sided houses, about half of them turned on an angle: 13 of 13 to 0.006.
- By inside face: 14 x 12 gives room 168, slab 195, 56; L 997, 140.
- An open run with no side, and a side on a closed run, refused with the reason.
- Price: 815.3611 SF at a made-up $2.00 = $1,630.72 | same. An unpriced floor says its area and line, and the estimate says nothing is priced on it.
- Saved jobs read and save back the same wherever check was run.

The walls' own finishes on the center line (call 464 part A): known, not looked at further.
```
