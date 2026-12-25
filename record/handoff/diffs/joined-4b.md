# Joined-4b: 472H2 then 472S. Base c693b9d4 (your three checkpoints and 472T2 on it)
joined-4b.diff; steps/01-472H2 then 02-472S give the same tree. Both applied with --3way, no conflict, nothing joined by hand.
## Runs
- build -p buildos-app -p buildos: passes. test -p buildos-app: 187 pass, 1 fails (the known w452c). Four gates: 0.
- Window, PASS run 1: builtw, trimw, dressw, tradesw, clashw, shinglew, itemneww, benchw, boxesw, cabinetsw, cardw, quietw,
  saidw, lettersw, waysw, movew. movew now passes whole.
- shapebenchw FAIL twice, and FAIL twice on bare c693b9d the same way (mean diff 7.34, 7.38; 7.36 joined; limit 2.0):
  "Vanity with a panel", kept as a new shape, loses its sink, tap, doors, pulls and toe kick in the picture. Not this join's.
  By eye: the starter is drawn with more than the 3 blocks the shape keeps. Which contract did it (472T?) was not traced.
## Seats (builtw 04, 06, 07, 10, 11; dressw one-each; quietw w; cabinetsw 01-03)
Roofer:
- 04: the fascia mitres cleanly at the hip; the hip cap stops short of it and leaves a dark slot over the mitre. No soffit.
- 06: the rake comes down over the eave's end; it hangs a little below the eave board. No roofing on this gable to judge.
Finish carpenter:
- 07: two sashes and a meeting rail read; white frame on white wall is hard to read with no casing priced.
- A casement as one sash is NOT in any picture I read; only the unit test holds it (dress.rs).
- 10: door on plan reads as an opening with its leaf; a pale fill and a tick by the right jamb remain. No swing.
- 11: the picked door on plan is two blue lines and reads much like the window beside it.
Estimator / builder:
- quietw w: ten tabs on one line at 880; the job name in the top bar is still cut ("Sample whole house (not a...").
Cabinet installer:
- cabinetsw 03: the message stands clear of the house; the box list in the tool card is small and dense.
## For the lead
- shapebenchw is red on the tip.
- From 472H2's notes, to rule: `trim_boards`' test still has the eave carried past the rake; fascia is no longer drawn so.
