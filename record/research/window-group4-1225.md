# Window demonstrations, group 4 of 4, run and read by seat (cloud runner, 2026-12-25)

On 72105b06. Filed as it arrived; ruled in call 473.

```
Group: quietw glassw layoutsw lettersw lightw navw pagew saidw screensw toolsw waysw cardw fixes197w fixes209w

RESULT
All 14 scripts PASS on their first complete run on commit 72105b06. No script failed. One pass is not whole: waysw's session d is cut short by a syntax error in the script itself and still reports PASS (particulars under FAILURES).
The repository is unchanged: nothing edited, committed or pushed, and git status is clean.

1. THE COMMIT AND THE README
Commit 72105b06. Origin's two branches were both at it when I started.

What ran:
- Packages (apt-get update and install): fine, a few seconds each.
- rustup line: exit 0, 12 s. rustup was already on this machine, so this does not prove a bare one. It warned about existing settings. Toolchain 1.97.1 was fetched at the first build, as the README says.
- cargo build (through tools/quiet.sh): exit 0, 14 min 48 s on 4 cores. One future-incompatibility note.
- cargo test --workspace --no-fail-fast (through tools/quiet.sh): 1908 passed, 0 failed, 0 ignored, 81 min 58 s.
- sixteen, estimate, vif (85 questions, $17,060.62) and clashes (11): all exit 0. Run from target/debug/buildos, not with "cargo run".
- tools/fetch-plans.sh: works (pagew needs its plan).

Stumbles:
- The README does not say the tests take over an hour on 4 cores. It says only that the first build takes a while.
- "cargo run -p buildos" is offered as "every verb, one line each". The program with no verb prints them as "buildos: usage:" and exits 1, so it reads as an error.

Not run:
- The git clone line. I used this session's own clean clone; git ls-remote showed the README's branch at the same commit.
- "cargo run -p buildos-app" by hand. The windows were opened only by the demonstrations.
- tools/check.sh, tools/committed.sh, the three gates, demos/d1.sh, tools/licenses.sh, tools/portmap.sh.
- lightw with SUN=1, so its sun pictures 05 to 10 do not exist here.

2. RESULTS (UTC, 2026-12-25; all through tools/window-run.sh, one to three names a call, no build beside them)
quietw     PASS run 1  02:55-03:11
glassw     PASS run 1  03:11-03:16
toolsw     PASS run 1  03:16-03:20
layoutsw   PASS run 1  03:26-03:34 (see note)
lettersw   PASS run 1  03:34-03:48
lightw     PASS run 1  03:48-03:52
navw       PASS run 1  03:52-04:36
pagew      PASS run 1  04:36-04:39
saidw      PASS run 1  04:39-05:04
screensw   PASS run 1  05:04-05:30
waysw      PASS run 1  05:30-05:42 (session d cut short)
cardw      PASS run 1  05:42-05:56
fixes197w  PASS run 1  05:56-06:26
fixes209w  PASS run 1  06:26-06:38
Note: the container restarted during the call for layoutsw, lettersw and lightw, and that run was lost. I ran the same call again from the start; the results above are the second start. results.txt keeps the extra "programs frozen 03:20" line from the lost one.

3. FAILURES' PARTICULARS
No FAIL. The defect inside waysw's PASS:
- The log says: steps-d.sh: line 26: unexpected EOF while looking for matching '"'. The next lines are "END: session d reached its end" and PASS.
- Cause: demos/waysw.sh line 145. An awk program in single quotes contains "MEETS WALL'S BOX: ", and the apostrophe closes the quote.
- What never ran: the FLYOUT / MEETS WALL'S BOX evidence, session d's third picture (ways/d holds only 01 and 02) and its close_window.
- Why it still passes: session_at writes its end mark after sourcing the steps, whether or not they parsed. A broken steps file therefore counts as a finished session, and that could hide the same fault in any script using session_at.
- The lines the script does assert were met. Not mended.

4. HOW THE PICTURES WERE READ
Exact duplicates were dropped by checksum. Some pictures were read full size; most were read two or three across at reduced scale, with zooms where in doubt. Most of navw's flight frames (e/01, 02, 04, 05, 07-09 and a/01-04) were seen only as small strips. A fault of a few dots in a picture I did not zoom could have been missed.
Paths are under demos/captured/. A finding is written in full once; later scripts name it briefly.

5. FINDINGS BY SCRIPT AND SEAT

QUIETW (quiet/)
Man in the field
- l/04-sheet, s/04-sheet: at the largest lettering the job's name is gone and "255 un", "General conditi", "238 li", "Subcontract 1", "Supervision 1" are cut off. l/03-sheet cuts "Sampl", "480.0", "3 line item". l/02-sheet cuts "Sample whole house" with no dots. quietw passes because it does not assert this on the sheet.
Builder
- r/01-sheet: Labor reads "None" on a whole house with $203,387.93 of material. If labor is inside the 190 sub lines, nothing says so. It reads as a missed cost.
- r/01-sheet, r/01-model: the price $468,050.22 and every recap figure carry no mark, while the heading beside them says 140 assumed and 255 unknown.
- a/01-sheet: "Not entered", "Unknown", "Not entered", "Unknown", "needs both" in red in one card, with the same sentence under three rows.
Architect
- r/03-model, a/01-model: wall ends overlap in a small square at every corner instead of meeting. No drawing looks like that.
Homeowner
- r/01-model: a plain box on an empty beige plain with a grid, a hard band across the sky, and a front door at the ground with no step.

GLASSW (glass/)
Builder
- 08-model, 09-model: the row "Where it came from: A frame and a plain leaf" pushes its arrow past the panel's right edge.
- 02-model: a "Systems" heading in Layers with nothing under it.
Homeowner
- 08-model: the selected door turns from brown to mauve inside a heavy double wire box, so its real colour is lost.
- 01-model, 04-model: the window shows frame on two sides only, with no sash or casing.
Architect
- 01-model: coloured lines on the roof's edges with nothing saying what each colour is.

LAYOUTSW (layouts/)
Builder
- 06-sheet says left out of job cost and price: "None". The bar in 06-model says "2 things not priced". One of the two is wrong to a reader.
- 04-sheet, 05-sheet, 09-sheet: file names on screen, as in "Addition 12 ft (addition-12-ft) less Addition 12 ft (addition-12)". Two alternates have the same title.
- 09-sheet: known/assumed/unknown jumps from 52/55/6 to 223/226/120 with nothing drawn, and Next goes from step 5 back to 4.
Man in the field
- 01-sheet: Open items holds a paragraph of electrical code text that has nothing to do with choosing between alternates.
Architect
- The wall to demolish is red dashed with no word on it, and red also means unknown and clash (model pictures of the demolish step).

LETTERSW (letters/)
Man in the field
- b/02-model: "Nothing selected." is half hidden behind the Next line (confirmed by zoom), and the tools list covers the plan.
- b/01-sheet to b/03-sheet: the sheet's figures and names are cut, as in quietw.
- a/02-model: the wall tool's card covers the south wall.
Architect
- a/01-model: only Living room is named. Kitchen, Bath, Utility and Office are gone and dimensions are piled on each other.
Builder
- a, b and d model pictures: the job's name is cut to "Sample whole house..." with empty room beside it.

LIGHTW (light/)
Architect
- 04-model: pipe, wire and refrigerant runs are drawn white and cut across walls and floor. The same plan in letters/a/01 and nav/g/01 has them in colour.
- 04-model: names and dimensions piled in Utility and Bath; no door swings, no dimension strings outside the walls.
Builder
- 03-model: the fascia and gutter stand open at the corner (confirmed by zoom). No hip or ridge caps, no downspouts.
- 02-model: casing legs and heads do not meet; every window has a notch at its corners.
Homeowner
- 02-model: flat blue glass, no light at the door, door on the ground.

NAVW (nav/)
Builder
- a/05-model to a/10-model: the receptacle is an empty purple box with a cable end hanging in it, on no wall, tagged twice, "0.03 SF".
- a/05-model to a/10-model: the kitchen sink is a grey trough in the air on a brown stick.
- f/02-model: the condenser is a white block with a blue disc; the vent is a green stick on the roof.
Man in the field
- h/01-model, h/02-model: "The whole job, in view." stands on screen while the view is against the siding, then a blank grey nothing. I did not establish whether the message is left over from an earlier step.
- g/01-model: the way out of the plan is told only as keys.
Architect
- f/02-model: says "North is up." with the needle lying sideways and the view on the side of the house.
Homeowner
- e/10-model, e/11-model: the selected door goes mauve in a double wire, as in glassw.

PAGEW (page/)
Man in the field
- 03-model: the plan is in and nothing on screen offers to set its scale. Next still says "Import a drawing and set its scale, 1 of 10".
- 02-model: the level's name box is filled with "usda-7213.pdf, 1".
- 03-model: "2 things not read from it: select the drawing to see what" does not say what they are.
Architect
- 02-model: pages offered as "Page 1" to "Page 4" with no small picture and no sheet title.
Builder
- 01-model: "Up to the folder above", "This job's folder" are a computer's words.

SAIDW (said/)
Man in the field
- w/04-model: three instruction cards at once. The first says type the boxes; the second says the job has no cabinet boxes.
- w/05-model: "It is under Items, on the left" with nothing on the left; "pick it under Trade, on the right" with Trade not in view. The list is titled Tool chest.
- f/02-sheet, t/02-sheet, s/02-sheet, w/04-sheet, w/07-sheet: the foot line cuts messages, as in "Click the wall's face where the".
- w/06-model: a message stops mid-sentence at "on the", then "More in Activity log."
- f/02-model, s/02-model, t/02-model: the message covers the plan being worked on.
Builder
- w/02-model: clash marks stand on the siding and roof as if outside, and the pipes that clash cannot be seen.
- w/01-sheet: most clashes are "outside any room", with coordinates to 1/16 in. Nobody can walk to that.
- Next goes from 9 back to 8 of 10 when an item is added.
Homeowner
- w/08-model: a vanity drawn as a base cabinet with no bowl, beside BLB36, F3, LS36, "timber, box", "starter shape: 3 blocks".

SCREENSW (screens/)
Builder
- h2/desktop.png, h3/desktop.png: the estimate window opens over the model and hides the price. At 1366 it hides about two thirds of the house and the view controls.
- e/02-sheet, e/03-sheet: words and figures cut at larger lettering.
Man in the field
- f/01-model, g/01-model: the recovery card is wordy. "Take the recovered work" / "Leave it" does not say what is lost either way.
- f/03-model: "Next: Add doors and windows" after a door is in.
Homeowner
- f/02-model: the door is the same white as the wall and can hardly be found.

TOOLSW (tools/)
Man in the field
- 01-model to 02-model: adding a door moves Next from 4 of 10 back to 3 of 10.
- 04-model: "Nothing was placed: the door's sizes are still open": Enter is needed before the click, and it is learned by failing.
- "Next: Add doors and windows" still stands after two doors.
Architect
- 02-model to 06-model: a door on plan is a brown box with no leaf and no swing.
Builder
- 03-sheet: "wall 1 Not priced wall 6 in" and "Door 1, type: door 3' 6" by 6' 8", and 4 more for the same reason" read as run-together notes.

WAYSW (ways/) (session d's third picture does not exist)
Homeowner
- c/03-model: on foot inside, a bare bright-blue duct crosses a white room with no casing and no lights.
Man in the field
- c/03-model: "W A S D to walk ... V to come out", with no button to leave.
- c and d sheet pictures: figures cut at larger lettering. d/01-model: the job's name cut.
Architect
- d/02-model: the tool's card covers the south half of the plan.
- c/02-model: "Tilt on zoom" means nothing to a drafter.

CARDW (card/)
Man in the field
- f/01, f/02, s/01-03, t/01, t/02 (model): the tool's own card covers the south wall, where the person would draw.
- t/01-model: the tag "Wall 1" is cut by the window's foot.
Architect
- f, s and t model pictures: only Living room, sometimes Office, is named; dimensions piled in Utility.
Builder
- "Size L x W x H, ft ... like 2 x 1.5 x 3": a lavatory asked for in decimal feet. No plumber gives it that way.
- 0' 0", 0 ft and 10 ft: one kind of length written different ways on one screen.

FIXES197W (fixes197w/)
Man in the field
- c/02-model to c/06-model: three or four cards stacked over the dock, one a block of about 30 codes (B12 B15 ... T2484 F3) in the smallest lettering, with "type one with its brackets". The stack covers the wall the cabinets go on.
- c/05-model to c/06-model: adding cabinets moves Next from 4 of 10 back to 3 of 10. It says "Add doors and windows" with a door in the wall.
- e/04-model: "The whole job, in view." still stands after the view was turned and the house is half out of the window. The message is left from the step before.
- c/10-model: "pick it under Trade, on the right, with the item selected" while the wall is what is selected.
Builder
- b/03-model: an item named "Vanity, 36 in" with a width of 48 in, and nothing remarks on it.
- d/03-sheet: Job cost $560.00 in bold with "1 priced, 14 not"; Material and Job cost each carry "$560.00 of it Assumed". The unpriced count is in grey on another line.
- c/01-sheet, d/01-sheet: the recap again has four to eight red words in one card, then the reasons in doubled words: "has no price (no price entered)", "no production rate (no production rate entered)".
- a/08-model: "The job cost was no figure and is now $3,700.00 (2 lines left out of it)". "Was no figure" is not how anyone speaks.
- a/01-sheet: Open items on a job holding two vanities: "Range, 30 in, width: 30 in, and 83 more for the same reason", "B12 ... and 80 more". Those are the library, not the job, and the heading counts them (185 assumed, 114 unknown).
Architect
- c/01-model, d/01-model: the overlapped corner squares again; the door a plain box in the wall.
- c/08-model: the door's row arrow runs off the panel, as in glassw.
- d/03-model: the message covers the selected wall's left half and most of its tag.
Homeowner
- e/01-model, e/03-model: the roof is a flat grey sheet with purple, green and brown edge lines; small white specks show through it near the eave; no casing head return at the door; the window is flat glass.

FIXES209W (fixes209w/)
Builder
- b/06-sheet: under Hot water, a row named only "not said, Unknown", beside "Pipe, size unknown". A plumber cannot tell what fitting is meant or where.
- b/01-sheet: Labor "None" and no mark on the price, as in quietw.
- c/01-model: the item's price cannot be typed. The panel says to import a price list with the new price. For one water heater nobody would.
- c/01-model: the panel shows Price $1,850.00/EA and, lower down, "Not priced: what is set down from it is in no line and no total". Both are on screen together.
- b/05-sheet: rooms add to 1,057.96 SF by the figures shown; the total says 1,057.95. Net wall figures add to 1,793.03; the total says 1,793.02. Rounding, but an estimator who adds the column will find it.
Man in the field
- b/01-model: the message after writing the BIM file is nine lines: "332 connections", "147 joints", "9 systems", "432 x cost line", "31 x wall, door, window or run type". It covers the corner of the house.
Architect
- b/02-model: "40' 0"" twice, "10' 0"" and the names in Utility and Bath on top of the duct, water heater and air handler; a partition's dimension reads as the house's.
- b/03-model: Known/Assumed/Unknown colours the rooms grey, pipes and ducts orange. The list says 3 things are unknown and I could not find one in red.

6. SECTION G, LINE BY LINE
"By script" means quietw or the theme test measured it and I did not measure it again.
1  Model keeps its share: PASS at rest (r/01-model). At work it fails to the eye when cards stack or two lists are open: fixes197w/c/06-model, fixes197w/a/06-model (not measured).
2  Things to press at rest: PASS by script (r/01-model, n/01-model).
3  Smallest lettering: PASS by script. The grey notes in an item's panel are still hard to read (fixes197w/b/03-model).
4  Sizes of lettering, four at most: PASS by script.
5  Tool size, word whole: PASS (r/01-model).
6  Gaps between tools and groups: PASS (r/01-model).
7  Three groups in the dock: PASS (r/01-model).
8  Three colours carry meaning: FAIL across the two windows. Assumed is orange in the model window and dark brown on the sheet; red is also the demolished wall (a/01-sheet against fixes197w/b/03-model).
9  Contrast: PASS by script (least 4.78 to 1).
10 Heights: PASS at rest (r/01-model). With an item selected, the panel and the tool list each run nearly the window's height (fixes197w/a/06-model); not measured against the limit.
11 Price on the model window once: PASS (r/01-model).
12 Two red words in a panel at most: FAIL (quiet/a/01-sheet, fixes197w/c/06-sheet, fixes197w/d/03-sheet).
13 No key labels at rest: PASS (r/01-model).
14 Nothing floating over the thing selected or the place under a tool: FAIL (card/f/01-model, card/s/01-model, letters/a/02-model, said/f/02-model, fixes197w/c/04-model, fixes197w/d/03-model).
15 Nothing cut, at any screen or lettering: FAIL (quiet/l/04-sheet, quiet/s/04-sheet, glass/08-model, fixes197w/c/08-model, card/t/01-model, letters/b/02-model).
16 Five tabs at most, on one line at 880: FAIL (quiet/r/01-sheet and fixes209w/b/01-sheet: ten tabs on two lines at the first lettering).
Count: 11 pass (1 and 10 at rest only), 5 fail: 8, 12, 14, 15, 16.
The mark-before-the-figure rule: FAIL on the sheet. It uses round dots, small squares and coloured figures, and Alternates uses a tilde and a question mark (quiet/a/01-sheet, layouts/06-sheet).

7. WOULD A PERSON WANT TO OPEN IT ON ITS LOOKS?
No. The first screen is calm and can be read, but nothing on it invites: a bare box house on an empty beige grid under a banded sky. The estimate window looks like a plain form from another program.
The three things that most read as a machine's work:
1. The house is unfinished in ways any builder sees at once: open fascia corner, notched casing, plan corners that do not meet, door on the ground, a receptacle that is an empty box.
2. It explains itself in stacked, doubled, cut-off sentences: three or four cards at once, "has no price (no price entered)", "and 83 more for the same reason", messages that end mid-word.
3. The program contradicts itself: "None" left out against "2 things not priced"; steps that count backward when work is done; "Add doors and windows" with a door in; messages left standing after they stop being true; certainty marked differently in each window.

8. WORDS THAT ARE SOFTWARE'S OR NOBODY'S, NOT A BUILDER'S
Files and program: "usda-7213.pdf, 1"; "addition-12-ft"; "Neither file changed"; "folder above"; "This job's folder"; "Activity log"; "More in Activity log"; "Shortcuts"; "Import" / "Export"; "Layers" (CAD's word, known to an architect, not to the field)
Keys: "W A S D"; "Page Up and Page Down"; "T again for 3D"; "Tab" / "Enter" / "Esc"
View: "Tilt on zoom"; "switched on" / "switched off" (as in "Plumbing: switched on.")
Items: "Bench"; "blocks"; "starter shape"; "Keep as a new shape"; "What its name says"; "as it is now"; "inside the box of its sizes"; "set down" for installed or placed; "on it now"
Data: "values known"; "name of its type stays among its values"; "432 x cost line"; "332 connections"; "schedule code"; "scheme"; "made-up tracing" (the sample's own note, but it is on screen); "4 figures are not worked out"; "was no figure"; "not said"; "scan: no drawn lines on it to snap to"
Coined for something that has a name: "Where it came from: Bare"; "Plan E 21' 8" S 9' 0" H 0' 0""

End of report. Nothing is running and I am stopping here.
```

**Correction from the same reader, 06:41 UTC:** four picture folders are written above
under the wrong names. Under `demos/captured/` read "nav/" as `navw/`, "page/" as
`pagew/`, "screens/" as `screensw/` and "layouts/" as `layoutsw/`. The picture numbers
and the findings do not change; the other folder names are right as written.
