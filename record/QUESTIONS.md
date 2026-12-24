# Questions for the owner

Each question states the assumption in use until it is answered. No assumption here
enters the money path.

## Q1. Primary cost code: CSI MasterFormat or UniFormat?
**Answered by Patrick, 2026-11-12 (DECISIONS.md call 57):** "the focus is a full 16
division building platform". The primary cost code is the division, one of the sixteen
of MasterFormat 1995. What follows is as it stood before.
**Was open.** MasterFormat codes work results (07 61 00 Sheet Metal Roofing); UniFormat codes
elements (B3010 Roof Coverings). Design-phase pricing by $/SF reads naturally in
UniFormat; a detailed sheet-metal estimate reads naturally in MasterFormat. D4 (macro to
micro) is where the choice bites.
**Assumption in use:** every cost code stores its scheme beside the code, so either can be
primary and both can coexist. The sample job's codes are MasterFormat and marked Assumed.
No total is grouped by code yet.

## Q2. Where does this repository live?
**Ruled, 2026-11-11 (DECISIONS.md call 42, ruling 9):** stay on the branch. Code in the cloud is fine; local-only covers job data and costs when people use the program.
**Answered by the owner, 2026-11-10.** Asked whether to push it to the public repository
of his earlier program, on the working branch of the session that carried this work on,
as a `plumbline/` folder with its history, he said yes. He also said that "local only"
in his rules is about job data, not about the code. It lives there until he says
otherwise. Job, client and supplier data and the ruling documents still never go in:
`refs/` is ignored by git and the sample job is made up.
**Still open:** whether that is its permanent home or it gets a repository of its own,
and whether the working branch is merged (QUESTIONS.md Q11 is the related question).

## Q3. Are MPL-2.0 crates allowed?
**Open.** Rule 1 names GPL and AGPL as reference-only. MPL-2.0 (ifc-lite, bimifc,
boolmesh) is file-level copyleft: an unmodified MPL crate can be linked from a permissive
program, but changes to its own files must be published.
**Assumption in use:** not linked. Nothing needs one before D6.

## Q4. Toolchain for the 3D window
**Decided for you, on your instruction, 2026-11-10** (DECISIONS.md call 23): rustc 1.97.1
is installed and pinned, `libxkbcommon-x11-0` is installed, and the window runs on a
virtual display. Still yours: nothing. What follows is the history.
**Was open.** Bevy 0.20 needs rustc 1.97.1 or newer. This workspace has 1.97.0. Updating the
toolchain changes files outside the repository, which needs your go-ahead.
**Assumption in use:** not updated. The world crate needs only rustc 1.95 and builds here.
The D2 viewport proof (DECISIONS.md, call 2) cannot run in this workspace until this is
ruled on, or the repository is on a machine with a current toolchain.

**Facts gathered since, to help you rule** (second stretch, 2026-11-10; a scratch folder
outside the repository, nothing added to the project, nothing installed):
* `cargo build` of a one-line Bevy 0.20.1 program on rustc 1.97.0 is refused, as expected.
* The same build with cargo's `--ignore-rust-version` **compiles** (6 min 29 s on 4 cores,
  with a 3D feature set and audio and gamepad left off). So the toolchain update may not
  be needed to build; whether to build against a compiler the engine says it does not
  support is yours to say. It was compiled, not run past start-up, so nothing is known
  about whether it behaves.
* **It cannot open a window in that workspace regardless.** Under a virtual display
  (`Xvfb`, already installed) it stops at start-up: the window library needs
  `libxkbcommon-x11.so.0`, which is not installed. Installing it is a system package.
  A software renderer was present (SwiftShader, shipped with the workspace's browser) but
  was never reached, so rendering is untested.
* So the opening proof needs one of: a machine with a display; or your go-ahead to install
  `libxkbcommon-x11-0` there and try the virtual display, which would prove the window,
  the second window and the readout, and leave "picked with the mouse" to a simulated
  pointer.

## Q5. Reference estimates
`refs/` is empty: no copper sheet-metal estimate and no whole-job estimate were provided.
**Assumption in use:** D3 will be built against the numbers in the brief (eave 12 in, step
flashing 8 in, valley 36 in, headwall 24 in) and D3 and D5's reproduction demonstrations
will be marked pending in STATUS.md until the spreadsheets are in `refs/`.

## Q6. D7 capture
The brief says you rule on capture before work starts. No work has started on it.

## Q7. IfcOpenShell for D6 validation
**Ruled, 2026-11-11 (call 42, rulings 11 and 12):** installing it in the workspace needs no approval, and the release candidate's IFC4 export is to be validated by it.
IfcOpenShell (LGPL-3.0) is the validation oracle for IFC4 export. It is run as a separate
tool and never linked, but running it means installing a package, which needs your
go-ahead. Not needed before D6.

## Q8. Name
"plumbline" is a working name. It appears in the crate names, the binary name, and the
`pl::` prefix on component keys in the saved file. Renaming before real jobs are saved
costs a search-and-replace; after, it costs a file migration.

## Q9. How tightly must a traced line fit its planes?
A hip is refused a length unless both planes put each of its ends within 0.01 ft (1/8 in)
of the same height, and its ends sit within 0.01 ft of both outlines. That is right for
geometry the program solves. On a hand trace of a scanned plan it will flag most hips.
**Assumption in use:** 0.01 ft, because D2 replaces hand-entered hips with solved ones.
If you want hand tracing to be a first-class route, this needs a snap step or a looser
figure, and you would know what tolerance a trace deserves better than a default does.

## Q10. The BIMCraft source for the skeleton port
**Closed, 2026-11-10.** Read access was available after all; the skeleton is ported
(DECISIONS.md calls 3 and 23). What follows is the history.
**Was open; it blocked the roof solver.** DECISIONS.md call 3 is to port BIMCraft's weighted
straight skeleton (`IPedrax/BIMCraft`, `crates/core/src/skeleton.rs`, MIT OR Apache-2.0).
The workspace the second stretch ran in may read one repository only, and the request to
add BIMCraft was declined, so the file was not fetched. Any of these unblocks it: allow
that repository to be read; start the work somewhere that can clone it; or put
`skeleton.rs`, its `geom` module and the commit they came from in `refs/`.
**Assumption in use:** none. Nothing was written in place of the port. The work done
meanwhile is what the port will plug into (DECISIONS.md call 17).

## Q11. Is this project meant to take over the ground of the earlier program?
**Ruled, 2026-11-11 (call 42, ruling 1):** the mission is the whole house, every trade. The earlier program is not built on; its solvers are ported if a step needs them.
The earlier estimating program on the same machine already solves the low-slope side:
tapered packages, crickets, copings, parapet flashing heights (DECISIONS.md call 18). D2
asks for "a low-slope area with tapered crickets" and D3 for a parapet's coping and
flashing.
**Assumption in use:** borrow its solvers by porting them when D2 and D3 reach those
steps, with attribution, and leave that program alone. If you would rather the two share
one core crate, or that this project not touch that ground yet, say so before the port.

## Q12. Is the SIL Open Font License acceptable for the program's typeface?
The windows are set in Inter, which is built into `plumbline-app`. Inter is under the SIL
Open Font License 1.1, not MIT or Apache. The OFL allows a font to be bundled, embedded
and redistributed with any software, including sold software; what it restricts is the
font itself (a changed font must stay under the OFL and cannot be sold on its own). It
places nothing on the program. `tools/licenses.sh` checks crates, not fonts, so this is
recorded by hand in LICENSES.md.
**Assumption in use:** yes. If not, the alternative is to use whatever sans-serif the
machine has (`FontSource::sans_serif()`), at the cost of the program looking different on
every machine and having no text at all on one with no fonts.

## Q13. The whole building: what comes next, and where it sits against the brief
**Ruled, 2026-11-11 (call 42, rulings 1, 6 and 12):** call 26 stands, the order of work is his and is in CLAUDE.md, and the thirteen items of the release candidate replace the brief's D0 to D7 as what is owed.
You widened the work from the envelope to the whole house and its services (DECISIONS.md
call 26). The model, the takeoff, and a window to see and walk it are built. It is outside
the brief's numbered deliverables, and those (D4 macro to micro, D5 the estimate sheet and
money, D6 interchange) are still where they were.
**Done, 2026-11-11 (DECISIONS.md call 29):** the building model is re-based on BIMCraft's
shapes, with fittings as elements, connectors, a network that says what is joined and
what is open, and rooms found from their walls. So (2) of the list below is built, on
BIMCraft's model and not from nothing.
**Assumption in use:** the next stretch of the whole building is, in this order, (1)
drawing and editing it in the window instead of in a file, (3) clashes. The brief's D4 to
D6 wait behind those unless you say otherwise. If you would rather money (D5) came to the
building before any of that, say so: a pipe, a fitting and a room can each carry a cost
line (a room's floor area and perimeter are figures a flooring or a paint line can use),
and no recipe for one is written.
**New, for you to rule on when you reach them** (each is in PROPOSALS.md, none is built):
whether equipment joins the runs that meet it into one network (11); whether three run
ends meeting with no fitting should be warned of (8).

## Q14. The estimate sheet: what are its columns, and what does a line's labor switch do?
The brief says "Material, labor, and general columns. Labor toggles per line." Your
whole-job estimate is not in `refs/` (Q5), so the sheet is built from those words.
**Assumption in use (DECISIONS.md call 32):** each line is one kind of cost and its
amount sits in one column: material; labor (with fabrication and supervision); general
(subcontract and general conditions). A labor line can be switched off and stays on the
sheet, out of every total. If your sheet has one row carrying both a material amount and
a labor amount, with the switch on the labor half, say so: the arithmetic is the same and
the rows would be paired.

## Q15. Which plan set is traced for the release candidate?
**Answered by a search, 2026-11-11 (DECISIONS.md call 43):** USDA Plan No. 7213, Two-Bedroom Farmhouse, two sheets, public domain by the National Agricultural Library's own statement. It is a scan. If you would rather a set of yours, place a sanitized one in `refs/`.
Item 3 wants a real residential plan PDF: a public set whose licence allows it, or a
sanitized set you place in `refs/`. `refs/` has none.
**Assumption in use:** find a public set on the web whose licence allows it to be used
and kept in the repository (public domain, or a Creative Commons licence without a
no-derivatives term), record where it came from and its licence beside it, and trace
that. If none can be found with a licence that is certain, the tracing is demonstrated
on a plan drawn for the purpose, marked as made up, and item 3 is reported as shown on
a made-up plan and still owed on a real one.

## Q16. What does M mean on screen?
Ruling 4 lists M among the units the trades write.
**Assumption in use:** M is a thousand, as lumber, fasteners and brick are priced (per M,
MBF). It is not metres: metric is still refused, not converted. If you meant something
else by it, say so.

## Q17. What is in each lens: supplier, subcontractor and PM?
Item 8 says three lenses come out of one estimate.
**Assumption in use:** each is a view of the one estimate that leaves out what its
reader is not shown. Supplier: the materials to quote, with quantities and order units
and no prices of ours. Subcontractor: the scope and quantities of the lines classed
Subcontract for that trade, with no prices of ours. PM: every line with its hours,
order quantities and cost codes, the budget by class, and the VIF list; no markup.

## Q18. Scanned plans and aerial images: how far does "snap" go?
Ruling 6 says snap to vector lines where they exist.
**Assumption in use:** a vector PDF's own lines are read out and snapped to. A scan, a
PNG, a JPEG or an aerial image is a picture under the tracing: it is calibrated from one
dimension and traced over by eye, with the program's own snaps (ends, square, angle)
and none to the picture. Finding lines in a picture is not built.

## Q19. A laser set to metres, and the day of a measurement

Two things field entry (order step 4) had to assume.

1. A Leica DISTO set to metres types `7.123m`. Metric is proposal 5 and is refused by
   name everywhere; **working assumption: it is refused here too**, and the refusal says
   to set the laser to feet and inches. If a lasered metre reading should be taken and
   shown in feet, say so; the arithmetic is exact and the source would keep what was
   typed.
2. A value measured in the window is sourced "measured on site" plus whatever the person
   types after it. **Working assumption: the program does not add the day**, because the
   only day it has is the machine's clock. If the record should carry the day (or who
   measured), say what it must hold.

## Q20. Which English, and what is a line's "class" called?

From the fifteenth judgment's list of words on screen.

1. The program writes "storey" and "centre". Its units are US, and US drawings say
   "story" and "center". **Working assumption: left as written**, because a name a
   person typed would be respelled with it if the screen changed these wholesale. If
   the screen should be in US spelling, say so and each word is changed where it is
   written.
2. A cost line's "class" is material, labor, fabrication, supervision, subcontract or
   general conditions. A judge says estimating programs call this "cost type" or
   "category". **Working assumption: "class" stays** until you say which word your
   estimators use.

## Q21. What are "the dollars riding on" a field question?

The verify-in-field list is sorted by them. **Working assumption (DECISIONS.md call
54):** for a value that is not Known, the sum of the estimate's lines whose quantity
is worked from it (a storey height scaled off a plan carries every wall face priced
up to it); for a clash, the sum of the lines priced on the two things in it. The cost
of fixing a clash is not something the program knows, and it does not guess one. If
"riding" should mean something else (an allowance per clash, a percentage, the cost of
the rework), say what.

**Patrick, 2026-11-12, on Q20 and on the screens as a whole (his words):** "I do not see
how the interface is showing a more manageable and Construcion oriented screen and using
English storey and the way things are worded does not seem to fit with good UI and
software design protocols". Work stopped for his review at this point; nothing further
is built until he rules on the screen and its words.

**Answered, 2026-11-12, on his word to "make the call" (DECISIONS.md call 55):**

1. **US English on screen, and a floor of the building is a "level".** Not "story":
   a US drawing set's own sheets and sections say Level 1, Level 2 and "T.O. level",
   and "story" is a count ("two-story"). The screen says level, center, color, meter.
   A name a person typed is not respelled: what is inside quotation marks, and a name
   shown by itself, is shown as typed. The job file and the command line keep the
   model's word (storey), which is IFC's (`IfcBuildingStorey`). **Still his to
   overrule**: if the command line should say level too, say so.
2. "Class" stays until he says which word his estimators use (unchanged).

**Closed, 2026-11-12 (DECISIONS.md call 57).** Patrick: "Why are you asking me on
language when I said US construction it's a known language and you are the driver of
this act like it." Both parts of Q20 are decided by the builder: a level everywhere a
person reads, the command line included; and a line's "class" is its cost type. No
wording question is put to him again.

## Q21. Does a line read Assumed when what it is priced on is only assumed to be that thing? (2026-11-12, from J17A-14)

A water heater placed as "50 gal", Assumed, with "Set and connected, $2,100" Known on
it: the estimate shows the line Known, because its quantity (1) and its price are.
The judge's reading of "nothing is shown as Known when it rests on something that is
not" would make it Assumed, and with it most lines of any traced job.
**Working assumption (call 59):** the line stays as its quantity and price make it,
and the verify-in-field list carries the doubt: everything priced on a thing whose
identity is to be checked rides on that check, in dollars. The build goes on with
that. If Patrick rules the other way, the change is one place (the status of a
line's amount takes in its element's identity) and the expectations that move with
it.

## Q22. Is there a sky now? (2026-11-12, from call 62)

The fixed rule said the model stands under studio light on a neutral ground: "no sky,
sun or grass". Call 62 asks for "a hyper realistic video game" and "Google Earth
feel"; both have a sky, and neither named the older rule.

**Working assumption, in use now:** a soft horizon and a sky gradient, lit as a real
place is lit, because light with no source does not read as real. No grass, trees,
neighbours or scenery: nothing is drawn that the estimate does not price. If the
answer is "studio only", it is one setting (`theme::sky`) and the pictures are
retaken.

## Q23. Are foundation, framing, interior woodwork and waterproofing to be drawn in the model? (2026-11-12, from call 69)

Patrick asked for one snapshot of each of seven trades. Electrical, plumbing and
HVAC are drawn in 3D. Foundation, framing, interior woodwork and waterproofing are
priced on the estimate and not drawn: there was nothing of them to take a picture of
but their lines.

**Working assumption: yes, each is drawn, with a switch of its own, and its
estimate lines take their quantities from what is drawn.** In this order, because
each rests on the one before and on what the model already holds:

1. Foundation: a footing and a foundation wall under each exterior wall, and the
   slab the floor already is.
2. Framing: plates, studs at their spacing, and a header over each opening, in each
   wall that has a framing line; joists and rafters after.
3. Waterproofing: the weather barrier as the layer between the framing and the
   finish, and flashing at each opening and each roof line that takes it.
4. Interior woodwork: base along each room's walls, casing at each opening, and
   cabinets as the items they already can be.

**What would change it:** if he wants these only as estimate lines, none of it is
built and the snapshots stand as they are. If he wants a different order, the order
changes. Nothing else waits on the answer; the build keeps going on what is already
owed (the light, judge 19's open notes, the release candidate's table).

**Where Q23 stands (2026-11-12, night).** Built on the working assumption, in the
order given, a first layer of each: footings and foundation walls (call 70), wall
frames (call 71), weather barrier and opening flashing (call 72), room base (call
73). A picture of each was sent to Patrick. The question is still his: if he wants
any of them as estimate lines only, its switch and its drawing come out and nothing
else depends on it. What each still lacks is in STATUS.md ("All seven of Patrick's
trades").

## Q24. What may a division's harness send off the machine, and what may it mark Known? (2026-11-13, from call 75)

Patrick: each of the sixteen divisions will have its own AI harness, with its own
knowledge base, pricing and tweaking, and he will run the program locally.

Two things are his to rule on, and the seam is built to the working assumption until
he does.

**a. Where a harness's model runs.** The program sends no job data and no costs
anywhere; that is a fixed rule and is checked. A harness is a separate thing beside
the program. If its model runs on his machine, nothing leaves. If it calls a model in
the cloud, the quantities, prices and names of whatever job it is given leave the
machine with every question. **Working assumption: a harness may run anywhere, and
the program never knows or cares; but the seam gives a harness only its own
division's lines and tables, so that the least possible is ever at stake, and the
program itself never opens a connection.** If he wants it enforced that nothing
leaves, that is a rule for the harnesses, and a line in their brief.

**b. What a harness may write as Known.** **Working assumption: nothing.** Whatever a
harness writes comes in as Assumed with the harness named as its source ("Division 9
harness, on such a date"), exactly as a traced value does, and turns Known only when a
person says so or a field measurement does. A price from a supplier's own list that
the harness merely carries in keeps the supplier as its source. If he wants a
harness's prices to stand as Known, that is a change to "flag, never fabricate" and
only he can make it.

**What would change the design:** if a division's harness is also to draw (the
framing harness placing studs, the plumbing harness routing pipe), the seam needs a
way in for the model as well as for the lines, and two harnesses could then want the
same wall. Working assumption: a harness prices and tunes; it does not draw.

**Q24 is answered (Patrick, 2026-11-13, DECISIONS.md call 76): "I agree with your
rulings".** The working assumptions above stand as rulings: a harness runs beside
the program and the program sends nothing; nothing a harness writes is Known; a
harness prices and tunes and does not draw. Q23 is still his: the four trades were
drawn on its working assumption and he has been sent a picture of each.

## Q25. Is a quantity rounded before it is priced? (2026-11-13, from the twentieth judgment, J20-3)

Today every cost line's quantity is rounded to four places and the rounded figure is
what is priced and shown: a 40 ft footing, 24 by 12, is 2.962963 CY, shown as "2.9630
CY", and at $450 comes to $1,333.35 where the unrounded figure gives $1,333.33. On
the made-up whole house the four footings come to $4,533.40 against $4,533.33 for the
concrete as drawn: seven cents on Division 3.

Both ways are defensible and estimators do both: price what is shown, so that anyone
can multiply the two figures on the line and get the amount; or price what is there
and round only the money. What is not defensible is not knowing which: call 74's
"by hand" figures used the rounded quantities without saying so.

**Working assumption: as it is.** The amount on a line is the quantity shown times
the price shown, to the cent, so the line can be checked by eye; the quantity shown
is to four places. A change would move every total in every job by cents and every
demonstration's figures with it, and is not made without his word.


## Q26. Is an allowance on a thing with no cost lines in the price? (2026-11-16, from the twenty-second judgment, J22A-10)

**ANSWERED by Patrick, 2026-11-17: "Allowances are allowed and noted as such."** It is in the price, on a row of its own named Allowances (DECISIONS.md call 114). What follows is the question as it stood.

A veteran estimator put $12.50/SF on a room (686.40 SF, $8,580.05) and read the top
bar: the price had not moved. The allowance was on the Budget tab, set against the
detail, and in no line of the estimate. To him the bid was $8,580 short and nothing
on the screen he was reading said so.

As built, the two are two readings of one job: the **allowance** is the design-phase
figure per SF or LF, the **detail** is the cost lines, and the price (job cost,
overhead, profit) is over the cost lines only. That is what "a design-phase price per
SF or LF grows into line items for the same condition, and the detail rolls back up"
was read to ask for (deliverable item 6): the allowance is what the detail is held
against, not a line of the bid.

An estimator at design phase prices whole rooms and walls by allowance and expects
them in his number. Both readings are real: a budget that is compared, and an
allowance carried in a bid until it is detailed.

**Working assumption: as built, and said.** An allowance is not in the price. Where a
thing is priced by an allowance and by no cost line, the price says so wherever it is
read: the top bar ("$8,580.05 in allowances, not in it"), under the price on the
estimate sheet, and on the command line, each from one figure the model works out
(`Pricing::allowances_alone`). **What would change:** if he rules that an allowance
with no detail is carried in the price, it becomes a line of the job cost (a cost
type and a division are then needed for it) until the first cost line is put on the
thing, and every total moves.

**Asked three times now.** Three veteran judges on three builds read it the same way
without knowing of one another: 22A (the finding this question came from), 24A, and
25A on 2026-11-16, night (J25A-14: "In a bid an allowance is carried in the price
until the owner picks ... the price a builder would send out is $1,575 + markup short
for that wall"). Each granted that the screen says so plainly. The builder's reading
is unchanged and is the minority of four: this wants Patrick's word more than any
other open question.

## Q27. Is one of the three geometry libraries to be used for the item bench? (2026-11-16, from call 105)

Patrick named rgeometry, plexus and fornjot as what the item workbench should be
"like or similar to". Read from their own pages
(`research/item-libraries-survey.md`): all three may be linked (Unlicense, MIT,
0BSD). rgeometry is 2D only. plexus has one release on crates.io, from 2019; its
current code would be a dependency on a git branch. fornjot's README begins "This
project has been shut down", and it is a mechanical-CAD kernel with no STEP export.
Not verified: their last commit dates, and whether plexus builds beside Bevy 0.20.

The question is what he wants from them: **the feel** (a library of things made of
solid shapes that a person changes), or **the code** (one of these three linked in).

**Working assumption: the feel, not the code.** An item is a few sizes and blocks
inside the box of those sizes; the program draws that itself and tests clashes on
the box. A shape that needs more (a swept trap, a boolean cut) is not needed to
estimate or to find a clash. **What would change:** if he wants real solid modelling
of items (cuts, sweeps, export to a CAD file), a kernel is needed and none of the
three is a safe one to stand on today; the survey says why, and the choice would be
looked at again then, with truck (MIT/Apache) and OpenCascade bindings (LGPL: may
not be linked) beside them.

## Q28. What does a shop want to receive, and for which trade first? (2026-11-17, from call 113)

Patrick asked for a converter from a simple table to "a machine shop spec or
countertop slabs". Before any of PROPOSALS.md 30 is built, two things are his to say.

- **Which trade first.** Countertops (slabs, edges, cutouts, seams) and sheet metal
  (flat patterns and bends) are the two nearest to what the program already holds: a
  quantity, a stretch-out, a material bought by the sheet. Cabinets and millwork are
  further.
- **What the shop takes.** A cut list in a workbook is one answer and needs no new
  format. A drawing a machine reads is another: DXF is what stone and sheet-metal
  shops are most often sent, and it would be the first format this program writes
  that is not a table or a building model. STEP is a machine shop's format for solid
  parts and is a much larger thing.

**Working assumption: nothing is built.** If he says go with no more than that, the
first step would be countertops, a cut list as a workbook, and the outline of each
piece as DXF, with the claim about what shops take checked against fabricators'
own published requirements before a line is written.


## Q29. Is a quantity rounded to the hundredth before it is priced? (2026-11-17; judges 17A, 26A and 27A each tripped on it)

Today a quantity is kept to four places and multiplied as kept; it is shown to two
places unless two will not multiply out to the amount, and then to four. So one line
reads 4.33 SQ before it is priced and 4.3267 SQ after, and 4.33 x $99.00 is not the
$428.34 on the line. An estimator's sheet carries a quantity to the hundredth and
multiplies that figure: what is written is what is priced.

**Working answer: nothing changes until this is decided.** If it changes, every
priced quantity is rounded to the hundredth (hours too) before it is multiplied, the
screen shows two places always, and the cents on most lines of every demonstration
move and are worked again by hand. It is a change to what a number means, so it is
the lead's to make and Patrick's to know about; a word from him ("round it the way
an estimator does") settles it.

## Q30. In what order is the review's list taken? (2026-11-25, call 216)
The lead's recommendation: (1) sound on any machine (the eight items, the egress
gate, autosave); (2) one window that follows its size; (3) feel (a ghost before
the click that shows fits-or-clashes, the length at the pointer, turn before
placing, move a door, copy, one search box); (4) the bench's window halves; (5)
notes, a measuring tool and one revision over another on a plan; (6) hand-offs
(clashes as an issue list, DXF, a shop's cut list); (7) the field companion.
**Working assumption: none; building is stopped until he says.**

## Q31. What will the desktop be? (2026-11-25, call 216)
Windows, a Mac or Linux, and with what graphics card. It decides the first
machine the program is made sound on and how remote access is set up (the set-up
found serves from Linux and Windows; a Mac has its own). **Working assumption:
none.**

## Q32. Two windows, or one with the estimate as a tab? (2026-11-25, call 216)
Today the model and the estimate are two windows side by side, 2,490 wide
together. A laptop, a remote session and a tablet each have one screen. The lead
recommends one window with the estimate as a tab or a panel that can be pulled
out to a second window where there is room. It changes the look, which is his.
**Working assumption: none.**

## Q33. Does a field companion that passes the job by file sit inside "sends nothing anywhere"? (2026-11-25, call 216)
A small companion would carry the verify-in-field list to the site and bring
measurements and photos back. By a file moved by hand, the fixed rule is plainly
kept. Over his own local network, a program would be opening a connection, which
the rule as written forbids for the program itself. **Working assumption: by
file only, until he says otherwise.**

## Q34. The two bench steps that were mid-build when he stopped (2026-11-25, call 216)
A maker's model as an item (call 214, stopped part-way) and a cabinet by rule
(call 215, not started): finish them now, or hold them behind the review's list?
**Working assumption: held.**

## Q35. "mailing programs like CNC" (2026-11-25, call 216)
Read as milling: programs that drive CNC machines. If he meant something else,
the survey `research/review-1125-cnc-and-fabrication.md` is beside the point and
is done again.

**Q30 to Q35 are answered (2026-11-25, DECISIONS.md call 217).** Patrick: "You are
able to make the calls". Q32 is his own ruling: two windows stay, and the second
can show plans. Q31 is withdrawn and is not raised again. Q30, Q33, Q34 and Q35
are the lead's calls and are written in call 217.

## Q36. A marked-up PDF of his own, made safe, to settle how marks are read (2026-11-26, call 231)
The marks on a marked-up PDF are read to the PDF standard (DECISIONS.md call
227). Which keys the marking program he uses writes a mark's label and figure
to, and whether it writes a count as placed symbols, is not confirmed against a
file that program wrote: none may be in the repository unless it is his and
made safe. One marked page with a length, an area and a count on it, with
nothing of a real job on it, placed in `refs/`, would settle it. **Nothing waits
on this.** Working assumption: the standard's keys as read; a count only when
asked for.

## Q37. Does a Layers chip with a sheet of switches keep "every layer has a switch that reads on or off at a glance"? (2026-11-26, call 240)

Your rule: every layer of the job has a switch that reads on or off at a glance.
Today that is twelve switches standing in the left panel, which is part of what
makes the window busy. The design judgment proposes one chip in the corner that
says how many are off ("Layers: 2 off"; call 264), which opens a
sheet with every layer's switch; the sheet can be pinned open for someone who
wants the switches standing. **Working assumption: that keeps your rule**, and
part B of the new layout is built that way. If you want the switches standing
always, say so and they stay as a slim strip. **Nothing waits on this.**


## Q38. Is a box held to the whole dot it is laid on? (2026-12-05, call 264)

**Settled by the lead, 2026-12-06 (call 272): "as written".** The dock's box is given a whole dot under the
figure (73 at the first step of lettering); the check is as it was. What follows is the question as it stood.

The quiet check's line N1 holds the dock of tools to one tool's height: 64 units
times the lettering. At the first step of lettering that is 73.60 dots; the window
lays every box on a whole dot and the dock is 74. Every tool is on one line there;
the line fails by four tenths of a dot. Taking the figure up to the whole dot was
refused by the permission check as easing a check, and it has not been done another
way. **Working assumption: the line stands as written and shows failing at that one
step**; nothing else waits on it. A word from you settles it: "whole dot" (the
figure is taken up to the dot a box is laid on, which is what the window can draw),
or "as written" (the dock is made a dot lower at that step so that it is under
73.60).

## Q39. Does a thing's panel need a switch of its own? (2026-12-05, call 266)

In the new layout the panel of a selected thing stands while the thing is selected.
Escape lets the thing go and its panel with it; Tab puts all the glass away; the
panel stands aside by itself while the thing is being moved. It has no switch that
puts it away while the thing stays selected. **Working assumption: that keeps your
rule** that every panel can be put away and reads on or off at a glance, because
the panel belongs to the selection. If you want a fold on it, say so. **Nothing
waits on this.**

## Q40. Is the homeowner handed something of his own? (2026-12-07, call 287)

Read from the homeowner's seat (you asked for the seats on 2026-12-07), the window's
money words are not his. **Working assumption: the window keeps the builder's and
the estimator's words**, as your fixed rule says, and the homeowner is not asked to
read it; a sheet written for him is proposed (`PROPOSALS.md` 42) and not built.
**Nothing waits on this.**


## Q41. Does the program ship with prices and production rates? (2026-12-15, call 357)

Taken through a real plan set whole, the program priced nothing until the
estimator typed prices, and no labor line had a rate: the starter library has
lines in every division and no dollars or hours in it. **Working assumption: it
ships none.** A price or a rate the program made up would be shown beside a
builder's own as if it were one; they come from the estimator, a supplier's
list, or later a division's harness, and arrive Assumed with their source. What
is mended is the road: a supplier's list must reach the starter's lines (call
357, M5). If you want a starter price book in the box, say whose. **Nothing
waits on this.** Since calls 399 and 400 the sample house carries a made-up
price list of its own, written out as a file and brought in like any yard's,
each price marked made up; a new job still starts with none.

## Q42. Should an elevation sheet be read for heights and pitch? (2026-12-15, call 357)

An elevation brought in is laid like a plan; nothing reads a plate height, an
eave or a pitch off it. **Working assumption: the estimator types them from
reading the sheet, and they show Assumed**, as an estimator does today with a
scale. Reading an elevation is proposed (`PROPOSALS.md` 49) and not built. **Nothing waits on this.**

## Q43. What follows the bid, and who opens a job? (2026-12-16, Patrick's question of that day)

Patrick asked whether someone can bid, estimate, keep inventory, order and bill
through the program, and said the idea was always one program that all parties
share. Estimating is built; a bid goes out as a workbook and three sheets, with
nothing for the owner; ordering, stock on hand and billing are not begun
(`PROPOSALS.md` 50; the owner's sheet is 42 and Q40). Three things are his:
whether the owner's bid sheet goes in before the release candidate; whether
orders, on hand and billing come before the tag or after it; and whether a job
is something several parties open, and where it may then be kept (the rule
today: a client's data stays on the machine). **Working assumption: the order
of work stands; what follows the bid is built after the tag; a job stays a
file on the builder's machine and each party is handed a sheet.** **Nothing
waits on this.**

**Answered 2026-12-16 (call 379)**: "You don't need my input"; the three are the
lead's, from published practice. The file is what is sent, and whoever has it works
on the whole job. Q40 (a sheet for the homeowner) is closed by the same call: it is in.

## Q44. Is the name BuildOS kept? (2026-12-18, call 396)

**Answered 2026-12-19 (call 403): the name is BuildOS.**

`research/survey-name-1218.md`: the trademark office's own page shows BUILDOS as a
live registered mark (number 7852202, 2025-07-01) of another company, for online
software for construction projects; and a program sold as "BuildOs Pro" does
estimating for contractors and remodelers. The lead is not a lawyer; this is the
record, not advice. **Working assumption: BuildOS stays on the screens; the name is
not put through the code until Patrick has answered, so that it is done once.**
Nothing else waits on it.

## Q45. A repository of its own, or this one cleaned in place? (2026-12-18, call 396)

**Answered 2026-12-19 (call 403): this repository, cleaned in place.**

The repository is named for the roofing program, which is on `main`. A new private
repository named for this program would start with a clean tree and one history.
**Working assumption: cleaned in place, on this branch (contract 395N, N2).**

## Q46. Is a job written out as one page any party can open? (2026-12-18, call 396)

`PROPOSALS.md` 52. The four parties other than the estimator have no way in today
but a spreadsheet. A job written as one page (the house to turn, the price by
division, the VIF list, the party's own sheet) opens on a phone with nothing
installed; the job's data is in the page and goes only where the builder sends it.
**Working assumption: it is built after the clean-up, as one more file the program
writes out.**

## Q47. The five other branches on the remote: removed, or left? (2026-12-18, call 396)

**Answered 2026-12-19 (call 404): delete. This session's access cannot delete a branch; it is done on the repository's branches page.**

`chore/roster`, `claude/repo-handoff-fable-web-yh3aqa`, `repair/hands`,
`repair/hands-wt`, `review/web-seat-2bd6894`. No branch but the two this work is
pushed to is touched without his word. **Working assumption: left alone.**

## Q48. A slab poured in one piece: to which outside face is it measured? (2026-12-24, call 452) CLOSED by call 455: the outside face of the wall, always

The review of 2026-12-24 found a slab laid out from walls measured to
their centerlines (short 3.8% on its house). Search settled that no one
measures to a centerline and that a slab between foundation walls is
measured inside them; it did not settle the line for a slab poured in
one piece with its edge. **Working answer:** the outside face of the
wall's framing (the sheathing and siding lap past the slab's edge); the
outline stays the estimator's to move. The build goes on with that.
