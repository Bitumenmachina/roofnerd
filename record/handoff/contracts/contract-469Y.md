# Contract 469Y: a yard and a sub quote from sizes (2026-12-25)

Call 469 point 7, call 482 point 10. Base: the branch's tip once it
holds "the estimate's marks are one rule" (482E) and "a door has a
hand" (485D). Read `record/handoff/cloud-builder.md`,
`record/research/survey-yard-1219.md` whole (sections 1, 3, 9 and
"What a yard's quote sheet looks like" are the form used here; no form
is coined), `record/research/judgment-pages2-1225.md` points 4 to 6,
calls 469, 482 and 485, `demos/yard.md`.

**May touch:** `crates/world/src/export.rs` (the supplier's and the
subcontractor's rows) and what only it calls, `crates/world/src/page.rs`
where those two tables are laid out, `crates/cli/src` where they are
written, `demos/yard.*`, `demos/yardunits.*`, `demos/page.*`. Not the
estimate, not a quantity, a price or a total: every total of the
supplier's sheet and of a sub's sheet is the same before and after, to
the cent, and that is a check. Not the window.

**Checks first, red first**, in `demos/yard.sh`, on a small job the
script makes (two window sizes, three of one; two door widths, one
handed and one not; walls of two heights; a floor of joists; a roof of
rafters; pipe of two sizes and duct of two on two levels), then on the
sample and the assembled sample:
1. **Windows.** One row for each size and type: the count, the size as
   width by height in feet and inches as a schedule writes it, the
   type's name. No row reads "Window unit" with a count of every
   window. A row's mark is the worst of its windows' sizes (482E's
   rule), and its Note says how many of them are to verify.
2. **Doors.** One row for each width, height, way of opening and hand:
   the yard's hand as call 485 prints it, or "hand not said". A pair,
   a slider, a pocket, a bypass, a bifold and an overhead door say
   which they are and no hand.
3. **Framing lumber.** Studs: a row for each section and wall height,
   by the piece. Plates, joists, rafters and headers: a row for each
   section and stock length, by the piece, the stock length the next
   even foot at or over the piece's length, 8 ft to 20 ft; a piece over
   20 ft is its own row and says "over 20 ft: ask the yard". A treated
   sill is its own row. Where the model holds a length and not the
   pieces (a plate as LF of wall), the row stays in LF, with its
   section, and says so once at the head of the group; no piece count
   is made up.
4. **Sheets.** Thickness and sheet size in the row's name; by the
   sheet, a whole number.
5. **A sub's rows.** Pipe, duct, cable and conduit: a row for each size
   and material on each level, and a total LF for each size under the
   group. Division 15 folds as Plumbing apart from HVAC; Division 6 as
   rough carpentry apart from finish. Every row of a thing on a level
   says the level.
6. A row of 0 is not sent (call 482 point 3 holds for the new rows).
7. The CSV of each sheet has the same rows as its page, and the
   workbook's lens the same again.

**Rules.** One arithmetic: a count by size is worked from the model's
own things, in the model, and the sheet only prints it; the rows of a
group add up to the group's quantity as it was, and the check says so
for every group. A size that is Assumed makes its row Assumed. A size
the model does not hold is "size not said", Unknown, never a guess.
Words: the survey's; a size is written as the trade writes it (2x6,
3'-0" x 5'-0", 23/32, 3/4 in), never as a decimal of a foot.

**Run against** call 426's list if a word of the printed estimate
moves (it should not), and call 439's: every demonstration that reads
an order off a line (`grep -l "to order" demos/*.sh`), window scripts
named, not run.

**Hand back** one difference and one page of notes:
`record/handoff/diffs/469Y.diff` and `469Y.md`, first line
`Hand-back, not applied: contract 469Y`; every expectation moved, old
and new; what the model could not say (a group left in LF, and why);
then ten lines to the lead.
