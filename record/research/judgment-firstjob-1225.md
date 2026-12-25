# A first takeoff, cold, in the window (cloud judge, 2026-12-25)

As it arrived, whole, from the judge's session. The judge finds; what is decided is call 462.

```
COLD FIRST TAKEOFF, PART 1 OF 2 (README, then the empty job through walls, doors and windows). Steps 3 to 6 follow in part 2.

COMMIT: 72105b06 (both branches point at it; I built and drove a clean clone of claude/nifty-tesla-qmn44n made by the README's own line).
HOW DRIVEN: virtual display, demos/window.sh sourced, with my own shorter waits (still waiting on drawn frames; about 1 frame a second). No tracing script or its page read. No source read so far.

README
- Both apt lines, the clone and tools/fetch-plans.sh worked as written. Rust was already on the machine, so step 2's rustup line was NOT exercised; the pinned 1.97.1 did fetch itself.
- cargo build: clean, 19 min 9 s on 4 cores.
- cargo test --workspace: DID NOT FINISH in the 60 minutes I allowed; it was stopped by my limit, not by a failure. At the stop: 1,547 passed, 0 failed, inside tests/call410y4. The README puts this line between the build and the first run and does not say it takes over an hour. A stranger thinks it has hung.

HOW FAR
1. Plan in, scale set: done alone, two stumbles.
2. Outside walls, partitions, 10 doors, 10 windows: done alone, with the stuck places below.

STUCK PLACES, WORST FIRST
1. A door cannot be moved. The door's own panel has a Move button. It takes both clicks, then: "Can't move it: a door is not moved this way; a wall, a run, a fixture, equipment, a fitting, a room or a room line is". It does not say which way a door IS moved. I deleted it and placed another. Needed: the move, or no Move button and a message that says delete and place again.
2. "Face" does not work on this scanned plan. The estimator picks Face because plan dimensions run to the outside of the wall. First click: "Wall: the plan's walls are still being found. Click again in a moment." Then, twice, clicking on the drawn outside wall: "Face is off: no wall of the plan lies under this point. Click again to lay the wall by its centerline." So every outside dimension has to be reduced by a wall thickness by hand (41'-3" typed as 40' 9 1/2"). I first typed 41-3 as printed: it was taken, one thickness too long, with no remark.
3. A small move fails with a nonsense message. Moving a partition 5 in. by two clicks: "Can't move it: wall 12 is moved by nothing". Typing "5 in" after the first click worked and the joining wall followed, but the Move prompt never says a distance can be typed; I only tried it because Wall allows it.
4. "click Set scale": the message after import names a button that is not on the screen. It is inside Layers, lower right, shut. About a second later the message is replaced by a three-line one about the scan. Getting started has the right path; that is what got me there.
5. The same scan message says "2 things not read from it: select the drawing to see what". Clicking the drawing on the plan does nothing and says nothing.
6. The page list is "Page 1 / 2 / 3 / 4" with no picture or sheet title, and Enter takes page 1. On this file that is an index card: a blank white window. The floor plan is page 4.

DONE DIFFERENTLY FROM WHAT I ASKED, WITHOUT SAYING SO
- The bedroom partition was started on the plan's partition line at the east wall; it was placed 5 in. south, at that wall's midpoint. The stub joining it came out 5' 0" instead of 4' 7". Nothing said.
- Changing "Priced as" from Exterior wall 2x6 to Interior partition 2x4 left the thickness at 5 1/2 in. I caught it by looking.
- An Entry door went into a closet partition with no remark.
- Setting the scale threw away my zoom and went back to the whole sheet.

LENGTHS TYPED
- Taken: 8-0, 41-3, 40' 9 1/2", 23-5 1/2, 3-6, 5 1/2 in, 4 1/2".
- Refused: 5-1/2 as a wall thickness, and 3068 as a door size: "...has no unit: is it 5-1/2 ft or 5-1/2 in? Type the unit with it. A number with no unit is never read as feet (a laser has to be set to send its unit with the reading)". Right to refuse, far too long, and no reader here has a laser in hand.
- A greyed "like 6 in" / "like 3 ft" is an example, not an offer: Enter is refused, in clear words, and the cursor goes to the field still owed. That part worked.

FIGURES, BY HAND AGAINST THE PROGRAM
- Overall 41'-3" x 23'-11" outside. Walls laid at 40' 9 1/2" and 23' 5 1/2" on centerline: agree.
- Outside walls: hand 130.33 LF to the outside face, 1,042.7 SF gross at 8'-0". Program 128.50 LF, 1,028.00 SF. The takeoff is on the centerline, 1.83 LF and 14.7 SF (1.4%) under the outside face, and the sheet does not say which it is. I will check what the siding and sheathing lines use.
- Partitions 112.92 LF before I corrected the one above; each length agrees with the plan to about an inch.

THE PLAN AGAINST THE LISTS
- The plan is a 2x4 outside wall; the list has 2x6 only. Doors are "Entry door" or "Interior door": no bifold, folding partition or pair (the plan has five of those). Windows are just "Window": no double hung or casement.

WORDS
- "Let go." when a wall run is ended; "by its type"; "moved by nothing"; "0 in shorter"; "Layers: 1 off", when I had turned nothing off; "Work: new"; "Where it came from: A partition". "Next" went to "Add doors and windows, 3 of 10" after ONE wall.
- Over one short line: every "Added wall..." message (three lines), the scan message, the no-unit message, the Move refusal.

FEEL SO FAR
Quiet, with room. I knew what to do first without reading ("Next: Add a level"). With the wall tool in hand, up to four stacked strips cover the lower left of the plan.
```
