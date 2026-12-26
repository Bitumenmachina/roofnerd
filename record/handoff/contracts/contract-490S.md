# Contract 490S: one message, one line, and never two that disagree (2026-12-25)

Call 490; the runners' findings under saidw, movew, moneyw and bringw.
**Issue after 464M and 473M are on the branch.** Read
`record/handoff/cloud-builder.md` first, then call 472 (472S) and
`crates/app/src/panels.rs` from `message_card_up`.

1. With the Cabinets tool taken up on a job with no boxes to set, one
   card stands: what is missing and the one step that mends it. The
   tool's own card gives way to it. Taking a tool up from All levels
   goes to the level last worked on, never to the foundation's plan
   unasked.
2. At 1024 by 768, and at any size where two cards would cover more than
   a quarter of the model, one card stands at a time; the others are in
   the status line.
3. A refusal is one line ("Can't move wall 2: it would run into wall 4."),
   its reason behind "More".
4. The estimate window's strip never cuts a message without a way to
   open it; a message's words name only what is on screen ("under Trade,
   on the right" is said only when it is there).
5. "If 20.00 % was meant, enter it again" says what to enter and where.
   "It was taken as the distance to the floor of the level above ..."
   becomes one line a builder can follow.
6. The pointer's key tag never lies over the Next line or its close
   mark.

**Added 2026-12-26** (the runners on dd192515,
`record/research/window-read-1226.md`; call 495). Where a message is
made in the model (`crates/world`), its words are changed there and
nothing else of the model is:

7. **No message is cut in its middle.** "Wall 1 is now / More in
   Activity log." (facew 03, tracew): the line that stands is a whole
   sentence, and "More" opens the rest.
8. **A message says what is so after the act.** After Undo the vanity
   is back in the water closet, red, and the card says "It is clear of
   everything." (carryw 05): what an undo says of clashes is asked of
   the model after the undo.
9. **Two figures in one message agree.** "$82.28 is out of the job
   cost" then "the job cost was $493.72 and is $493.72" (gablew 04);
   "5 prices read, 6 set on the job"; "$9.05/LB, which Tinners Yard
   had not quoted"; "4 lines read, 1 set on the job" then "it is no
   part of this job's price" (bringw 04, 05). Each is one line that
   adds up, or says the one thing that explains the difference.
10. **Every message drawn is on the map.** With no `message` row on
   the map a pill "Plumbing: switched on." stood at the lower left
   (fixes209w b/07). The pill of the last message is a row of the map
   under its own name, with its words in `.said`.
11. **A homeowner can read it.** "~$1,440.00: ~$2,880.00 under its
   allowance" and "The job cost was $13,896.00 (1 line left out of it)
   and is now $11,016.00 (1 line left out of it)" (allowancew2 05):
   one line, the new figure and what changed it.
12. **Lengths in a message are feet and inches** ("1.75 ft left to the
   corner", "from 1 ft to 14 ft", "a run of 6.5 ft": cabinetsw 05,
   fixes197w c/06), and a move made by hand is said to the inch, not
   the sixteenth ("1' 11 15/16\" east": carryw).
13. **What a tool answers is not a formula.** Changing a wall's
   assembly answers "outside net area + gable area to outside net area
   - outside net area below wainscot + gable area, wainscot = 3 ft"
   (fixes197w d/03): one line of what changed ("Siding now stops at a
   3 ft wainscot."), the figures behind "More".
14. **The order of a message is what happened, then what to do.**
   "If that is not the size of the house..." leads the message of a
   scan brought in, ahead of what was read (scanw 13); a refusal is
   followed by advice about another thing (scanw 11).
15. A message on a job with no drawing does not ask for one where the
   house was built without ("No drawing under this level. Import one"
   over a built house: trimw 01).
16. **A list of files never ends in a dead end** (calls 495 and 496;
   vocab1w w/07). Import on a folder with no file of the kind and no
   folder in it says "No drawing here. Look in a folder, or go back."
   with no folder to look in (`panels.rs`, the list under `files
   .is_empty()`). It says only what can be done from where the list
   is: with folders listed, look in one; with none and a way back,
   "No drawing here." and the row that goes back is the one thing
   lit; with neither, where drawings are looked for, in the words the
   list's head has. The field "Or type its name" stays (call 98: a
   name in the folder on show, never where a file lies).
17. **The card for work not saved** (contract 464W2). Its sentence is
   drawn in `panels.rs` (near line 473) and rewritten after by
   `screen.rs`; it is written once, where it is drawn. Its two
   answers are in `docs/VOCABULARY.md` as "Recover; Discard": the
   buttons keep those two words as their names on the map and their
   first words, and what each does to the job on screen is the short
   line under it, as 464W2 has it.

**Checks, first:** tests in the window crate for points 1 to 4 and 6;
`demos/saidw.md` gains the parts; `tools/window-run.sh saidw movew
moneyw`, then `bringw cabinetsw quietw`, then, for points 7 to 15,
`facew carryw gablew`, `allowancew2 fixes197w scanw`, `trimw`. Each message's words old > new
in your notes; the scripts that hold an old message are found by `grep`
of its words and run. The four gates (the language gate reads these).

**Hand back** `490S.diff`, `490S.md` (`Hand-back, not applied: contract
490S`), then ten lines to the lead.
