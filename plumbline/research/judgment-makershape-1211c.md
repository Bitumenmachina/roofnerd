# Third reading (judge f1b3): the nine fixes of call 312, on bin2/plumbline. My files: .../312/judge/f/, runner run2.sh.
N1 HELD: two-units, two-units-rev, two-ctx -> Unknown x3 "names two different length units (inches and millimetres)" (either order named in order listed). three-units: Unknown. same unit listed twice -> millimetres, right.
N2 HELD: INCHES / FEET with matching measure read inches / feet (600/500/850 in; 7200/6000/10200 in); INCHES with measure 25.0 -> Unknown "names inches but gives one as 25 millimetres".
N3 HELD: a STEP whose context lists no length unit and which states none: head "no unit stated"; no --unit -> Unknown x3 with the body's own numbers (600 x 500 x 850) and how to say the unit; --unit in -> 600/500/850 in, --unit mm -> 23.622 ... Assumed. A context naming a unit not in the file (nounit.step earlier, dangling) is still "could not be found"; --unit refused there. 
N4 HELD for a mark at the front: bom.step 23.622/19.685/33.4646; bom-inch.step 600/500/850; bom6.obj 100/10/10 (right); two-boxes with mark = 110/10/10 (step 15); CRLF + mark right; `kind` says "a maker's model" for STEP and OBJ with marks.
N5 HELD: weight 2, 0.5, 0, -1 each read as the first three numbers (10/10/10) and say "1 point carries a weight that is not used"; weight 1 / 1.0 / 1e0 no remark; every point weighted: "4 points carry a weight ...", 10 in; six numbers (colour) and seven read, no remark, no refusal.
N6 HELD: IN, Mm, FT, Ft, inch, inches, feet, foot all taken; Y/y/Z up taken; yd and x refused plainly.
N7 HELD: OBJ named .step, empty .step, STEP named .obj, and the made two-boxes.step / base-box.obj all refused "not read: the file is not what its ending says: ...", no word of IFC.
N8 HELD: hinge-leaf.step 3.937 / 1.7717 / 0.3936; hinge-leaf-m.step 3.937 / 1.7716 / 0.3937; each within 0.004 of 3.937 / 1.7717 / 0.3937; source says "curves read to within 0.1 mm" in both (file states millimetres / metres).
N9 HELD: 999,999 ft (11,999,988 in) accepted; exactly 1,000,000 ft accepted; 1,000,001 ft refused `its body is 12,000,012 in at its longest, more than a job can hold (1,000,000 ft); check the unit`, naming file; 1e30 mm refused "more than 1,000,000,000,000,000 mm". Metre STEP with --unit refused "this one states metres".
Steps 1-13 figures still right (hood 30/20/18; base box; inch box 600/500/850; two-boxes 110/10/10 with 2 objects; flat sheet 10/20/Unknown; hinge 3.937/1.7717/0.3936).

## New findings
T1 (estimator; should fix) A line the reader does not recognise is dropped with no word, and every later face then points one point off. Seen with a byte-order mark in the MIDDLE of a file (two files joined by `cat`): f/bom-mid6.obj, 5 points, the mark before `v -500 0 0`, faces on points 1..4: `import maker-model ... bom-mid6.obj --as furnishing --unit in` -> width 1 in, depth 10, height 10, Assumed, nothing said (right is 500 in). Same silent drop for `V -500 0 0` (upper case), `v-500 0 0`, `vv -500 0 0` (width 1 in each). Where the file is short of points it is refused as "a face names a point the file does not have" (wrong cause). The fix (N4) only strips a mark at the front. Expected: say how many lines were not read ("3 lines not read"), or refuse a line that begins with something that is not an OBJ word.
T2 (builder, small) three units in one context: three-units.step lists inch, mm, cm; reply names only two ("inches and millimetres"). Safe (Unknown) but incomplete.
T3 (builder, small) a point's fourth number that is not a number (`v 10 0 0 x`) is dropped with no word; `v 10 0 0 nan` is counted as "a weight that is not used". Size right either way.
T4 (builder, small) "carries a weight" says nothing a cabinet man can use ("what is a weight?"); and says no consequence. Suggest: "1 point has a fourth number; it is not used".
T5 (builder, small) refusal for a file whose ending lies ends "(ISO-10303-21 first)" / "(v x y z)": standard's number and a letter code; they do name what to look for, but not what to do (save it again as OBJ/STEP, or rename). 
T6 (HVAC/plumber, small) 'flat' wording for a single point (N11, left by ruling).
No new wrong size arrived by: tabs between fields, a weight on every point, a unit listed twice, INCHES with a disagreeing measure, a metre file with --unit, bodies just under and just over 1,000,000 ft, a mark in front of CRLF text.

## N1 to N9: all HELD (N1, N2, N3, N4 at the front, N5, N6, N7, N8, N9). T1 is the same family as N4 (the mark's other places).
## Count: blocks 0; should fix 1 (T1); small 5 (T2 to T6).
