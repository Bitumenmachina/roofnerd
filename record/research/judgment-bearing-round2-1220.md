# Judgment: the bearing, round two of its mends (2026-12-20)

A judge on Opus that did not build it, from the seats of a framer, the builder's
estimator and a structural engineer, on the program of the lead's tree after call 434
(the brief is call 434's claims (a) to (j)). Its notes as it wrote them; what was
decided is `record/DECISIONS.md` call 435. Every job in it is made up.

# Judge 434 notes (bearing mends)

Work folder: work/. Base job base.json: levels ground 0/9, upper 9/9, floor 10 in (type-0004), partition 4 1/2, beam 3.5x11.875;
floor-0007 40x28 short way; wall-0008 at y=14 x 0..40 --top level-0003.
- Uncut: 31 EA, 868 LF, 28 ft. By hand: 480 in/16 = 30 spaces -> 31 joists x 28 = 868. Matches.
- bear on wall-0008 Known: 62 EA, 868 LF, longest 14. By hand: 31x2=62, 868. Matches. rim 80 LF unchanged.

## (a) sureness
- --top floor's level (exception): ground Assumed, upper Assumed, thickness Assumed -> no ~ (as claimed). Wall made Assumed -> ~. Bearing Assumed -> ~.
- --height 9 ft wall: each of ground elev, upper elev, thickness, wall Assumed -> ~ on all three + quantity. rim stays sure. HELD.
- wall --top a third level "plate" at 9 ft Assumed -> ~. HELD.
- beam on ground top 9 ft: each of ground, upper, thickness, beam Assumed -> ~. HELD.
- beam on floor's own level top 0 ft: upper Assumed -> ~; thickness Assumed -> ~ (conservative; reach is by drawing as for the wall exception; P4 at most). ground Assumed -> sure (right).
- measure level elev "same" -> Known -> ~ gone (right). Measure wall height same on a wall drawn Assumed -> ~ stays (wall line still Assumed; right).
- Height and thickness cannot be `set` afterwards (refused with a pointer to measure) - so routes are: at making, measure, hand-edit/import.
- FINDING A1: floor type thickness hand-edited to Unknown (value null) in u1.json (from h0: wall --height 9 ft, all Known), re-solved by a no-op set: 62 EA / 868 / 14 ft show with NO ~, check clean. Thickness Assumed (h3) gives ~. Unknown reads surer than Assumed. Need: is there a route not by hand (database import)?
- FINDING A1 confirmed worse: u2.json: thickness Unknown (hand-edited), wall --height 8 ft (1 ft under, accepted by the 2 ft allowance), bear on Known -> 62 EA, 14 ft, 868 LF all with NO ~. Reach rests entirely on an Unknown thickness. Route: hand-edit of the job file (no verb makes a floor type without thickness: --thickness unknown "not a number", 0 refused; database export has no types). P1 vs claim (a), sure: high; route narrow.

## (b) edges (thickness 10 in Known, wall --height on ground 0..9)
- 8 ft 1 in OK; 8' 1" OK; 97 in OK; 8 ft 0 63/64 in refused "stops 0.92 ft under this floor". 9 ft 1 in OK; 9 ft 1 1/64 refused "tops out 0.08 ft above". HELD.
- Decimal: 8.0833333 ft (= 8'0.9999996") REFUSED; 9.0833334 ft refused. Zero tolerance; an estimator's 8.0833333 for 8'1" is refused. 8.0834 (beam) OK. P3.
- Message for refused 11 1/64 in says "0.92 ft under" - same figure as the allowed limit 11 in (0.9167); beam typed --top "-0.92 ft" refused with "stops 0.92 ft under". Message does not say the limit. P3 (decimal feet known; the limit's absence is the point).
- Refusal: sha1 of file same before/after (r.json). HELD.
- Beam edges: ground top 8'1" OK, 8'0 63/64 refused; own level top 1 in OK, 1 1/64 refused; -11 in OK; -0.92 ft refused. HELD.
- No-thickness allowance (hand-edited Unknown): 7 ft OK; 6'11 63/64" (2'0 1/64" under) ACCEPTED; 6'11" (2'1") accepted; 6'10 63/64" refused "stops 2.08 ft under". Built allowance is 2 ft + 1 in, not "2 ft" as claimed. P4 (claim wording) unless 2 ft was meant.

## (c)
- c1.json (from h0): `measure wall-0008 height "8 ft"` -> 31 EA / 868 / 28 ft all ~, note "wall-0008 stops 1.00 ft under this floor". HELD. check caution printed.
- FINDING C1: `measure` reply says only "wall 1: height is 8 ft, measured (it was 9 ft...)": no word that floor-0007's joists went 62 -> 31 (set says "figures worked out again on"). Estimator seat P3.
- FINDING C2: `carries c1.json` still says wall-0008 "carries: the joists of floor 1 bear on it, as that floor says" though the floor's joists no longer bear on it (it stops 1 ft under; joists run whole). Engineer seat, P2.
- not bearing Known: 31 EA, 28 ft, ~, note "wall-0008 is said not bearing"; Assumed: "... (Assumed)". check caution both. HELD. carries then says "said not bearing (Known)" AND "the joists of floor 1 bear on it, as that floor says" (contradicts; part of C2).
- demolish: 62 EA ~, "wall-0008 comes down"; temporary: "is temporary". check cautions. HELD (framer may question cutting the new floor on a wall coming down; decided).
- remove wall: 31 EA ~, check "wall-0008 is not in the job". HELD.
- FINDING D1: wall moved 20 ft off the floor (mv.json) -> 31 EA ~ note "no joist crosses wall-0008", but `check` gives NO caution. And naming a fresh wall 10 ft outside the floor (out.json, wall-0009 at x=50) is accepted with "set ... (Known)", figures ~ 31 EA, check silent, carries says the floor's joists bear on it. Engineer P2 / estimator P3. Claim (d) lists 5 reasons; "crosses no joist" is not caught.
- two bearings wall y=14 + beam y=7: 93 EA (31x3), longest 14, 868. Wall then not bearing: 62 EA, longest 21, ~, note names wall only. HELD.

## (e)
- straight wall y=4: 62 EA longest 24 (exactly 4 kept). y=3.99: 31 EA, note "no joist is cut at wall-0009: a piece there would be under 4 ft". y=24 kept, 24.01 not. HELD.
- skew wall (0,a)-(40,a+4): hand, joist centres at 0.75+16k in from x=0, last inside edge; a=1.99375 -> k=15 exactly 4.0 -> 16 cut -> 47 EA. Program 47. HELD.
- but a=1.989 also 47 (by hand k=15 piece 3.99525 ft = 4 ft - 0.057 in, should be uncut -> 46). Threshold search both slopes: pieces down to 4 ft - 1/16 in are kept. Straight wall y=3.996 ft (3'11.95") -> 62 EA Known, each piece 3'11.95". FINDING E1: a tolerance of about 1/16 in under 4 ft, not said; claim says "no piece under 4 ft". P4 (framer would not care; claim wording).
- lengths add to 868 in every case. HELD.

## (f)
- outside end walls y=0 and y=28 named: nothing said, 31 EA Known. HELD.
- FINDING F1: outside end wall drawn with its centreline 2 1/4 in inside the floor edge (y=0.1875, outside face flush, the usual way): note "no joist is cut at wall-0009: a piece there would be under 4 ft" under the priced line. Claim (f) says an outside wall says nothing. Estimator P3/P4. Centreline 2 1/4 in outside: ~ Assumed "no joist crosses wall-0009", no check caution.
- FINDING F2: a side wall (x=0, along the joists) or a wall parallel to the joists at x=20 named as bearing -> all three figures go ~ with "no joist crosses"; check silent. A framer naming every wall the floor sits on loses the Known count. Estimator P3.

## (g) names: "wall 1", "wall  1", "WALL 1", "  Wall   1 " -> wall-0008 (reply names path). floor 1/upper/partition/type-0004/level-0003/floor-0007/kitchen(room)/footing-0010/footing 1/post-0012 each refused "X is a <kind>: joists bear on a wall or a beam". "nothing here is not in the job". Two "wall 1" (ground, upper) refused with both paths. "wall-0008, Wall-0008" dedup to wall-0008. HELD.

## (h) h3.json: attic floor on wall-0011 (upper level, --top attic), nothing under: before naming "stands on the floor alone there, which is ordinary for a partition"; after naming "it stands on the floor alone there" (no "ordinary"). HELD. check silent on a named bearing wall with nothing under it (engineer P3).

## Aside (not the mends) FINDING X1: a joists line counts only if its description has "joist" and a spacing ("Attic joists" / "Floor joists" / "2x10 at 16 in" / "J, 2x10 at 16 in" -> quantity ? unknown; "Attic joists, 2x10 at 16 in" -> 31). The Unknown quantity carries no reason (no note in file; estimate shows "no figure", only the missing price is explained). Setting bearing on such a floor says "no measure changed". Estimator P2.

## more (a)/(c)
- measure upper elevation 8'6" (both levels Assumed, wall own height 9 ft): 31 EA ~, "wall-0008 tops out 0.50 ft above this floor's level", check caution; measure reply names the wall but not the floor's count change (C1). HELD.
- measure Known levels to 8'6" refused (chain conflict). measure beam "height above its level" 8'6" still cuts (6 in under, allowed), 7'6" -> 31 ~, "stops 1.50 ft under". HELD.
- move wall by 0,1 --status Assumed -> ~ longest 15. HELD.
- top-held wall has no "height" to measure (refused). OK.

## (i) rim: Known 80 LF in every case (demolish, not bearing, stops under, removed, moved off, bearing Assumed, ground Assumed, skew). Note only "blocking, hangers...". HELD.
- FINDING I1 (P4): rim_length's inputs list floor-0007#pl::joists_bear and wall-0008#pl::wall (and with bearing Assumed, a Known figure lists an Assumed input). Its status is right; its "made of" says it rests on the bearing. In y.json (24.01, no cut) the inputs leave them out - inconsistent.

## (j) set "" / "," / " , " -> "name the wall or the beam the joists bear on"; "wall-0008,wall-0008", "wall-0008, wall 1", "wall-0008,," -> wall-0008; floor-0007 refused; "unknown" Known -> "marked Known but carries no value"; unknown --status Unknown -> figures whole ~ "what these bear on is not known". check reads every time. base.json (never had bearing) has no "joists_bear" in it. cp + check reads same. Removed path not reused by next wall. HELD.

## A1 extended
- u2.json priced $12.50/EA: estimate "62.00 EA $12.50/EA $775.00" with no ~ and no caution; the wall stops 1 ft under a floor whose thickness is Unknown. P1.
- u5.json (from h0): ground level's elevation AND level height hand-edited Unknown; wall 9 ft on it; re-solved: 62 EA / 14 ft Known, check clean, carries no longer lists the wall at all. (u4: elevation alone Unknown is derivable from upper 9 - height 9, so not counted.) P1 same root: Unknown inputs to reach read as sure where Assumed reads ~.
- builder's skew 0,0-40,30: 51 EA by hand (marks 4..23 cut), program 51. HELD.
- bearing.md step 10 says what the floor says and what its wall says "do not disagree"; C2 shows they do (stops under / not bearing / moved off the floor: carries still "bear on it").
- bearing.md step 6 intends the "no joist is cut ... under 4 ft" note for a wall 3 in inside the ends: F1 is by design; P4 only.

## (d) a.json (sound bearing) check: no caution; base.json: none. Cautions seen for not in the job, stops under, tops out above, not bearing (Known/Assumed), comes down, temporary. Missing for "no joist crosses" (D1).
## DONE - final reply handed back.
