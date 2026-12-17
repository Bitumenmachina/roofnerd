# BuildOS

(Its working name was plumbline, and the folder, the crates and the two commands are still called that: `plumbline` and `plumbline-app`. DECISIONS.md call 115 says what was renamed and what is owed.)

A 3D estimating program for the whole house, every trade. Trace the drawings you are
given, build the 3D house from the tracing, price it division by division (the sixteen
divisions), and get the list of what has to be verified in the field with the dollars
riding on each question. The job is one model; the 3D view, the estimate sheet, the
workbook and the lists are views of it. Every value is Known, Assumed or Unknown and
says where it came from. The program sends no job data and no costs anywhere.

## Install on Linux

Tested on Ubuntu 24.04. Three steps, in order.

**1. What the build needs** (a C toolchain, the X11 development files the window is
built against, and a Vulkan driver; Mesa's runs on any machine, with or without a
graphics card):

```
sudo apt-get update
sudo apt-get install -y build-essential pkg-config curl git libx11-dev libxcursor1 libxi6 libxkbcommon-x11-0 mesa-vulkan-drivers
```

(The window opens these libraries by name when it starts, so a missing one shows as a
window that will not open, not as a build that fails. `tools/installs.sh` checks this
list against what the running window has open.)

**2. Rust**, through rustup. The repository names the version it builds with
(`rust-toolchain.toml`, 1.97.1) and rustup fetches it on the first build:

```
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
. "$HOME/.cargo/env"
```

**3. The program:**

```
git clone --depth 1 -b claude/nifty-tesla-qmn44n https://github.com/Bitumenmachina/roofnerd
cd roofnerd/plumbline
cargo build                         # the first build takes a while: it builds the 3D engine
cargo test --workspace              # the model, the command line, the window's crate
cargo run -p plumbline-app          # a new job, job.json, in the model window and the sheet window
```

(plumbline is on the branch named there until it is merged; the repository's default
branch holds the earlier program only.)

The window opens on an empty job with the next step in one line at the top left, under
the job's name: add a level, add a drawing and set its scale, draw the walls, and so on
to a price. Click it to see all ten steps. To try it on a real plan,
`tools/fetch-plans.sh` fetches a public-domain USDA farmhouse plan into `plans/` (it
needs the network once); in the window, Drawing (in the job's menu, under Import)
lists it to pick.

To run the demonstrations as well (each is a script that drives the real program and
checks what it did; the ones ending in `w` drive the window on a virtual display):

```
sudo apt-get install -y xvfb xdotool python3 python3-pil python3-openpyxl python3-numpy
demos/d1.sh                # one of the command-line ones
demos/pricew.sh            # one of the window ones; its pictures land in demos/captured/price
```

Where things stand is in [STATUS.md](STATUS.md). The model is in [SPEC.md](SPEC.md).

| File | What it holds |
|---|---|
| STATUS.md | Each deliverable: what was run, what it showed, what remains |
| SPEC.md | The world data model and the saved-job format |
| DECISIONS.md | Every build-on, borrow, or write call, with its evidence |
| LICENSES.md | Every linked crate and its license; every candidate's license |
| QUESTIONS.md | Open questions for the owner and the assumption in use meanwhile |
| PROPOSALS.md | Work outside a deliverable. Not built until accepted. |
| handoff/briefs/ | The three briefs of 2026-11-11 the first work was done from, kept as they were written. They describe the tree of that day and are not how the work is done now |
| VISUAL.md | The visual standard: what every screen and every picture of the house is held to, line by line |
| PORTMAP.md | Each public item of the building model: ported from where, or ours and how that was checked |

## Run it

```
cargo test                 # the world-model checks
tools/landscape.sh         # re-run the D0 landscape checks (needs network)
demos/d1.sh                # the D1 demonstration
demos/units.sh             # the units demonstration: 30 in, 25' 6 1/2", stretch-out
demos/d3.sh                # the D3 demonstration: a parapet's four lines, sheets and pounds
demos/d4.sh                # the D4 demonstration: priced from allowances, priced from its lines, rolled up, reconciled
demos/d5.sh                # the D5 demonstration: the estimate sheet, the recap, suppliers side by side, a change of material
demos/d5w.sh               # the same in the window
demos/draw.sh              # a small house modelled from an empty job at the command line, one verb at a time
demos/draww.sh             # the same house drawn in the window's plan view with the pointer and typed lengths; pictures in demos/captured/draw
demos/fit.sh               # fittings worked out from the runs that meet, runs joined to what they serve, and what the takeoff says is still open
demos/clash.sh             # what is in the same space as what, what passes through a wall, and what is only close
demos/clashw.sh            # fittings, a connection and the clashes in the window; pictures in demos/captured/clash
demos/fixes197w.sh         # the six window points of call 197 and what came with them (set down listed, the Cabinets card, a refused corner, a mark left, the swing, an assembly changed, Priced as), a session at a time (ONLY="a b c d d2 e"); pictures in demos/captured/fixes197w
demos/dxf.sh               # a CAD drawing (DXF) in and out: a made-up room in inches at true size with its layers switched, the walls finder on it, DWG, Revit and SketchUp refused by name, the plan of a level written out and read back, what cannot be carried counted
demos/marks.sh             # the marks on a marked-up PDF read as quantities (call 227): listed in the page's order, brought into the estimate as lines (Assumed, naming the mark, not priced, no division), brought again (same, moved, gone), what cannot be read named; a TIFF taken in as a plan (pages, packings)
demos/tools-feel.sh        # how tools feel, the model's side: a change tried and taken back (what it would make, what it would be in the same space as, the holes, the refusal), a door moved along its wall and to another wall, a copy that is Assumed, a row of copies, a wall copied with its door, and one search by name; the file is byte for byte what it was after every try
demos/plan.sh              # a plan laid under a level, given its scale from one dimension and traced over, at the command line
demos/field.sh             # what is measured on site put on a traced job: the floor above moves and the price with it, one clash clears, one becomes a finding
demos/fieldw.sh            # the same in the window, each reading typed as a laser in keyboard mode types it; pictures in demos/captured/field
demos/field-sheet.sh       # the same measurements made by file: the list to verify written as a sheet to fill (a row for each value, by dollars, each with its own reference), filled and brought back, each row setting its value Known as a typed one does; a sheet cut down and put in another order, a figure that cannot be read (nothing brought in, the row named), a value changed since the sheet went out (refused unless --anyway), a second sheet that differs
demos/div.sh               # sixteen divisions: a whole house's lines in all sixteen, the recap by division, and the workbook's Divisions sheet
demos/library.sh           # the starter assemblies: no price in them, a house's takeoff in fourteen divisions, three prices by division
demos/partwork.sh          # work on part of a thing typed as a measure ("60 SF", with how sure and where from) and the starter assembly "Take down a partition", each against a figure worked by hand
demos/hidden.sh            # what a wall the work opens may be hiding: bearing and what is in it asked in the field, what a bearing wall that comes down needs, and what is in the way of it
demos/stretch.sh           # a wall moved takes the ends of the walls that meet it: an addition made longer, a partition slid between two walls, a move refused for a window it would strand, and --alone, each against a figure worked by hand
demos/joists.sh            # joists counted across a floor and rafters across a roof plane where a priced line names them: the short and the long way, an L, a gable and a hip roof, the starter library's Framed floor
demos/structure.sh         # a beam, its posts and their pad footings: typed sizes (nothing is sized), figures, price, the clash test, the list for the engineer, the BIM file, the three starter assemblies
demos/structure-takeoff.sh # posts, beams and pad footings in the takeoff (call 319): under the level, after the strip footings, the pads, their concrete (not added to the strip footings'), the posts and the beams, from the model's own figures; marked work three ways; a pad of unknown thickness left out by name; the sample whole house's takeoff the same to the byte; trim lines written "5/4 x 6" and "1 x 8" drawn at their size, no quantity or price moving
demos/carries.sh           # what a wall carries and what it stands on, worked from what is drawn above and below it and the roof (and said to be only that): the joists said and not said, a wall to demolish with a wall on it as a caution and a field question with its dollars riding, a beam answering it, a wall said not bearing with a wall on it, nothing else moving, and a header's depth said to be a rule of thumb
demos/trim.sh              # the outside trim priced (call 185): each eave's and rake's overhang beside the wall under it, each wall's outside corners and corner board, each opening's casing, as the program works them and as worked by hand; the starter lines (fascia, soffit, downspouts with no quantity until typed, rake fascia and soffit, corner boards, exterior casing) with no price and then with made-up prices to the cent; an L (five outside corners, one inside); a roof alone (no wall under its edge: no overhang, and why); and the sample houses the same to the byte; and `plumbline trim <job> --pieces`, where each piece of outside trim lies (fascia, rake fascia, soffit, rake soffit, corner boards, casing), drawn only where a cost line prices it, the pieces of a kind adding up to its line (call 184, step 1); and what the judge of call 191 found: a line priced on another figure said and set against the total, a soffit with no overhang "no figure", the corners of a soffit said to be in two runs, quantities to 2 places
demos/sixteen-trim.sh      # the sample whole house prices its outside trim (call 194), at the command line on `plumbline sixteen`: corner boards on each outside wall (on the ground level from the top of the 3 ft stone, by the new figure corner_board_length_above_wainscot with the wainscot entered on the line), exterior casing at each window, fascia and soffit at each eave; each added line set beside the figure worked by hand (128 LF, 289 LF, 144 LF, 108 SF, 33 lines, $3,721.40), the recap and the price moved by exactly that and nothing else; a ground wall's boards 14 LF and refused with the entry taken off; `trim --pieces` laying two of 7 ft that start 3 ft up and the pieces adding to the priced 128 LF and 289 LF; `trim` saying what it said; the starter wainscot wall 14 LF where it was 20; no casing line on the front door and no corner boards on the foundation walls
demos/gable.sh             # a wall under a rake rises to the roof (call 192, the model's half): the gable ends of a gable roof, a shed roof and a hip roof and a house with no roof, each wall's gable area and its top as points beside the figure worked by hand; the starter outside wall priced on net_area + gable_area (the siding, sheathing, weather barrier and hanging bought over the gable) and the inside of it not; the frame of a gable said not to be counted
demos/kitchen.sh           # a kitchen's base that does not run behind the cabinets, the lump lines said to be in the price beside the things set, and the countertop priced and its corner leg said
demos/spec.sh              # items made from manufacturers' sheets (PDF), placed, moved clear of a clash, and out to an IFC4 model
demos/bcf.sh               # the clashes handed over as an issue list another program opens (call 228): the made-up whole house's 11 clashes in the same space as 11 issues in the clash list's order (5 findings, 6 questions for the field, the clash list's own marks), each naming its two things by the ids the IFC file gives them (22, every one in the BIM file written from the same job) with a view of the place (the line of sight within a foot of it), `--holes` adding the 47 holes to cut as issues of their own kind (58), the file against buildingSMART's own BCF 2.1 schema by an outside checker (tools/bcf-check.py, lxml; stops with 2 and says so where it cannot run), two writings differing only in the time, a job with no clash written with no issue, and the sample house byte for byte
demos/gltf.sh              # the house written out as glTF to look at anywhere (call 229): the made-up whole house as one .glb of 236 parts, one for each thing the BIM file writes a body or a line for (the BIM file's own count, read from the BIM file written from the same job), in metres with up as the format has it and north behind the asset (the first floor's walls 12.3444 m by 8.6868 m, the front door south of the middle and the kitchen sink north of it), each part under the name the clash list gives it, the south wall's three openings cut (35.005 ft3 = 0.99123 m3), the file read back by its own table of contents and checked by the Khronos glTF Validator, an outside checker (tools/gltf-check.sh; says "not checked" where it is not installed), what is not carried said (prices, certainty, the window's patterns, the shapes things are drawn as, a roof plane's thickness, two fittings with no size), and the sample house byte for byte
demos/items.sh             # the item library: the things that can be placed, by trade, in a table that is brought in, written out the same, changed and brought back
demos/found.sh             # the foundation drawn: strip footings and foundation walls, footing concrete by the CY, and out to an IFC4 model
demos/foundation.sh        # foundation work taken off from the starter library: forms, concrete, bars, anchor bolts, dampproofing and a drain, each against a figure worked by hand, and the same figures in the IFC model
demos/shingle.sh           # a shingle roof priced whole: the roof's own figures, and sheathing, underlayment, ice barrier, shingles, starter, cap and drip edge in whole packs, each against a figure worked by hand
demos/framing.sh           # a wall's frame counted as a framer counts it: studs by the piece, plates in 16 ft pieces, headers in two plies, rough sills, each against a figure worked by hand
demos/tradesw.sh           # the layers in the window, a click each: finish off to the weather barrier, walls as frames, the ground off the foundation, one floor looked into
demos/moneyw.sh            # what the window says when money is at stake: a roof measured off the verify-in-field list, a labor line added, a priced wall deleted, a markup typed ten times too large
demos/roofw.sh             # a roof priced once in the window: an assembly given to one plane goes on all four, a price typed once prices every plane, a rate said in squares
demos/pagew.sh             # a plan and its page picked from a list in the window, with two clicks and nothing typed
demos/gablew.sh            # priced work taken off in the window: a wall's assembly changed, a hip made a gable; what went, and the job cost before and after
demos/itemlibw.sh          # the item library in the window: sample items by trade, one set down, an item opened and changed, the library written out and read back
demos/turnw.sh             # a panelboard set down into a wall on plan, turned a quarter to clear it, and widened in the library where it stands
demos/itemneww.sh          # an item typed into the job's library in the window, given its trade, renamed with what stands, kept from deletion while one stands, and another taken out
demos/benchw.sh            # the bench (call 195, step A): an item opened and put on a floor of its own, alone, drawn as it is set down, with its width, depth and height dimensioned; no tool offered; a size typed on its panel is Assumed and says how many set down from it follow; back to the house by the button and by Esc to the view that was left; the water heater, never set down, the same way; the saved job the same to the byte as without the bench
demos/shapebenchw.sh       # a shape seen and changed on the bench (call 205 point 6): an item's blocks listed, a starter shape shown and not changed, kept as a new shape, a block added and its figures typed, a figure above the box refused, a block taken away and Undo, the things set down drawn from the job's own shape, the same file to the byte as the command line's shape verb, and an assembly changed naming what was typed on a line that came off (call 206 point 1); sessions a b c d e (ONLY="a b c d e", STATE=<folder>); pictures in demos/captured/shapebenchw
demos/fixes209w.sh         # the third window judge's points that are the window's (call 209): what is set down read from the model's count, where the estimate is written out, a pipe with no size drawn quietly, the lone square, Priced as once, the Price row said; BEFORE=1 shows each on the frozen program first; sessions a b c; pictures in demos/captured/fixes209w
demos/quantityw.sh         # what a cost line is priced by, changed on the line in the window ("face area x 1.10"), and a figure the thing does not have refused
demos/scan.sh              # a scan of a room (a PLY point cloud) brought in as a sheet to trace: to scale, in its own place, Assumed; traced walls to the foot; text and bytes alike; refusals
demos/scan-files.sh        # a scanner's own files (call 230): a made-up room 12 ft by 10 ft as a PLY, a LAS, a LAZ and an E57 makes the same sheet to trace, Assumed; the file's own unit offered and said; a map-grid place taken to the zero and said; a kind not read refused by name; the files are made by demos/scan-files/make.py
demos/findwalls.sh         # walls, doors, windows and what stands short found in a scan, said in full and laid only on the word (call 173): two faces make a wall and its thickness, a wall seen from one side needs a type named, what is not seen is taken as wall and said, nothing is found without a ceiling; the house turned 17 degrees the same; and what call 179 asked of it (needs numpy: `tools/made-up-scan.py --scene list` names each made-up house and its right answer): a scan too thin or read the wrong way is said and nothing is found or laid on its word, a wall hidden behind cabinets is found and said not seen, whether the walls close is said, a bank of cabinets to the ceiling is laid only with `--take`, two ceiling heights and a slope are read, a wall is never laid leaning, a wall that cannot be laid is named and the rest laid (`--anyway` lays what is not likely a house); and what call 188 asked of it after three real phone scans (the scene `phone`: rough, bowed, off plumb, uneven and scanned in passes): a bowed wall is found and its bow said, a wall scanned in passes is found once and how many faces were joined is said, a house on its side is said by the shape of its floor and ceiling, a large scan says how it is going and is thinned first, and a left-out face of 6 ft or more is offered by its number as likely a wall and laid only with `--take`; and what call 189 asked of it (`--by-ceiling`: the walls found the way the published Cloud2BIM method finds them, by the points near the ceiling, where furniture does not reach, laid on the plan as how dense they are, their outlines made straight, opposite faces paired into walls, each wall's face then read for openings: the same words, the same doubts, the same laying)
demos/planwalls.sh         # walls, doors and windows found on a drawn plan (a PDF with lines of its own; call 181): the program's own plan set is brought into an empty job, scaled from one dimension and its walls asked for: pairs of lines a wall's thickness apart make a wall, a line across ends it, evenly spaced lines (a stair, boards) are not walls, a pair that meets nothing is in doubt and laid only with `--take`, a break in both lines is a door or (with lines across it) a window and is laid only where `--doors` and `--windows` give the heights, dimension lines, lettering, the border and the title block are left out and counted, a second laying is refused, everything laid is Assumed and sourced to the sheet; and, from sheets of its own (call 186), what a judge broke: a dashed pair (a beam) is no wall, a pier between a door and a window is part of its wall, a wall drawn in its layers is one wall and a line beside a wall's face is no second wall, a house drawn with single lines is told so, faces that run past a jamb do not end the wall, what the page cuts off and a picture on it are said, a head is above the floor and its sill, a sheet not lined up and a name that is no drawing are said, and a scale no drawing is made at is cautioned; and, from sheets drawn with what three real city sheets showed (call 188, items 6 to 9), a sheet of more than one drawing says so and lays none until `--plan <n>` or `--within` says which is the plan, a wall drawn with its faces twice is found once and says how many pairs of lines were joined, a shower's glass inside a room is no window and a tag is no opening, and the sheet's own dimension strings are listed (`--dimensions`) and offered to scale by (`--scale-by <n>`, Assumed, its source the string; strings that disagree are said); needs python3 (standard library only); and what the judge of call 191 found: --plan takes one drawing's walls and no others, a gap wider than 8 ft with nothing drawn in it is two walls, much of a sheet in doubt lays nothing unasked, a Known scale is kept unless --anyway, laid walls are named when the scale changes
demos/wallruns.sh          # a wall whose line runs on as something else's is still found (call 346): a made-up room whose west outside line runs on as a 4 in wall's, with a bay's mouth drawn across and a sliding door's leaf on a face; every line is a wall's or is counted, a line beside another for part of its length is said so, the five walls are found with the doorway its drawn width, and a box round the room finds the same room; needs python3 (standard library only)
demos/bandwalls.sh         # walls drawn as solid bands are found as the walls they are (call 358): a made-up building whose new walls are filled grey, cut at its doors and windows, with a bay, a shelf and a counter, a hatched standing house and a dashed wall; the ten walls are read from the bands with their openings, the bay's mouth is no opening, the shelf and counter are in doubt, and the picture is written to demos/captured/bandwalls/found.png; needs python3 (standard library only)
demos/sheetroad.sh         # one road for the walls found on a drawn sheet (call 366): the command line and the window call crates/files; three made-up sheets, two drawings on one, and one with no lines, each given the same commands as the program was before the move, and every reply and job file the same, byte for byte (PLUMBLINE_OLD names the old program)
demos/mends1.sh          # four small faults the whole-set trial found, from empty jobs (calls 357, 361): a saved database comes into a new job in one step, the project manager's list says cost only, find-walls says when its box lies off the sheet, a price typed takes its unit in either case; red before the mends in demos/mends1-before.txt
demos/pricedas.sh        # a thing priced as its type or its kind is (call 363): a made-up cottage drawn from an empty job is priced in nine commands, what is drawn after arrives priced, a thing given its own is left; red before in demos/pricedas-before.txt
demos/pricedas2.sh       # the mends of that rule (call 367; demos/pricedas2.md): work that stands or comes down is never priced as new by a rule, said again a rule takes up what missed it, an assembly a rule names is not removed, the rule is read back by `show`, plain words; red before in demos/pricedas2-before.txt
demos/madeof.sh          # a line says what it is made of, and the price list prices it (calls 384 and 385, M5a; demos/madeof.md): the starter names its materials, one price prices every line made of it, waste and the sheet bought kept, a supplier's list lands, a price typed on the line is the line's own and made_of ties it back (call 385), the table alone brings it back, a job saved before reads as it was
demos/typed.sh           # a price typed on a line prices its material where the material has none (call 392; demos/typed.md): every line made of it follows, typed again it is the line's own, $0 is never the material's, the unit is the material's, a job saved before reads as it was
demos/yard.sh            # the yard's sheet out and back (call 389, M5b; demos/yard.md): the sheet to quote has a Price column and comes back by import prices, our own price list under a yard's name gives the yard only what it changed, two rows at two prices are both named, a list's $0.00 is not a price and a typed one stands, the recap counts the lines at $0.00
demos/pricedw.sh         # the estimate's unpriced line prices by type and by kind (call 374, M2Wa; demos/pricedw.md): "Priced as" beside the sentence, ten groups, a type picked and every one of it takes it, Undo, a wall drawn after says what it is priced as; a window demonstration: tools/window-run.sh pricedw
demos/pricedcardw.sh     # what a tool draws is priced as its card says (call 378, M2Wb; demos/pricedcardw.md): "Priced as" on the Wall, Door, Window and Floor cards, two 6 in walls of two make-ups, Not priced, the card left alone, Undo; a window demonstration: tools/window-run.sh pricedcardw
demos/movew.sh             # a wall moved in the window: its floor, footing and roof go with it and the card says so, one Undo takes it all back, a move across a wall is refused; pictures in demos/captured/movew
demos/tracew.sh            # a wall traced over a scan, set by the scan's face (call 190), in the window: a made-up house scan is brought in, its sheet's straight lines are places to click, the Wall tool is on Face over it and lays each wall with its body on the side away from the room (center 3 in off the line clicked for a 6 in type) and says which side it took, Other side lays them on the other, a partition seen on both faces is laid between them with the scan's thickness said beside the type's, a click with no face near stays where it was put and says so, Centerline lays the same clicks on the faces; opened again without the scan's file the faces are still found; pictures in demos/captured/tracew; needs python3 with PIL and numpy
demos/lightw.sh            # the same views of the whole house for a before and after of the light (SUN=1 for the Sun control); pictures in demos/captured/light
demos/trimw.sh             # the outside trim drawn (call 184, step 1): the house of demos/trim.sh with its trim lines given, opened in the window; the Show list's Trim switch reads the model's count (27), each fascia, soffit, corner board and piece of casing is a board where the model lays it and casts its shadow, Trim off is the house as it was drawn with no trim priced, a fascia line taken off an eave takes its board off, a click on a piece selects what it trims; measured against the program's map of where each piece is on screen; pictures in demos/captured/trimw; needs python3 with PIL and numpy
demos/gableendw.sh         # the gable drawn (call 192, the window's half): the house of demos/trimw.sh under a gable roof, a shed roof and a hip roof; the wall carried up to the rake and sided like the wall under it (the middle of the gable reads the siding's colour, and on the program before it does not), its panel reads Gable 40.00 SF and 204.00 SF under the shed's high edge, none on a wall under an eave, Finishes off shows the weather barrier on the gable, a hip-roofed house is the picture of the program before dot for dot (GABLE_BEFORE_BIN names that program); pictures in demos/captured/gableendw; needs python3 with PIL and numpy
demos/glassw.sh            # moving round the model, measured: the wheel closes on the pointer, a turn is about it, a flick carries on; pictures in demos/captured/glass
demos/navw.sh              # how the window moves, read as curves (call 218): the wheel from the lot to a receptacle with the place held under the pointer, the tilt as it dives, a pan, Shift and the left button, a flight that frames the door, F, the north arrow, Page Up and Page Down, plan to 3D; seven sessions (ONLY="a b c d e f g"); pictures and strips in demos/captured/navw
demos/screensw.sh          # any screen, and work never lost (call 222, part A): three screens, the model window drawn in and out, what a person set kept, larger lettering, a program stopped dead and its work taken back; seven sessions (ONLY="a b c d e f g"); pictures in demos/captured/screensw
demos/waysw.sh             # the way on the map (call 242, point 3; demos/waysw.md): a control in a menu that is shut has a `way` row (control, opener) on the map and the kit's `on` presses the opener, waits for a drawn frame and then the control (Larger lettering through the job's menu); a control with no way that is not in view still fails with the kit's message; pictures in demos/captured/ways
demos/lettersw.sh          # lettering no larger than the window has room for (call 283, piece L; demos/lettersw.md): at 720 by 520 Larger changes nothing and says there is no room, the dock and the view's cluster stand apart and Wall can be taken in hand; at 1020 by 636 every step, the dock's list whole; at 1019 by 636 the fourth step has no room; a window made 900 by 600 under the fourth step shows the third and says so once, and the fourth comes back without a word; sessions a b c d; pictures in demos/captured/letters
demos/cardw.sh             # the card of the tool in hand on a line of its own (call 283, piece C; demos/cardw.md): at 1024 by 696 at the third and fourth steps and at 720 by 520 at the first, Wall, Door and Fixture taken in hand: the card whole in the window, every label and the hint whole in the card, the hint 240 units wide or on one line, the card no taller than 100 units, the dock not moved, no box over another; at 1600 by 960 the cards as they were; sessions f t s w; pictures in demos/captured/card
demos/saidw.sh             # what was said is never cut, and a clash says what meets what (call 290, points 5 and 6; demos/saidw.md): the strip of what was said up to four lines, a longer message three and "The rest is under What was said.", the capital on the first line only, the strip over no other glass in the four windows of cardw; a clash's mark "duct and pipe, in utility", the pair alone outside any room; sessions w f t s r; pictures in demos/captured/said
demos/quietw.sh            # quiet, with room (calls 239, 240; demos/quietw.md): the window measured from its own map, VISUAL.md G1 to G16: what floats and how much of the window it covers, the lettering by size, the tools by box and gap, keys, price, red words, what lies over the selected wall, what is cut, at four screens and every step of lettering; sessions r a w n s l m x (ONLY="r a w n s l m x"); part B1 owes every line but G16 (the estimate window's tabs, part C: printed as not yet); pictures in demos/captured/quiet
demos/sheetsw.sh           # every sheet opens whole (call 264, piece 3d; demos/sheetsw.md): the job's menu, Bring in, Write out, the tool chest, Keys, What was said, the first job, Layers, View and Levels, each pressed by its name, its title drawn, every control inside it whole in the window, no "more below" strip at 1600 by 960, shut again by Escape; then a wall moved part way; two views (1600 by 960, and 1366 by 696 at the largest lettering); pictures in demos/captured/sheets
demos/vocab1w.sh           # the job's menu in the trade's words (call 299, piece V1; demos/vocab1w.md): its rows Import, Export, Save, Save as, Activity log, Shortcuts, Getting started, Smaller text and Larger text, none of the words they replace; Text size said as a count; the sheets Import, Export, Activity log, Keyboard shortcuts and Getting started; Pin on Layers; whole at 720 by 520; pictures in demos/captured/vocab1
demos/vocab4w.sh           # the estimate window in the trade's words, piece a (call 299, contract 299V4a; demos/vocab4w.md): the VIF list tab and table, Cost impact, the price's caption "85 VIF, $17,060.62 cost impact", Getting started's step Clear the VIF list, none of Verify in field, to verify or riding; the figures unmoved; pictures in demos/captured/vocab4
demos/boxesw.sh            # cabinet boxes typed by hand before a run is started (call 305; demos/boxesw.md): S, B, 3, 6 and Enter, a key at a time, with a wall selected: the cabinet line is said once, no allowance is opened or set, the view does not walk, and the saved job's estimate is the estimate of before
demos/twoplansw.sh         # a plan in the second window (call 222, part C; call 224): Estimate and Plan, one plan or two, each with its own wheel, drag, level and layers; what is selected in one marked in the other; looking, never drawing; kept between runs; the estimate's tabs on two lines; six sessions (ONLY="a b c g d e"); pictures in demos/captured/twoplansw
demos/carryw.sh            # a vanity picked up in the model and carried clear of a clash, red while it is in it; pictures in demos/captured/carry
demos/itemsw.sh            # in the window: a maker's sheet made into an item, one set down with a click, and the BIM model, workbook, CSV and lenses written out; pictures in demos/captured/items
demos/toolsw.sh            # a tool shows the sizes it will place and typing is never thrown away; pictures in demos/captured/tools
demos/pricew.sh            # the same in the window: Sample assemblies, an assembly picked from the list and changed, a price typed on the sheet
demos/dress.sh             # what the house is dressed in, read from what is priced on it: each wall, the roof, a window and a door, with the line that says so
demos/dressw.sh            # the same in the window: one cladding to a wall, the priced sample house, and the same house bare; pictures in demos/captured/dress
demos/vif.sh               # the verify-in-field list: each question, what to measure, and the dollars riding on it, before and after measuring
demos/export.sh            # the estimate as a workbook of formulas (worked again by a second hand), as CSV, three lenses, and the building as IFC4 checked by IfcOpenShell
demos/imports.sh           # a price list and an assembly library out as CSV and back; a supplier's list from CSV and from a workbook; a prior estimate set against the job
demos/model.sh             # another trade's model (IFC) brought in: what comes in, what is listed instead, and the clash it hid
demos/ifc-whole.sh         # a model brought in whole (call 197) and what is connected (call 200): the made-up whole house written out as IFC4 and brought into an empty job: its fixtures and equipment where they stood, each connection of a thing and each end of a run written as a connection point and the joined ones tied, so the open ends by system (supply air 4, cold water 1, sanitary 1, vent 1, power 1, the rest none) and the three hot-water runs with no size come back as they were, a run 0.5 ft from a fixture with nothing tied reads open and says so, its fittings on their runs (and where the file's word for one is not what the runs make, the place and both words), its footings, its roof (a hip, and a gable made on two edges) by the change the Roof tool makes, its names; what is left out says what follows; IfcOpenShell as the outside checker (the model, and each tie's two points at one place)
demos/ifc-runs.sh          # another trade's model into a job that has a building (call 210): the made-up whole house is the job; a designer's model made in the script (four walls and a floor over the house's own, one duct through a partition, one air handler) is brought in whole (the duct and the air handler come in, the walls and the floor are left out for lying over the house's, and the reply says only its runs can be chosen) and as `--only runs` (1 duct and 1 piece of equipment; 4 walls and 1 floor counted as not asked for; its level is the house's first floor and none is added; the price stays $468,050.22; the one clash it makes, a hole to cut where the duct goes through the partition at 24, is counted from the clash list before (47 holes) and after (48) and is on the list to verify in the field), the same file again refused, everything Assumed and sourced to the file, a run on a level at a height the job lacks put on the level it stands within, a model of walls alone brings nothing
demos/change-assembly.sh   # an assembly changed for another writes the quantities of the one it becomes (call 199): a wall changed for the wainscot wall and back, each shared line named with what it was and what it is, a quantity typed by hand left as entered and what the new assembly would write said
demos/itemcost.sh          # an item carries its cost (call 196, the bench's step B): "Water heater, 50 gal" set down twice and said to be set down and not priced; priced as "Bought and set", the two follow; the price list prices it from two suppliers side by side; "Set in place" at 4 hr and $85.00/hr; priced as another assembly and back, the hours named when they go; the chest written out is a priced table that comes back to the byte
demos/pricelist.sh         # a price set where it is seen (call 207, the model's half): the price list as rows (`price <file> list`) and one change, `set <item or material, by name> price`, that sets or clears the estimator's price or a named supplier's and says the lines it prices, on how many things, and the job cost before and after: $1,850.00 each makes $3,700.00, a new supplier's $1,790.00 makes $3,580.00; cleared is no price and never $0.00, $0.00 typed is taken and marked, refusals leave the job as it was, four suppliers, a rename, a list over a typed price, and the list written out comes back byte for byte
demos/shapes.sh            # an item's shape as data (call 198, the bench's step C): the 36 in vanity's three blocks printed from the rows of the starter shape table; the starter shapes held to the code they replaced; a shape of the user's own brought in with the chest, an item drawn as it, its blocks worked by hand; the two tables written out and brought into a second job, the same to the byte; an item naming a shape that is not there refused; a job saved before opens as it did; a cost line written min(net_area, 100 SF); and (call 205) a shape changed by hand, in seven steps: the vanity's shape kept as a new shape, a block added and its six figures typed, a figure that leaves the box refused (how far, which way, at which size), a starter shape not changed, a starter's name refused on the way in, a block taken away, the job saved and written out the same to the byte
demos/devices.sh           # appliances and small devices drawn as what they are (call 233, contract 233M): the tool chest is 57 items; the range, refrigerator, dishwasher, washer, dryer, air handler and panelboard, plain boxes before, are drawn as a range, a refrigerator, a dishwasher, a laundry machine, an air handler and a panelboard at the sizes they had; nine items the chest lacked (a duplex receptacle, a switch, a ceiling light, a recessed light, a smoke alarm, a thermostat, a supply register, a return grille, a shower base) are there, Assumed, each size typical; each of the 14 new shapes fills its item's box and reaches all six faces at its size and at half again as wide; a receptacle set on a wall at 18 in to its middle is its plate's size (2 3/4 by 1/2 by 4 1/2 in) and set against the wall, not a clash; the shapes and the items written out and brought into an empty job the same to the byte; the sample whole house and its estimate, clash list and verify-in-field list as they were
demos/cabinet-rules.sh     # a cabinet by rule (call 215, contract 215M): the letters of a code and the number after them make the box, from a table of rules the person owns; in nine steps from an empty job: all 27 starter codes are what their rules make, a code the chest lacks (B42, W3342, T2490, SB42) is made by its rule and said, a width the trade does not stock is made and flagged, a code no rule reads (W33, B, X42) is refused with how to write it, the made boxes written out and brought back, the rules as a table changed (B 21 in deep) and brought back with what was made before left as it was, the job of the starter codes the same to the byte as before, and the rules as a tab of the database after Items
demos/loose-ends.sh        # loose ends at the command line (call 226, contract 226M): a length in a sentence said as a builder says it ("10 ft", "14 in by 8 in") while a quantity on a line is untouched; what a try costs on the sample whole house (a tenth of a second in the release build); the database's reply (the line about how cells are shown once, a tab named as typed); a cabinet rule taken away in its three cases; a height the rule does not stock flagged as a width is; the sample whole house unmoved
demos/database.sh          # "they own their database" (call 223, the command line's half): every table, items, shapes, where the items connect, assemblies and prices by supplier, written out as one workbook (a tab to a table) or a folder (a file to a table) and brought back whole or not at all; in seven steps from an empty job: each tab the table's own cells (and each file its table's bytes), brought into a new job with each tab's count, written out again the same cell for cell and byte for byte, brought into a job that has it all and nothing changes, a tab and a column it does not know named and left alone, one bad row and nothing comes in (the tab, the row and why), and the starter database in one bringing-in the same as the starter tables one by one
demos/connections.sh       # where an item connects (call 211, the bench's step D, the model's side): an item of three connections shown at its sizes in inches; one set down has them, Assumed, naming the item; a pipe ending at one joins it and is no clash, one 3 in short of one is a clash that says so and is refused by connect; the item's height typed, the thing follows and a run left standing off is counted; the thing turned and its connections with it; three refusals; the rows written out and brought into a new job to the byte; the BIM file with three connection points, read back; the sample house byte for byte as before
demos/maker-model.sh       # a maker's model brought in as an item (call 214, contract 214M): five made-up IFC files in demos/maker-model/, each passed by IfcOpenShell as an outside checker; file 1 (a basin in millimetres, no building, no level) is 1 item, 20 x 18 x 8 in, maker and model from the manufacturer's set, its three connections 4 in each side of the middle and at the back, 2 in up, waste at the foot facing down, all Assumed and naming the file, set down with its connections open, the same file again refused by name with the job byte for byte as before; a proxy left out and named, and 1 item with --as fixture; a shape shared by its type (2 of the type, 1 item); a turned body with its sizes Unknown and saying why; no manufacturer's set (Unknown, not said in the model); a fourth point 100 mm behind the body named and not written
demos/maker-shape.sh       # a maker's OBJ or STEP model imported as an item (calls 307 to 317): made-up files in demos/maker-shape/; an OBJ said to be in cm and to stand on y comes in as 30 x 20 x 18 in, each Assumed and naming the file and that the person said the unit; with no unit it comes in Unknown, nothing guessed; a STEP box in mm is 23 5/8 x 19 11/16 x 33 7/16 in, and a part with arcs is read; a file stated in inches is read in inches; where a size could be wrong without a word it is given no size and the reason is said (two units, a flat body, a line not read, quoted with its number) or the file is refused (no --as, a file cut short, a file that is not what its ending says, the same name twice); the saved job is unchanged in form
demos/maker-dwg.sh         # a maker's DWG model imported as an item (call 320): sixteen made-up files in demos/maker-dwg/; a box of 3D faces saved as AutoCAD 2000 in inches comes in as 24 x 18 x 34.5 in, each Assumed and naming the file; millimetres and feet stated are read; no unit stated is Unknown until said; a block is read where it is set and as it is stretched, turned and tilted; lines, circles, texts and notes are left out of the sizes and counted; a sheet for printing is left out; a solid, or a mesh in a 2000 file, leaves the sizes Unknown and says why; a drawing with no body, a file with nothing read and one cut short are refused and the job is untouched
demos/kind.sh              # what a file is (call 242 point 1): `plumbline kind <file> ...` says one line to a file by the one rule the window's Bring in list also calls: a plan (with its measured marks, a picture, a CAD drawing), a scan, a designer's or a maker's model, a price list or a prior estimate by each table's own headings, my database, a field sheet, a job; a file with the wrong ending not read with the reader's reason; no file changed; the five library files print for the lead's ruling
demos/judged-1125.sh       # what the command-line judge of 2026-11-25 found, fixed (call 206): nothing typed on a line lost unsaid when an assembly or an item's pricing changes (a quantity of 7 on a $1,000.00 line: $7,000.00 named); a shape held inside its item's box at the item's own sizes; a model brought into a job with a building (the level at the job's height is the job's, and the living room 614.72 SF to 365.72 SF is named); and the words and refusals of points 4 to 14
demos/judged-1125b.sh      # what the second command-line judge found (2026-11-25), fixed (call 213): an item renamed to a material's name refused and the job as it was; how far a run stands off its connection measured (2 3/8 in, not the 3 in the connection moved), a run carried farther said, a run brought onto its connection said joined; a run over a waste connection named by takeoff and joined, going on 18 in inside, by the clash; connect refused 1/2 in outside, naming the connection; a size typed at the command line saying so, the same size again no check, Known with how sure and where from; a turn said from 0 to 360; lengths written as lengths are (1/2 in, 5 1/2 in, 3 ft 6 in, 3'6"); a connection's size saying it was typed; a model 9 ft above the top of the job's highest level flagged; a lone fixture brought as only its runs; three shapes kept and all three written out; a figure refused on the item first; a block with no thickness or written backwards refused
demos/planw.sh             # the same in the window, on a real scanned sheet and on a vector plan; pictures in demos/captured/plan
demos/wholejobw.sh         # "Whole job" frames what is built (call 349): on the made-up sheet with its scale set, the view stands at the sheet while nothing is built and at the traced room once it is, the wheel still backs out to the sheet, and a job with no sheet is framed as before; pictures in demos/captured/wholejobw
demos/build.sh             # a floor from the outline its walls enclose, rooms and a hip roof, at the command line, with the figures worked by hand
demos/buildw.sh            # the same in the window, traced over the made-up plan with the Floor, Room and Roof tools; pictures in demos/captured/build
tools/fetch-plans.sh       # fetches the public-domain plan set the demonstrations trace (USDA Plan No. 7213) into plans/
demos/d4w.sh               # the same in the window: the sheet's Budget tab, and prices typed on what is selected
demos/d2.sh                # the 3D prototype, driven on a virtual display; pictures in demos/captured/d2
demos/house.sh             # a whole house with its heating, plumbing and wiring, walked round; pictures in demos/captured/house
demos/sweep-money.sh       # what the sweep found wrong in dollars (call 175): siding not bought over stone, base not across a doorway, a thing set against its wall is not a clash, a hole counted once, the BIM file's own word for existing, demolished and new; each against a figure worked by hand
demos/drywall.sh           # drywall bought for both faces of a partition, and gypsum board with its waste in whole sheets (call 143)
demos/slab.sh              # a slab on grade bought by its own thickness: concrete, base, vapor retarder and edge forms (call 145)
demos/taper.sh             # drains on a low-slope roof and the tapered insulation laid out to them (call 139)
demos/receptacles.sh       # the fewest receptacles a room's walls need, by NEC 210.52(A) (call 147)
demos/reno.sh              # a renovation: existing to remain, to demolish, new; the taking down priced (call 148)
demos/renow.sh             # the same renovation marked in the window (call 149)
demos/roomline.sh          # an open plan: a room line parts two rooms with no wall (call 152)
demos/roomlinew.sh         # a room line drawn in the window (call 153)
demos/options.sh           # two or three alternates of one house side by side: rooms, walls, job cost and each one's price, or what the price needs (calls 154, 318)
demos/layoutsw.sh          # alternates saved and compared in the window, each one's price among the rows (calls 156, 161, 318)
demos/cabinets.sh          # a kitchen from the tool chest: a run of cabinet boxes by their codes, and a countertop (call 155)
demos/cabinetsw.sh         # a run of cabinet boxes set in the window (call 156)
demos/lists.sh             # lists by what is built, kept and taken down, and by trade (call 158)
demos/planset.sh           # a plan set on paper: the sheets of a job written out as a PDF (call 168)
demos/bringw.sh            # what people already have, brought in from the window: another trade's model, a supplier's price list, an estimate made before
demos/firstw.sh            # the first job, on a real plan in the public domain: scaled from one dimension and traced in the window
demos/foundw.sh            # foundation work in the window: footings and poured walls given their assemblies, the ground taken away
demos/scanw.sh             # a scan of a house as it stands, brought in from the window and traced over (call 128)
demos/shinglew.sh          # a shingle roof priced whole, in the window
cargo run -p plumbline-app -- job.json    # the model window and the sheet window (every button says its key)
tools/licenses.sh          # every linked crate and its license; fails on a non-permissive one
tools/installs.sh          # the README's install list brings every system library the running window opens
tools/portmap.sh           # the building model accounted for against BIMCraft's source, item by item
cargo run -p plumbline -- sample job.json
cargo run -p plumbline -- house house.json     # the sample whole house
cargo run -p plumbline -- sixteen house.json  # the same house with a made-up price on everything, in all sixteen divisions
cargo run -p plumbline -- takeoff house.json   # its walls, floors and rooms, and each system's runs by size, its fittings and what is joined
cargo run -p plumbline -- clashes house.json   # what is in the same space as what; add --clearance "2 in" for what is closer than that
cargo run -p plumbline -- price job.json       # what the job comes to from its allowances and from its cost lines, and the two compared
cargo run -p plumbline -- show job.json
cargo run -p plumbline -- set job.json parapet-0024 height "30 in" --status Known --source "detail 3/A-501"
```

A length is typed the way the drawing or the tape gives it (`2.5 ft`, `30 in`, `19 1/2"`,
`25' 6 1/2"`) and is kept in that unit. A length with no unit is refused, never read as feet.

## The window

```
cargo run -p plumbline -- new job.json "A job"
cargo run -p plumbline-app -- job.json
```

The window on this branch is part way through being laid out again, and that work is
not finished (STATUS.md, row 5b, says where it stands). What follows is the window as
it is in the tree today. It has not been judged.

The model fills the window. What is on screen with it is a layer of frosted glass
panels floating over it (the scene behind each one, blurred, under a tint), each with
round corners and a shadow:

* **At the top left**: the job's name, which opens the job's menu (Import, Export,
  Save, Save as, Activity log, Shortcuts, Getting started, Smaller and Larger text), Undo and Redo
  once something has been done, and Save, which reads Saved when there is nothing to
  save; under it, while the first job is not done, one line: the next
  step ("Next: Add doors and windows · 3 of 10"), which opens the ten steps.
* **At the top right**: the job's price in the color of how sure it is, what is to
  verify and the dollars riding on it.
* **At the foot, right**: the view's cluster: the level (Levels: each level with its
  switch and height, Add level), Layers (every switch, in Building, Systems and On the
  model, the plans under the tracing with Set scale and Line up; it can be pinned open),
  3D, Plan, Walk, Whole job (brings the whole job back into view), the compass, and View
  (the sun, Tilt on zoom).
* **At the foot**: the tools, in two levels. Wall, Door, Window, Floor, Room and Roof by
  name; "Cabinets and items" and "Systems", which open upward and show the tool last used
  from them (Cabinets, Fixture, Equipment; Duct, Pipe, Conduit, Cable, Fitting, Connect);
  Move and Delete. All items, at the foot of "Cabinets and items", opens the tool chest at
  the left. The number keys 1 to 9 and 0 take the first ten in hand when no tool is in
  hand. With a tool in hand a number is the start of a length (once a line has its start)
  and never another tool: click the tool you want, or press Esc first. Room line is a
  choice in Room's fields.
* **Over the tools**: the sizes of the tool picked, in one strip. They are shown every
  time a tool is picked, filled with what it will place; type over any of them, and
  Enter takes the tool in hand.
* **At the right**: what is selected, when something is: its kind and name, Move, Copy
  and Delete, its key figures, one main button (Measure, or Price it) and rows that open:
  Price, Where it came from, Work.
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
it; press on it and carry it over the floor. While it is in the same space as another
thing it is drawn red and the line across the screen says what it is in and by how
much; let go and it stands there. The whole carry is one Undo.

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
* **Floor** is one click on the level: the floor fills the outline its walls enclose.
  **Room** is a click inside the room, then its name. **Roof** is each corner of its
  outline, then the first again; every side has the pitch typed, and a plane is made a
  gable afterwards with its Gable button.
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
* **Line up**, under Layers as well: click a place on the sheet, then the place on the
  plan it is.
* Then draw over it with the tools above. What is traced is flagged Assumed and says
  which drawing it was traced from. A length typed off a dimension goes that far, to a
  ten-thousandth of a foot.

The job keeps where the plan file is, never the plan itself. If the file changes or
moves, the drawing says so.

At the command line: `plumbline drawing job.json <level> "A-1" --file plans/a-1.pdf`,
`plumbline calibrate job.json <drawing> --from "126,90" --to "666,90" --distance "30 ft"`,
`plumbline drawings job.json`, and `--on <drawing>` on `wall`, `door`, `window`, `room`,
`run` and `place` to give points as places on the page.

## Bring in what you already have

```
plumbline import prices job.json list.xlsx --supplier "Their name" --status Known --source "their list of 3 March"
plumbline export prices job.json prices.csv
plumbline import assemblies job.json assemblies.csv
plumbline import prior job.json last-estimate.csv --status Assumed --source "our estimate of last year"
plumbline compare job.json
plumbline import ifc job.json their-model.ifc --status Assumed --source "the mechanical contractor's model of 3 March"
plumbline import ifc job.json their-model.ifc --status Assumed --source "the mechanical contractor's model of 3 March" --only runs   # another trade's model of the same building: only its runs and what they serve; its walls and floors are not asked for
plumbline import spec job.json sheets/vanity.pdf        # a maker's sheet made into an item to place
plumbline place job.json <level> <item> --at "7,0.875" --status Assumed --source "set by eye"
```

A price list is a CSV file or a workbook with a row of headings: what is priced, what
it is bought by, and the price. The program finds the headings, sets the prices it can,
and lists every row and column it did not use and why. An estimate made before is kept
beside the job and set against it line by line with `compare`; it adds nothing to the
job's price. A model from another trade or a designer (IFC) comes in as levels, walls
with their doors and windows, floors, rooms, ducts, pipes, trays and cables; what the
program has no element for, or cannot read the shape of, is listed with why.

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
and the item goes into the tool chest (Cabinets and items, then All items): click it
there, then click where one stands.

## Send it out

```
plumbline export estimate job.json estimate.xlsx        # a workbook: each amount, the recap and the price are formulas
plumbline export estimate job.json estimate.csv         # the same lines as values
plumbline export supplier job.json to-quote.xlsx        # what to quote, by what is bought; none of our prices
plumbline export subcontractor job.json scope.csv       # the scope classed Subcontract; none of our prices
plumbline export pm job.json for-the-pm.xlsx            # every line with its hours, the budget by class, what is to verify; no markup
plumbline export ifc job.json building.ifc              # the building as an IFC4 model, lengths in feet
plumbline export gltf job.json house.glb  # the house as one file to look at in a browser, on a phone or in any 3D program, in metres: each wall (its openings cut), floor, room, roof plane, run and thing set down a named part coloured by what it is finished in; what it does not carry is said
plumbline export bcf job.json issues.bcfzip [--holes]  # the clashes as an issue list (BCF 2.1) another program opens: each issue names its two things by the ids the IFC file gives them, with a view of the place; --holes adds each hole to cut
```

In the window, **Export** in the job's menu holds eight, one click each: "IFC",
"Estimate (Excel)", "Estimate (CSV)", "Supplier report", "Subcontractor report", "PM
report", "Catalog (CSV)" and "VIF list". The file is written beside the job
under the job's own name (`job.ifc`, `job estimate.xlsx`, ...). glTF and the issue
list (BCF) are written from the command line only.

In the workbook, change a quantity or a price and the amounts, the recap and the price
follow: the formulas are the program's own arithmetic, to the cent. Each lens is the one
estimate with what its reader is not shown left out, and says at its head what that is.
The IFC model carries every value's status and source with it (what is Assumed here is
still said to be Assumed there), and the command lists what a building model has no
place for. A scan of the building (a PLY point cloud, as a phone's LiDAR scanner writes) comes in with `import scan <job> <scan.ply> --level <level>`: it is cut 4 ft above its floor into a sheet under that level, to scale and in the scan's own place, to trace over as any sheet is; it is taken as metres with z up unless `--units ft` or `--up y` says otherwise, and everything from it is Assumed. An estimate written as CSV reads back in with `import prior`. `estimate <job> by-item` reads the estimate as an estimator writes it: each item once, with how many places it is in, under its division. What is to verify in the field goes out as a sheet to print with `export vif <job> <out.xlsx or out.csv>`, or Field list under Write out in the window.

## Assemblies, and pricing

An assembly is everything priced on one thing: a wall's framing, sheathing, siding,
gypsum board and paint, each line in its own division. The program ships with a
starter set, 42 assemblies and 202 lines for a house's footings, walls, floors, rooms,
roofs, doors, windows, beams and posts, runs and what is set down, with a line in
every one of the sixteen divisions and **no prices**: those are yours. Twenty-nine of
its lines are labor (framing a wall, hanging siding, setting a window), each with
**no production rate and no wage**: on the sheet such a line reads
"Rate not entered"; click that and type how fast your crew does it (`40 SF/hr`, or
`0.5 hr/EA`), then its price by the hour.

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

    cargo run -p plumbline -- import assemblies job.json starter     # the starter set
    cargo run -p plumbline -- apply job.json wall-0004 "Exterior wall, 2x6, lap siding" --source "the plans"
    cargo run -p plumbline -- apply job.json wall-0004 "Exterior wall, 2x6, brick veneer" --source "the plans" --change
    cargo run -p plumbline -- estimate job.json                      # the sheet, the recap, and the cost by division

## The house, dressed

In 3D the house is drawn in what the estimate prices on it. Price "Brick veneer, red"
on a wall and its outside face is red brick; "Cedar lap siding" and it is lap siding;
"Stone veneer wainscot, 3 ft" and the bottom 3 ft is stone. A roof plane takes its
roofing the same way (asphalt shingles, standing seam, slate, tile, shakes), a
window how it operates and whether its lites are divided ("double-hung, 6 over 6,
black"), a door how it is built ("six panel"). A wall with nothing priced on it that
names a cladding is drawn bare: that is a wall nobody has priced the siding for.
Click anything and its Finish says what it is dressed in and which line says so.

    cargo run -p plumbline -- finishes job.json   # the same reading, written out

**A trade at a time.** The same rule goes under the finish. Switch Finishes off and
the siding, the stone and the casing come off: a wall with a weather barrier priced
on it ("Sheathing and weather barrier", "house wrap", "Tyvek") is drawn in its
barrier, and an opening with "Flashing and sealant" priced on it has its flashing
round it. Switch Framing on and each wall with a framing line ("Wall framing, 2x6 at
16 in") is drawn as its frame: plates, studs on their centres, and a header, jacks,
kings, sill and cripples at each opening. A room with base priced on it has its base
drawn at the foot of its walls. Switch Ground off and what is under it is seen:
strip footings and the foundation walls on them, drawn with `plumbline footing` and
`plumbline wall` on a level under the first floor. Nothing is drawn that no line
prices, and no switch changes a figure.

A line is read by what it is, not by a word in it: "Stone sill at windows" is a sill
and dresses nothing, "Lap siding with brick mold casing" is lap siding, and
"Roofing, standing seam, charcoal" is standing seam. Two finishes priced on one
thing: the first is drawn and the second is said, not dropped.

## What is left to verify

```
plumbline vif job.json
```

The verify-in-field list: every thing with a value that can be measured or checked on
site and is not Known, and every clash that rests on one, with the dollars of the
estimate riding on each, largest first. In the window it is the sheet's **VIF
list** tab, and the price at the top right says how many there are and their cost
impact; a click on
a row selects the thing in the model window, where its values say Measure or Check.

## Measure on site

```
plumbline measure job.json level-0002 "level height" "8' 10 1/2\"" --source "JM with the laser"
plumbline measure job.json duct-0011 "height above its level" "7' 10 3/4\"" --to bottom --source "JM with the laser"
plumbline measure job.json duct-0011 "line on the plan" same --source "JM on site"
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

Everything drawn in the window is flagged Assumed and says it was drawn there. At the
command line the same verbs take a status and a source: `plumbline floor job.json
<level> <floor type> --walls --status Assumed --source "..."`, `plumbline room job.json
<level> "name" --at "6,8" --status Assumed --source "..."`.

`refs/` is for the owner's reference estimates. Git ignores it. Nothing in it is ever committed.

Licensed under either of Apache License 2.0 or the MIT license, at your option.
