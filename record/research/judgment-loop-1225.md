# The verify loop, from the PM's and the field's seats (cloud judge, 2026-12-25)

As it arrived, whole, from the judge's session. The judge finds; what is decided is call 462.

```
JUDGE'S REPORT: the verify loop, from the project manager's seat and the field man's seat
Commit 1201ff5a (origin/claude/hopeful-cannon-kng8eo). Command line only. No file of the repository was changed; nothing was committed or pushed.

SHORTHAND. P = target/debug/buildos. K = --status Known --source plan. A = --status Assumed --source traced. Every job below starts from an empty one. Paths are the ones the program gave in that order of commands.

HOUSE A (used by several findings). Two walls and a door, geometry all Assumed, prices Known:
P new a.json "A"
P level a.json ground --elevation "0 ft" --height "9 ft" A -> level-0002
P level a.json upper --elevation "9 ft" --height "8 ft" A -> level-0003
P type a.json wall "ext 6" --thickness "6 in" A -> type-0004
P type a.json door entry --width "3 ft" --height "7 ft" A -> type-0005
P wall a.json level-0002 type-0004 --points "0,0 20,0" --top level-0003 A -> wall-0006
P wall a.json level-0002 type-0004 --points "20,0 20,10" --top level-0003 A -> wall-0007
P door a.json wall-0006 type-0005 --offset "5 ft" --sill "0 ft" A -> door-0008
Lines (P line ... --cost-type material, then P set ... unit_cost): wall-0006 Siding net_area at 6, Plate plan_length at 2; wall-0007 Siding net_area at 6; door-0008 "Door casing" "2*height + width" at 3. Overhead 10, profit 10.
By hand: 159x6 + 20x2 + 90x6 + 17x3 = 954 + 40 + 540 + 51 = $1,585.00. The program: $1,585.00.

==== FINDINGS, WORST FIRST ====

1. WRONG FIGURE, SILENT. PM and field. A wall's allowance does not ride on the level that sets its height, nor on the door type cut from it, nor a roof plane's on its roof.
P new z.json z; the two levels as in house A; P type z.json wall w --thickness "6 in" K; P wall z.json level-0002 type-0004 --points "0,0 20,0" --top level-0003 K; P set z.json wall-0005 allowance 24 K
P vif z.json
Hand: 20 x 9 = 180 SF x $24 = $4,320.00, all of it resting on the ground level's height.
Program: "Verify in field: 2 questions. Nothing priced rides on them. ground (level): no dollars riding on it". Job cost ~$4,320.00.
P measure z.json level-0002 "level height" "10 ft" --source JM -> job cost ~$4,800.00. It moved $480 on a question said to carry nothing.
Beside ordinary lines it also spoils the order: house A plus an unpriced "Paint sub" line and an allowance of 20 on wall-0007 (and one unpriced line on wall-0006). Hand for the ground level: 954 + 1,800 = $2,754, which is first on the list. Program: ~$954.00, fifth. Measuring 10 ft gave $3,165.00 (hand: 1,074 + 40 + 51 + 2,000 = 3,165), so the allowance did move.
A door type Assumed in a wall carrying an allowance of 10/SF: "no dollars riding"; measured 4 ft instead of 3, job cost $4,944.10 -> $4,874.10 (hand 1,590 -> 1,520). There the header said ~$3,354.10 rides on the list; by hand all $4,944.10 does.
A roof drawn from its footprint with an allowance on each plane: the planes carry their dollars, "Main roof" says "no dollars riding on it"; measuring its edge 1 at 8:12 moved the price by $66.73. With cost lines in place of allowances the roof carries them correctly.
Where I would look (not a ruling): crates/world/src/vif.rs, the allowance_on loop, against the cost-line loop above it.
Misled: he skips the one measurement his design-phase number stands on.

2. SILENT, WRONG FIGURE AS READ. PM. The PM's cost types do not add to the job cost when anything is carried at an allowance.
The job z.json of finding 1, then P export pm z.json z.csv. Program at a 10 ft height: Material none, Labor none, Fabrication none, Supervision none, Subcontract none, General conditions none, Job cost 4800.00.
In the mixed job: Material 1045.00, five "none", Job cost 2845.00. Hand: types add to 1,045; $1,800 is missing from the table and nothing in the table says so. The recap of `estimate` has an Allowances row here; the PM's cost-type table (CSV and xlsx) has not. It appears only at the foot of the division table.
Also: the Lines part has no row for the allowance (its rows add to 1,045), where the estimate's CSV carries one. The PM's job cost row counts "4" lines where the recap says "3 lines and 1 allowance". Subcontract and "9 Finishes" read "none, 0 lines" while a Finishes subcontract line sits unpriced under the allowance; the only word of it is on its own line and in the sentence at the foot.

3. SILENT, WRONG CERTAINTY AS READ. PM and field. A duct or pipe straight across the joists is "laid in the floor, along its length: no hole to cut".
P new j.json j; level g 0 ft / 9 ft and level u 9 ft / 8 ft, K; P type floor f --thickness "10 in" K; P type duct 12x8 --width "12 in" --depth "8 in" K; P floor j.json level-0003 type-0004 --points "0,0 24,0 24,16 0,16" K; P import assemblies j.json starter; P apply j.json floor-0006 "Framed floor" --source plan; P set j.json floor-0006 joists_span "the short way" K; P run j.json level-0002 duct type-0005 --points "2,12 22,12" --height "8 ft 7 in" K
Hand: joists run the 16 ft way at 16 in on center, 2x10 (9 1/4 in deep). A duct 8 in deep running the 24 ft way for 20 ft crosses about 15 of them.
Program: "In the same space: 0. Through a wall or a floor: 0. Laid in a floor or a wall (it runs inside it, along its length: no hole to cut): 1 (1 finding)". `vif`: "nothing". The issue list (bcf, with --holes) is empty. The same words come with joists_span "the long way", so the direction is not used, though the job holds it and counts 19 joists from it. A 3 in pipe across reads the same.
Misled: the framer and the PM are told outright there is nothing to cut.

4. WRONG CERTAINTY. Field. The same two measurements leave different certainty depending on which is typed first, and an agreeing measurement leaves less Known than a differing one.
a) House A. Elevation first: P measure a.json level-0002 elevation same; then "level height" 8' 10". "upper's floor is now at 8' 10", Known". The other order: height first ("Assumed"), then elevation same. The upper floor STAYS Assumed, is still on the list to measure, and every wall to it stays Assumed. Same tape, same figures. It stays so after a save and a reopen. Measuring the height "same" a second time clears it.
By the field sheet: both on one sheet is right (rows go in elevation first). Height on day one and elevation on day two leaves it Assumed.
b) House A, ground elevation same, then upper elevation same (9 ft). Hand: 9 - 0 = 9, both ends Known, so the ground's level height is Known. Program: level height ~9 ft, still asked. Type 9' 1" for the upper floor instead and it says "ground's level height is now 9' 1", Known". The man whose tape agreed is sent back; the man whose tape disagreed is not.
Where: floor_set in crates/world/src/editing/measure.rs, the arms that do nothing when the heights already agree within the tolerance.

5. SILENT. PM. A clash the field confirms leaves the verify list with its dollars, and is on no sheet the PM is given.
P sixteen s.json. First list: $17,060.62 riding, 11 in the same space (5 findings, 6 to verify). After I answered the first questions: $1,647.30 riding, 11 in the same space, 11 findings.
Hand, for what left the total: heat pump 7,800.00; air handler 4,300.00; water heater and its three pipes 2,336.55; riser and vent 334.55; trunk and stack 268.45; cables, receptacles and tub waste 373.77. 17,060.62 less those = 1,647.30. The arithmetic is right.
But about $2,991 of it (2,336.55 + 334.55 + 268.45 + 51.59) sits on things now confirmed to be in each other, among them a cold main 6 3/8 in inside the water heater. The PM's export holds no "finding", "clash" or "same space" anywhere, and the verify sheet drops the pairs. `clashes` gives no dollars on a finding. Only the clash list and the BCF have them.
Misled: the riding figure falls by 90 percent and reads as settled, when part of it has become certain trouble.

6. SILENT. PM and homeowner. A vanity standing square in a doorway is reported nowhere.
Level and types K; P wall --points "0,0 20,0" --height "9 ft" K; P door ... --offset "5 ft" --sill "0 ft" K (a 3 ft by 7 ft door); P place ... furnishing Vanity --at "5,1.2" --offset "0 ft" --size "3,1.75,2.8" K
Hand: the vanity covers 3.5 to 6.5 ft, exactly the opening, its back 0.9 in off the wall.
Program: 0 in the same space, 0 set against, "Verify in field: nothing". The clash report's foot does say "nothing is tested against what fills it"; `vif` and the sheets do not. Call 118 ruled that no swing is made up without a hand, but this is the opening itself, no swing needed. The mission names moving a bathroom vanity.

7. WRONG CERTAINTY. Field. One door measured makes every door of its type Known, and the sheet does not say so.
Ten doors of one Assumed type "Hall door", each with casing at $3/LF ("2*height + width"). The field sheet has two rows: What "Hall door", Where blank, no count of doors, "Measure its width". P measure ... width 2' 8" -> all ten Known at 2' 8"; job cost $510 -> $500 (hand: 10 x 3 x 16.667 = 500, right). Nobody measured nine of them, and the reply does not say ten doors changed.
On the sample house, one diameter typed on the cable type confirmed nine clashes and holes across the house, each "everything it rests on is Known".

8. HARD TO FIND / DEAD END. Field. What a tape most often reads cannot be entered.
- A wall's length. P measure a.json wall-0006 "wall line" 19' 10" -> "wall 1's wall line is not one length, so one measurement does not give it; move it to where it is, then say same". Moving the wall that meets it works (wall 1 follows, 2 in shorter), but he has to know which wall to move and by what difference. For the end of a wall that nothing meets I found no way at the command line.
- A thing's size (a vanity or an air handler found at 2' 6"): the same message. "Move it to where it is" is no answer to a size, and I found no verb that changes it.
- A thing whose value is Unknown. P measure s.json pipe-0190 type same -> "not known, so there is nothing for it to be the same as"; a type's name -> "is not one length ... move it to where it is". This is among the top questions by dollars on the sample house, and he can answer it neither way. A boiler placed with no size carries $5,000 at the top of the list and refuses a figure the same way.
- The sheet's rows say only "Write same if it is as drawn", with no word on what to write if it is not. Writing 19' 10", "no", "ok" or "yes" there refuses the whole sheet. (The one-row refusal is known; this is how an ordinary answer sets it off.)

9. SILENT. Field. A wild reading is taken as Known without a question.
House A: P measure a.json level-0002 "level height" "90 ft" -> "level height is 90 ft, measured (it was 9 ft ...)". Job cost $1,585.00 -> $16,165.00. Hand: (20 x 90 - 21) x 6 + 40 + 10 x 90 x 6 + 51 = 16,165, so the sum is right and the reading is absurd. The field sheet takes it too, price $1,917.85 -> $19,559.65, with no caution. A 6 in wall measured "6 ft" passes likewise, and `check` finds nothing to say of either. A door width of 30 ft is refused, because it runs past its wall.

10. SILENT. Field. `measure` typed at the command line does not say what the price did or that a clash came, went or was confirmed.
A pipe raised into a duct by `measure`: one line, "height above its level is 8' 4", measured". The same reading by the field sheet: "a new clash to verify in the field: duct 1 and pipe 1, in each other by 5 in", and the price before and after. The 90 ft of finding 9 is likewise said with no price.

11. WRONG FIGURE AS READ. PM and field. Dollars ride on values that cannot move them.
House A, ground elevation and height measured: "upper (level): ~$1,464.00, measure: ~level height". Measured 10 ft in place of 8: job cost unchanged at $1,555.00. Hand: no wall stands on the upper level, so $0 rides. In the same way a door's center and sill carry $1,005.00; I moved the center 4 ft and the sill 1 in and the price did not move. On the field sheet every row of a thing shows the whole thing's dollars, so the man cannot tell the width (moves money) from the sill (does not).

12. WRONG FIGURE AS READ. PM. The verify sheets overlap and do not say so.
House A's PM sheet lists rows adding to $6,583 on a $1,585 job; the sample house's rows add to $23,360.62 where the program's own total is $17,060.62. `vif` on screen says "each counted once"; the PM's sheet and the verify sheet, CSV and xlsx, have neither the total nor a word that rows share lines. Anyone who sums the column is wrong.

13. HARD TO FIND. PM. Who measured, and how, cannot be read back once a value is Known.
After saving and opening, `show` on a measured thing prints the value with no mark and no source. The source is kept in the job file, but no command I tried prints it: `show`, `vif`, the field sheet and the PM's export list or name only what is not Known. `measure` records no date; the field sheet does.

14. HARD TO FIND. A measured type keeps the name of its old size. "Duct 16 in x 8 in, assumed" measured 10 in deep is still called that, "assumed" included, while the takeoff rightly says 16 in x 10 in. The two elbows on that trunk keep their old sizes and nothing is said of them.

15. WORDS THAT DISAGREE. A vanity 0.30 in into a wall: `clashes` says "Set against ... not a clash", the exported sheets say "not in its way", and `vif` says "in the same space by 0.30 in" and puts it first with the vanity's $900 on it.

16. SMALL. `show` heads the job "plumbline/judge-house-a": the name of before, on screen (crates/world/src/job.rs:122). The refusal "door-0008 starts 10 ft before the start of its wall" names a path, not door 1. An overall length in meters is refused plainly, with no conversion offered.

==== WHAT I TRIED THAT HELD ====
- PM's budget with no allowance: on both sample houses the lines, the cost types and the divisions each add to the job cost to the cent ($393,981.66 over 432 lines; $358,570.88 over 830), summed by a script of mine.
- The estimate workbook of both houses, recalculated in LibreOffice headless: job cost, overhead, profit and price as the program has them ($468,050.22 and $425,982.21), no error cells. The PM's own xlsx holds figures, not formulas, and says so.
- A line with no price: its division on the PM's sheet says "no figure", names the line and why; the job cost says what it leaves out.
- The verify list on lines, by hand: wall length, wall thickness (face area x thickness), slab thickness, roof pitch through the roof and through its planes, door size, a level under four walls ($1,800.00; floor measured 3 in up gave $1,750.00, by hand the same). Sorted by dollars; the header's total counts each line once.
- A standing allowance and the lines under it are not both counted (call 458).
- An Unknown size shows as a question ("check: ?size") and does not vanish; an unpriced line riding on a question is counted and said.
- Clash certainty: Known with Known is a finding; one side Assumed is to verify; it turns to a finding only when every value under it is Known; two Known tanks on an Assumed floor are to verify until the floor is measured. Depths by hand agreed: tanks 12 in, beam and duct 8 in, toilet in a wall 16.80 in, vanity 0.30 in.
- Measured to its top, the duct cleared the beam at 7' 11 3/4" and clashed by 0.25 in at 8' 0 1/4". Moving a thing clears a clash; moved "by eye" it goes back to Assumed. A wall that follows another carries the mover's certainty.
- Readings: 24' 6", 24-6, 294", 24.5', curly marks, 8'-10 1/2", 106.5in all read right. 24.5 with no unit, 24 6, 8' 13", commas, letters, zero, minus and metric are refused with the reason.
- Three heights that cannot all be so are refused, naming all three. A second man's different reading on the same sheet is refused without --anyway, naming the first man, the date and the row; by `measure` it replaces the first and says what it was.
- Undo: the program's own history code, called from a small program outside the repository: three measurements undone return the job byte for byte, redone byte for byte, saved and opened the same.
- The ten-question loop on both houses: the list shorter (85 to 61; 89 to 67), dollars smaller, the price unmoved. That is right here, since runs are priced by the foot and I changed only sizes.
- demos vif, clash, field-sheet and allowance pass on this build. None of them meets findings 1 to 4.

==== README ====
Step 1's packages installed as written. Rust was already on the machine; cargo fetched 1.97.1 by itself. I built only the command line (cargo build -p buildos), clean apart from a future-incompatibility note. I worked in the checkout I was given, so the clone line was not tried.

==== NOT RUN ====
Neither window, so undo by its button, measuring by clicking and what the window says after a measurement are not judged. No window demonstration, no whole check, no cargo test, no full `cargo build`. The IFC file was not looked at. In the loop, about half the answers agreed, but for the first six questions "same" was the only answer the program would take (finding 8). No command was refused for want of permission.
End of report.
```
