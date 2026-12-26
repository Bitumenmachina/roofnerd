# The sixteen divisions: what the program has for each

For whoever builds next, and for a harness given one division (DECISIONS.md calls 75 and
76). One place to start from for each trade: what the made-up whole house prices in it
(`buildos sixteen`), what is drawn in the model for it, and what the program knows of
it and where that comes from. Every figure and name here is made up; an estimator's own
prices and knowledge live on his machine and never in this repository.

The lists below were read off the program on 2026-11-13 (`buildos sixteen`, then
`export estimate`; and `import assemblies <job> starter`, then `export assemblies`):
they are a picture of that day and are taken again the same way when either changes.
The starter assemblies' lists were taken again on 2026-11-16, when eighteen labor
lines were added to them (DECISIONS.md call 92): a labor line is in hours and has no
wage in it, as a material line has no price. Since contract 464L fifty-six of the sixty-one
carry a production rate, Assumed, from a page of a published guide named on the row. They were taken
again on 2026-12-19, row for row from `library/sixteen-divisions.csv` (241 rows, 43
assemblies), when the finish trades' labor and the ceilings' own rows were added
(DECISIONS.md call 410 point 5 (b), contract 410B): one line here for each row of the
library, under the division the row names. The same day, contract 410C (call 410 point 5
(c)) brought them to 291 rows and 45 assemblies: a ridge board and framed hips, waste on
the floors and the 4 in slab's concrete, and beside the board what a finisher buys
(compound, tape, screws, primer), with tile's thinset and grout and the paper under
hardwood; each rate Assumed and sourced on its row to the maker's or the code's page.
On 2026-12-20 contract 410D brought them to 298 rows and 47 assemblies: "Ceiling under a
roof" (ceiling joists, blown attic insulation by the bag at a maker's R-49 coverage, and
two labor rows) and "Roof edges and flashing" (drip edge, ice barrier and pipe boots on a
whole roof, the first two bought as the whole shingle roof buys them); the 4 in slab's
gravel and concrete bought whole once on the job, not on the line; 10 % waste on a roof
plane's sheathing.

How high a panelboard, a receptacle, a switch and a thermostat hang when nobody says is a table too: the database's last tab,
"Mounting heights" (contract 493H).

The divisions are MasterFormat 1995's sixteen (DECISIONS.md call 57). Nothing can yet
take one division out of a job and put it back: that is PROPOSALS.md 21, not built.

## Division 1. General Requirements

**Priced on the made-up whole house:** 4 lines.

- Superintendent, days on site, by the hr
- Building permit, by the EA
- Temporary power and toilets, by the EA
- Final cleaning, by the EA

**In the model:** Nothing: these are lines on the job.

**In the starter assemblies the program ships with** (no prices in them; `buildos import assemblies <job> starter`):

- "Building permit", in the assembly "General conditions" (goes on a job): general conditions, by `1`
- "Temporary power and toilets", in the assembly "General conditions" (goes on a job): general conditions, by `1`
- "Dumpsters", in the assembly "General conditions" (goes on a job): general conditions, by `1`
- "Final cleaning", in the assembly "General conditions" (goes on a job): general conditions, by `1`
- "Protect the floors, both sides", in the assembly "Take down a partition" (goes on a wall): general conditions, by `2 * plan_length * strip` (strip = 4 ft, Assumed)
- "Dust barrier", in the assembly "Take down a partition" (goes on a wall): general conditions, by `barrier * height` (barrier = unknown ft, Unknown)

## Division 2. Site Construction

**Priced on the made-up whole house:** 3 lines.

- Site clearing and grading, by the EA
- Driveway and walks, by the EA
- Excavation and gravel base, by the SF

**In the model:** The ground (a plain plane with a switch). No grading, paving or utilities are drawn.

**In the starter assemblies the program ships with** (no prices in them; `buildos import assemblies <job> starter`):

- "Excavation and grading", in the assembly "Slab on grade, 4 in" (goes on a floor): subcontract, by `plan_area`
- "Gravel base, 4 in", in the assembly "Slab on grade, 4 in" (goes on a floor): material, by `plan_area`, ordered by the CY at 81 SF/CY (a share, Known; bought whole once on the job, contract 410D), made of "Gravel base, 4 in"
- "Trench for the footing", in the assembly "Strip footing, formed, two #4 bars" (goes on a footing): subcontract, by `plan_length`
- "Foundation drain, perforated pipe in gravel", in the assembly "Basement wall, poured concrete, with a drain" (goes on a wall): subcontract, by `plan_length` (IRC R405.1: where the wall retains earth and encloses habitable or usable space below grade)
- "Excavation and grading", in the assembly "Slab on grade, by its thickness" (goes on a floor): subcontract, by `plan_area`
- "Base course, gravel", in the assembly "Slab on grade, by its thickness" (goes on a floor): material, by `plan_area * base`, made of "Gravel" (base = 4 in, Assumed)
- "Take down the partition", in the assembly "Take down a partition" (goes on a wall): subcontract, by `face_area`
- "Haul off and dump", in the assembly "Take down a partition" (goes on a wall): subcontract, by `net_area * thickness * swell` (swell = 1.5, Assumed)
- "Shore the floor above", in the assembly "Take down a partition" (goes on a wall): labor, by `plan_length`, in hours, with no production rate in it, off until it is turned on

## Division 3. Concrete

**Priced on the made-up whole house:** 9 lines.

- Concrete slab on grade, 4 in, by the SF
- Concrete footing, in place, by the CY (4 lines)
- Foundation wall, 8 in concrete, formed and placed, by the SF (4 lines)

**In the model:** Strip footings (a kind of their own, `Kind::Footing`) and foundation walls as walls on a level under the first floor; the slab is the first floor's floor. A wall priced as concrete is drawn as concrete. Ground switch under Layers.

**What the program knows, and where from:** Footing concrete is length x width x depth / 27 CY (call 70); where one footing stops on the run of another (a T, a cross), the part inside the other is taken off (J20-1, J21-1 to -4, closed). A wall knows its thickness and a floor its thickness and perimeter, and a line's formula can come out in CY (`net_area * thickness`, call 130), worked from each figure as it was worked out rather than as written to four places (call 133). The starter library takes off strip footings, foundation walls and basement walls with forms, concrete, bars, anchor bolts, dampproofing and a drain (call 132), each code rule on its line as Assumed with its 2021 IRC section; `demos/foundation.sh` checks every figure against one worked by hand. Quantities are still rounded to four places before pricing (J20-3; Q29 is Patrick's). **Not yet:** pad or stepped footings, corner bars, laps counted splice by splice, excavation by the CY (the model has no grade). **A slab by its own thickness** (call 145): "Slab on grade, by its thickness" buys its concrete (`plan_area * thickness`, 5 % over), its gravel base (`plan_area * base`, 4 in by 2021 IRC R506.2.2), a 10 mil vapor retarder (R506.2.3, 10 % for the laps) and its edge forms (`perimeter * thickness`) from the floor's own figures; the older "Slab on grade, 4 in" buys 4 in whatever the floor is, and is kept for the jobs priced with it; `demos/slab.sh`.

**In the starter assemblies the program ships with** (no prices in them; `buildos import assemblies <job> starter`):

- "Vapor barrier under the slab", in the assembly "Slab on grade, 4 in" (goes on a floor): material, by `plan_area`, ordered by the roll at 2940 SF/roll (a share, Assumed), made of "Vapor barrier"
- "Welded wire reinforcing", in the assembly "Slab on grade, 4 in" (goes on a floor): material, by `plan_area`, made of "Welded wire reinforcing"
- "Concrete, 4 in slab", in the assembly "Slab on grade, 4 in" (goes on a floor): material, by `plan_area`, 5 % waste, ordered by the CY at 81 SF/CY (a share, Known; bought whole once on the job, contract 410D), made of "Concrete, 4 in slab"
- "Place and finish concrete", in the assembly "Slab on grade, 4 in" (goes on a floor): subcontract, by `plan_area`
- "Footing forms, both sides", in the assembly "Strip footing, formed, two #4 bars" (goes on a footing): subcontract, by `2 * plan_length * depth`
- "Footing concrete", in the assembly "Strip footing, formed, two #4 bars" (goes on a footing): material, by `volume`, 5 % waste, made of "Concrete"
- "Footing bars, #4, continuous", in the assembly "Strip footing, formed, two #4 bars" (goes on a footing): material, by `bars * plan_length`, 12.5 % waste, ordered by the lb at 0.668 lb/LF (a share, Known), made of "Bar, #4" (bars = 2, Assumed)
- "Place the footing concrete", in the assembly "Strip footing, formed, two #4 bars" (goes on a footing): labor, by `volume`, in hours, at 2.5 CY/hr, Assumed
- "Wall forms, both faces", in the assembly "Foundation wall, poured concrete" (goes on a wall): subcontract, by `2 * face_area`
- "Wall concrete", in the assembly "Foundation wall, poured concrete" (goes on a wall): material, by `net_area * thickness`, 5 % waste, made of "Concrete"
- "Horizontal bars, #4", in the assembly "Foundation wall, poured concrete" (goes on a wall): material, by `rows * plan_length`, 12.5 % waste, ordered by the lb at 0.668 lb/LF (a share, Known), made of "Bar, #4" (rows = 2, Assumed)
- "Vertical bars, #4", in the assembly "Foundation wall, poured concrete" (goes on a wall): material, by `(plan_length / spacing + 1) * height`, ordered by the lb at 0.668 lb/LF (a share, Known), made of "Bar, #4" (spacing = 48 in, Assumed)
- "Anchor bolts, 1/2 in, with nut and washer", in the assembly "Foundation wall, poured concrete" (goes on a wall): material, by `(plan_length - 2 * end) / spacing + 1`, made of "Anchor bolt, 1/2 in, with nut and washer" (end = 12 in, Assumed; spacing = 6 ft, Assumed)
- "Place the wall concrete", in the assembly "Foundation wall, poured concrete" (goes on a wall): labor, by `net_area * thickness`, in hours, at 2.5 CY/hr, Assumed
- "Wall forms, both faces", in the assembly "Basement wall, poured concrete, with a drain" (goes on a wall): subcontract, by `2 * face_area`
- "Wall concrete", in the assembly "Basement wall, poured concrete, with a drain" (goes on a wall): material, by `net_area * thickness`, 5 % waste, made of "Concrete"
- "Horizontal bars, #4", in the assembly "Basement wall, poured concrete, with a drain" (goes on a wall): material, by `rows * plan_length`, 12.5 % waste, ordered by the lb at 0.668 lb/LF (a share, Known), made of "Bar, #4" (rows = 2, Assumed)
- "Vertical bars, #4", in the assembly "Basement wall, poured concrete, with a drain" (goes on a wall): material, by `(plan_length / spacing + 1) * height`, ordered by the lb at 0.668 lb/LF (a share, Known), made of "Bar, #4" (spacing = 48 in, Assumed)
- "Anchor bolts, 1/2 in, with nut and washer", in the assembly "Basement wall, poured concrete, with a drain" (goes on a wall): material, by `(plan_length - 2 * end) / spacing + 1`, made of "Anchor bolt, 1/2 in, with nut and washer" (end = 12 in, Assumed; spacing = 6 ft, Assumed)
- "Place the wall concrete", in the assembly "Basement wall, poured concrete, with a drain" (goes on a wall): labor, by `net_area * thickness`, in hours, at 2.5 CY/hr, Assumed
- "Welded wire reinforcing", in the assembly "Slab on grade, by its thickness" (goes on a floor): material, by `plan_area`, made of "Welded wire reinforcing"
- "Slab edge forms", in the assembly "Slab on grade, by its thickness" (goes on a floor): subcontract, by `perimeter * thickness`
- "Slab concrete", in the assembly "Slab on grade, by its thickness" (goes on a floor): material, by `plan_area * thickness`, 5 % waste, made of "Concrete"
- "Place and finish the slab", in the assembly "Slab on grade, by its thickness" (goes on a floor): subcontract, by `plan_area`
- "Pad concrete", in the assembly "Pad footing, formed" (goes on a pad footing): material, by `volume`, made of "Concrete" (call 164)
- "Pad forms", in the assembly "Pad footing, formed" (goes on a pad footing): subcontract, by `form_area`
- "Place the pad concrete", in the assembly "Pad footing, formed" (goes on a pad footing): labor, by `volume`, in hours, at 2.5 CY/hr, Assumed

## Division 4. Masonry

**Priced on the made-up whole house:** 4 lines.

- Stone veneer wainscot, 3 ft, by the LF (4 lines)

**In the model:** Brick, stone and stucco as a wall's cladding or wainscot, read from what is priced on the wall (`finish.rs`, `dress.rs`).

**In the starter assemblies the program ships with** (no prices in them; `buildos import assemblies <job> starter`):

- "Stone veneer wainscot, 3 ft", in the assembly "Exterior wall, 2x6, lap siding over a stone wainscot" (goes on a wall): subcontract, by `net_length`
- "Brick veneer", in the assembly "Exterior wall, 2x6, brick veneer" (goes on a wall): subcontract, by `net_area + gable_area`
- "Brick ties and flashing", in the assembly "Exterior wall, 2x6, brick veneer" (goes on a wall): material, by `net_area + gable_area`

## Division 5. Metals

**Priced on the made-up whole house:** 1 line.

- Steel ridge beam, by the LF

**In the model:** Nothing of its own: the ridge beam is a line on the ridge.

**In the starter assemblies the program ships with** (no prices in them; `buildos import assemblies <job> starter`):

- "Steel ridge beam", in the assembly "Ridge, steel beam and cap" (goes on a ridge): material, by `true_length`, made of "Steel ridge beam"

## Division 6. Wood and Plastics

**Priced on the made-up whole house:** 41 lines.

- Wall framing, 2x6 at 16 in, by the SF (8 lines)
- Partition framing, 2x4 at 16 in, by the SF (8 lines)
- Casing and trim, by the EA (9 lines)
- Fascia and soffit on an eave, rake fascia and rake soffit on a rake, corner boards on a wall that has lap siding, exterior casing on a window and an entry door (call 185; starter lines, by the LF or the SF, each by a figure the model works out from what is drawn: `overhang`, `corner_board_length`, `casing_length`; no price)
- Base and trim, by the LF (10 lines)
- Cabinets and countertops, by the EA
- Floor framing and subfloor, by the SF
- Roof sheathing, by the SF (4 lines)

**In the model:** Framing: each wall with a framing line as its frame (plates, studs, kings, jacks, headers, sills, cripples), behind the Framing switch. Interior woodwork: base along the walls of each room with base priced, cut at doors. Exterior casing and corner boards with the finishes.

**What the program knows, and where from:** Lumber's dressed sizes are the American Softwood Lumber Standard's (a 2x6 is 1 1/2 x 5 1/2 in). The frame's layout is BIMCraft's `timber.rs` and the IRC's R602.3 and R602.7. Two rules of thumb, said where used: a header's depth by its span (2x6 to 4 ft, 2x8 to 6 ft, 2x10 to 8 ft, 2x12 beyond), and the bottom plate laid whole under a door. Framing is priced by the SF of wall, not by the stud. Base is 5 1/4 in by 5/8 in as drawn, a drawing size; priced by the LF of room perimeter.

**In the starter assemblies the program ships with** (no prices in them; `buildos import assemblies <job> starter`):

- "Subfloor", in the assembly "Framed floor" (goes on a floor): material, by `plan_area`, 5 % waste (Assumed, contract 452B2), ordered by the sheet at 32 SF/sheet (whole ones, Known), made of "Subfloor"
- "Floor joists, 2x10 at 16 in", in the assembly "Framed floor" (goes on a floor): material, by `joists`, made of "Joist, 2x10" (call 165: counted across the floor by the framer's rule, the way they run Assumed until said; blocking, hangers and doubled members are not in the count)
- "Rim joist", in the assembly "Framed floor" (goes on a floor): material, by `rim_length`, made of "Rim joist"
- "Frame the floor and lay the subfloor", in the assembly "Framed floor" (goes on a floor): labor, by `plan_area`, in hours, at 21 SF/hr, Assumed
- "Ceiling joists, 2x8 at 16 in", in the assembly "Ceiling under a roof" (goes on a floor): material, by `joists`, made of "Joist, 2x8" (counted as a framed floor's joists are; no subfloor, no rim)
- "Frame the ceiling", in the assembly "Ceiling under a roof" (goes on a floor): labor, by `plan_area`, in hours, at 40 SF/hr, Assumed
- "Studs, 2x6 at 16 in", in the assembly "Exterior wall, 2x6, lap siding" (goes on a wall): material, by `studs`, 10 % waste, made of "Stud, 2x6"
- "Plates, 2x6", in the assembly "Exterior wall, 2x6, lap siding" (goes on a wall): material, by `plate_length`, 10 % waste, ordered by the piece at 16 LF/piece (whole ones, Assumed), made of "Plate, 2x6"
- "Headers, two plies", in the assembly "Exterior wall, 2x6, lap siding" (goes on a wall): material, by `2 * header_length`, made of "Header"
- "Rough sills, 2x6", in the assembly "Exterior wall, 2x6, lap siding" (goes on a wall): material, by `sill_length`, made of "Sill, 2x6"
- "Wall sheathing", in the assembly "Exterior wall, 2x6, lap siding" (goes on a wall): material, by `face_area + gable_area`, 5 % waste (Assumed, contract 452B2), ordered by the sheet at 32 SF/sheet (whole ones, Known), made of "Wall sheathing"
- "Corner boards", in the assembly "Exterior wall, 2x6, lap siding" (goes on a wall): material, by `corner_board_length`, made of "Corner board"
- "Frame and sheathe the wall", in the assembly "Exterior wall, 2x6, lap siding" (goes on a wall): labor, by `face_area`, in hours, at 15 SF/hr, Assumed
- "Studs, 2x6 at 16 in", in the assembly "Exterior wall, 2x6, lap siding over a stone wainscot" (goes on a wall): material, by `studs`, 10 % waste, made of "Stud, 2x6"
- "Plates, 2x6", in the assembly "Exterior wall, 2x6, lap siding over a stone wainscot" (goes on a wall): material, by `plate_length`, 10 % waste, ordered by the piece at 16 LF/piece (whole ones, Assumed), made of "Plate, 2x6"
- "Headers, two plies", in the assembly "Exterior wall, 2x6, lap siding over a stone wainscot" (goes on a wall): material, by `2 * header_length`, made of "Header"
- "Rough sills, 2x6", in the assembly "Exterior wall, 2x6, lap siding over a stone wainscot" (goes on a wall): material, by `sill_length`, made of "Sill, 2x6"
- "Wall sheathing", in the assembly "Exterior wall, 2x6, lap siding over a stone wainscot" (goes on a wall): material, by `face_area + gable_area`, 5 % waste (Assumed, contract 452B2), ordered by the sheet at 32 SF/sheet (whole ones, Known), made of "Wall sheathing"
- "Corner boards", in the assembly "Exterior wall, 2x6, lap siding over a stone wainscot" (goes on a wall): material, by `corner_board_length_above_wainscot`, made of "Corner board" (wainscot = 3 ft, Assumed)
- "Frame and sheathe the wall", in the assembly "Exterior wall, 2x6, lap siding over a stone wainscot" (goes on a wall): labor, by `face_area`, in hours, at 15 SF/hr, Assumed
- "Studs, 2x6 at 16 in", in the assembly "Exterior wall, 2x6, brick veneer" (goes on a wall): material, by `studs`, 10 % waste, made of "Stud, 2x6"
- "Plates, 2x6", in the assembly "Exterior wall, 2x6, brick veneer" (goes on a wall): material, by `plate_length`, 10 % waste, ordered by the piece at 16 LF/piece (whole ones, Assumed), made of "Plate, 2x6"
- "Headers, two plies", in the assembly "Exterior wall, 2x6, brick veneer" (goes on a wall): material, by `2 * header_length`, made of "Header"
- "Rough sills, 2x6", in the assembly "Exterior wall, 2x6, brick veneer" (goes on a wall): material, by `sill_length`, made of "Sill, 2x6"
- "Wall sheathing", in the assembly "Exterior wall, 2x6, brick veneer" (goes on a wall): material, by `face_area + gable_area`, 5 % waste (Assumed, contract 452B2), ordered by the sheet at 32 SF/sheet (whole ones, Known), made of "Wall sheathing"
- "Frame and sheathe the wall", in the assembly "Exterior wall, 2x6, brick veneer" (goes on a wall): labor, by `face_area`, in hours, at 15 SF/hr, Assumed
- "Studs, 2x6 at 16 in", in the assembly "Exterior wall, 2x6, stucco" (goes on a wall): material, by `studs`, 10 % waste, made of "Stud, 2x6"
- "Plates, 2x6", in the assembly "Exterior wall, 2x6, stucco" (goes on a wall): material, by `plate_length`, 10 % waste, ordered by the piece at 16 LF/piece (whole ones, Assumed), made of "Plate, 2x6"
- "Headers, two plies", in the assembly "Exterior wall, 2x6, stucco" (goes on a wall): material, by `2 * header_length`, made of "Header"
- "Rough sills, 2x6", in the assembly "Exterior wall, 2x6, stucco" (goes on a wall): material, by `sill_length`, made of "Sill, 2x6"
- "Wall sheathing", in the assembly "Exterior wall, 2x6, stucco" (goes on a wall): material, by `face_area + gable_area`, 5 % waste (Assumed, contract 452B2), ordered by the sheet at 32 SF/sheet (whole ones, Known), made of "Wall sheathing"
- "Frame and sheathe the wall", in the assembly "Exterior wall, 2x6, stucco" (goes on a wall): labor, by `face_area`, in hours, at 15 SF/hr, Assumed
- "Studs, 2x4 at 16 in", in the assembly "Interior partition, 2x4" (goes on a wall): material, by `studs`, 10 % waste, made of "Stud, 2x4"
- "Plates, 2x4", in the assembly "Interior partition, 2x4" (goes on a wall): material, by `plate_length`, 10 % waste, ordered by the piece at 16 LF/piece (whole ones, Assumed), made of "Plate, 2x4"
- "Headers, two plies", in the assembly "Interior partition, 2x4" (goes on a wall): material, by `2 * header_length`, made of "Header"
- "Rough sills, 2x4", in the assembly "Interior partition, 2x4" (goes on a wall): material, by `sill_length`, made of "Sill, 2x4"
- "Frame the partition", in the assembly "Interior partition, 2x4" (goes on a wall): labor, by `face_area`, in hours, at 30 SF/hr, Assumed
- "Studs, 2x6 at 16 in", in the assembly "Interior partition, 2x6" (goes on a wall): material, by `studs`, 10 % waste, made of "Stud, 2x6"
- "Plates, 2x6", in the assembly "Interior partition, 2x6" (goes on a wall): material, by `plate_length`, 10 % waste, ordered by the piece at 16 LF/piece (whole ones, Assumed), made of "Plate, 2x6"
- "Headers, two plies", in the assembly "Interior partition, 2x6" (goes on a wall): material, by `2 * header_length`, made of "Header"
- "Rough sills, 2x6", in the assembly "Interior partition, 2x6" (goes on a wall): material, by `sill_length`, made of "Sill, 2x6"
- "Frame the partition", in the assembly "Interior partition, 2x6" (goes on a wall): labor, by `face_area`, in hours, at 20 SF/hr, Assumed
- "Base and trim", in the assembly "Room, hardwood floor" (goes on a room): material, by `base_run`
- "Install base and trim", in the assembly "Room, hardwood floor" (goes on a room): labor, by `base_run`, in hours, at 14 LF/hr, Assumed
- "Base and trim", in the assembly "Bath, tile floor" (goes on a room): material, by `base_run`
- "Install base and trim", in the assembly "Bath, tile floor" (goes on a room): labor, by `base_run`, in hours, at 14 LF/hr, Assumed
- "Base and trim", in the assembly "Kitchen" (goes on a room): material, by `base_run`
- "Install base and trim", in the assembly "Kitchen" (goes on a room): labor, by `base_run`, in hours, at 14 LF/hr, Assumed
- "Set the cabinets and tops", in the assembly "Kitchen" (goes on a room): labor, by `1`, in hours, with no production rate in it
- "Base and trim", in the assembly "Laundry or utility room" (goes on a room): material, by `base_run`
- "Install base and trim", in the assembly "Laundry or utility room" (goes on a room): labor, by `base_run`, in hours, at 14 LF/hr, Assumed
- "Roof sheathing", in the assembly "Asphalt shingle roof" (goes on a roof plane): material, by `surface_area`, 10 % waste (Assumed: cuts at the hips and valleys, contract 410D), ordered by the sheet at 32 SF/sheet (a share, Known; bought whole once on the job), made of "Roof sheathing"
- "Sheathe the roof", in the assembly "Asphalt shingle roof" (goes on a roof plane): labor, by `surface_area`, in hours, at 50 SF/hr, Assumed
- "Roof sheathing", in the assembly "Standing seam roof" (goes on a roof plane): material, by `surface_area`, 10 % waste (Assumed: cuts at the hips and valleys, contract 410D), ordered by the sheet at 32 SF/sheet (a share, Known; bought whole once on the job), made of "Roof sheathing"
- "Sheathe the roof", in the assembly "Standing seam roof" (goes on a roof plane): labor, by `surface_area`, in hours, at 50 SF/hr, Assumed
- "Ridge board, 2x10", in the assembly "Ridge, board and cap" (goes on a ridge): material, by `true_length`, made of "Ridge board, 2x10" (the 2x10 is Assumed: IRC R802.3, read in an extract, asks a ridge board not less in depth than the cut end of the rafter; the row has no cell to say it)
- "Hip rafter, 2x10", in the assembly "Hip, rafter and cap" (goes on a hip): material, by `true_length`, made of "Hip rafter, 2x10" (the 2x10 is Assumed, by the same sentence of IRC R802.3)
- "Fascia", in the assembly "Gutter" (goes on an eave): material, by `true_length`, made of "Fascia"
- "Soffit", in the assembly "Gutter" (goes on an eave): material, by `true_length * overhang`, made of "Soffit"
- "Rake fascia", in the assembly "Rake trim" (goes on a rake): material, by `true_length`, made of "Fascia"
- "Rake soffit", in the assembly "Rake trim" (goes on a rake): material, by `true_length * overhang`, made of "Soffit"
- "Casing and trim at the window", in the assembly "Window" (goes on a window): material, by `1`
- "Exterior casing", in the assembly "Window" (goes on a window): material, by `casing_length`, made of "Exterior casing"
- "Casing and trim at the door", in the assembly "Entry door" (goes on a door): material, by `1`
- "Exterior casing", in the assembly "Entry door" (goes on a door): material, by `casing_length`, made of "Exterior casing"
- "Casing and trim at the door", in the assembly "Interior door" (goes on a door): material, by `1`
- "Roof sheathing", in the assembly "Asphalt shingle roof, whole roof" (goes on a roof): material, by `surface_area`, 10 % waste, ordered by the sheet at 32 SF/sheet (whole ones, Known), made of "Roof sheathing"
- "Rafters, 2x8 at 24 in", in the assembly "Asphalt shingle roof, whole roof" (goes on a roof): material, by `rafters`, made of "Rafter, 2x8" (call 165)
- "Sheathe the roof", in the assembly "Asphalt shingle roof, whole roof" (goes on a roof): labor, by `surface_area`, in hours, at 50 SF/hr, Assumed
- "Beam, engineered lumber", in the assembly "Beam, engineered lumber" (goes on a beam): material, by `length` (call 164: sizes typed, nothing sized by the program)
- "Hangers and bearing hardware", in the assembly "Beam, engineered lumber" (goes on a beam): material, by `hardware` (hardware = 2, Assumed)
- "Set the beam", in the assembly "Beam, engineered lumber" (goes on a beam): labor, by `length`, in hours, with no production rate in it
- "Post", in the assembly "Post" (goes on a post): material, by `1`
- "Post cap and base", in the assembly "Post" (goes on a post): material, by `hardware`, made of "Post cap and base" (hardware = 2, Assumed)
- "Set the post", in the assembly "Post" (goes on a post): labor, by `1`, in hours, at 1 EA/hr, Assumed

## Division 7. Thermal and Moisture Protection

**Priced on the made-up whole house:** 54 lines.

- Sheathing and weather barrier, by the SF (8 lines)
- Batt insulation, by the SF (8 lines)
- Cedar lap siding, installed, by the SF (8 lines)
- Flashing and sealant, by the EA (17 lines)
- Standing seam roofing, by the SF (4 lines)
- Gutter, by the LF (4 lines)
- Downspouts, by the EA (call 185: no quantity until a person types how many; the program does not size them)
- Hip cap, by the LF (4 lines)
- Ridge cap and vent, by the LF

**In the model:** Siding and roofing as finishes; gutters where priced; with the Finishes switch off, the weather barrier on each wall that has one priced and flashing round each opening that has it priced.

**A low-slope roof's tapered insulation** (call 139): `buildos low-slope` draws a low-slope area, `buildos drains` places its roof drains and the insulation's thickness at them, and roofnerd's solver (`crates/roofing`) lays the taper out on NRCA's four-way layout (*Membrane Roof Systems* 2019, ch. 4) at the area's pitch. The area then has `drains` (EA), `thinnest`, `thickest` and `average_thickness` (in), `board_feet` (BF, what tapered insulation is quoted by) and `valley_length` (LF); a line is priced by `board_feet` or `drains`. Not yet: the build-up capped at the flashing height along a parapet, crickets and sumps, the boards by letter, and a drain drawn in the window. In the starter assemblies: "Low-slope roof, tapered insulation, single-ply membrane" (goes on a low-slope area): the tapered polyiso by `board_feet`, a 1/2 in cover board in 4 ft by 8 ft sheets, 60 mil TPO in 1,000 SF rolls, the drains (Division 15, subcontract) and the labor, each rule Assumed with its reason.

**What the program knows, and where from:** A weather barrier is read by the trade's words for it (weather barrier, house wrap, building paper, WRB, air barrier). **Judgment 20 expected, not yet verified:** "Tyvek" and "felt paper" are not read. Flashing is drawn 4 in wide, a drawing size; priced by the opening.

**In the starter assemblies the program ships with** (no prices in them; `buildos import assemblies <job> starter`):

- "Weather barrier", in the assembly "Exterior wall, 2x6, lap siding" (goes on a wall): material, by `net_area + gable_area`, 10 % waste (Assumed, contract 452B2), ordered by the roll at 900 SF/roll (a share, Assumed), made of "Weather barrier"
- "Batt insulation", in the assembly "Exterior wall, 2x6, lap siding" (goes on a wall): material, by `net_area`, made of "Batt insulation"
- "Lap siding", in the assembly "Exterior wall, 2x6, lap siding" (goes on a wall): material, by `net_area + gable_area`, 10 % waste (Assumed, contract 452B2), made of "Lap siding"
- "Hang the siding", in the assembly "Exterior wall, 2x6, lap siding" (goes on a wall): labor, by `net_area + gable_area`, in hours, at 21 SF/hr, Assumed
- "Insulate the wall", in the assembly "Exterior wall, 2x6, lap siding" (goes on a wall): labor, by `net_area`, in hours, at 83 SF/hr, Assumed
- "Weather barrier", in the assembly "Exterior wall, 2x6, lap siding over a stone wainscot" (goes on a wall): material, by `net_area + gable_area`, 10 % waste (Assumed, contract 452B2), ordered by the roll at 900 SF/roll (a share, Assumed), made of "Weather barrier"
- "Batt insulation", in the assembly "Exterior wall, 2x6, lap siding over a stone wainscot" (goes on a wall): material, by `net_area`, made of "Batt insulation"
- "Lap siding", in the assembly "Exterior wall, 2x6, lap siding over a stone wainscot" (goes on a wall): material, by `net_area - net_area_below_wainscot + gable_area`, 10 % waste (Assumed, contract 452B2), made of "Lap siding" (wainscot = 3 ft, Assumed)
- "Hang the siding", in the assembly "Exterior wall, 2x6, lap siding over a stone wainscot" (goes on a wall): labor, by `net_area - net_area_below_wainscot + gable_area`, in hours, at 21 SF/hr, Assumed (wainscot = 3 ft, Assumed)
- "Insulate the wall", in the assembly "Exterior wall, 2x6, lap siding over a stone wainscot" (goes on a wall): labor, by `net_area`, in hours, at 83 SF/hr, Assumed
- "Weather barrier", in the assembly "Exterior wall, 2x6, brick veneer" (goes on a wall): material, by `net_area + gable_area`, 10 % waste (Assumed, contract 452B2), ordered by the roll at 900 SF/roll (a share, Assumed), made of "Weather barrier"
- "Batt insulation", in the assembly "Exterior wall, 2x6, brick veneer" (goes on a wall): material, by `net_area`, made of "Batt insulation"
- "Insulate the wall", in the assembly "Exterior wall, 2x6, brick veneer" (goes on a wall): labor, by `net_area`, in hours, at 83 SF/hr, Assumed
- "Weather barrier", in the assembly "Exterior wall, 2x6, stucco" (goes on a wall): material, by `net_area + gable_area`, 10 % waste (Assumed, contract 452B2), ordered by the roll at 900 SF/roll (a share, Assumed), made of "Weather barrier"
- "Batt insulation", in the assembly "Exterior wall, 2x6, stucco" (goes on a wall): material, by `net_area`, made of "Batt insulation"
- "Insulate the wall", in the assembly "Exterior wall, 2x6, stucco" (goes on a wall): labor, by `net_area`, in hours, at 83 SF/hr, Assumed
- "Underlayment", in the assembly "Asphalt shingle roof" (goes on a roof plane): material, by `surface_area`, 10 % waste (Assumed, contract 452B2), ordered by the roll at 1000 SF/roll (a share, Assumed), made of "Underlayment"
- "Asphalt shingles", in the assembly "Asphalt shingle roof" (goes on a roof plane): material, by `squares`, 15 % waste, ordered by the bundle at 3 bundle/SQ (a share, Assumed; bought whole once on the job), made of "Asphalt shingles" (field shingles only: starter, cap, drip edge and ice barrier are on the whole roof; contract 452B2)
- "Lay underlayment and shingles", in the assembly "Asphalt shingle roof" (goes on a roof plane): labor, by `surface_area`, in hours, at 27 SF/hr, Assumed
- "Underlayment", in the assembly "Standing seam roof" (goes on a roof plane): material, by `surface_area`, 10 % waste (Assumed, contract 452B2), ordered by the roll at 1000 SF/roll (a share, Assumed), made of "Underlayment"
- "Standing seam roofing", in the assembly "Standing seam roof" (goes on a roof plane): subcontract, by `surface_area`
- "Ridge cap and vent", in the assembly "Ridge, steel beam and cap" (goes on a ridge): material, by `true_length`
- "Ridge cap and vent", in the assembly "Ridge, board and cap" (goes on a ridge): material, by `true_length`
- "Hip cap", in the assembly "Hip cap" (goes on a hip): material, by `true_length`
- "Hip cap", in the assembly "Hip, rafter and cap" (goes on a hip): material, by `true_length`
- "Gutter", in the assembly "Gutter" (goes on an eave): material, by `true_length`
- "Downspouts", in the assembly "Gutter" (goes on an eave): material, by `downspouts`, made of "Downspout" (downspouts = unknown EA, Unknown)
- "Flashing and sealant at the window", in the assembly "Window" (goes on a window): material, by `1`
- "Dampproofing, outside face", in the assembly "Foundation wall, poured concrete" (goes on a wall): subcontract, by `plan_length * below_grade` (below_grade = unknown ft, Unknown) (IRC R406.1; the height to grade Unknown until it is given)
- "Dampproofing, outside face", in the assembly "Basement wall, poured concrete, with a drain" (goes on a wall): subcontract, by `plan_length * below_grade` (below_grade = unknown ft, Unknown) (IRC R406.1; the height to grade Unknown until it is given)
- "Underlayment, synthetic", in the assembly "Asphalt shingle roof, whole roof" (goes on a roof): material, by `squares`, 10 % waste, ordered by the roll at 10 SQ/roll (whole ones, Assumed), made of "Underlayment, synthetic" (the whole roof's rows: each rule Assumed with its IRC R905 section or the maker's data, call 135)
- "Ice barrier, eaves and valleys", in the assembly "Asphalt shingle roof, whole roof" (goes on a roof): material, by `eave_length * eave_width + valley_length * valley_width`, ordered by the roll at 200 SF/roll (whole ones, Assumed), made of "Ice barrier" (eave_width = 3 ft, Assumed; valley_width = 3 ft, Assumed)
- "Field shingles", in the assembly "Asphalt shingle roof, whole roof" (goes on a roof): material, by `squares`, 15 % waste, ordered by the bundle at 3 bundle/SQ (whole ones, Assumed), made of "Field shingles"
- "Starter strip", in the assembly "Asphalt shingle roof, whole roof" (goes on a roof): material, by `eave_length + rake_length`, 5 % waste, ordered by the bundle at 105 LF/bundle (whole ones, Assumed), made of "Starter strip"
- "Hip and ridge cap", in the assembly "Asphalt shingle roof, whole roof" (goes on a roof): material, by `hip_length + ridge_length`, 5 % waste, ordered by the bundle at 20 LF/bundle (whole ones, Assumed), made of "Hip and ridge cap"
- "Drip edge", in the assembly "Asphalt shingle roof, whole roof" (goes on a roof): material, by `eave_length + rake_length`, ordered by the piece at 9.8333 LF/piece (whole ones, Assumed), made of "Drip edge"
- "Ridge vent", in the assembly "Asphalt shingle roof, whole roof" (goes on a roof): material, by `ridge_length`, made of "Ridge vent"
- "Open valley flashing", in the assembly "Asphalt shingle roof, whole roof" (goes on a roof): material, by `valley_length`, made of "Valley flashing"
- "Headwall flashing", in the assembly "Asphalt shingle roof, whole roof" (goes on a roof): material, by `headwall_length`, made of "Headwall flashing"
- "Pipe boots", in the assembly "Asphalt shingle roof, whole roof" (goes on a roof): material, by `boots`, made of "Pipe boot" (boots = unknown, Unknown)
- "Attic insulation, blown, R-49", in the assembly "Ceiling under a roof" (goes on a floor): material, by `plan_area`, ordered by the bag at 39.9 SF/bag (a share, Assumed: Owens Corning's AttiCat PINK coverage chart at R-49, 17 in settled), made of "Attic insulation, blown"
- "Blow the attic", in the assembly "Ceiling under a roof" (goes on a floor): labor, by `plan_area`, in hours, at 62 SF/hr, Assumed
- "Drip edge", in the assembly "Roof edges and flashing" (goes on a roof): material, by `eave_length + rake_length`, ordered by the piece at 9.8333 LF/piece (whole ones, Assumed), made of "Drip edge" (as the whole shingle roof has it: one material is bought one way)
- "Ice barrier, eaves and valleys", in the assembly "Roof edges and flashing" (goes on a roof): material, by `eave_length * eave_width + valley_length * valley_width`, ordered by the roll at 200 SF/roll (whole ones, Assumed), made of "Ice barrier" (eave_width = 3 ft, Assumed; valley_width = 3 ft, Assumed)
- "Pipe boots", in the assembly "Roof edges and flashing" (goes on a roof): material, by `boots`, made of "Pipe boot" (boots = unknown EA, Unknown: how many is the job's to say)
- "Lay the roof", in the assembly "Asphalt shingle roof, whole roof" (goes on a roof): labor, by `squares`, in hours, at 0.27 SQ/hr, Assumed
- "Tapered polyiso insulation", in the assembly "Low-slope roof, tapered insulation, single-ply membrane" (goes on a low-slope area): material, by `board_feet`, 5 % waste, made of "Tapered polyiso insulation"
- "Cover board, 1/2 in", in the assembly "Low-slope roof, tapered insulation, single-ply membrane" (goes on a low-slope area): material, by `surface_area`, 5 % waste, ordered by the sheet at 32 SF/sheet (whole ones, Assumed), made of "Cover board, 1/2 in"
- "TPO membrane, 60 mil", in the assembly "Low-slope roof, tapered insulation, single-ply membrane" (goes on a low-slope area): material, by `surface_area`, 10 % waste, ordered by the roll at 1000 SF/roll (whole ones, Assumed), made of "TPO membrane, 60 mil"
- "Lay the insulation and membrane", in the assembly "Low-slope roof, tapered insulation, single-ply membrane" (goes on a low-slope area): labor, by `squares`, in hours, with no production rate in it
- "Vapor retarder, 10 mil", in the assembly "Slab on grade, by its thickness" (goes on a floor): material, by `plan_area`, 10 % waste, made of "Vapor retarder, 10 mil"

## Division 8. Doors and Windows

**Priced on the made-up whole house:** 35 lines.

- Entry door, mahogany, six panel, prehung, by the EA
- Door hardware, by the EA (9 lines)
- Window unit, clad wood, double-hung, divided lites, bronze, by the EA (17 lines)
- Interior door, six panel, prehung, by the EA (8 lines)

**In the model:** Windows with frame, sashes, lites and glass; doors with frame, leaf and knob; what each is read from its priced line.

**In the starter assemblies the program ships with** (no prices in them; `buildos import assemblies <job> starter`):

- "Window unit", in the assembly "Window" (goes on a window): material, by `1`
- "Set the window", in the assembly "Window" (goes on a window): labor, by `1`, in hours, at 2.5 hr/EA, Assumed
- "Entry door, prehung", in the assembly "Entry door" (goes on a door): material, by `1`, made of "Entry door, prehung"
- "Door hardware", in the assembly "Entry door" (goes on a door): material, by `1`, made of "Door hardware"
- "Hang the door", in the assembly "Entry door" (goes on a door): labor, by `1`, in hours, at 5.5 hr/EA, Assumed
- "Interior door, prehung", in the assembly "Interior door" (goes on a door): material, by `1`, made of "Interior door, prehung"
- "Door hardware", in the assembly "Interior door" (goes on a door): material, by `1`, made of "Door hardware"
- "Hang the door", in the assembly "Interior door" (goes on a door): labor, by `1`, in hours, at 4 hr/EA, Assumed

## Division 9. Finishes

**Priced on the made-up whole house:** 52 lines.

- Gypsum board, hung and finished, by the SF (8 lines)
- Paint, two coats, by the SF (8 lines)
- Gypsum board, both sides, by the SF (8 lines)
- Paint, both sides, by the SF (8 lines)
- Hardwood flooring, by the SF (8 lines)
- Ceiling, gypsum board and paint, by the SF (10 lines)
- Tile flooring, by the SF (2 lines)

**In the model:** Nothing drawn of its own yet. **A room has `wall_area`** (call 144): round it at its walls' faces, each side as tall as the wall it is against, less the doors and windows along it (a door between two rooms comes off both); its ceiling is its `floor_area`. That is how a drywall estimator takes a house off; the wall assemblies put board on each wall instead, and a job priced both ways buys the board twice. **The partition's board and paint are for both faces** (`2 * net_area`, call 143: they had been one face), and gypsum board is bought in 4 ft by 8 ft sheets with 10 % waste, Assumed; `demos/drywall.sh`.

**In the starter assemblies the program ships with** (no prices in them; `buildos import assemblies <job> starter`):

- "Gypsum board, inside face", in the assembly "Exterior wall, 2x6, lap siding" (goes on a wall): material, by `net_area`, 10 % waste, ordered by the sheet at 32 SF/sheet (whole ones, Known), made of "Gypsum board"
- "Joint compound", in the assembly "Exterior wall, 2x6, lap siding" (goes on a wall): material, by `net_area`, ordered by the gal at 0.0094 gal/SF (a share, Assumed), made of "Joint compound"
- "Joint tape", in the assembly "Exterior wall, 2x6, lap siding" (goes on a wall): material, by `net_area`, ordered by the LF at 0.37 LF/SF (a share, Assumed), made of "Joint tape"
- "Board screws", in the assembly "Exterior wall, 2x6, lap siding" (goes on a wall): material, by `net_area`, ordered by the lb at 0.0027 lb/SF (a share, Assumed), made of "Board screws"
- "Primer, one coat", in the assembly "Exterior wall, 2x6, lap siding" (goes on a wall): material, by `net_area`, ordered by the gal at 350 SF/gal (a share, Assumed), made of "Primer"
- "Paint, inside face, two coats", in the assembly "Exterior wall, 2x6, lap siding" (goes on a wall): material, by `net_area`, ordered by the gal at 200 SF/gal (a share, Assumed), made of "Paint"
- "Hang and finish the board", in the assembly "Exterior wall, 2x6, lap siding" (goes on a wall): labor, by `net_area`, in hours, at 21 SF/hr, Assumed
- "Paint the inside face", in the assembly "Exterior wall, 2x6, lap siding" (goes on a wall): labor, by `net_area`, in hours, at 67 SF/hr, Assumed
- "Gypsum board, inside face", in the assembly "Exterior wall, 2x6, lap siding over a stone wainscot" (goes on a wall): material, by `net_area`, 10 % waste, ordered by the sheet at 32 SF/sheet (whole ones, Known), made of "Gypsum board"
- "Joint compound", in the assembly "Exterior wall, 2x6, lap siding over a stone wainscot" (goes on a wall): material, by `net_area`, ordered by the gal at 0.0094 gal/SF (a share, Assumed), made of "Joint compound"
- "Joint tape", in the assembly "Exterior wall, 2x6, lap siding over a stone wainscot" (goes on a wall): material, by `net_area`, ordered by the LF at 0.37 LF/SF (a share, Assumed), made of "Joint tape"
- "Board screws", in the assembly "Exterior wall, 2x6, lap siding over a stone wainscot" (goes on a wall): material, by `net_area`, ordered by the lb at 0.0027 lb/SF (a share, Assumed), made of "Board screws"
- "Primer, one coat", in the assembly "Exterior wall, 2x6, lap siding over a stone wainscot" (goes on a wall): material, by `net_area`, ordered by the gal at 350 SF/gal (a share, Assumed), made of "Primer"
- "Paint, inside face, two coats", in the assembly "Exterior wall, 2x6, lap siding over a stone wainscot" (goes on a wall): material, by `net_area`, ordered by the gal at 200 SF/gal (a share, Assumed), made of "Paint"
- "Hang and finish the board", in the assembly "Exterior wall, 2x6, lap siding over a stone wainscot" (goes on a wall): labor, by `net_area`, in hours, at 21 SF/hr, Assumed
- "Paint the inside face", in the assembly "Exterior wall, 2x6, lap siding over a stone wainscot" (goes on a wall): labor, by `net_area`, in hours, at 67 SF/hr, Assumed
- "Gypsum board, inside face", in the assembly "Exterior wall, 2x6, brick veneer" (goes on a wall): material, by `net_area`, 10 % waste, ordered by the sheet at 32 SF/sheet (whole ones, Known), made of "Gypsum board"
- "Joint compound", in the assembly "Exterior wall, 2x6, brick veneer" (goes on a wall): material, by `net_area`, ordered by the gal at 0.0094 gal/SF (a share, Assumed), made of "Joint compound"
- "Joint tape", in the assembly "Exterior wall, 2x6, brick veneer" (goes on a wall): material, by `net_area`, ordered by the LF at 0.37 LF/SF (a share, Assumed), made of "Joint tape"
- "Board screws", in the assembly "Exterior wall, 2x6, brick veneer" (goes on a wall): material, by `net_area`, ordered by the lb at 0.0027 lb/SF (a share, Assumed), made of "Board screws"
- "Primer, one coat", in the assembly "Exterior wall, 2x6, brick veneer" (goes on a wall): material, by `net_area`, ordered by the gal at 350 SF/gal (a share, Assumed), made of "Primer"
- "Paint, inside face, two coats", in the assembly "Exterior wall, 2x6, brick veneer" (goes on a wall): material, by `net_area`, ordered by the gal at 200 SF/gal (a share, Assumed), made of "Paint"
- "Hang and finish the board", in the assembly "Exterior wall, 2x6, brick veneer" (goes on a wall): labor, by `net_area`, in hours, at 21 SF/hr, Assumed
- "Paint the inside face", in the assembly "Exterior wall, 2x6, brick veneer" (goes on a wall): labor, by `net_area`, in hours, at 67 SF/hr, Assumed
- "Stucco, three coat", in the assembly "Exterior wall, 2x6, stucco" (goes on a wall): subcontract, by `net_area + gable_area`
- "Gypsum board, inside face", in the assembly "Exterior wall, 2x6, stucco" (goes on a wall): material, by `net_area`, 10 % waste, ordered by the sheet at 32 SF/sheet (whole ones, Known), made of "Gypsum board"
- "Joint compound", in the assembly "Exterior wall, 2x6, stucco" (goes on a wall): material, by `net_area`, ordered by the gal at 0.0094 gal/SF (a share, Assumed), made of "Joint compound"
- "Joint tape", in the assembly "Exterior wall, 2x6, stucco" (goes on a wall): material, by `net_area`, ordered by the LF at 0.37 LF/SF (a share, Assumed), made of "Joint tape"
- "Board screws", in the assembly "Exterior wall, 2x6, stucco" (goes on a wall): material, by `net_area`, ordered by the lb at 0.0027 lb/SF (a share, Assumed), made of "Board screws"
- "Primer, one coat", in the assembly "Exterior wall, 2x6, stucco" (goes on a wall): material, by `net_area`, ordered by the gal at 350 SF/gal (a share, Assumed), made of "Primer"
- "Paint, inside face, two coats", in the assembly "Exterior wall, 2x6, stucco" (goes on a wall): material, by `net_area`, ordered by the gal at 200 SF/gal (a share, Assumed), made of "Paint"
- "Hang and finish the board", in the assembly "Exterior wall, 2x6, stucco" (goes on a wall): labor, by `net_area`, in hours, at 21 SF/hr, Assumed
- "Paint the inside face", in the assembly "Exterior wall, 2x6, stucco" (goes on a wall): labor, by `net_area`, in hours, at 67 SF/hr, Assumed
- "Gypsum board, both sides", in the assembly "Interior partition, 2x4" (goes on a wall): material, by `2 * net_area`, 10 % waste, ordered by the sheet at 32 SF/sheet (whole ones, Known), made of "Gypsum board"
- "Joint compound, both sides", in the assembly "Interior partition, 2x4" (goes on a wall): material, by `2 * net_area`, ordered by the gal at 0.0094 gal/SF (a share, Assumed), made of "Joint compound"
- "Joint tape, both sides", in the assembly "Interior partition, 2x4" (goes on a wall): material, by `2 * net_area`, ordered by the LF at 0.37 LF/SF (a share, Assumed), made of "Joint tape"
- "Board screws, both sides", in the assembly "Interior partition, 2x4" (goes on a wall): material, by `2 * net_area`, ordered by the lb at 0.0027 lb/SF (a share, Assumed), made of "Board screws"
- "Primer, both sides, one coat", in the assembly "Interior partition, 2x4" (goes on a wall): material, by `2 * net_area`, ordered by the gal at 350 SF/gal (a share, Assumed), made of "Primer"
- "Interior paint, both sides", in the assembly "Interior partition, 2x4" (goes on a wall): material, by `2 * net_area`, ordered by the gal at 200 SF/gal (a share, Assumed), made of "Paint"
- "Hang and finish the board", in the assembly "Interior partition, 2x4" (goes on a wall): labor, by `2 * net_area`, in hours, at 21 SF/hr, Assumed
- "Paint the partition", in the assembly "Interior partition, 2x4" (goes on a wall): labor, by `2 * net_area`, in hours, at 67 SF/hr, Assumed
- "Gypsum board, both sides", in the assembly "Interior partition, 2x6" (goes on a wall): material, by `2 * net_area`, 10 % waste, ordered by the sheet at 32 SF/sheet (whole ones, Known), made of "Gypsum board"
- "Joint compound, both sides", in the assembly "Interior partition, 2x6" (goes on a wall): material, by `2 * net_area`, ordered by the gal at 0.0094 gal/SF (a share, Assumed), made of "Joint compound"
- "Joint tape, both sides", in the assembly "Interior partition, 2x6" (goes on a wall): material, by `2 * net_area`, ordered by the LF at 0.37 LF/SF (a share, Assumed), made of "Joint tape"
- "Board screws, both sides", in the assembly "Interior partition, 2x6" (goes on a wall): material, by `2 * net_area`, ordered by the lb at 0.0027 lb/SF (a share, Assumed), made of "Board screws"
- "Primer, both sides, one coat", in the assembly "Interior partition, 2x6" (goes on a wall): material, by `2 * net_area`, ordered by the gal at 350 SF/gal (a share, Assumed), made of "Primer"
- "Interior paint, both sides", in the assembly "Interior partition, 2x6" (goes on a wall): material, by `2 * net_area`, ordered by the gal at 200 SF/gal (a share, Assumed), made of "Paint"
- "Hang and finish the board", in the assembly "Interior partition, 2x6" (goes on a wall): labor, by `2 * net_area`, in hours, at 21 SF/hr, Assumed
- "Paint the partition", in the assembly "Interior partition, 2x6" (goes on a wall): labor, by `2 * net_area`, in hours, at 67 SF/hr, Assumed
- "Hardwood flooring", in the assembly "Room, hardwood floor" (goes on a room): material, by `floor_area`, 5 % waste, made of "Hardwood flooring"
- "Underlayment paper", in the assembly "Room, hardwood floor" (goes on a room): material, by `floor_area`, made of "Underlayment paper" (the NWFA's guide asks #15 or #30 felt or kraft paper, lapped; no roll size was found, so it is by the SF)
- "Ceiling board", in the assembly "Room, hardwood floor" (goes on a room): material, by `floor_area`, 10 % waste, ordered by the sheet at 32 SF/sheet (whole ones, Known), made of "Gypsum board"
- "Joint compound", in the assembly "Room, hardwood floor" (goes on a room): material, by `floor_area`, ordered by the gal at 0.0094 gal/SF (a share, Assumed), made of "Joint compound"
- "Joint tape", in the assembly "Room, hardwood floor" (goes on a room): material, by `floor_area`, ordered by the LF at 0.37 LF/SF (a share, Assumed), made of "Joint tape"
- "Board screws", in the assembly "Room, hardwood floor" (goes on a room): material, by `floor_area`, ordered by the lb at 0.0027 lb/SF (a share, Assumed), made of "Board screws"
- "Primer, one coat", in the assembly "Room, hardwood floor" (goes on a room): material, by `floor_area`, ordered by the gal at 350 SF/gal (a share, Assumed), made of "Primer"
- "Ceiling paint, two coats", in the assembly "Room, hardwood floor" (goes on a room): material, by `floor_area`, ordered by the gal at 200 SF/gal (a share, Assumed), made of "Paint"
- "Hang and finish the ceiling", in the assembly "Room, hardwood floor" (goes on a room): labor, by `floor_area`, in hours, at 16 SF/hr, Assumed
- "Paint the ceiling", in the assembly "Room, hardwood floor" (goes on a room): labor, by `floor_area`, in hours, at 67 SF/hr, Assumed
- "Lay the flooring", in the assembly "Room, hardwood floor" (goes on a room): labor, by `floor_area`, in hours, at 31 SF/hr, Assumed
- "Tile flooring", in the assembly "Bath, tile floor" (goes on a room): material, by `floor_area`, 10 % waste, made of "Tile flooring"
- "Thinset mortar", in the assembly "Bath, tile floor" (goes on a room): material, by `floor_area`, ordered by the bag at 85 SF/bag (a share, Assumed), made of "Thinset mortar"
- "Grout", in the assembly "Bath, tile floor" (goes on a room): material, by `floor_area`, ordered by the bag at 177 SF/bag (a share, Assumed), made of "Grout"
- "Ceiling board", in the assembly "Bath, tile floor" (goes on a room): material, by `floor_area`, 10 % waste, ordered by the sheet at 32 SF/sheet (whole ones, Known), made of "Gypsum board"
- "Joint compound", in the assembly "Bath, tile floor" (goes on a room): material, by `floor_area`, ordered by the gal at 0.0094 gal/SF (a share, Assumed), made of "Joint compound"
- "Joint tape", in the assembly "Bath, tile floor" (goes on a room): material, by `floor_area`, ordered by the LF at 0.37 LF/SF (a share, Assumed), made of "Joint tape"
- "Board screws", in the assembly "Bath, tile floor" (goes on a room): material, by `floor_area`, ordered by the lb at 0.0027 lb/SF (a share, Assumed), made of "Board screws"
- "Primer, one coat", in the assembly "Bath, tile floor" (goes on a room): material, by `floor_area`, ordered by the gal at 350 SF/gal (a share, Assumed), made of "Primer"
- "Ceiling paint, two coats", in the assembly "Bath, tile floor" (goes on a room): material, by `floor_area`, ordered by the gal at 200 SF/gal (a share, Assumed), made of "Paint"
- "Hang and finish the ceiling", in the assembly "Bath, tile floor" (goes on a room): labor, by `floor_area`, in hours, at 16 SF/hr, Assumed
- "Paint the ceiling", in the assembly "Bath, tile floor" (goes on a room): labor, by `floor_area`, in hours, at 67 SF/hr, Assumed
- "Lay the flooring", in the assembly "Bath, tile floor" (goes on a room): labor, by `floor_area`, in hours, at 6 SF/hr, Assumed
- "Hardwood flooring", in the assembly "Kitchen" (goes on a room): material, by `floor_area`, 5 % waste, made of "Hardwood flooring"
- "Underlayment paper", in the assembly "Kitchen" (goes on a room): material, by `floor_area`, made of "Underlayment paper" (the NWFA's guide asks #15 or #30 felt or kraft paper, lapped; no roll size was found, so it is by the SF)
- "Ceiling board", in the assembly "Kitchen" (goes on a room): material, by `floor_area`, 10 % waste, ordered by the sheet at 32 SF/sheet (whole ones, Known), made of "Gypsum board"
- "Joint compound", in the assembly "Kitchen" (goes on a room): material, by `floor_area`, ordered by the gal at 0.0094 gal/SF (a share, Assumed), made of "Joint compound"
- "Joint tape", in the assembly "Kitchen" (goes on a room): material, by `floor_area`, ordered by the LF at 0.37 LF/SF (a share, Assumed), made of "Joint tape"
- "Board screws", in the assembly "Kitchen" (goes on a room): material, by `floor_area`, ordered by the lb at 0.0027 lb/SF (a share, Assumed), made of "Board screws"
- "Primer, one coat", in the assembly "Kitchen" (goes on a room): material, by `floor_area`, ordered by the gal at 350 SF/gal (a share, Assumed), made of "Primer"
- "Ceiling paint, two coats", in the assembly "Kitchen" (goes on a room): material, by `floor_area`, ordered by the gal at 200 SF/gal (a share, Assumed), made of "Paint"
- "Hang and finish the ceiling", in the assembly "Kitchen" (goes on a room): labor, by `floor_area`, in hours, at 16 SF/hr, Assumed
- "Paint the ceiling", in the assembly "Kitchen" (goes on a room): labor, by `floor_area`, in hours, at 67 SF/hr, Assumed
- "Lay the flooring", in the assembly "Kitchen" (goes on a room): labor, by `floor_area`, in hours, at 31 SF/hr, Assumed
- "Tile flooring", in the assembly "Laundry or utility room" (goes on a room): material, by `floor_area`, 10 % waste, made of "Tile flooring"
- "Thinset mortar", in the assembly "Laundry or utility room" (goes on a room): material, by `floor_area`, ordered by the bag at 85 SF/bag (a share, Assumed), made of "Thinset mortar"
- "Grout", in the assembly "Laundry or utility room" (goes on a room): material, by `floor_area`, ordered by the bag at 177 SF/bag (a share, Assumed), made of "Grout"
- "Ceiling board", in the assembly "Laundry or utility room" (goes on a room): material, by `floor_area`, 10 % waste, ordered by the sheet at 32 SF/sheet (whole ones, Known), made of "Gypsum board"
- "Joint compound", in the assembly "Laundry or utility room" (goes on a room): material, by `floor_area`, ordered by the gal at 0.0094 gal/SF (a share, Assumed), made of "Joint compound"
- "Joint tape", in the assembly "Laundry or utility room" (goes on a room): material, by `floor_area`, ordered by the LF at 0.37 LF/SF (a share, Assumed), made of "Joint tape"
- "Board screws", in the assembly "Laundry or utility room" (goes on a room): material, by `floor_area`, ordered by the lb at 0.0027 lb/SF (a share, Assumed), made of "Board screws"
- "Primer, one coat", in the assembly "Laundry or utility room" (goes on a room): material, by `floor_area`, ordered by the gal at 350 SF/gal (a share, Assumed), made of "Primer"
- "Ceiling paint, two coats", in the assembly "Laundry or utility room" (goes on a room): material, by `floor_area`, ordered by the gal at 200 SF/gal (a share, Assumed), made of "Paint"
- "Hang and finish the ceiling", in the assembly "Laundry or utility room" (goes on a room): labor, by `floor_area`, in hours, at 16 SF/hr, Assumed
- "Paint the ceiling", in the assembly "Laundry or utility room" (goes on a room): labor, by `floor_area`, in hours, at 67 SF/hr, Assumed
- "Lay the flooring", in the assembly "Laundry or utility room" (goes on a room): labor, by `floor_area`, in hours, at 6 SF/hr, Assumed
- "Patch the floor where it stood", in the assembly "Take down a partition" (goes on a wall): subcontract, by `plan_length * thickness`
- "Patch the ceiling where it stood", in the assembly "Take down a partition" (goes on a wall): subcontract, by `plan_length * thickness`
- "Patch the walls it met", in the assembly "Take down a partition" (goes on a wall): subcontract, by `ends` (ends = 2, Assumed)

## Division 10. Specialties

**Priced on the made-up whole house:** 3 lines.

- Toilet and bath accessories, by the EA (2 lines)
- Closet shelving, by the EA

**In the model:** Nothing.

**In the starter assemblies the program ships with** (no prices in them; `buildos import assemblies <job> starter`):

- "Toilet and bath accessories", in the assembly "Bath, tile floor" (goes on a room): material, by `1`
- "Closet shelving", in the assembly "Laundry or utility room" (goes on a room): material, by `1`

## Division 11. Equipment

**Priced on the made-up whole house:** 2 lines.

- Kitchen appliances, by the EA
- Laundry appliances, by the EA

**In the model:** Placed things: a piece of equipment as a box of its size, or as one of twenty-seven forms where its name says.

**In the starter assemblies the program ships with** (no prices in them; `buildos import assemblies <job> starter`):

- "Kitchen appliances", in the assembly "Kitchen" (goes on a room): material, by `1`
- "Laundry appliances", in the assembly "Laundry or utility room" (goes on a room): material, by `1`
- "Set in place", in the assembly "Bought and set" (goes on equipment, a fixture or furnishings): labor, by `1`, in hours, with no production rate in it
- "The item itself", in the assembly "Bought and set" (goes on equipment, a fixture or furnishings): material, by `1`, made of the thing's own material (it has no division of its own: it is the item's)

## Division 12. Furnishings

**Priced on the made-up whole house:** 17 lines.

- Window treatment, by the EA (17 lines)

**In the model:** Placed things made from makers' sheets (items): vanity, cabinet, table, chair, bed, sofa, desk, wardrobe.

**In the starter assemblies the program ships with** (no prices in them; `buildos import assemblies <job> starter`):

- "Cabinets", in the assembly "Kitchen" (goes on a room): material, by `1`
- "Countertops", in the assembly "Kitchen" (goes on a room): material, by `1`
- "Window treatment", in the assembly "Window" (goes on a window): material, by `1`

## Division 13. Special Construction

**Priced on the made-up whole house:** 1 line.

- Sauna, prefabricated, by the EA

**In the model:** Nothing.

**In the starter assemblies the program ships with** (no prices in them; `buildos import assemblies <job> starter`):

- "Prefabricated room, set in place", in the assembly "Sauna or other built room" (goes on a room): subcontract, by `1`

## Division 14. Conveying Systems

**Priced on the made-up whole house:** 1 line.

- Residential elevator, two stops, by the EA

**In the model:** Nothing.

**In the starter assemblies the program ships with** (no prices in them; `buildos import assemblies <job> starter`):

- "Residential elevator, installed", in the assembly "Residential elevator" (goes on a piece of equipment): subcontract, by `1`

## Division 15. Mechanical

**Priced on the made-up whole house:** 148 lines.

- Set and connected, by the EA (21 lines)
- Ductwork, installed, by the LF (23 lines)
- Fitting, installed, by the EA (41 lines)
- Piping, installed, by the LF (63 lines)

**In the model:** Ducts, pipes, fittings, equipment and plumbing fixtures, by system, each system with a switch; clashes against structure and each other.

**What the program knows, and where from:** Fittings are made where runs meet; a run through a wall or floor is listed as a hole to cut, not a clash.

**In the starter assemblies the program ships with** (no prices in them; `buildos import assemblies <job> starter`):

- "Ductwork, installed", in the assembly "Duct run" (goes on a duct run): subcontract, by `true_length`
- "Piping, installed", in the assembly "Pipe run" (goes on a pipe run): subcontract, by `true_length`
- "Fixture, set and connected", in the assembly "Plumbing fixture" (goes on a fixture): subcontract, by `1`
- "Equipment, set and connected", in the assembly "Mechanical equipment" (goes on a piece of equipment): subcontract, by `1`
- "Roof drain, set", in the assembly "Low-slope roof, tapered insulation, single-ply membrane" (goes on a low-slope area): subcontract, by `drains`

## Division 16. Electrical

**Priced on the made-up whole house:** 24 lines.

- Set and connected, by the EA (6 lines)
- Conduit, installed, by the LF (2 lines)
- Cable, pulled, by the LF (16 lines)

**In the model:** Conduit, cable, panel, meter, receptacles and lights, by system. **A room has `receptacles`** (call 147): the fewest receptacle outlets its walls need by NEC 210.52(A)(1), its floor line cut at each door into runs of wall, one outlet for each 12 ft of a run or part; Assumed, since fireplaces, fixed cabinets and stationary appliances are not drawn and bathrooms, hallways, foyers and counters have rules of their own; `demos/receptacles.sh`.

**In the starter assemblies the program ships with** (no prices in them; `buildos import assemblies <job> starter`):

- "Conduit, installed", in the assembly "Conduit run" (goes on a conduit run): subcontract, by `true_length`
- "Cable, pulled", in the assembly "Cable run" (goes on a cable run): subcontract, by `true_length`
- "Device, set and connected", in the assembly "Electrical device" (goes on a fixture): subcontract, by `1`
- "Electrical equipment, set and connected", in the assembly "Electrical equipment" (goes on a piece of equipment): subcontract, by `1`
