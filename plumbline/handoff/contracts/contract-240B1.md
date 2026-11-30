# Contract 240B1: quiet, with room, part B1, the layout (window builder)

**Issued on commit 23cd6c7 (call 258): part A as mended, with the lead's own run of every
window demonstration on it under way. If that run finds a fault of part A, the lead sends
it to you as a mend to make first.**
You are the one window builder, in /home/user/roofnerd. Read `CLAUDE.md` whole, then
`plumbline/DECISIONS.md` calls 239, 240 (with its "as built" for part A) and 242
(points 3, 4, 6 and 7), `plumbline/VISUAL.md` section G, `demos/quietw.md`, and
`research/judgment-design-1126.md` sections 2 to 6: section 3 gives each region its
place and size, section 4 the tools, section 5 where each thing goes. Where call 240
or 242 says otherwise than the judgment, the call is right. Notes as you go to
`SCRATCH/review/W-240B1-report.md`, after every run. Commit nothing, push nothing.

## Before any code, in your report

1. `quietw` run on the tree as part A left it: every line with its figure (the
   lines part B owes must be red).
2. **The way on the map, and the kit's `on` following it** (call 242, point 3),
   built and shown first on one control: with a menu closed, `on "<a control in
   it>"` presses the opener, waits for a drawn frame, presses the control. The rows
   you added to the map. A red proof: a control with no way and not in view still
   fails with the kit's present message.
3. Every existing demonstration that names a control you will move, by control
   (`grep` the scripts): the list. None is edited.
4. Every demonstration that measures a place, a share, a count in view or a region
   that this part moves, with its line and what it expects. **Not edited: the lead
   rules on each.**

## What is built

1. **The job's cluster** (top left, 40 high): the job's name, which opens the job's
   menu (Bring in, Write out, Save, Save a copy, Messages, Keys, Help with the
   first-job guide, Lettering); Undo and Redo; the way to save as call 257 point 6 has it ("Save" in
   ink with changes to save, "Saved" in the fainter ink with none).
2. **The price's cluster** (top right, 40 high): the price once, with its cents;
   "N to verify", which opens Verify in field in the estimate window; the counts of
   Known, Assumed and Unknown when the pointer rests on the price.
3. **The next step** on a job whose guide is not done: one line under the job's
   cluster ("Next: Add doors and windows · 3 of 10"); pressed, the ten steps; a mark
   puts it away; afterwards it is under Help.
4. **The view's cluster** (bottom right, 40 high): the level ("Level: first floor"),
   opening the levels top down with each one's switch and height, All levels first,
   Add level at the foot; Layers, saying what is off by name or by count, opening
   every layer's switch in three groups (Building; Systems; On the model) with the
   presets as one row at its head and the plans under the tracing as rows of their
   own (Set scale and Line up beside a plan's row); **the Layers sheet can be pinned
   open**; 3D and Plan; Walk; "Whole job" (today's Frame: call 257; its name on the map
   changes with it, and every script that presses it); the compass; View (Sun, Tilt
   as I dive).
5. **The tools in two levels**: Wall, Door, Window, Floor, Room, Roof by name; then
   "Cabinets and items" and "Systems", each opening upward and showing the tool
   last used from it; then Move and Delete. Room line is a choice in Room's fields
   and keeps its name and its key. A tool's fields are one strip directly above the
   tools, there with the tool and gone with it.
6. **The panel for a thing**: as tall as what it holds; its kind and name; Move,
   Copy and Delete by word; its key figures; **one main button** (Measure when its
   key figure is Assumed or Unknown; Price it when nothing prices it; none when it
   is Known and priced); then rows that open and are closed at first: Price, Where
   it came from, Work. What is there today is all still there, inside those rows.
7. **The items of the tool chest**: "All items" at the foot of "Cabinets and items"
   opens the list at the left, 320 wide, as it is today, and it closes.
8. **A new, empty job shows less and grows** (call 242, point 6).
9. **Bring in and Write out** each open a sheet whose rows are today's kinds.
10. **Tab** hides all glass and brings it back. The three panel switches and the
    standing Job and Details panels are gone.

## What must not change

- **Every control keeps its name on the map** and can be pressed by `on` through
  its way. No number of the job, no meaning, no file format, no word a builder
  would not say (a new word on screen is listed in your report for the lead). The
  saved job is byte for byte what it was. What is kept between runs
  (`screen.rs`) still reads an older file without a word.
- **No expectation of an existing demonstration is edited by you.** Where one
  fails because the layout moved what it measures, stop on that one, write what it
  expects, what it gets and a picture's name, and go on.
- Files you may touch: `crates/app/src/*.rs`, `demos/quietw.sh`, `demos/window.sh`
  (the way, and helpers), `README.md` rows. Nothing else.

## How it is run

As contract 240A: every cargo command through `tools/quiet.sh`, every window session
through `tools/window-run.sh`, long commands in the background, nothing left running.
**Look at every picture as Patrick will**: is it quiet; does the house have the
window; can a first-time user find Wall; can an estimator find a layer's switch in
two presses. Four pictures for the lead in `SCRATCH/review/240B1/`: at rest and at
work at 1600 by 960, at rest at 1366 by 768, a new job at 1600 by 960; and one of
each sheet open. If a tool asks a permission you do not have, stop and say so in
the report; do not ask the lead to do it.

## Done when

`cargo test -p plumbline-app` passes (the count); `quietw` passes every line but 16
(the estimate window: part C), at the figures in `demos/quietw.md`; every window
demonstration has been run by `tools/window-run.sh all` on your last frozen build
and passes or stands in your report with what moved; the three gates pass; the
report has the four "before any code" answers, the results, the pictures and what
is not right.

## What part A paid for (calls 248, 250, 252, 254): hold to these

- **The middle of the view is the middle of the window.** A fit moves the pose (where
  the eye is and what it looks at), never the camera's own middle: every hand and
  every script reasons from the pose.
- **The tools do not move for a selection, a message or typing.** The panel for a
  thing ends above them. A row low in a panel is reached with the wheel over that
  panel; the map's `away` line says where to turn it. Never make a panel taller, or
  move a control, so that a script can reach a row.
- **A selected thing is never under its own panel**, and with a drawing tool in hand
  no card stands over the drawing.
- **What goes by itself draws only what it changes.** A message that goes after a
  time must not draw the estimate window again: on this renderer a redraw across a
  click loses the click.
- **Two inks.** Lettering that can be used reads at 4.5 to 1 on the glass as
  pictured; a control that cannot be used keeps the fainter ink and is under no
  contrast rule.
- **A place in a demonstration is asked of the program** (a place in the model, a
  line of the map), never a dot of the window.
- **When a demonstration fails, find the cause before mending anything**, and say
  which it is: the program's, a place, or an ink. "Cause not found" is not a
  hand-back.
- At most three demonstrations to one call of `tools/window-run.sh`; results are
  reported with the build they ran on.

## From the judgment of part A's pictures (call 257): these are B1's

`research/judgment-240A-pictures.md` findings 1, 2, 6, 8, 11, 12, 16, 17, 18, 20, 22
and the word "Whole job" for "Frame" (its name on the map changes with it, and every
script that presses it). G1 and G2 in full are measured on B1's pictures: 90 % of the
window at rest at 1600 by 960, 85 % at 1366 by 768, 75 % with a thing selected; at
most 24 things to press at rest and 16 on a new job.

## From part A's last mends (call 258): also B1's

- **On the plan at 1366 by 768 with a tool in hand, no part of the drawing stands
  under a card**: coming onto the plan, the view backs off until the whole job
  stands in the part of the window the glass leaves free (it never comes nearer than
  it was). Today the south of the sample house runs under the tool's strip and the
  two rows of tools at that size.
- **A panel that ends at a whole row** (`panels::whole_rows`) is kept only if its
  foot does not step while the panel scrolls: show it in a strip of pictures across
  one turn of the wheel, or give the panel a fixed height and let the rows end at a
  whole row inside it.
- Run window demonstrations with `WINDOW_RUN_OUT=target/window-run-b1` (your own
  results; the lead's runs share the machine and the lock), at most three names a
  call (`all` is not used), and leave the machine ten minutes after each call.
