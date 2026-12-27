# The visual standard

What every screen of BuildOS is held to, since Patrick's ruling of 2026-11-12
(DECISIONS.md call 62): "an Apple product with windows depth"; "glassy overlays";
"Google Earth feel"; "editing software for construction that feels like playing a
hyper realistic video game". It replaces the standard that came before it (flat, dense,
matte: "the look is an instrument"), which was shown to him and read as no better.

It is written so that a person, or a judge who has never seen the program, can look at
one picture, or one short run of pictures, and say pass or fail on each line. A picture
fails a line if any one place in it breaks that line. "Not in this picture" is a third
answer, not a pass. Where a line cannot be judged from a still picture it says what to
do instead.

Where the figures behind a line come from is in DECISIONS.md call 63; the figures
themselves are named at the top of `crates/app/src/theme.rs`.

## A. Glass over the model: the model window

1. **The model is the window.** The 3D view (or the plan) runs edge to edge behind
   everything. No panel is docked against an edge as an opaque strip; the model is
   seen in the gaps round every panel.
2. **Panels are glass.** Each panel is translucent: what is behind it tints it, and a
   change behind it shows through it. It has round corners, a light edge and a soft
   shadow under it. **The best glass is frosted:** what is behind is blurred, so text
   on the panel is never fought by detail behind it. (The panels and the message
   shown over the model are both frosted since 2026-11-12.)
3. **Depth.** What floats nearer reads nearer: a message over the model casts a
   deeper shadow than a panel; a control on a panel is a little whiter than the panel;
   a control in hand or selected is washed in the accent and edged with it.
4. **Round, never square.** Buttons, fields, keys, cards, switches, and the small
   action buttons in a row are round-cornered. Nothing on the glass has a square
   corner or a hard hairline box.
5. **Nothing cut, nothing cramped.** No text is clipped, written over other text, or
   ended in an ellipsis where room exists. No control runs under another panel. A
   panel is as tall as what is in it, not a tall sheet half empty.
6. **One way to say how sure.** Known is plain ink; Assumed is amber; Unknown is red;
   a figure's colour and its mark agree. Red is also what is in the same space as
   something else, where both are Known; where either is not yet measured the mark
   is amber, and the Show panel says how many of each. A panel is not a column of red sentences: what is not yet priced
   or not yet known is said once, in a place, not on every row.
7. **One accent**, a blue, marks what is selected, in hand or switched on.
   Accent-coloured text is never the only thing that says so.
8. **A builder's words.** Every word is one a builder or an estimator says. Units as
   the trades write them. No software term; no folder path; no file name where the
   job's name belongs.
9. **It says what just happened and what to do next**, in a line a person can read
   whole. A refusal says why and what to do instead. Nothing a person does is met
   with nothing.

## B. How it moves (judged from a run of pictures, or by `demos/glassw.sh`)

1. **The wheel closes on what is under the pointer.** The place under the pointer
   stays under the pointer as the view goes nearer or further.
2. **A drag slides the ground with the hand.** The place grabbed stays under the
   pointer.
3. **A turn is about what is under the pointer**, which stays where it is on screen.
4. **It carries on.** Let go while moving and the view goes on and eases to a stop.
5. **A double-click flies to a thing.**
6. **No view jumps.** Plan and 3D ease into each other with no step in size at the
   moment one becomes the other. Nothing flips, and the eye never goes under the
   ground.
7. **The wheel over a panel scrolls the panel and nothing else**, smoothly, and the
   panel shows where in its length it is.
8. **Switches.** Every layer of the job (each level, each system, the roof, the
   finishes, the drawing under the tracing, the clashes) and every panel has a switch
   that reads on or off at a glance.

## C. The place the building stands in

1. **Real light.** One sun that casts soft shadows, light from the sky, and shade
   where surfaces meet. Shadows are never black and edges are never jagged. (Since
   call 68 there is one sun and the sky lights the house; the shadow's edge is not
   yet softened with distance, and fails "soft" close up.)
2. **A place.** A ground the building stands on and a sky that is pale at the horizon
   and deeper overhead (QUESTIONS.md Q22). No grass, trees, neighbours or scenery:
   nothing is drawn that the estimate does not price.
3. **Materials read as what they are.** Brick as brick, glass as glass that reflects a
   little, wood as wood, metal as a satin. Nothing looks like painted plastic, and
   nothing has a hot white highlight.
4. **Still.** Nothing flickers or swims between two pictures of the same view; no two
   surfaces fight for the same place.
5. **What is selected** is plainly selected and keeps the colour of what it is made
   of; its outline is fine, not a heavy wire. What is in the same space as another
   thing is drawn red while it is selected or carried.

## D. The house, dressed

1. **Dressed in what is priced, bare where nothing is.** A wall, a roof plane, a
   window or a door with a finish priced on it is drawn in that finish; one with none
   is plain. The panel says which line says so, and agrees with the picture.
2. **At size and level.** Courses run level, seams and battens plumb; a brick, a lap
   and a seam are their real sizes against a door.
3. **Corners close.** No gap, notch or sliver where two walls meet.
4. **Openings are built.** A window has a frame, sashes and glass, casing and a sill;
   a door has a frame, a leaf and a knob. All of it sits in the wall.
5. **The roof sits on the house.** A fascia at its edge, a closed soffit where it
   overhangs, a gutter only where one is priced.
6. **A thing placed is drawn as what it is.** A vanity is a vanity and a water closet
   a water closet, not a box of its sizes. (As of this writing a thing whose name
   names one of ten forms is drawn as it: cabinet, wardrobe, WC, washbasin, bathtub,
   table, chair, bed, sofa, desk. Equipment, and anything else, is still a box, and
   fails this line. The twenty-second judgment read the bathtub's form as "a plain
   box" too: its form is a tub's outside with nothing to show it is hollow, and it
   fails this line until it reads as a tub.)
7. **A trade at a time.** With Finishes off the walls show their weather barrier
   and the openings their flashing, where each is priced; with Framing on a framed
   wall is its frame, and no piece of lumber runs through another; with Ground off
   the footings and foundation walls are seen; a room with base priced has its base.
   Nothing is drawn that no line prices. With the house seen through, all of it goes
   glass with the walls. (As of this writing: no joists or rafters, no roof
   underlayment, no casing inside, and the footings sit behind the tool bar in the
   opening view.)
8. **It looks like a house a builder would build**, at the standard of good
   residential work. A picture that reads as a toy or a diagram of boxes fails.

## E. On plan

1. **It reads as a drawing.** The floor is paper. Walls are drawn in ink as their two
   faces and their ends. Openings read as openings. What is overhead is in broken
   lines. There is no sky and no shadow.
2. **Lines by type.** Each kind of roof line has its one colour everywhere it is
   drawn or named; a line with no length is broken and red.
3. **A drawing laid under the tracing** is shown as it is, flat and unlit, and the
   tracing reads against it.
4. **Runs** are in their system's colour at their own size and read apart from walls.

### The colours of systems (contract 495K)

No two systems are nearer than **16.5** by CIEDE2000, which is what the published table
keeps between its own nearest two (Vent and Power). The table is Multnomah County's Revit
standard, "MEP Color Mapping" (multco.us/file/112647; `record/research/survey-legend.md`
section 2). The nearest two here are Return air and Exhaust air, **16.8**. A published
colour is used where it can be. It gives way to the three colours that mean something on
the glass (section G, 8), and to 18 degrees of hue from amber and red.

| System | Published | Here | Why it is not the published one |
|---|---|---|---|
| Supply air | 007FFF | 6FA8DC | its hue, paler: a picked thing is outlined in a near blue (J24B-27) |
| Return air | 00FF7F | 26DD8F | its hue, a little quieter |
| Exhaust air | 67A552 | 67A552 | as published |
| Refrigerant | none given | EE99C9 | the program's own |
| Domestic cold water | 003FFF | 28C2CC | the published blue is the accent's |
| Domestic hot water | FF3C3C | BE185D | the published red is Unknown's |
| Sanitary | FF7F00 | 8B5E34 | its hue, dark: the published orange is Assumed's |
| Vent | FFBF00 | 917B04 | its hue, dark: the published gold is Assumed's |
| Power | BDBD00 | 7C3AED | call 240, point 6: electrical is violet |
| Lighting | FFFFAA | A78BFA | the same |
| On no system | none | 64748B | the program's own |

The Layers list, the legend, the tags and the model all take these from one place
(`theme::system_colour`). Where there is something coloured by meaning on the drawing, the
control **Legend** stands with the view's, and lists each colour and mark that is drawn.

## F. The estimate window

1. **It reads as an estimate.** The recap first, then the cost by division, all
   sixteen in order, then every line under its division's heading, then the suppliers
   side by side.
2. **Every total says how sure it is and what it leaves out.** "none" means no work;
   "no figure" means work with no price yet.
3. **What can be typed is a field on its own line**, and looks like one.
4. **It belongs to the same program.** Round corners, the same type, the same accent,
   the same depth. Dense text sits on a surface thick enough to read on; the estimate
   is not glass, and it is not a grey web page either. (Since 2026-11-13 its
   heading and its foot are round cards lifted off the page like its tables, its
   tabs lie on the page, and the heading carries the job's name.)

## G. Quiet, with room (DECISIONS.md calls 239 and 240)

Patrick, 2026-11-26: "it still seems quite busy and the tools look a bit cramped".
Sections A to F had no number that failed what he saw. Each line here has one, and
`demos/quietw.sh` measures it from what the program says of every box and size.
"At rest" is the model window with nothing selected and no tool in hand. Where a line
of A to F says otherwise, this section is right.

1. **The model keeps the window.** At rest the model keeps at least **90 %** of the
   model window at 1600 by 960 and **85 %** at 1366 by 768 (the window less every
   floating thing's box); with a thing selected and a tool in hand, at least **75 %**.
2. **Few things to press.** At rest no more than **24** things to press are in view;
   on a new, empty job no more than **16**.
3. **Lettering.** Nothing is smaller than **11 px**, and 11 px is only for a unit, a
   count, a field's label. A sentence, and a control's only word, is **13 px** or
   more; a tool's word is **12 px**.
4. **Four sizes.** No more than **4** sizes of lettering on one screen (11, 13, 15,
   20, and the tools' 12 in the dock alone).
5. **A tool can be read and hit.** A tool is at least **56 by 52 px**, its word whole
   on one line with at least **6 px** to each edge.
6. **Tools have room.** At least **6 px** between two tools, **16 px** between two
   groups.
7. **Three groups** of tools at most in the dock.
8. **Three colours carry meaning on the glass**: the accent, assumed, unknown. A
   trade's colour is in the model and beside its name in the open list of layers and
   the open legend, nowhere else.
9. **Text can be read**: at least **4.5 to 1** against the glass under it at the
   glass's lightest (3 to 1 for lettering of 24 px or more).
10. **Nothing tall stands at rest.** Nothing floating at rest is taller than **64 px**.
    A panel is no taller than what is in it, and the panel for a thing selected is no
    taller than the window less 136 px.
11. **A figure once.** The price is on the model window **once**.
12. **Red is rare.** No more than **2** red words in any one panel or card.
13. **No key labels at rest**: **0** keys drawn on the glass (they are said when the
    pointer rests on a control, and on the sheet of keys).
14. **Nothing floats over the work**: **0 px** of any floating thing over the thing
    selected or the place under a tool.
15. **Nothing is cut**: **0** controls or figures cut, at 1366 by 768, 1600 by 960,
    1920 by 1080 and 2560 by 1440, at every step of lettering.
16. **The estimate's tabs** are no more than **5** and fit one line at 880 wide at the
    largest lettering.

And two that have no number: **a control at rest has no box of its own unless it is
a field; its group is the box**; **how sure a figure is, is a mark before it (none
for Known, a half-filled amber circle for Assumed, an open red circle for Unknown)
and the figure stays in ink**.

## How a screen is judged

Sections A, C and D apply to a 3D picture of the model window; A and E to a plan; F
to the estimate window; B to a run of pictures or to the demonstration that measures
it. The judge writes, per picture, each line as pass, fail (with the place in the
picture and what is wrong), or not in this picture. A screen passes when no line fails
on any picture of it. The lines marked "as of this writing" are known to fail: a judge
who finds them passing has found the note out of date, which is also a finding.

## How it was last judged

The twenty-second judgment, part B (2026-11-16, on the build of 17ab7a6), went
through every line above: `research/judgment-22b-notes.md` has its verdict on each,
with the picture, and STATUS.md ("The twenty-second judgment") has where each
finding stands. It failed the window on A1, A2 and C2, and on A4, A5, A6 and D8.
C2, A4, most of A5 and part of A6 have been changed since. So have A1 (the top bar
and the status line are each two floating cards with the model between them; the
side panels still stand nearly the height of the window) and A2 (on plan the paper
is unlit white and a panel's shadow shows on it): DECISIONS.md call 93. The
twenty-fourth judgment, part B, went through every line again on the build of
d20ac60 (`research/judgment-24b-notes.md`): **14 lines passed, 18 failed, and B3 to
B6 could not be judged from still pictures.** It passed A1, A4, B1, B2, C1, C2, D2,
D3, D4, D7, E2, E3, F4 and, with a defect, A3 and B7. It failed A2 (the panels are
grey sheets), A5 ("more below" written over words), A6, A7, A8, A9, B8, C3, C4, C5,
D1, D5, D6, D8, E1, E4, F1, F2 and F3. Calls 96 to 100 in DECISIONS.md answer A2,
A5, A6, A7, part of A8 and A9, B8, C4, C5, part of E1 and F2; none of that has been
judged. D6 (equipment and fixtures are boxes), D8's empty kitchen and bath, D5's
fascia and soffit, E4 and F1 are as they were. STATUS.md ("The twenty-fourth
judgment, part B") has a row for each finding.

The twenty-fifth judgment, part B, went through every line a third time on the build
of 9868569 (`research/judgment-25b-notes.md`): **17 lines passed, 16 failed, B3 to B5
could not be judged from stills, B6 and C4 are in doubt.** It passed A2 (with a
reservation), A3, A4, B1, B2, B7, C1, C2, D1, D2, D3, D4, D7, E2, E3, E4, F3 and F4;
C5 in 3D and not on plan. It failed A1 (the side panels stand nearly the height of
the window; passed before), A5, A6, A7, A8, A9, B8, C3, D5, D6, D8, E1, F1 and F2.
What decided it was E1: with every level on show, a finished house on plan was a
solid roof. Call 109 answers that and has not been judged.

