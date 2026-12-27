# The window demonstrations on 635f00ce, read from the seats (2026-12-27, round d)

Nine runners on Sonnet, each on a machine of its own, each built from the README as
written and ran its group of `demos/*w.sh` through `tools/window-run.sh`, then read the
pictures from the seats named in `record/handoff/cloud-runner-window.md`. They report;
they change nothing. Each report is below as it was sent. What the lead ruled on them
is the call that files this page.

## Group 9: pagesw, partitionw, teeoffw, outinw

All four PASS on run 1.

COMMIT 635f00ce (results.txt says 635f00c, programs frozen 2026-12-27 22:21 and 22:38 UTC).

README
No step failed as written on this container: apt line, rustup line (Rust was already here, so it updated, warning of existing settings), clone line (branch claude/nifty-tesla-qmn44n into a scratch folder: also 635f00ce), cargo build (exit 0, 12m09s wall, 4 cores). Checks section: apt line, tools/fetch-plans.sh, pip install ifcopenshell all exit 0. python3/pip here are a local 3.13; whether a stock Ubuntu 24.04 system pip accepts that pip line was not tried. Not run: cargo run by hand, cargo test --workspace, tools/check.sh.

RESULTS
pagesw PASS (run 1, 6 min)
partitionw PASS (run 1, 5 min)
teeoffw PASS (run 1, 6 min)
outinw PASS (run 1, 56 min, run alone)
No failures. Pictures read: all 10 of pagesw, all 8 of partitionw, all 20 of teeoffw (three were opened after the first report: 03-sheet, 06-sheet, 08-sheet; they add no new finding), all 24 of outinw.

FINDINGS, worst first under each seat

== pagesw ==
Window: quiet, model keeps the room. The second window is nearly empty.
Estimator: (1) "0 values known / 2 assumed", "1 value known / 3 assumed / 1 unknown" on a job with nothing drawn: a count of "values" tells nothing (a/01-sheet, a/02-sheet). (2) "The drawing made-up-set, page 3: its page is read." does not say what was done or what is next; the title FOUNDATION PLAN the list had just read is not in it (a/02-model).
Builder: (1) The same level reads "ground" in the model window's level button and "Ground" in the second window (b/01-model, b/01-sheet). (2) "5 drawn, no line" beside "Not priced" does not say 5 what (b/02-model). (3) A file-name syntax is typed into the box, "made-up-set.pdf, 1", under "Or type its name" (a/01-model).
Homeowner: "corner on the plan: E 0' 0", N 0' 0"" and "its lower-left corner put at the plan's corner; not yet lined up..." cannot be understood (a/02-sheet).
Finish carpenter: "hand not said / its hinge is not said, and its swing is not said" is not how a door is spoken of (b/02-sheet).

== partitionw ==
Window: model view quiet with room; the bottom left stacks up to four floating pieces (message, E/N/H readout, Face card, dock) (04-model). Second window busy: 97 to 142 open items under a 4 to 7 row takeoff.
Estimator: (1) The row "Exterior wall, 2x6, lap siding, 6 in, total" is captioned "outside walls at the outside face, partitions one face" and adds walls 1 to 4 and 7 (outside face) to wall 6 (one face): 101.50 LF, 913.50 SF, a subtotal of two different measures (04-sheet). (2) Partition wall 5 reads 15.50 LF, 139.50 SF "one face" in Takeoff (center line x 9), while demos/partitionw.md works its face at 15 ft, 135 SF, which is what the gypsum lines use (270 SF both faces): two figures for one face (03-sheet). I did not open the Estimate tab to see the line figure. (3) "order factor: 0.002088889 pail/SF", "0.00148 roll/SF", "0.0027 LB/SF" cannot be read or checked by eye (01-sheet). (4) "82 values known / 326 assumed / 127 unknown" and "Open items 97" against "6 VIF": three counts with no stated relation (01-sheet).
Framer: wall 6, picked as an exterior wall and drawn inside, reads "Exterior wall ..., one face", and nothing on the plan tells it from the partition (04-model, 04-sheet).
Homeowner: "The walls just laid by Face" with "Other side" cannot be understood (04-model). The "E 28' 0" N 8' 0" H 0' 0"" readout means nothing to them (01-model).
Builder: faint marks show through just above the top wall, apparently a label hidden under the wall line; nothing readable there (03-model, 04-model).
Software words: none seen outright; "values known" is the nearest.

== teeoffw ==
Window: plan quiet with room; with a duct open the right card runs from top to near the bottom and covers the picked duct's own label, showing only "du" (09-model, 10-model). Second window: busy, long sentences.
HVAC: (1) After a tee is deleted the branch still runs into the side of the main (02-model), or meets it as an elbow with no fitting (04-model), and I saw no open item, VIF row or mark saying a tap or elbow is missing (06-sheet and 08-sheet show none for the branch left on the main after tee 2 / tee 3 is deleted). (2) The message says only "Deleted 6 in round tee." / "... tee 2." / "... tee 3." (02-model, 06-model, 08-model); whether the run became one piece again or was not joined is behind "More", which is the thing that matters. (3) Duct 3 changed to 8 in: surface goes 65.97 to 87.96 SF, cost stays $420.00 (priced by LF), its tee is still "6 in round", and nothing says reducer (10-model).
Estimator: (1) VIF "What" is a paragraph that cannot be used in the field: "...check what it is, where it is, which way it faces, its size, its connection 1 (duct), ... and its system. the pieces add to the run's length wherever the cut is", with "the" lower case after the period (01-sheet, every VIF sheet). (2) "Duct 1: 2 figures are not worked out ... cut at 6 in round tee" does not say which figures (01-sheet). (3) "6 drawn, no line" and "3 VIF, the whole price": neither says what it means (01-model). (4) Two half-filled marks side by side on each VIF row, no key (01-sheet).
Plumber/HVAC field man: "connection 1 (duct): E 0' 0", N 0' 0", H 0' 3"" and "turned: 180 deg" cannot be used on site (01-sheet).
Builder: "Next: Import a drawing and set its scale · 3 of 9" on a job already drawn and priced, where the step line says step 3 and names step 1's work (01-model).

== outinw ==
Window: quiet, the house keeps the window; menus are small and top left. Second window: orderly but dense. The Database menu is nine to ten rows.
Estimator: (1) After the estimate is brought into an empty job, the second window says "Estimate 0" and "No line items or allowances in this job."; the 830 lines and $355,097.22 show only as one open item, "lines of a prior estimate" (b/04-sheet). May be by design; I did not open "More". (2) Plumber's copy: "Take all / job cost $355,147.22" gives the new total with no figure now and no difference beside it (d/02-model). (3) "3,785 values known, 2,979 assumed, 264 unknown" tells nothing (a/01-sheet). (4) "14 CY, 13.8272 worked out", "0.381 worked out" four places, under "ROUNDING UP" with "Bought whole / materials sold whole" (a/01-sheet).
Builder: (1) "Not in job cost: the job: "South wall": the line has no cost type, so it is in no row of the recap": "the job:" twice over, wordy, and "row of the recap" is the program talking about itself (d/03-sheet, d/02-sheet). (2) "house bid request, Division 9, Finishes.xlsx written to a." ends in a bare folder name ("a" is the script's folder) and reads as cut off; "29 earlier" beside it (a/04-model).
Homeowner: (1) The front door has no knob or hardware (a/01-model). (2) Dark bars show inside the upper windows and read as something broken in the glass (a/01-model). (3) "102 VIF, $27,002.13 cost impact" beside the price is not understandable (a/01-model).
Software words on screen: none seen beyond file endings in the written-file message (allowed by call 503) and "Database", "CSV".
