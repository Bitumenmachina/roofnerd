# Worker notes, contract 399D (working copy w399, base 001509e0)

## Read
- CLAUDE.md (fixed rules, how work is done), contract-399D.md, DECISIONS calls 396 (pt 3), 399.
- Build of world+cli started in background (log build0.log).
- Read sample.rs (house, house_priced), yard.md/yard.sh, starter library (library/sixteen-divisions.csv),
  editing/priced.rs (type_priced_as, kind_priced_as, apply_to_kind), tables/prices.rs (prices_in; call 108: a supplier's
  quote becomes the job's price only where the job has none), files/said.rs ("set: N", "not used: N").
- Roads found: types -> type_priced_as; rooms/roof planes/eaves/hips/ridges -> kind_priced_as; runs, fixtures, equipment
  (no item in the sample) -> apply on each thing (`apply`), the way the program tells a person to ("priced one by one").
  Starter CSV read in world by building::shape::csv_rows (world cannot use the sheets crate); numbers None (row numbers only).

## Decided (worker)
- D1. Ground-floor outside walls: `apply` "Exterior wall, 2x6, lap siding over a stone wainscot" on each of the four first;
  then type "Outside wall, 6 in" priced_as "Exterior wall, 2x6, lap siding": the rule leaves the four (own assembly) and
  prices the second floor's four.
- D2. Starter Material lines that name no material (Floor framing, Base and trim, Ceiling..., Window unit, etc.): a material
  of the line's name is added (`material` verb) and each line set made_of it, so that no Material line of an assembly is
  priced by itself. The starter table is not changed.
- D3. Yards come in by the import-prices road (tables::prices_in) with --supplier and how = Known, "<yard> price list
  (made up)". Cedar Flats first, so the job's price of each yard-quoted material is Cedar Flats' (call 108).
- D4. The five typed prices of the demo come back WITHOUT --supplier (the job's own price), --status Known --source "...":
  every material already has a price, and a supplier's quote never writes over the job's price (call 108), so a quote
  would not move the total. Said so in samplejob.md.
- D5. Overhead 10 and profit 8 as house_priced (Known, made-up price).

## List 1: thing or type -> assembly
| what in the house | road | assembly |
| the job (root) | apply | General conditions (Building permit, Temporary power and toilets, Dumpsters, Final cleaning) |
| type "Slab on grade, 4 in" (first floor's floor) | type priced_as | Slab on grade, 4 in |
| type "Framed floor, 12 in" (second floor's floor) | type priced_as | Framed floor |
| 4 first-floor outside walls | apply each | Exterior wall, 2x6, lap siding over a stone wainscot |
| type "Outside wall, 6 in" (the 4 second-floor outside walls) | type priced_as | Exterior wall, 2x6, lap siding |
| type "Partition, 4 1/2 in" | type priced_as | Interior partition, 2x4 |
| type "Wet wall, 6 in" | type priced_as | Interior partition, 2x4 (no 2x6 partition in the starter: see not right) |
| door type 3 ft x 6.67 ft (front door) | type priced_as | Entry door |
| door types 2.67 and 2.5 ft x 6.67 ft | type priced_as | Interior door |
| every window type | type priced_as | Window |
| rooms (kind) | kind priced_as | Room, hardwood floor |
| bath, bath (two) | apply each (before the kind rule) | Bath, tile floor |
| kitchen | apply | Kitchen |
| utility | apply | Laundry or utility room |
| hall closet | kind rule (Room, hardwood floor) + one line "Closet shelving" added, made of a material "Closet shelving" |
| roof planes (kind) | kind priced_as | Standing seam roof |
| eaves (kind) | kind priced_as | Gutter (downspouts: 1 a eave, Assumed, made-up) |
| ridges (kind) | kind priced_as | Ridge, steel beam and cap |
| hips (kind) | kind priced_as | Hip cap |
| every duct / pipe / conduit / cable | apply each | Duct run / Pipe run / Conduit run / Cable run |
| lavatories, water closets, tubs, kitchen sink | apply each | Plumbing fixture |
| air handler, heat pump, water heater | apply each | Mechanical equipment |
| receptacles, lights | apply each | Electrical device |
| meter, panel | apply each | Electrical equipment |
| footing type "footing 24 in x 12 in" | type priced_as | Strip footing, formed, two #4 bars |
| wall type "foundation wall, 8 in concrete" | type priced_as | Foundation wall, poured concrete (below_grade 3 ft Assumed, made-up) |
| NO starter assembly, keep house_priced lines priced by themselves: every elbow fitting ("Fitting, installed",
  Subcontract $38), the nine registers and two return grilles ("Set and connected", Subcontract $85), and on the job:
  Superintendent (60 days x 8 hr at $85/hr), Site clearing and grading $6,500, Driveway and walks $9,800, Sauna,
  prefabricated $9,200, Residential elevator, two stops $38,000 (the house holds no sauna room and no elevator thing). |
| stone wainscot and corner boards: the starter HAS them (the wainscot assembly), so nothing is kept for them. |

## List 2: the made-up prices (every one invented; none from any real list)
Yards, Known, source "<yard> price list (made up)"; brought in Cedar Flats, then Harlow, then North Fork:
| material | by | Cedar Flats Lumber (made up) | Harlow Building Supply (made up) | North Fork Millwork (made up) |
| Stud, 2x6 | EA | 6.85 | 7.10 | 7.25 |
| Stud, 2x4 | EA | 4.15 | 4.30 | 4.45 |
| Plate, 2x6 | piece | 13.60 | 14.05 | 14.40 |
| Plate, 2x4 | piece | 8.90 | 9.20 | 9.45 |
| Header | LF | 3.95 | 4.10 | 4.20 |
| Sill, 2x6 | LF | 0.86 | 0.90 | 0.92 |
| Sill, 2x4 | LF | 0.56 | 0.58 | 0.60 |
| Joist, 2x10 | EA | 24.80 | 25.60 | 26.10 |
| Rim joist | LF | 2.95 | 3.05 | 3.10 |
| Wall sheathing | sheet | 21.40 | 22.10 | 22.75 |
| Roof sheathing | sheet | 23.60 | 24.25 | 24.90 |
| Subfloor | sheet | 36.50 | 37.40 | 38.20 |
| Gypsum board | sheet | 14.20 | 13.85 | 14.60 |
North Fork alone (siding and trim): Lap siding 4.35/SF, Corner board 2.85/LF, Exterior casing 2.40/LF, Fascia 3.10/LF,
Soffit 3.65/SF, Base and trim 3.20/LF.
Estimator's own, Assumed, source "made-up price book":
 materials: Gravel base, 4 in $38/CY; Vapor barrier $0.12/SF; Welded wire reinforcing $0.28/SF; Concrete, 4 in slab
 $165/CY; Weather barrier $0.22/SF; Batt insulation $0.95/SF; Paint $0.42/SF; Hardwood flooring $7.80/SF; Tile flooring
 $6.40/SF; Underlayment $0.48/SF; Steel ridge beam $38/LF; Downspout $64/EA; Door hardware $145/EA; Entry door, prehung
 $2,150/EA; Interior door, prehung $310/EA; Concrete $158/CY; Bar, #4 $0.78/lb; Anchor bolt, 1/2 in, with nut and washer
 $2.40/EA; and the materials added for lines that name none (D2): Floor framing $0.65/SF; Ceiling, gypsum board and paint
 $2.60/SF; Toilet and bath accessories $420/EA; Kitchen appliances $8,200/EA; Cabinets $14,800/EA; Countertops
 $4,600/EA; Closet shelving $620/EA; Laundry appliances $2,300/EA; Ridge cap and vent $14.50/LF; Hip cap $12.80/LF;
 Gutter $8.75/LF; Window unit $1,080/EA; Flashing and sealant at the window $42/EA; Casing and trim at the window $95/EA;
 Window treatment $340/EA; Casing and trim at the door $88/EA.
 labor (production rate, wage): Frame the floor and lay the subfloor 45 SF/hr, $58/hr; Frame and sheathe the wall 40
 SF/hr, $58/hr; Hang the siding 30 SF/hr, $54/hr; Frame the partition 60 SF/hr, $58/hr; Install base and trim 25 LF/hr,
 $52/hr; Sheathe the roof 55 SF/hr, $58/hr; Set the window 2.5 hr/EA, $56/hr; Hang the door 3 hr/EA (entry) and 1.5
 hr/EA (interior), $56/hr; Place the footing concrete 1.5 CY/hr, $50/hr; Form and place the wall 12 SF/hr, $55/hr.
 subcontract and general, on the line: Excavation and grading $1.85/SF; Place and finish concrete $2.40/SF; Stone veneer
 wainscot, 3 ft $95/LF; Standing seam roofing $11.50/SF; Ductwork $18/LF; Piping $9.50/LF; Conduit $7.25/LF; Cable
 $2.25/LF; Fixture, set and connected $640/EA; Equipment, set and connected: water heater $2,100, heat pump $7,800, air
 handler $4,300; Device, set and connected: receptacle $145, light $185; Electrical equipment: panel $2,900, meter $650;
 Trench for the footing $6.50/LF; Footing forms, both sides $4.20/SF; Wall forms, both faces $3.80/SF; Dampproofing
 $2.10/SF; Building permit $4,200; Temporary power and toilets $1,800; Dumpsters $2,600; Final cleaning $1,250.
 Kept as house_priced has them (Known, "made-up price"): fittings $38, registers and grilles $85, superintendent 480 hr at
 $85/hr, site clearing $6,500, driveway $9,800, sauna $9,200, elevator $38,000; overhead 10, profit 8.
- (session was cut and resumed; working copy intact; files so far: sample/assembled.rs, sample.rs mod line, main.rs flag+usage)

## Built so far (as it went)
- FOUND: `import assemblies starter` refuses the whole library on the sample house: its floor type "Slab on grade, 4 in"
  has the name of a starter assembly (a type and an assembly are both the job's children; one name each). No verb renames a
  type. Worked round: house_assembled sets that type's Node name to "Slab, 4 in" (paths unchanged; the floor holds its type
  by path). The one step that is not a person's verb. LEAD'S CALL (not right).
- FOUND: the same for materials: a material may not take an assembly's name ("Hip cap", "Gutter"). The materials added
  for those lines are "Hip cap, metal" and "Gutter, aluminum".
- Downspouts figure is typed "1 EA" (a measure). Supervision line needs its hours (order) before its $/hr.
- wrote demos/samplejob.md (hand figures: east wall wall-0011, partition at 24 wall-0016; sheathing 84 sheets, Plate 2x6 60 pieces; five prices -612.00)
- wrote demos/samplejob.sh (s1..s8) and crates/world/tests/call399.rs (6 tests). house checksum 142cf01e4b86939d and
  sample 6b0eb1955d4381e6, read off the build (house()/sample() unchanged; to confirm against the original at the red step).
- build2 waiting on the window lock (lead's timed run) since ~23:33.
- sixteen --assembled writes the job (after: superintendent line added with no class, hours and wage, then cost type)
- FIRST GREEN of demos/samplejob.sh (before the source tidy): every point passes (s1..s8). Hand figure corrected: studs are
  bought whole: 38.5 -> 39 EA, $267.15 (md says so). Rough sills, 2x4 came to 0 LF on every partition (no partition has a
  window) and gave the yard's sheet a row of 0: the sample takes the line off each by remove_line (the verb remove-line).
- Yard source tidied: "made-up price list" (was "<yard> price list", which the job's price read twice over).
- demos/README.md row added; tools/index.sh --check exit 0; gate-language pass; gate-egress pass; gate-clientdata --all pass

## The job's price and recap (sixteen --assembled)
THE RECAP
  Material              ~$128,096.67   341 lines
                         $115,134.98   of it rests on something assumed
  Labor                  ~$20,815.34   73 lines   ~372.8092 hr
                          $20,815.34   of it rests on something assumed
  Fabrication                   none
  Supervision             $40,800.00   1 line   480.0000 hr
  Subcontract           ~$135,964.23   202 lines
                          $69,971.23   of it rests on something assumed
  General conditions      ~$9,850.00   4 lines
                           $9,850.00   of it rests on something assumed
  Job cost              ~$335,526.24   621 lines
  Overhead at 10.00 %    ~$33,552.62
  Profit at 8.00 %       ~$29,526.31
  PRICE                 ~$398,605.17

BY DIVISION
   1 General Requirements                ~$50,650.00   5 lines
   2 Site Construction                   ~$19,788.00   8 lines
   3 Concrete                            ~$20,410.26   44 lines
   4 Masonry                             ~$12,635.00   4 lines
   5 Metals                                 ~$456.00   1 line
   6 Wood and Plastics                   ~$25,890.97   173 lines
   7 Thermal and Moisture Protection     ~$35,386.36   74 lines
   8 Doors and Windows                   ~$27,515.00   61 lines
   9 Finishes                            ~$25,983.32   52 lines
  10 Specialties                          ~$2,080.00   4 lines
  11 Equipment                           ~$10,500.00   2 lines
  12 Furnishings                         ~$25,180.00   19 lines
  13 Special Construction                  $9,200.00   1 line
  14 Conveying Systems                    $38,000.00   1 line
  15 Mechanical                          ~$27,182.24   148 lines
  16 Electrical                           ~$4,669.09   24 lines
  the sixteen divisions                 ~$335,526.24

- run 2 of samplejob.sh (after source tidy): samplejob: every point passes
- tests: cargo test -p plumbline-world -p plumbline: 1032 passed, 0 failed (call399: 6 passed). Exit 0.

## What is not right (for the lead)
1. Name clash, slab type vs starter assembly "Slab on grade, 4 in": import of the starter is refused whole. Worked round
   by setting the type's Node name to "Slab, 4 in" in house_assembled (no verb renames a type; paths unchanged). This is
   the one step that is not a person's verb, and it means any job with a type named as a starter assembly cannot take the
   starter. Lead's call: let a type and an assembly share a name, or `rename` a type, or rename the type in house() (moves
   the `house` and `sixteen` checksums).
2. A material cannot take an assembly's name either: the lines "Hip cap" and "Gutter" are made of "Hip cap, metal" and
   "Gutter, aluminum".
3. The wet wall (6 in) is priced as "Interior partition, 2x4": 2x4 studs and plates in a 6 in wall. The starter has no 2x6
   partition (the table is not changed in this contract).
4. "Rough sills, 2x4" came to 0 LF on all 8 partitions; taken off each (remove_line) so the yard's sheet has no row of 0.
   Header lines of 0 LF stay on partitions with no door (they come to nothing).
5. Kept lines (elbows $38, registers/grilles $85, superintendent, site clearing, driveway, sauna, elevator) are Known
   "made-up price" as house_priced has them; every other price is Assumed "made-up price book" (subcontract and general
   lines included). The lead may want the kept ones Assumed too.
6. The five typed prices come back with no --supplier (D4): under a yard's name a quote stands beside the job's price and
   moves nothing (call 108), so "a yard's prices come back and price the job" holds only as the job's own prices.
7. One "Window unit" price for 17 windows of 7 sizes; plumbing fixtures are priced only by "Fixture, set and connected"
   (the starter's Plumbing fixture has no material line), as house_priced had it. Dumpsters is new (the starter's GC).
8. Not run: tools/check.sh, any window demonstration, plumbline-app (not built, by the brief), tools/portmap.sh (no
   public item of building*/editing* added).
- RED STEP IN PROGRESS: crates/cli/src/main.rs is the HEAD copy while the original CLI builds; mine is saved at w399-notes/main.rs.mine and is copied back by the same background command (log build-red.log ends RESTORED). If cut off: cp w399-notes/main.rs.mine w399/crates/cli/src/main.rs
- RED: with the CLI of HEAD (001509e0) samplejob.sh: 'FAIL s1: sixteen --assembled: exit 1; plumbline: sixteen takes one file and nothing else; "--assembled" would be ignored' and the rest not run. main.rs restored (cmp equal). call399.rs is red on HEAD by not compiling (no sample::house_assembled).
- original CLI: house 142cf01e4b86939d, sample 6b0eb1955d4381e6, sixteen 880d9fd3c364b5f7 (as s8 expects)
- FINAL: samplejob.sh: samplejob: every point passes (11 PASS lines); yard.sh: yard: every point passes

# Round 2 (call 402)
- three mends: kept lines Assumed BOOK; rafters + Frame the roof on the Roof; Floor framing line off framed floors.
- R2: samplejob.md section 'Round 2' written first: rafters 68 (20+20+14+14), $1,251.20 (yards quote rafter: 18.40/18.95/19.30); Frame the roof 40.2492 hr $2,334.45; floor framing -$728.00; recap by hand Material 128,619.87, Labor 23,149.79 / 413.0584 hr, job cost 338,383.89 (622 lines), OH 33,838.39, profit 29,777.78, price 402,000.06
- R2 code: assembled.rs: kept lines Status::Assumed/BOOK (superintendent order and wage too); Rafter, 2x8 added to the three
  yards' lists (18.40/18.95/19.30, framing lumber per call 399 decision 2); "Floor framing" dropped from MADE_HERE (16) and
  the line taken off each framed floor (remove_line); roof lines "Rafters, 2x8 at 24 in" (rafters, made of Rafter, 2x8, div 6)
  and "Frame the roof" (surface_area, 35 SF/hr, $58/hr, Assumed BOOK, Labor, div 6) by add_line/set_made_of/set_on_line/set_class.
- R2 expectations of my own that moved: call399 test what_the_starter_has_no_assembly_for_keeps_its_line (kept lines Known)
  -> ..._as_the_estimators_own (Assumed BOOK, same quantity/price/amount as house_priced); yards test adds Rafter, 2x8;
  new test the_roof_is_framed_and_the_floor_is_not_framed_twice. samplejob.sh s7 Known example: an elbow's "Fitting,
  installed" $38.00 -> the east wall's Wall sheathing $192.60 (and the elbow now ~$38.00); new s9, s10.
- R2 run: cargo test -p plumbline-world --test call399: 7 passed, 0 failed (recap matches the hand figures exactly)
THE RECAP
  Material              ~$128,619.87   341 lines
                         $114,406.98   of it rests on something assumed
  Labor                  ~$23,149.79   74 lines   ~413.0584 hr
                          $23,149.79   of it rests on something assumed
  Fabrication                   none
  Supervision            ~$40,800.00   1 line   ~480.0000 hr
                          $40,800.00   of it rests on something assumed
  Subcontract           ~$135,964.23   202 lines
                         $135,964.23   of it rests on something assumed
  General conditions      ~$9,850.00   4 lines
                           $9,850.00   of it rests on something assumed
  Job cost              ~$338,383.89   622 lines
  Overhead at 10.00 %    ~$33,838.39
  Profit at 8.00 %       ~$29,777.78
  PRICE                 ~$402,000.06
  ! counted twice: roof is priced whole, and plane 1, plane 2 and 2 more are priced on their own as well: what both carry (its sheathing, its shingles) is in the price twice; take one of the two off

- R2 runs: samplejob.sh every point passes (13 PASS incl. s9, s10); yard.sh every point passes; checksums sixteen 880d9fd3c364b5f7, house 142cf01e4b86939d, sample 6b0eb1955d4381e6 unmoved. Gates not rerun (not asked).
- R3: md 'Round 3' written first (per plane 20/20/14/14, $368.00 x2 $257.60 x2; 12.9373 hr $750.36 x2, 7.1874 hr $416.87 x2; shown amounts add to 2,334.46, exact 2,334.454992); code: lines moved from the roof to each plane; test and s9 moved; s9 checks no 'counted twice' and nothing on the roof
- R3 first run: call399 FAILED (Labor 23149.8 vs 23149.79), samplejob s9 FAIL: the program adds the planes' labor as shown: Labor 23,149.80 / 413.0586 hr, job cost 338,383.90, price 402,000.07 (the 'shown' branch worked by hand in md). Moved my round-2 figures in md, s9 and the test to these.
- R3 final: call399 7 passed; samplejob every point passes (s9 incl. no 'counted twice', nothing on the roof); yard every point passes (run on the same build before the expectation fix, which touched only the script and test); checksums 880d9fd3c364b5f7 / 142cf01e4b86939d / 6b0eb1955d4381e6. Recap: Material 128,619.87 (344), Labor 23,149.80 (77, 413.0586 hr), Supervision 40,800.00, Subcontract 135,964.23, GC 9,850.00, job cost 338,383.90 (628), OH 33,838.39, profit 29,777.78, price 402,000.07.
