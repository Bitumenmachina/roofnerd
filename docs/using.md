# Using BuildOS, task by task

The window and the command line, in words. The [manual](manual/manual.md) shows the same tasks with
a picture of each and is the first read; this page is the longer text that stood in the README
until 2026-12-18. Commands are run from the repository's root.

## The window

```
cargo run -p buildos -- new job.json "A job"
cargo run -p buildos-app -- job.json
```

The window's layout is accepted as the ground it is built on and is not yet right
(`../STATUS.md`, "What is not right"). What follows is the window as it is in the tree
today.

The model fills the window. What is on screen with it is a layer of frosted glass
panels floating over it (the scene behind each one, blurred, under a tint), each with
round corners and a shadow:

* **At the top left**: the job's name, which opens the job's menu (Import, Export,
  Save, Save as, Activity log, Shortcuts, Getting started, Smaller and Larger text), Undo and Redo
  once something has been done, and Save, which reads Saved when there is nothing to
  save; under it, while the first job is not done, one line: the next
  step ("Next: Add doors and windows · 3 of 9"), which opens the nine steps.
* **At the top right**: the job's price in the color of how sure it is, what is to
  verify and the dollars riding on it.
* **At the foot, right**: the view's cluster: the level (Levels: each level with its
  switch and height, Add level), Layers (every switch, in Building, Systems and On the
  model, the plans under the tracing with Set scale and Align; it can be pinned open),
  3D, Plan, Walk, Zoom to fit (brings the whole job back into view), the compass, and View
  (the sun, Tilt on zoom).
* **At the foot**: the tools, in two levels. Wall, Door, Window, Floor, Room and Roof by
  name; "Cabinets and items" and "Systems", which open upward and show the tool last used
  from them (Cabinets, Fixture, Equipment; Duct, Pipe, Conduit, Cable, Fitting, Connect);
  Move and Delete. All items, at the foot of "Cabinets and items", opens the Catalog at
  the left. The number keys 1 to 9 and 0 take the first ten in hand when no tool is in
  hand. With a tool in hand a number is the start of a length (once a line has its start)
  and never another tool: click the tool you want, or press Esc first. Room divider is a
  choice in Room's fields.
* **Over the tools**: the sizes of the tool picked, in one strip. They are shown every
  time a tool is picked, filled with what it will place; type over any of them, and
  Enter takes the tool in hand.
* **At the right**: what is selected, when something is: its kind and name, Move, Copy
  and Delete, its key figures, one main button (Measure, or Price it) and rows that open:
  Price, Source, Work.
* **Tab** puts every floating thing away and brings them back.

**Moving round the model** is by the pointer, the way a map is moved:

* The **wheel** closes on what is under the pointer (and backs off from it).
* A **drag** (left button, with no tool in hand; or the middle button) slides the
  ground with the hand: the place grabbed stays under the pointer.
* A **right-drag** turns the view about what is under the pointer.
* Let go while moving and it **carries on** and eases to a stop.
* A **double-click** flies to the thing clicked.
* Over a panel the wheel scrolls that panel, and the model stays still.

**Picking a thing up.** Click a fixture, a piece of equipment or a furnishing to select
it; press on it and carry it over the floor. While it clashes with another
thing it is drawn red and the line across the screen says what with and the overlap
("Clashes with Wall 2, overlap 3 1/2 in"; "No clash" when it is clear); let go and it stands there. The whole carry is one Undo.

Every button says the key that does the same. The words on screen are US English and a
drawing set's: a floor of the building is a level.

## Draw in the window

With nothing in the job, click any tool: it asks for the first level (its name, the
elevation of its floor, and floor-to-floor, like `Ground`, `0 ft`, `9 ft`). Then:

* Click a tool. The first time, its fields open over the tools (a wall: thickness
  and height). Type each, Tab or a comma to the next, Enter to take the tool in hand. It
  draws with nothing until they are typed. Click a field later to change it.
* Click to place points. The pointer snaps to ends, middles, crossings, the square and
  the angle guides, and otherwise to the inch; a small strip over the tools, at their
  left, says where the pointer is and what it is on ("On an end", "Square to it"). With
  one point placed, type a length (`24 ft`) and Enter: it goes that far toward the
  pointer. Esc ends the chain; Esc again puts the tool down.
* A door or a window is one click on a wall. A fixture or equipment is one click.
* **Floor** is one click on the level: the floor fills the outline its walls enclose;
  a slab goes to the outside face of those walls.
  **Room** is a click inside the room, then its name. **Roof** is each corner of the
  walls, then the first again. It asks the pitch, the eave height and the overhang, which
  opens on 1 ft: the eaves go that far out from the walls' outside face. Every side has the
  pitch typed, and a plane is made a gable afterwards with its Gable button. A roof that
  does not meet its walls at their outside face says so on its panel and on the VIF list ("Roof 6 in
  above the walls' top: 9 ft 6 in at the outside face, top at 9 ft"); nothing is moved to make them
  meet. Its panel takes the overhang and the height above plate.
* Select something and use Move (two points, or one and a typed length) or Delete.
  On plan, a click on a door or window in its wall selects the opening.
* Fitting: one click on a joint. What meets says what it is (two ends at an angle, an
  elbow; three, a tee; a branch on a run's side cuts the run and makes a tee). Connect:
  one click where a run ends at a fixture or a piece of equipment.
* Ctrl+Z undoes and Ctrl+Y redoes (Z and Y alone do too). Ctrl+S or F2 saves.
* Under Layers: each trade, See through, Known, Assumed, Unknown (everything drawn in the
  color of how sure it is), and Clashes (each clash marked on the model in red). The
  sheet's Clashes tab lists the hard clashes and the penetrations.

## Trace a plan

The plan you were given goes under the level it is a plan of: a PDF (drawn or scanned),
a PNG or a JPEG.

* **Drawing**, in the job's menu under Import: pick the file from the list, and
  for a PDF of more than one page, pick the page. Or drop the file on the window. The
  sheet appears under the plan and says it has no scale yet. Nothing can be traced over
  it until it has one.
* **Set scale**, under Layers once a drawing is on the level: click the two ends of a
  dimension on the sheet, then type what the dimension says (`41' 3"`). The sheet is now to scale. On a PDF that was drawn, not
  scanned, the pointer snaps to the sheet's own lines.
* **Align**, under Layers as well: click a place on the sheet, then the place on the
  plan it is.
* Then draw over it with the tools above. What is traced is flagged Assumed and says
  which drawing it was traced from. A length typed off a dimension goes that far, to a
  ten-thousandth of a foot.

The job keeps where the plan file is, never the plan itself. If the file changes or
moves, the drawing says so.

At the command line: `buildos drawing job.json <level> "A-1" --file plans/a-1.pdf`,
`buildos calibrate job.json <drawing> --from "126,90" --to "666,90" --distance "30 ft"`,
`buildos drawings job.json`, and `--on <drawing>` on `wall`, `door`, `window`, `room`,
`run` and `place` to give points as places on the page.

A door has a hand. `buildos door job.json <wall> <type> --offset "4 ft" --sill "0 ft" --hinge first --swing left` says it as
the door is drawn, and `buildos set job.json <door> hinge second --status Known --source "door schedule"` (or `swing`)
afterwards. The hinge is `first` or `second`: the end of the wall, as it was drawn, that the hinges are nearer. The swing is
`left` or `right` of the wall, looking from its first end to its second. `buildos show job.json <door>` then gives the hand
both ways, hardware's and the yard's, with where the hinges are and which way it opens, so nobody orders from a bare word.
A door with either one not said reads "hand not said" and is on the list to verify; `none` takes one off.
A door marked existing or to demolish is not asked its hand: nobody buys it.

A pair, a slider, a pocket, a bypass, a bifold or an overhead door has no hand. Say so once, on its type:
`buildos type job.json door "Closet, 5-0" --width "5 ft" --height "7 ft" --operation bypass`, or
`buildos set job.json <type> operation bypass --status Known --source "door schedule"`. Its doors then read "a bypass door" and
are not asked their hand.

`buildos wall` takes its points on the walls' center line unless it is told otherwise. For
dimensions to the outside of the walls add `--face outside`, for a room measured between its
walls `--face inside`; a run that does not close also says which side of the points its walls
are on, `--side left` or `--side right`, walking the points in order:
`buildos wall job.json <level> <wall type> --points "0,0 40,0 40,28 0,28" --closed --face
outside --height "9 ft" --status Known --source "A-1"`. It says each wall's length, on that
face and on its center line.

## Bring in what you already have

```
buildos import prices job.json list.xlsx --supplier "Their name" --status Known --source "their list of 3 March"
buildos export prices job.json prices.csv
buildos import assemblies job.json assemblies.csv
buildos import prior job.json last-estimate.csv --status Assumed --source "our estimate of last year"
buildos compare job.json
buildos import ifc job.json their-model.ifc --status Assumed --source "the mechanical contractor's model of 3 March"
buildos import ifc job.json their-model.ifc --status Assumed --source "the mechanical contractor's model of 3 March" --only runs   # another trade's model of the same building: only its runs and what they serve; its walls and floors are not asked for
buildos import spec job.json sheets/vanity.pdf        # a maker's sheet made into an item to place
buildos place job.json <level> <item> --at "7,0.875" --status Assumed --source "set by eye"
```

A price list is a CSV file or a workbook with a row of headings: what is priced, what
it is bought by, and the price. The program finds the headings, sets the prices it can,
and lists every row and column it did not use and why. An estimate made before is kept
beside the job and set against it line by line with `compare`; it adds nothing to the
job's price. A model from another trade or a designer (IFC) comes in as levels, walls
with their doors and windows, floors, rooms, ducts, pipes, trays and cables; what the
program has no element for, or cannot read the shape of, is listed with why.

An assembly library is a CSV file or a workbook whose first row has these headings, in any
order: Assembly, Goes on, Line, Cost type, Quantity and Unit cost. Any other heading that
`export assemblies` writes is read too, and one it has no place for is named. An assembly the
job has and the file writes otherwise is left, with what differs said; `--change` takes the
file's, and gives the job cost before and after.

A **maker's sheet** (a cut sheet, as a PDF with words on it) is read into an *item*: a
thing that can be placed any number of times. What is read off it is its name, its
maker, its model number, its width, depth and height, and its weight. Each is Assumed
and its source is the sheet, the page and the line as written (`vanity.pdf, page 1:
"Overall dimensions: 36" W x 21" D x 34-1/2" H"`); what the sheet does not say is
Unknown and is listed to be entered. A size is taken only where the sheet writes it
with a unit and says which way it runs, or writes three in a row. Equipment, fixtures
and furnishings (casework, furniture: Division 12) are the three kinds of thing an
item can be; the name says which, or `--as` does. A scanned sheet is a picture of
words and is refused with that reason. In the window it is Import, Spec sheet,
and the item goes into the Catalog (Cabinets and items, then All items): click it
there, then click where one stands.

## Send it out

```
buildos export estimate job.json estimate.xlsx        # a workbook: each amount, the recap and the price are formulas
buildos export estimate job.json estimate.csv         # the same lines as values
buildos export supplier job.json to-quote.xlsx        # what to quote, by what is bought; none of our prices
buildos export subcontractor job.json scope.csv       # the bid request: the scope classed Subcontract, a Unit price and an Amount to fill; none of our prices or hours
buildos export subcontractor job.json drywall.xlsx --division 9   # the same for every line of one division
buildos import bid job.json drywall.xlsx --from "Bay Interiors"   # it comes back: his bid beside the estimate, in none of its figures; --tab "Revised" picks the tab where his workbook has two with prices
buildos bids job.json                                 # each bid beside the Estimate for the same lines; each is set against the job as it is now; one that is not like for like says why, and what he includes, excludes and holds his price until is under it
buildos award job.json bid-0123 --status Known --source "signed letter"   # his bid awarded, how sure and source; decline is the same. It moves no figure of the estimate
buildos export pm job.json for-the-pm.xlsx            # every line with its hours, the budget by class, what is to verify; no markup
buildos proposal job.json                             # the homeowner's page: the Price, the work by part, what is theirs to decide, what is still to be checked; --good-until 2027-01-31
buildos export owner job.json proposal.pdf            # the same words as one PDF page, text a reader can search and copy; no cost or quantity on it
buildos export ifc job.json building.ifc              # the building as an IFC4 model, lengths in feet
buildos export gltf job.json house.glb  # the house as one file to look at in a browser, on a phone or in any 3D program, in meters: each wall (its openings cut), floor, room, roof plane, run and thing placed a named part coloured by what it is finished in; what it does not carry is said
buildos export page job.json for-the-owner.html --for owner   # one page to send: opens in any browser, on a phone, with no connection; the house to turn, a switch for each trade, and what that party is given today. --for architect, supplier, subcontractor (--division 9 for one division) or pm
buildos export bcf job.json issues.bcfzip [--holes]  # the clashes as an issue list (BCF 2.1) another program opens: each issue names its two things by the ids the IFC file gives them, with a view of the place; --holes adds each hole to cut
```

In the window, **Export** in the job's menu holds eight, one click each: "IFC",
"Estimate (Excel)", "Estimate (CSV)", "Supplier report", "Subcontractor report", "PM
report", "Catalog (CSV)" and "VIF list". The file is written beside the job
under the job's own name (`job.ifc`, `job estimate.xlsx`, ...). glTF, the issue
list (BCF), the page to send and the homeowner's page are written from the command line only.

In the workbook, change a quantity or a price and the amounts, the recap and the price
follow: the formulas are the program's own arithmetic, to the cent. Each lens is the one
estimate with what its reader is not shown left out, and says at its head what that is.
The IFC model carries every value's status and source with it (what is Assumed here is
still said to be Assumed there), and the command lists what a building model has no
place for. A scan of the building (a PLY point cloud, as a phone's LiDAR scanner writes) comes in with `import scan <job> <scan.ply> --level <level>`: it is cut 4 ft above its floor into a sheet under that level, to scale and in the scan's own place, to trace over as any sheet is; it is taken as meters with z up unless `--units ft` or `--up y` says otherwise, and everything from it is Assumed. An estimate written as CSV reads back in with `import prior`. `estimate <job> by-item` reads the estimate as an estimator writes it: each item once, with how many places it is in, under its division. What is to verify in the field goes out as a sheet to print with `export vif <job> <out.xlsx or out.csv>`, or Field list under Write out in the window.

## Send a copy to another party, and take it back

```
buildos me "Ana Ruiz" "plumbing"                      # who is working on this machine: said in the source of each change from then on; `me` alone says who, `me none` forgets
buildos copy job.json plumber.json --for "Reyes Plumbing"   # a copy to send: it says which job it was made from, when and for whom
buildos compare job.json plumber.json                 # what the copy added, removed and changed, and the job cost with each taken
buildos take job.json plumber.json --all              # or --only "Lavatory" "pipe 1", or --but "Water heater, 50 gal"
buildos take job.json plumber.json --use-copy "wall-0010: Lap siding, waste"   # the copy's side of one row both changed
```

The copy is the whole takeoff with no costs and none of your hours in it. `--with hours` sends your
hours and production rates; `--with price` the price and each part's price, as your file had them that
day, and nothing they are made of; `--with costs` your unit costs, labor rates, hours, overhead and
profit, and the price. A copy sent with the price shows that price and works out no other; what is
changed in it since is said apart. Another party's price is never sent. `compare` changes neither file. It lists the party's
own division first and then the others, each change with what the job has, what the copy has, the
party and where the value came from, and the job cost now and with that one change taken (for overhead
and profit, the price). A thing added is said by its size, where it is and whether it is priced. A
line item is said as a line: added, taken off, or changed, every value of it that differs under
it and what it is made of first. At the end it counts the things and the lines, and says the
clashes that go and come with all taken; `take` says the same of what it took.
**both changed** is a value the job has changed too since the copy was made: each side is said,
and `take` never picks between the two. Set the right one by hand, or take the copy's with
`--use-copy` and the row's name, as `take` writes it, one row at a time.
A thing the copy named as the job has since named another comes in under the next free name, and
the list says so. What is taken says in its source whose copy it came from. Anything left is
listed with why. Where two things have one name, name the one meant by its number
(`fixture-0012`). A job saved under another name without `copy` can be compared too, by name and
kind: what it lacks is then left in the job unless `--only` names it, since the job may have added
it. The name kept by `me` is on the machine only, never in a job but in the sources it signs.

## Assemblies, and pricing

An assembly is everything priced on one thing: a wall's framing, sheathing, siding,
drywall and paint, each line in its own division. The program ships with a
starter set, 47 assemblies and 298 lines for a house's footings, walls, floors, rooms,
roofs, doors, windows, beams and posts, runs and what is placed, with a line in
every one of the sixteen divisions and **no prices**: those are yours. Sixty-one of
its lines are labor (framing a wall, hanging siding, insulating, hanging and finishing
board, painting, laying a floor, setting a window), each with **no wage**. Fifty-six
carry how fast the work goes, by one worker's hour, Assumed, from a page of a published
guide that the line names: a place to start, to be put right by your own. Five have no
rate a guide gave, and on the sheet such a line reads "Rate not entered"; click that and
type how fast your crew does it (`40 SF/hr`, or `0.5 hr/EA`).

What an hour costs is entered once a trade, not once a line: `buildos crew` with the
trade and its rate prices every labor line of that trade, and `buildos crew job.json`
lists the trades with their hours and dollars. A price typed on a line stands over its
crew's. A price list with a row by the hour ("Carpenter, hr, $55.00") sets the crew's rate.

In the window: under **Import**, click **Sample assemblies**. Click a wall, then
**Assembly**, and pick one from the list. Its lines are on the sheet's Estimate tab,
each with a field for its price; the recap, the sixteen divisions and the price at
the top right follow as you type. Pick another assembly for the same wall and it
changes: lines the two share keep their prices, and the message over the tools says
what came off.

To put a line of your own on anything, labor included: click the thing, then **Add line
item**. Type what it is; click what it is priced by in the list under the field (the
thing's own takeoff: net area, plan length...); and type its cost type. In-house
work is by the hour, so its cost type carries how fast it goes: `labor at 40 SF/hr`.
The line has no price until you type one on the sheet.

    cargo run -p buildos -- import assemblies job.json starter     # the starter set
    cargo run -p buildos -- apply job.json wall-0004 "Exterior wall, 2x6, lap siding" --source "the plans"
    cargo run -p buildos -- apply job.json wall-0004 "Exterior wall, 2x6, brick veneer" --source "the plans" --change
    cargo run -p buildos -- crew job.json 6 '$55/hr' --status Assumed --source "my shop"    # what a carpenter's hour costs
    cargo run -p buildos -- trade job.json wall-0004 "Painter" --line "Paint the inside face" # a line that is another trade's than its division's
    cargo run -p buildos -- export crew-rates job.json rates.csv   # every trade's rate, to fill in and bring back
    cargo run -p buildos -- estimate job.json                      # the sheet, the recap, and the cost by division

### Allowances

An allowance is a budget on a thing before its lines are priced: so much per SF on a wall, a
floor, a room or a roof, per LF on a run, or each on a thing placed (a light or plumbing
fixture, an appliance, a cabinet).

    cargo run -p buildos -- set job.json wall-0004 allowance 24 --status Assumed --source "budget"
    cargo run -p buildos -- set job.json fixture-0009 allowance 450 --status Assumed --source "budget"   # $450.00 each
    cargo run -p buildos -- set job.json wall-0004 carry lines      # its lines are the price from now on
    cargo run -p buildos -- set job.json wall-0004 carry allowance  # and back
    cargo run -p buildos -- set job.json walls carry lines          # every wall at once; so floors, roofs, rooms
    cargo run -p buildos -- set job.json wall-0004 allowance off    # none

- **It is the price until you say its lines carry it.** Lines you add under it are shown with
  what they come to and are in no total. The estimate says how many are still to price and how
  far over or under they are, and the yards are still side by side, under "Not in the price".
- **It is for new work.** On a wall that is existing to remain or to demolish it is in no total,
  and the estimate lists it as left out. Price that work by lines and `carry lines`.
- **What may be in the price twice is named, never taken out**: a floor and the room over it, a
  roof and its planes. Take one off, or leave both where they are two things, as framing under
  a finish is.
- **A kind at once is all or none**: a wall with a line still to price stops it, by name. A wall
  with no line, or carried so already, is left as it is and counted.
- **The estimate ends its list of them with one line**: the allowances, the lines, and how far over
  or under the lines are. One with a line still to price is named there as not counted.
- `show` says which carries a thing ("in the price at"), and `price` sets every allowance
  against its lines.
- On the homeowner's page each is listed by what it buys. Overhead and profit are in the price,
  not in the allowance.

## The house, dressed

In 3D the house is drawn in what the estimate prices on it. Price "Brick veneer, red"
on a wall and its outside face is red brick; "Cedar lap siding" and it is lap siding;
"Stone veneer wainscot, 3 ft" and the bottom 3 ft is stone. A roof plane takes its
roofing the same way (asphalt shingles, standing seam, slate, tile, shakes), a
window how it operates and whether its lites are divided ("double-hung, 6 over 6,
black"), a door how it is built ("six panel"). A wall with nothing priced on it that
names a cladding is drawn bare: that is a wall nobody has priced the siding for.
Click anything and its Finish says what it is dressed in and which line says so.

    cargo run -p buildos -- finishes job.json   # the same reading, written out

**A trade at a time.** The same rule goes under the finish. Switch Finishes off and
the siding, the stone and the casing come off: a wall with a weather barrier priced
on it ("Sheathing and weather barrier", "house wrap", "Tyvek") is drawn in its
barrier, and an opening with "Flashing and sealant" priced on it has its flashing
round it. Switch Framing on and each wall with a framing line ("Wall framing, 2x6 at
16 in") is drawn as its frame: plates, studs on their centres, and a header, jacks,
kings, sill and cripples at each opening. A room with base priced on it has its base
drawn at the foot of its walls. Switch Ground off and what is under it is seen:
strip footings and the foundation walls on them, drawn with `buildos footing` and
`buildos wall` on a level under the first floor. Nothing is drawn that no line
prices, and no switch changes a figure.

A line is read by what it is, not by a word in it: "Stone sill at windows" is a sill
and dresses nothing, "Lap siding with brick mold casing" is lap siding, and
"Roofing, standing seam, charcoal" is standing seam. Two finishes priced on one
thing: the first is drawn and the second is said, not dropped.

## What is left to verify

```
buildos vif job.json
```

The verify-in-field list: every thing with a value that can be measured or checked on
site and is not Known, and every clash that rests on one, with the dollars of the
estimate riding on each, largest first. In the window it is the sheet's **VIF
list** tab, and the price at the top right says how many there are and their cost
impact; a click on
a row selects the thing in the model window, where its values say Measure or Check.

## Measure on site

```
buildos measure job.json level-0002 "level height" "8' 10 1/2\"" --source "JM with the laser"
buildos measure job.json duct-0011 "height above its level" "7' 10 3/4\"" --to bottom --source "JM with the laser"
buildos measure job.json duct-0011 "line on the plan" same --source "JM on site"
```

What is traced is Assumed until someone measures it. In the window, select a thing (a
level by its row under Levels, at the lower right; anything else on the model); each of its values on the
right says **Measure** or **Check**. Click the value and type what the tape reads, or
shoot it with a laser in keyboard mode: the reading lands where it is asked for, and
the Tab or Enter the laser sends ends it. `same` says the value was looked at and is as
drawn. For a duct or a pipe, `bottom` or `top` before the reading says where the shot
was taken to. Who measured can follow a comma. The value is then Known, the clashes
that rested on it are findings or are gone, and the price in the sheet window follows.

A laser has to send its unit with the reading (Leica calls this its text setting), in
feet and inches, with a point for the decimal mark. A figure with no unit, a comma, or
meters is refused, and the refusal says so.

A wall takes its length (`"wall line" "19 ft 10 in"`): the end nothing meets moves, and
where both ends are met the reply says which wall to move and how far. A placed thing
takes its width, depth or height, or all three as its `size` (`"2 ft 6 in x 2 ft x 4
ft"`). A run nobody knew the type of takes the name of its type. A type measured says how
many things it changed. At the command line a reading over twice or under half what the
job has is asked about first, with what the price would become; `--anyway` takes it.

Everything drawn in the window is flagged Assumed and says it was drawn there. At the
command line the same verbs take a status and a source: `buildos floor job.json
<level> <floor type> --walls --status Assumed --source "..."`, `buildos room job.json
<level> "name" --at "6,8" --status Assumed --source "..."`.

A floor laid with `--walls` follows its walls when they are moved, added, taken out or
measured. A slab goes to their outside face by the words of its type; a framed floor goes to
their center lines, Assumed, and the verify list asks which; a floor that says neither is
taken as a slab on the lowest level where 6 in thick or less, and framed otherwise; `--edge outside` or `--edge center` says it yourself, and `buildos
set job.json <floor> edge center --status Known --source "..."` after. `--at "60,10"` lays
the outline that point is in; `--open "20,20"` leaves a closed space out of the floor.

`refs/` is for the owner's reference estimates. Git ignores it. Nothing in it is ever committed.

Licensed under either of Apache License 2.0 or the MIT license, at your option.
