# Window pictures read by seat, on 92bd5591 (2026-12-25, evening)

Three Sonnet runners on clean clones of the tip, each given five or six
window demonstrations to run through `tools/window-run.sh` and to read
from named seats. They pushed nothing; their reports are filed here as
they arrived. What is decided about them is a call.

All three: the README's install (apt line, rustup line, `cargo build`)
worked as written; first build 13 min 30 s to 13 min 48 s on 4 cores
(the README says about 15). One warning, an import used only by a test
in `crates/app/src/map.rs`: mended the same evening.

## Runner A: startw foundw tradesw sheetsw moneyw

All five PASS on the first run (14, 4, 16, 16 and 6 min). Also run from
the README: the window on a new job stayed up 90 s with no panic; the
sample-house verbs ran. Not run: `tools/check.sh`, `cargo test`.

### startw
1. ESTIMATOR: the price bar reads "15 VIF, $21,232.65 cost impact",
   which is the whole job cost: reads as every dollar in question.
   `startw/opened/01-model.png`
2. ESTIMATOR: "Bought whole 11 materials sold whole; not in the price
   $622.81", then "Wall sheathing 31 sheet, 30.375 worked out $13.37":
   $13.37 reads as the cost of 31 sheets. `startw/opened/02-sheet.png`
3. BUILDER (first time): four walls drawn and the sheet is a long run of
   "Extension: ... of wall 1 is Unknown / its material has no price",
   Open items 78; the header says "82 values known, 274 assumed, 127
   unknown". "Values" is a data word; the wall table is buried above a
   list of faults. `startw/03-sheet.png`, `04-sheet.png`
4. ESTIMATOR: "Imported the price list: 128 prices read, 130 set on the
   job": more set than read, no reason given. `startw/opened/01-model.png`
5. ROOFER/SIDING, HOMEOWNER: on pressing 3D the walls are flat white
   with no lap siding to be seen; after Whole job the courses are very
   faint and the open-topped box, seen low, shades like a low hip roof
   that is not there. `startw/06-model.png`, `07-model.png`

Quiet, with room: yes. Words: "values"; "Extension: X of wall 1 is
Unknown" reads as a machine's.

### foundw
1. CONCRETE: on Takeoff, "Footings, 4 ... 7.00 CY" sits in the column
   headed NET, ONE SIDE under wall SF: a volume under an area's heading.
   `foundw/02-sheet.png`, `05-sheet.png`
2. CONCRETE/HOMEOWNER: as opened the whole foundation is a faint white
   rectangle on the ground; nothing says it is below grade or how to
   see it. `foundw/01-model.png`
3. BUILDER: a foundation-only job says "Next: Add doors and windows";
   the count reads 4 of 10 saved and 3 of 10 once something changes
   (Save is one of the steps): looks like going backwards.
4. ESTIMATOR: quantities to four places (66.6667 SF, 2.0576 CY) and
   "Concrete 7 CY, 6.3086 worked out" under "Bought whole", with no
   plain order quantity on the footing's own panel.
5. ESTIMATOR: the price bar "7 things not priced 5 lines not priced":
   "things" and "lines" side by side, no telling them apart.

Quiet, with room: yes; the footing's panel is long and dense.

### tradesw
1. ELECTRICIAN: the Electrical view is ten tags, most "power, size not
   known" / "lighting, size not known", over faint thin purple lines;
   no panel, circuits or devices can be made out. `layers/09-model.png`
2. PLUMBER/HVAC: clash marks are drawn on top of the finished siding and
   roof, labelled only "two pipes", "duct and pipe", crosses stacked on
   one another; no depth, no room. (The script's comment at line 181
   still says each says its room; check 16 asserts it does not: a stale
   comment.) `layers/16-model.png`
3. PLUMBER: on the list, "Water closet (water closet 1) and soil stack
   ... outside any room"; the Location column's "(E, N, UP)" figures are
   no use on site. `layers/17-sheet.png`
4. PLUMBER/HVAC: in the see-through view the pipes nearly vanish under
   their tags (three "1 in cold water" stacked); duct shadows on the
   ground through the house read as ducts lying in the yard.
5. FRAMER: the framing view is one dense mass of studs, walls not
   separable; only the LVL and posts are tagged; "joists: direction not
   said" reads as a machine's. `layers/10-model.png`

Also: with one level in, the supply and return risers stand in the air
above the walls with no cut mark; "Finishes off" shows plain pale walls
a roofer cannot read as barrier or flashing. Words: "Architectural";
"Mechanical" beside "HVAC", "Sanitary" beside "waste".

### sheetsw
1. BUILDER (first time): one thing, several names: the dock's "Cabinets
   and items", the panel's "Tool chest", its button "New item", its text
   "Import the Sample catalog", Export's "Catalog (CSV)".
2. BUILDER: with Move up, the thing picked is a small unnamed blue mark
   off the house; the card says "Click a point on it" without saying
   what it is.
3. ESTIMATOR: at the largest lettering the sheet's header cuts the job
   name to "Sample w" and "3,575 values known" breaks over three lines.
4. HOMEOWNER: the View panel's "Sun" is a bare word with no switch or
   value.
5. BUILDER: Export offers both "IFC" and "3D file" with nothing to tell
   them apart.

At 1366 with the largest lettering the open panels cover much of the
house. Words: "Activity log", "3D file", "Orbit", "Pan".

### moneyw
1. ESTIMATOR: the VIF list shows $71.55 on "Main roof" and again $71.55
   on "plane 1"; a reader adds $143.10. `money/01-sheet.png`
2. ESTIMATOR: the labor line "Hang the board" files under "No division",
   unit cost "Not priced" with no $/hr asked. `money/04-sheet.png`
3. ROOFER/FRAMER: after the eave is measured 9 ft 2 in the roof lifts
   off walls still 9 ft, leaving a dark gap under the eave with nothing
   saying the walls are now short. `money/02-model.png`
4. BUILDER: the wall panel's "quantity ÷ factor" for hours: the row
   above calls it Production rate.
5. ESTIMATOR: the markup warning ends "If 20.00 % was meant, enter it
   again": enter what again is unclear.

Also: the recap's "No line items in General Requirements, ..." repeats
the By division table under it. Words: "factor", "solved again".
