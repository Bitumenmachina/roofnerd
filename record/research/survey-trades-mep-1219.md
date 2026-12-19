# Survey: electrical, plumbing and HVAC, from the trade's seat

Written 2026-12-19. What each of the three trades expects to find on its takeoff and bid
sheet for a house, the code minimums it looks for at a glance, what the model holds today,
what the sample house has, and what to put in the sample house. Every number in the
proposals is invented. Claims about other products and codes carry the page they were read
from; "not confirmed" where no page confirmed it.

Sections are written in this order: the model (3) and the sample (4) first, since they were
read from the repository; then for each trade the takeoff (1), the minimums (2) and the
proposal (5).

---

## Part A. The model today, for the three trades (read from the code)

### A1. What any run or placed thing can hold

| What | Held? | Where |
|---|---|---|
| A run of duct, pipe, conduit or cable, piece by piece, with a type | yes | `Kind::Duct/Pipe/Conduit/Cable`, `crates/world/src/components.rs:101-104`; `Segment`, `crates/world/src/building/model.rs:442` |
| A run's size: round (diameter) or rectangular (width × depth), Known/Assumed/Unknown | yes | `SegmentType`, `model.rs:387-399`; said as `3/4" round` or `16" × 8"`, `model.rs:425` |
| A run's material (PVC, PEX, copper, NM cable, sheet metal) | yes, by a Material element named on the run (`pl::material`); the type itself carries none | `MadeOf`, `components.rs:1000`; `Supply` (price, how bought, supplier quotes), `components.rs:1008`; note in `model.rs:47-49` |
| The run's type name (free text: "PVC DWV, 3 in", "NM-B 12/2 w/G") | yes, the name is free; today the sample names types itself as "Pipe 3/4\" round" | `sample.rs:382` |
| Quantity a run is bought by | `true_length` LF only (a duct also `surface_area` SF) | `components.rs:256`, `304-307` |
| A system: one of ten classifications | yes: Supply Air, Return Air, Exhaust Air, Refrigerant, Domestic Cold Water, Domestic Hot Water, Sanitary, Vent, Power, Lighting | `CLASSIFICATIONS`, `crates/world/src/building.rs:140-151` |
| Gas, storm, condensate, outside air as systems | no: a pipe connector can say `gas` or `storm` (`model.rs:567-574`), but no system classification takes them (`model.rs:585`), and no pipe may go on such a system (`building.rs:159`) | model change |
| An element on more than one system | no: `InSystem` is one path | `building.rs:220` |
| Fittings: elbow (bend), tee, cross, change of size (transition), coupling | yes, with size by connector | `FittingKind`, `model.rs:509-515` |
| Fitting angle (90°, 45°, long-sweep, sanitary tee vs wye, P-trap, cleanout) | no as a field; only as the fitting's "what it is" text | `Placed.what`, `model.rs:476` |
| A placed thing (fixture, equipment): what it is, where, height, size, turned, from an item | yes | `Placed`, `model.rs:475-486` |
| An item from a maker's sheet: maker, model, size, weight, division, priced as | yes | `Item`, `model.rs:780-805`; starter items `library/items.csv` |
| A connection on a thing: pipe/duct/conduit/power, what a pipe carries (cold, hot, waste, vent, storm, gas), in/out, place, nominal size, facing | yes | `Connector`, `model.rs:615-637`; `ItemConnection`, `crates/world/src/building/connections.rs:83-107` |
| Takeoff by system: runs by kind and size in LF, placed things counted by what they are, fittings counted by kind and what they are | yes | `SystemTakeoff`, `crates/world/src/building/takeoffs.rs:5-46`, built at `108-217` |
| Clashes, holes to cut through walls and floors, open ends | yes | `crates/world/src/building/clash.rs`; `takeoffs.rs:245-279` |
| Any field of an electrical circuit: breaker amps, poles, volts, wire gauge, conductors, load VA, GFCI/AFCI | no; deliberately not ported ("Not taken: ... what sizes a circuit (`system`, `poles`, `voltage`, `load_va`, `power_factor`, `classification`)", `model.rs:60-62`) | model change |
| A circuit as a thing | only as a System of classification Power or Lighting, by its name (e.g. "Circuit 7, kitchen counts, 20 A"); its breaker and wire then live in names and the cable's type name, not as figures | table change only |
| A panel schedule | only as the panel's connectors: one per circuit, by name (up to 64 a thing, `model.rs:653`) | table change only; no amps column |
| Air flow (CFM), static pressure, heating/cooling load (BTU/h, tons), SEER2/HSPF2, AFUE | no field | model change; can be written into an item's or a placed thing's name or model text only |
| Plumbing fixture units (DFU, WSFU), trap size, GPM | no field; a connector's nominal size is the nearest (`model.rs:626-628`) | model change |
| Pipe slope (1/4 in per ft) | the geometry holds it (a sloped piece has `offset` and `end_offset`, `model.rs:447-449`); no figure says the slope | figure missing |
| Room figure for receptacles: fewest outlets by NEC 210.52(A)(1), 12 ft rule, Assumed | yes | `room_receptacles`, `crates/world/src/building/room_figures.rs:340`; `docs/divisions/README.md:356` |
| Labor per line, three suppliers, assemblies | yes (every line) | `CostLine`, `components.rs:519-590` |

### A2. Starter assemblies and items for these divisions

`library/sixteen-divisions.csv` rows 131-138: one assembly each, all Subcontract, no price:
"Duct run" (by `true_length`), "Pipe run" (by `true_length`), "Plumbing fixture" (1 EA),
"Mechanical equipment" (1 EA), "Conduit run", "Cable run", "Electrical device" (1 EA),
"Electrical equipment" (1 EA). One rate per LF for every size and material of pipe. No
assembly for fittings.

`library/items.csv` rows 42-58: water closet, lavatory, 5 ft bathtub, double-bowl kitchen
sink, 50 gal water heater, heat pump outdoor unit, air handler, 200 A panelboard, duplex
receptacle, switch, ceiling light, 6 in recessed light, smoke alarm, thermostat, 4 × 10
supply register, 20 × 20 return grille, 60 × 32 shower base. No "Priced as" on any of them.
Missing from the item list (each is a table row only): GFCI receptacle, 20 A receptacle,
weatherproof receptacle, 3-way switch, dimmer, CO alarm (combination), exhaust fan,
range hood, garbage disposer, hose bibb, laundry box, floor drain, cleanout, expansion
tank, PRV, main shutoff, furnace, condensate pump, ERV/HRV, dryer vent, bath fan, sump pump.

### A3. Defects found while reading (the sample's own code)

1. **The service conduit's elbow is filed under Division 15.** `crates/world/src/sample.rs:773`
   picks the fitting's division by `name.to_lowercase().contains("conduit")`, but the elbow
   is named "service entrance, elbow 1" (made at `sample.rs:406`), which has no "conduit" in
   it; the `job.kind(path).is_some()` beside it is always true. The estimate shows it at
   `w399-look/estimate.txt` line 1100 as "Fitting, installed" under Mechanical. Fix: take the
   division from the fitting's system's discipline (Electrical is 16), or from the kind of
   connector it joins (`ConnectorKind::Conduit`).
2. **Every plumbing fixture is on "Cold water".** `sample.rs:467-471` puts the lavatories,
   water closets, tubs and kitchen sink on `&cold`. The model holds one system per element
   (`building.rs:220`), so the takeoff lists all fixtures under cold water and none under
   sanitary, where a plumber counts drainage fixture units. Today's model has the remedy
   only in the sample's choice; the right one is a model change (a fixture counted under
   every system its connections carry, which the open-end code already does for connections,
   `takeoffs.rs:263-272`).
3. **Every pipe is one rate per LF** (`sample.rs:777`, `$9.50/LF` for a 1/2 in PEX branch and
   a 4 in building drain alike); every duct `$18/LF` for a 6 in round flex branch and a 20 × 10
   return trunk alike (`sample.rs:776`); every fitting `$38` (`sample.rs:774`).
4. **The second-floor "south bedrooms" are one room** (`sample.rs:334`, 40 × 16 ft, no
   partition) while the mechanical plan serves "bedroom 1" and "bedroom 2" in it
   (`sample.rs:454`). A trade reading registers by room sees two bedrooms that are not there.
5. **The cable type is "the jacket of a 12-2 cable, roughly"** (`sample.rs:505`), Assumed 0.4 in
   round, one type for every circuit: lighting and 20 A kitchen circuits alike.

---

## Part B. The sample house as it is (`sample.rs`, `house` and `house_priced`; the estimate, VIF and clash lists in `w399-look`)

The house: 40 × 28 ft, two storeys (first floor at 0 ft, 10 ft floor to floor; second at
10 ft, 9 ft), a hip roof, eaves at 19 ft. About 1,120 SF a floor, 2,240 SF in all.

| Level | Room (number) | Plan, ft (outside lines, before wall thickness) |
|---|---|---|
| First | living room (101) | 0-40 × 0-16, about 40 × 16 |
| First | kitchen (102) | 0-14 × 16-28, about 14 × 12 |
| First | bath (103) | 14-24 × 16-22, about 10 × 6 |
| First | utility (104) | 14-24 × 22-28, about 10 × 6 (air handler, water heater) |
| First | office (105) | 24-40 × 16-28, about 16 × 12 (panel on its east wall) |
| Second | south bedrooms (201) | 0-40 × 0-16, one room |
| Second | bedroom 3 (202) | 0-14 × 16-28 |
| Second | bath (203) | 14-24 × 16-22 |
| Second | hall closet (204) | 14-24 × 22-28 |
| Second | bedroom 4 (205) | 24-40 × 16-28 |

No stair, no hall, no laundry, no garage, no exterior outlets are in the model.

**Electrical today:** a 200 A meter socket and a 200 A panelboard (`sample.rs:502-503`), a 2 in
service conduit with one elbow, four cables ("kitchen circuit", "living circuit", "first-floor
lights", "second-floor lights", `sample.rs:506-513`), 2 duplex receptacles and 2 ceiling
lights. No switches, no smoke alarms, no GFCI or AFCI, no breaker or wire size, no circuit
numbers, no bath or laundry or bedroom circuits, no range, dryer, water heater or HVAC
circuits. Division 16 is 24 lines, about $4,669 (estimate line 1262).

**Plumbing today:** a 50 gal water heater (Assumed), 2 lavatories, 2 water closets, 2 tubs, a
double-bowl kitchen sink; 1 in water service, 3/4 in mains and risers, 1/2 in branches; one
hot branch with no size (an Unknown on the VIF list); 3 in stack, 4 in building drain, 3 in WC
arms, 2 in tub and kitchen arms, 1 1/2 in lav arms, 2 in vent through the roof
(`sample.rs:465-499`). No material on any pipe. No traps, cleanouts, shutoffs, hose bibbs,
washer box, dishwasher, ice maker, gas, PRV or expansion tank. Every pipe $9.50/LF.

**HVAC today:** an air handler and a heat pump (both Assumed, "the unit is not specified");
supply trunks 16 × 8, 14 × 8, 12 × 8; 6 in round branches; 9 ceiling registers all
"4 × 10"; a 20 × 10 return riser and two 20 × 20 return grilles; a 7/8 in refrigerant line
(one line where a line set is two) (`sample.rs:444-462`). No CFM, no tonnage, no
thermostat placed, no bath or kitchen exhaust, no dryer vent, no condensate drain, no
registers in the baths. Every duct $18/LF; every fitting $38.

**Clashes and VIF:** 11 in the same space (5 findings, 6 to verify), 10 set against, 47
holes. The most dollars on the VIF list ride on the heat pump ($7,800), air handler ($4,300),
and the water heater against three cold pipes (`vif.txt` lines 1-8).

---

## Part C. Electrical (Division 16)

### C1. What the electrician's takeoff and bid sheet holds for a house

Read from the makers' and publishers' pages:

- **Counts by device and fixture, each (EA); lengths of conduit and wire (LF).** Takeoff programs
  count "devices, fixtures, panels, and equipment" off the plans and measure conduit and wire
  runs, totalling "the conduit footage and the length of every conductor" on a run
  ([zzTakeoff, electrical](https://www.zztakeoff.com/trades/electrical-takeoff-software)).
  PlanSwift's page names counting "wiring devices" and fixtures and measuring "lengths of conduit
  and wire" ([PlanSwift](https://www.planswift.com/estimating/electrical-estimating-software/)).
- **Assemblies: one device count carries its box, plate, connectors, wire and labor**
  ([zzTakeoff](https://www.zztakeoff.com/trades/electrical-takeoff-software)).
- **Organized by system, circuit or feeder** ("Categorize by system, circuit, or feeder",
  [zzTakeoff](https://www.zztakeoff.com/trades/electrical-takeoff-software)).
- **Residential work: standard circuits, NM ("Romex") cable, a basic panel schedule**
  (summarized from [Simpro, electrical estimating software](https://www.simprogroup.com/blog/electrical-estimating-software); vendor page).
- **Per-opening pricing is common for new houses**: a set price for each hole (receptacle, switch,
  light outlet), each device in a multi-gang box counted, then the service, panel, feeders and
  fixtures added on top ([ECN forum thread](https://www.electrical-contractor.net/forums/ubbthreads.php/topics/18374.html);
  [EC&M, estimating in a variety of categories](https://www.ecmag.com/magazine/articles/article-detail/vive-la-difference--how-to-estimate-projects-in-a-variety-of-categories)).
  So the electrician reads the house as **openings by room**, then **circuits on a panel schedule**,
  then **service and equipment**.
- **The panel schedule's columns** (circuit number, what it feeds, breaker amps and poles,
  wire, AFCI/GFCI): standard practice, but no maker's page read here lists the columns; **not
  confirmed** from a page.

The rows an electrician expects for a house, with units:

| Row | Unit | Sizes / what it says |
|---|---|---|
| Service: meter socket, service entrance conduit and conductors, main breaker | EA, LF | 200 A, 120/240 V, 1 ph; conduit trade size |
| Panelboard | EA | amps, spaces, main breaker |
| Branch circuits (panel schedule) | EA | circuit no., load, breaker A and poles, wire (14/2, 12/2, 10/3, 6/3 NM-B), AFCI / GFCI / dual |
| Receptacles: duplex 15 A, 20 A, GFCI, weather-resistant in-use, range 50 A, dryer 30 A | EA (openings) | by room |
| Switches: single-pole, 3-way, dimmer | EA (openings) | by room |
| Light outlets: ceiling box, recessed can, exterior fixture | EA | by room |
| Smoke and CO alarms, interconnected, hardwired | EA | by level and bedroom |
| Appliance and equipment connections: range, dryer, water heater, dishwasher, disposer, hood, heat pump with disconnect, air handler | EA | each with its circuit |
| NM cable by size | LF | 14/2, 12/2, 12/3, 10/2, 10/3, 6/3 |
| Boxes, plates | EA | from the device counts (assembly) |

### C2. Minimums a US house must have, at a glance (2023 NEC; IRC 2021 for alarms)

States adopt the NEC on their own schedule; the 2023 edition was read.

- **Receptacles on walls:** any wall 2 ft or wider; no point along the floor line more than 6 ft from
  one, NEC 210.52(A) ([Mike Holt, 2023 NEC 210.52](https://www.mikeholt.com/files/PDF/23_UNEC1_210.52.pdf)).
- **Countertops:** no point along the counter wall more than 2 ft from a receptacle, 210.52(C)(1);
  on or within 20 in above the counter; an island or peninsula gets one or the provision for one,
  210.52(C)(2) (same source).
- **Kitchen circuits:** at least two 20 A small-appliance circuits feed the counter receptacles,
  210.52(C)(3), 210.11(C)(1); they feed no lighting or other rooms (same source;
  [EC&M Code Q&A, additional branch circuits](https://www.ecmweb.com/national-electrical-code/qa/article/20901729/code-qa-additional-branch-circuit-requirements-for-dwelling-units)).
- **Laundry:** one 20 A circuit, 210.11(C)(2), and a receptacle where the laundry goes, 210.52(F)
  (same two sources).
- **Bath:** one 20 A circuit for bathroom receptacles, 210.11(C)(3); a receptacle within 3 ft of the
  outside edge of each basin, 210.52(D) (same two sources).
- **Outside:** one receptacle at the front and one at the back, reachable from grade, not over 6 1/2 ft,
  210.52(E)(1); one at any deck, porch or balcony, 210.52(E)(3) ([Mike Holt 210.52](https://www.mikeholt.com/files/PDF/23_UNEC1_210.52.pdf)).
- **Hallway 10 ft or longer:** one receptacle, 210.52(H); a foyer over 60 SF: one on each wall 3 ft or
  wider, 210.52(I) (same source).
- **GFCI (125-250 V receptacles):** bathrooms, garages, outdoors, crawl spaces, basements, kitchens
  (all receptacles), within 6 ft of any sink, within 6 ft of a tub or shower, laundry areas, indoor
  damp and wet locations, 210.8(A) ([Mike Holt, 2023 NEC 210.8](https://www.mikeholt.com/files/PDF/23UNEC1_210.8.pdf)).
- **AFCI (120 V, 15 and 20 A circuits):** kitchens, family, dining and living rooms, parlors, libraries,
  dens, bedrooms, sunrooms, recreation rooms, closets, hallways, laundry areas, similar rooms,
  210.12(B); not required for bathrooms, garages or outside ([Mike Holt, 2023 NEC 210.12](https://www.mikeholt.com/files/PDF/23_CC_210.12.pdf)).
- **Switched light:** a wall-switched lighting outlet in every habitable room and bathroom (a switched
  receptacle may stand in, but not in a kitchen or bath); one in each hallway, stairway and attached
  garage, 210.70(A) ([EC&M, lighting outlet requirements](https://www.ecmweb.com/national-electrical-code/code-qa-lighting-outlet-requirements)).
  Outdoor entrances: a switched light is required; exact wording **not confirmed** from the page read.
- **Wire to breaker:** 14 AWG copper on 15 A, 12 AWG on 20 A, 10 AWG on 30 A, 240.4(D)
  ([EC&M, Code requirement for sizing overcurrent protection](https://www.ecmweb.com/qa/stumped-code-code-requirement-sizing-overcurrent-protection-conductors);
  [Encore Wire ampacity table](https://encorewire.com/products/tools-and-resources/calculators/wire-size-table.html)).
- **Service:** a one-family house's service disconnect is at least 100 A, 3-wire, 230.79(C), and is
  sized by the Article 220 load calculation ([EC&M, Electrical Services Part 2](https://www.ecmweb.com/code-basics/electrical-services-part-2)).
- **Smoke alarms:** in each sleeping room, outside each separate sleeping area near the bedrooms, and
  on each storey including basements; interconnected where more than one is needed, IRC R314.3
  ([Boise, IRC smoke alarm handout](https://www.cityofboise.org/media/14976/441_irc-handout-smoke-alarm_may-2022.pdf)).
- **CO alarms:** outside each sleeping area near the bedrooms, where the house has a fuel-burning
  appliance or an attached garage, IRC R315 ([Anne Arundel County, CO alarms](https://www.aacounty.org/sites/default/files/2023-08/CARBON%20MONOXIDE%20ALARMS.pdf)).
  The sample house is all-electric with no garage, so CO alarms are not required by this rule;
  combination alarms are still common (choice, not code).

### C3. What the model can hold, row by row

| Electrician's row | Today | How |
|---|---|---|
| Devices and lights by room, each | **yes** | Fixture with `Placed.what` ("GFCI receptacle, 20 A, WR"), in its storey; room is found by position (`model.rs:475`) |
| A device's own type (GFCI, 3-way, dimmer, 20 A) | **table change**: an item row each in `library/items.csv`, or the `what` text | `Item`, `model.rs:780` |
| Circuit as a group of devices | **table change**: a System of classification Power or Lighting per circuit, named with its number, breaker and wire ("12 — Bath 1 recp., 20 A 1P, 12/2, GFCI") | `SystemInfo`, `building.rs:135`; takeoff by system, `takeoffs.rs:18` |
| Breaker amps, poles, AFCI/GFCI as figures | **cannot** (names only) | not ported, `model.rs:60-62` |
| Panel schedule | **table change** in part: one named connection on the panel per circuit, up to 64 (`model.rs:653`); no amps column | `Connectors` |
| Wire size and type (12/2 NM-B) | **table change**: a cable type named for it, and a Material "NM-B 12/2 w/G" priced per LF on the cable (`MadeOf`) | `SegmentType` + `MadeOf`, `components.rs:1000` |
| Conductor count / gauge as a figure; voltage drop; load VA | **cannot** | model change |
| Openings count per room, to price per opening | **yes**: every device is one fixture, one line "1 EA"; a room-level count of openings is **not** a figure | `takeoffs.rs:160-173` counts by what it is per system, not per room |
| Required receptacles by NEC 210.52(A) | **yes** (Assumed), the room's `receptacles` figure | `room_figures.rs:340` |
| Countertop, bath, hallway, outdoor rules; GFCI/AFCI where required | **cannot**: no check | model change |
| Service: meter, conduit, main | **yes** (equipment and conduit) | `sample.rs:502-504` |
| Electrical fittings filed under 16 | **defect in the sample**, not the model | `sample.rs:773` |

### C4. Proposal for the sample house (Electrical)

All-electric house: heat pump with air handler and strip heat, electric water heater, electric range
and dryer. Every size below is made up; mark sizes "Assumed: sized by rule of thumb; no load
calculation has been done", as the sample already does (`sample.rs:236`).

**Service and panel** (office 105, east wall, as today)

| Thing | Kind | Size / what it is | Where |
|---|---|---|---|
| Meter socket | equipment | 200 A, ring type (as today) | outside east wall, (40.45, 20.0) |
| Service entrance | conduit | 2 in Sch 80 PVC, underground lateral; 2 elbows (as today, plus the sweep at the trench) | meter down and east |
| Service conductors | cable | 4/0-4/0-2/0 Al URD (name only; a cable run in the conduit) | in the service conduit |
| Panelboard | equipment | 200 A main breaker, 40 spaces, 120/240 V 1 ph | office east wall (39.55, 20.0) |
| Ground rods and bond | fixture ×2 + cable | 2 rods 5/8 × 8 ft; 4 AWG bare Cu | outside east wall |
| Heat pump disconnect | equipment | 60 A non-fused, WR | beside heat pump (43, 26.8) |

**Panel schedule** (each circuit a System by this name; cable type and material as shown)

| Ckt | Feeds | Breaker | Wire | Protection | Lighting/Power |
|---|---|---|---|---|---|
| 1-3 | Range, kitchen | 50 A 2P | 6/3 NM-B | | Power |
| 2-4 | Air handler with 10 kW strip heat | 60 A 2P | 6/2 NM-B | | Power |
| 5-7 | Heat pump, 2 1/2 ton | 30 A 2P | 10/2 NM-B | | Power |
| 6-8 | Water heater, 50 gal, 4.5 kW | 30 A 2P | 10/2 NM-B | | Power |
| 9-11 | Dryer, utility | 30 A 2P | 10/3 NM-B | | Power |
| 10 | Kitchen counter SA-1 | 20 A 1P | 12/2 NM-B | dual function (AFCI/GFCI) | Power |
| 12 | Kitchen counter SA-2 | 20 A 1P | 12/2 NM-B | dual function | Power |
| 13 | Dishwasher | 20 A 1P | 12/2 NM-B | dual function | Power |
| 14 | Disposer | 20 A 1P | 12/2 NM-B | dual function | Power |
| 15 | Refrigerator | 20 A 1P | 12/2 NM-B | dual function | Power |
| 16 | Range hood | 15 A 1P | 14/2 NM-B | AFCI | Power |
| 17 | Laundry (washer) | 20 A 1P | 12/2 NM-B | dual function | Power |
| 18 | Bath receptacles, both baths | 20 A 1P | 12/2 NM-B | GFCI | Power |
| 19 | Bath fans and lights, both baths | 15 A 1P | 14/2 NM-B | | Lighting |
| 20 | Living room receptacles | 20 A 1P | 12/2 NM-B | AFCI | Power |
| 21 | Office receptacles | 20 A 1P | 12/2 NM-B | AFCI | Power |
| 22 | First-floor lights | 15 A 1P | 14/2 NM-B | AFCI | Lighting |
| 23 | Bedroom 1 and 2 receptacles and lights | 15 A 1P | 14/2 NM-B | AFCI | Power |
| 24 | Bedroom 3 and 4 receptacles and lights | 15 A 1P | 14/2 NM-B | AFCI | Power |
| 25 | Second-floor hall lights, smoke alarms | 15 A 1P | 14/3 NM-B (interconnect) | AFCI | Lighting |
| 26 | Exterior receptacles and lights | 20 A 1P | 12/2 NM-B | GFCI | Power |
| 27 | Attic and air handler service receptacle | 20 A 1P | 12/2 NM-B | GFCI | Power |

22 circuits (5 two-pole, 17 one-pole), 27 spaces used of 40.

**Devices by room** (every one a fixture on the circuit above; counts follow C2; the room's
`receptacles` figure should agree with the wall-receptacle count, and a judge should check it does)

| Room | Receptacles | Switches | Lights | Other |
|---|---|---|---|---|
| Living room 101 (40 × 16) | 10 duplex 15 A TR (ckt 20) | 4 SP at the door and hall doors, 2 three-way at the front door and the stair | 6 recessed 6 in, 1 ceiling box at entry (ckt 22) | smoke alarm 1 (storey alarm, ckt 25 via interconnect) |
| Kitchen 102 (14 × 12) | 5 GFCI 20 A on the counters (ckts 10, 12, alternate), 1 wall duplex; range 50 A, 3-wire (ckt 1); dishwasher, disposer and refrigerator receptacles (ckts 13-15) | 2 SP (lights, under-cabinet), 1 disposer switch | 4 recessed 6 in, 1 pendant over the sink, 3 under-cabinet strips | range hood connection (ckt 16) |
| Bath 103 (10 × 6) | 1 GFCI 20 A within 3 ft of the lav (ckt 18) | 2 SP (light, fan) | 1 vanity light, 1 fan/light (ckt 19) | |
| Utility 104 (10 × 6) | 1 GFCI 20 A washer (ckt 17); dryer 30 A, 4-wire (ckt 9) | 1 SP | 1 ceiling | water heater and air handler disconnects or whips (ckts 2-4, 6-8) |
| Office 105 (16 × 12) | 5 duplex 15 A TR (ckt 21) | 1 SP | 1 ceiling | panel here |
| Bedroom 1 (proposed, see below) | 4 duplex (ckt 23) | 1 SP | 1 ceiling box (fan-rated) | smoke alarm |
| Bedroom 2 (proposed) | 4 duplex (ckt 23) | 1 SP | 1 ceiling box (fan-rated) | smoke alarm |
| Second-floor hall (proposed) | 1 duplex (210.52(H)) (ckt 25) | 2 three-way (stair) | 2 ceiling | smoke alarm (outside sleeping area) |
| Bedroom 3 202 (14 × 12) | 4 duplex (ckt 24) | 1 SP | 1 ceiling box | smoke alarm |
| Bath 203 (10 × 6) | 1 GFCI 20 A (ckt 18) | 2 SP | 1 vanity, 1 fan/light (ckt 19) | |
| Hall closet 204 | | 1 SP | 1 LED closet light | |
| Bedroom 4 205 (16 × 12) | 5 duplex (ckt 24) | 1 SP | 1 ceiling box | smoke alarm |
| Outside | 2 GFCI WR in-use (front, back) (ckt 26), 1 GFCI WR at the heat pump (ckt 27) | 1 SP at the front door | 2 wall lanterns at the door(s) | heat pump disconnect |

Totals to show on the takeoff (by count of fixtures, worked from the table): 50 receptacle
outlets (including range, dryer and appliance receptacles), 23 switches, 30 light outlets, 6 smoke alarms (interconnected, hardwired with battery), 1 panel, 1 meter,
1 disconnect, 22 circuits.

**The south bedrooms** are one 40 × 16 room in the model (`sample.rs:334`) while HVAC serves
"bedroom 1" and "bedroom 2" in it. The electrician's count needs real rooms: add two partitions on
the second floor, at x = 14 and x = 24 from y = 0 to y = 16, giving bedroom 1 (201, 14 × 16), a
hall and stair landing (206, 10 × 16) and bedroom 2 (207, 16 × 16), with doors in the hall
partition to each. This is the architect's change and touches every trade's figures; it needs a
call before it is made. There is no stair anywhere in the model, and only one outside door
(front); the NEC "back" receptacle is placed at the north wall all the same.

**Cable runs:** one home run per circuit from the panel (about 15-55 LF each, drawn along the
first-floor ceiling and up the wet wall), then device to device. Lengths are the model's own
(true_length); no figure is typed.

### C5. What the electrician would still miss (needs the model to grow), most important first

1. **Circuit as a thing with breaker amps, poles, wire and AFCI/GFCI as fields**, and a panel
   schedule written from them (today: names only).
2. **Openings per room** as a figure and a per-opening price (today: one line per device).
3. **Code checks against C2**: counter spacing, GFCI/AFCI where required, small-appliance and bath
   circuits, smoke alarm placement; each a flag on the VIF list, Assumed.
4. **A device on more than one system** is not needed for electrical, but **a fitting's division by
   its system** is (sample defect, A3.1).
5. Load calculation (Article 220) to size the service; voltage drop: last.


## Part D. Plumbing (Division 15, plumbing)

### D1. What the plumber's takeoff and bid sheet holds for a house

- **Fixtures counted first, each (EA); then pipe by the foot, by size and material, system by system
  (domestic water, sanitary and vent, storm); then fittings, valves and connections, each.** A
  sample takeoff workbook keeps supply footage "by pipe size and material (copper, PEX, CPVC)",
  DWV sizes "1.5", 2", 3", 4", 6"", fixtures by type, valves and fittings each, and on every row a
  $/unit and labor hours ([Vertigraph, plumbing takeoff](https://www.vertigraph.com/plumbing-takeoff-software)).
- **One row per size and material, each with its own unit cost**, e.g. 1/2 in copper, 3/4 in copper,
  1 in PEX, 3 in PVC DWV; every run brings its fittings, valves and connections to be counted
  (vendor guidance summarized in search results from
  [Simpro, commercial plumbing takeoff](https://www.simprogroup.com/blog/take-off-commercial-plumbing-job);
  the page itself refused a direct read, so the wording is **not confirmed** first-hand).
- Assemblies grouping pipe, fixtures and fittings; linear footage of supply and drain piping
  ([PlanSwift, plumbing estimating](https://planswiftactivations.app.constructconnect.com/estimating/plumbing-estimating-software/), from search summary; **not confirmed** first-hand).
- Residential plumbers commonly bid by **rough-in per fixture** plus a trim-out per fixture and the
  water heater and service as their own lines: practice, **not confirmed** from a page read here.

The rows a plumber expects for a house:

| Row | Unit | Sizes / what it says |
|---|---|---|
| Fixture schedule: tag, fixture, maker and model, trap size, supply size, DFU | EA | WC 1.6 gpf, lav, tub/shower with valve, kitchen sink, dishwasher, washer box, hose bibb, ice maker box |
| Water service: tap or meter to the house, main shutoff, PRV if over 80 psi | LF, EA | 1 in PE or Type K copper |
| Water distribution: cold and hot, by size and material | LF | 3/4 in and 1/2 in PEX (or Type L copper, CPVC) |
| DWV: building drain, stack, branches, arms, vents, by size and material | LF | 4, 3, 2, 1 1/2 in PVC Sch 40 DWV (or ABS, cast iron) |
| Fittings by kind and size: sanitary tee, wye, long-sweep 1/4 bend, closet bend and flange, P-trap, cleanout, vent flashing | EA | |
| Valves: fixture stops, ball valves, tub/shower valve, hose bibbs | EA | |
| Water heater: size, fuel, T&P relief and discharge, pan, expansion tank | EA | 50 gal electric |
| Gas piping, if any | LF | not in this house |

### D2. Minimums a US house must have, at a glance (IRC 2024, the plumbing chapters; the IPC and UPC differ, and several states use the UPC)

- **DFU by fixture** (Table P3004.1): lavatory 1, bathtub 2, shower 2, kitchen sink 2, dishwasher 2,
  clothes washer standpipe 2, WC 1.6 gpf 3; full-bath group (tub, 1.6 gpf WC, lav) 5; two baths 8;
  kitchen group 2; laundry group 3 ([IRC 2024 ch. 30 on UpCodes](https://up.codes/viewer/general-services-administration/irc-2024/chapter/30/sanitary-drainage)).
- **Drain sizes by DFU** (Table P3005.4.1): horizontal branch 1 1/2 in to 3 DFU, 2 in to 6, 3 in to 20,
  4 in to 160; stack 1 1/2 in 4, 2 in 10, 3 in 48; no water closet on a pipe under 3 in (same page).
- **Building drain** (Table P3005.4.2): 3 in to 42 DFU, 4 in to 216 DFU at 1/4 in per ft (same page).
- **Slope:** 1/4 in per ft for 2 1/2 in and smaller; 1/8 in per ft for 3 in and larger, P3005.3 (same page).
- **Cleanouts:** every 100 ft of horizontal drain; at the building drain and sewer junction or within
  10 ft upstream; 18 in clearance, P3005.2 (same page).
- **Traps** (Table P3201.7): lavatory 1 1/4 in, bathtub 1 1/2, kitchen sink 1 1/2, dishwasher 1 1/2,
  laundry tub 1 1/2, washer standpipe 2, floor drain 2, shower 1 1/2 at 5.7 gpm or less
  ([IRC 2024 ch. 32](https://up.codes/viewer/general-services-administration/irc-2024/chapter/32/traps)).
- **Vents:** at least one vent to the outdoors, P3102.1; 6 in above the roof, P3103.1; no vent under
  1 1/4 in nor under half the drain served, P3113.1; 3 in through the roof where the winter design
  temperature is 0 °F or colder, P3103.2; trap arm to vent at most 5 ft (1 1/4 in trap), 6 ft (1 1/2),
  8 ft (2), 12 ft (3), Table P3105.1; air admittance valves allowed, one stack still to open air,
  P3114 ([IRC 2024 ch. 31](https://up.codes/viewer/general-services-administration/irc-2024/chapter/31/vents)).
- **Water service** not under 3/4 in, P2903.8; static pressure not over 80 psi, else a PRV,
  P2903.3.2; a main shutoff near the entrance of the service, P2903.10.1; a shutoff on each fixture
  supply (tub and shower excepted), P2903.10.3; hose bibbs with a vacuum breaker, P2902.4.3;
  WSFU: lav 0.7, kitchen sink 1.4, tub 1.4, tank WC 2.2, hose bibb 2.5 combined, Table P2903.7
  ([IRC 2024 ch. 29](https://up.codes/viewer/general-services-administration/irc-2024/chapter/29/water-supply-and-distribution)).
  The table of minimum fixture supply pipe sizes was **not confirmed** (not reached on the page).
- **Water heater:** T&P relief, discharge by gravity to an air gap in the same room, P2804; a pan
  1 1/2 in deep with a 3/4 in drain where a leak would do damage, P2801.5; a pressure-control device
  (expansion tank) where a check valve or PRV closes the system, P2903.4
  ([IRC 2024 ch. 28](https://up.codes/viewer/general-services-administration/irc-2024/chapter/28/water-heaters);
  P2903.4 from ch. 29 above).
- **Pipe materials** for distribution: PEX (ASTM F876), copper Types K, L, M (ASTM B88), CPVC (ASTM D2846),
  rated 100 psi at 180 °F, Table P2906.5 (ch. 29 page above).

### D3. What the model can hold, row by row

| Plumber's row | Today | How |
|---|---|---|
| Fixture schedule (count by type) | **yes** | Fixture with `Placed.what`; takeoff counts by what it is per system, `takeoffs.rs:160-173` |
| Maker, model, trap size, supply size per fixture | **yes** in part: maker and model on the item (`model.rs:782-783`); trap and supply as connection sizes (`ItemConnection.size`, `connections.rs:105`) | table change: fill `library/items.csv` and the items' connection rows |
| DFU, WSFU, gpf, gpm | **cannot** as figures | model change |
| A fixture listed under sanitary as well as cold and hot | **cannot**: one system per element (`building.rs:220`) | today put it on Sanitary; model change to count it under each system its connections carry |
| Pipe by size | **yes** | `SegmentType` round, `model.rs:402`; takeoff line per size, `takeoffs.rs:3-15` |
| Pipe by material, priced per size and material | **table change**: a Material element per size and material ("PEX-A, 3/4 in", "PVC Sch 40 DWV, 3 in") with its $/LF and three quotes, named on each pipe (`MadeOf`), lines `of_material` | `components.rs:1000-1014`, `566` |
| Systems: cold, hot, sanitary, vent | **yes** | `CLASSIFICATIONS`, `building.rs:140-151` |
| Gas, storm, condensate | **cannot** as systems | `model.rs:585`, `building.rs:159` |
| Fittings: tee, wye, bend, transition, coupling, with size | **yes** by kind (`model.rs:509`), the angle and DWV pattern (sanitary tee, wye, long sweep, closet bend, P-trap) in `what` text | table change |
| Valves, cleanouts, hose bibbs, washer box, PRV, expansion tank | **table change**: as fixtures or fittings named so, or equipment (expansion tank) | no valve kind |
| Slope of a drain | geometry **yes** (`offset`/`end_offset`, `model.rs:447-449`); a figure that says "1/4 in per ft" **no** | model change (a measure) |
| Water heater size, fuel, T&P, pan | **yes** as equipment and its name; pan and T&P as named fixtures | table change |
| Labor per fixture, rough-in and trim as two lines | **yes** (two cost lines on an assembly) | `CostLine`, `components.rs:519` |

### D4. Proposal for the sample house (Plumbing)

All supply PEX-A with expansion fittings, 1 in PE water service, PVC Sch 40 DWV, electric water heater.
Sizes are sample-plan values; fixtures from the starter items.

**Fixture schedule** (put every fixture on **Sanitary**, the system its drainage units are counted on;
its cold and hot connections stay as they are)

| Tag | Room | Fixture | Trap | Cold / hot | DFU (Table P3004.1) | Where (ft) |
|---|---|---|---|---|---|---|
| P-1 | Bath 103 | Water closet, 1.6 gpf, floor-mount, 12 in rough | integral, 3 in closet bend | 1/2 in / – | 3 | (18.5, 20.8), as today |
| P-2 | Bath 103 | Lavatory, vanity top, 1 1/2 in drain | 1 1/4 in (1 1/2 in used) | 1/2 / 1/2 | 1 | (16.0, 21.2), as today |
| P-3 | Bath 103 | Bathtub 5 ft with tub/shower valve | 1 1/2 in | 1/2 / 1/2 | 2 | (22.6, 19.2), as today |
| P-1 | Bath 203 | Water closet, as above | | | 3 | (18.5, 20.8) |
| P-2 | Bath 203 | Lavatory, as above | | | 1 | (16.0, 21.2) |
| P-3 | Bath 203 | Bathtub, as above | | | 2 | (22.6, 19.2) |
| P-4 | Kitchen 102 | Kitchen sink, double bowl, with disposer | 1 1/2 in | 1/2 / 1/2 | 2 | (11.0, 27.0), as today |
| P-5 | Kitchen 102 | Dishwasher (on the sink's trap by an air gap or high loop) | – | – / 3/8 in | 0 (kitchen group 2) | (8.5, 27.0) |
| P-6 | Kitchen 102 | Ice maker box, recessed | – | 1/4 in / – | – | (1.5, 22.0), at the refrigerator |
| P-7 | Utility 104 | Washer box, recessed, with 2 in standpipe | 2 in | 1/2 / 1/2 | 2 | (21.5, 27.6) north wall |
| P-8 | Outside | Hose bibb, frost-free, with vacuum breaker | – | 1/2 in / – | – | south wall (10, 0) and north wall (30, 28) |
| WH-1 | Utility 104 | Water heater, 50 gal electric, 4.5 kW, T&P relief, pan with 3/4 in drain, 2 gal expansion tank | – | 3/4 / 3/4 | – | (16.0, 26.5), as today |

DFU worked by hand: two full baths = 8 (multiple-bath group, Table P3004.1); kitchen group 2;
clothes washer 2. **Total 12 DFU** on a 4 in building drain at 1/4 in/ft (good for 216) and a 3 in stack
(good for 48). WSFU (Table P2903.7, combined): 2 × (2.2 + 0.7 + 1.4) + 1.4 + 1.4 (washer, not confirmed,
taken as the tub's value) + 2 × 2.5 = 16.4 WSFU; the service stays 1 in (Assumed: sized by rule of thumb).

**Pipe, by system, size and material** (each a Material element, priced per LF; made-up rates)

| System | Run (as in `sample.rs` or new) | Size | Material | About LF |
|---|---|---|---|---|
| Domestic Cold Water | water service | 1 in | PE (CTS) 200 psi, then PEX-A inside | 20 |
| Domestic Cold Water | cold main, riser, header | 3/4 in | PEX-A | 40 |
| Domestic Cold Water | cold branches to fixtures, washer, hose bibbs, ice maker | 1/2 in (ice maker 1/4 in) | PEX-A | 85 |
| Domestic Hot Water | hot main, riser, header | 3/4 in | PEX-A | 30 |
| Domestic Hot Water | hot to the kitchen sink (Unknown size today: keep it Unknown, it is a VIF question on purpose) | ? | PEX-A | 12 |
| Domestic Hot Water | hot branches | 1/2 in | PEX-A | 30 |
| Sanitary | building drain | 4 in | PVC Sch 40 DWV | 9 + 5 ft out to the sewer |
| Sanitary | soil stack | 3 in | PVC Sch 40 DWV | 13 |
| Sanitary | WC arms | 3 in | PVC Sch 40 DWV | 4 |
| Sanitary | tub, kitchen sink, washer standpipe arms | 2 in | PVC Sch 40 DWV | 25 |
| Sanitary | lav arms | 1 1/2 in | PVC Sch 40 DWV | 7 |
| Vent | stack vent through the roof | 3 in (cold-climate rule; 2 in today) | PVC Sch 40 DWV | 12 |
| Vent | individual vents: kitchen sink, washer, lav and tub on each floor (tie into the stack vent above the flood rim) | 1 1/2 in | PVC Sch 40 DWV | 45 |
| Other | water heater T&P discharge and pan drain | 3/4 in | CPVC | 10 |

The kitchen sink drain runs about 11 ft to the stack at the building drain (`sample.rs:498`) with no
vent: past the 6 ft trap-to-vent limit for a 1 1/2 in trap (Table P3105.1). Give it a 1 1/2 in vent
(or an AAV under the sink, named as such). This is a believable finding for the plumber's seat and
should stay on the VIF list until a vent is drawn.

**Fittings and valves** (fittings at joins as the model makes them; add tees where branches leave a
main, which the sample joins today without a fitting)

| What | Kind in the model | Size | About EA |
|---|---|---|---|
| Closet bend 3 in and flange 4 × 3 | bend | 3 in | 2 |
| Sanitary tee 3 × 3 × 2 (tub, lav at stack) | tee | 3 in | 4 |
| Combination wye and 1/8 bend (building drain) | tee | 4 × 3, 4 × 2 | 2 |
| Long-sweep 1/4 bend at the base of the stack | bend | 4 in | 1 |
| P-trap | fitting, `what` "P-trap" | 1 1/2, 2 in | 6 |
| Cleanout, at the base of the stack and where the drain leaves the house | fitting, `what` "cleanout with plug" | 4 in | 2 |
| Vent flashing (roof) | fitting | 3 in | 1 |
| PEX tees | tee | 3/4 × 1/2 | 12 |
| Main shutoff, full-port ball valve | fitting, `what` "ball valve" | 1 in | 1 |
| Fixture stops, 1/4-turn | fitting | 1/2 × 3/8 | 14 |
| Water heater shutoff | fitting | 3/4 in | 1 |
| PRV (only if street pressure is over 80 psi: VIF question, Unknown) | fitting | 1 in | 1 |

**Prices that a plumber would believe** (made up, by size and material, per LF installed):
1/2 in PEX $4.10, 3/4 in PEX $5.60, 1 in PE $6.80, 1 1/2 in PVC $11.50, 2 in PVC $13.75, 3 in PVC
$19.50, 4 in PVC $24.00. Fixtures: rough-in and trim as two lines per fixture (e.g. WC rough $310,
set $185; tub rough with valve $520, set $240). Water heater set and connected $1,450 with the tank
priced as material.

### D5. What the plumber would still miss (needs the model to grow), most important first

1. **A fixture counted under every system its connections carry** (today one system; all fixtures
   show under cold water, A3.2).
2. **DFU and WSFU as figures**, summed by system and set against the drain and pipe sizes of
   Tables P3005.4.1, P3005.4.2 and P2903.7: the plumber's first check.
3. **A slope figure on a drain** (1/4 in per ft, 1/8 in per ft) from the geometry it already has.
4. **Trap-to-vent distance check** (Table P3105.1) and "fixture with no vent" as a VIF question.
5. **Gas as a system** (the connector already says `gas`, `model.rs:573`) for a house that has one.
6. Valve as a kind of its own; a tee made where a branch leaves a main.


## Part E. HVAC (Division 15, mechanical)

### E1. What the HVAC contractor's takeoff and design sheets hold for a house

The HVAC contractor's paper on a house is a load calculation, an equipment selection and a duct
layout, then a takeoff of duct, fittings, registers and equipment. Read from a maker's sample
reports (Wrightsoft's, as published):

- **Load report (Manual J):** design conditions (indoor and outdoor temperatures), heating and
  cooling loads in Btuh by component (walls, glazing, doors, ceilings, floors, infiltration, ducts,
  internal gains), latent load, "Req. total capacity at 0.70 SHR" in tons, and **room by room**:
  room name, area, heating and cooling Btuh, "Air required (cfm)"
  ([Wrightsoft sample Right-J report](https://www.wrightsoft.com/wp-content/uploads/2023/11/RJMReport.pdf)).
- **Equipment summary (Manual S):** AHRI reference number, efficiency (AFUE, SEER), heating and
  cooling output, "Actual air flow" cfm, air flow factor (same report).
- **Duct report (Manual D):** external and available static pressure (in H2O), friction rate
  (in/100 ft), total effective length; **supply branch table**: room name, design Btuh, heating and
  cooling cfm, friction rate, diameter (in), rectangular size, material ("ShMt"), length, effective
  length, the trunk it is on; **supply and return trunk tables**: cfm, velocity (fpm), diameter,
  rectangular size, material; **return branch table** with grille size and cfm
  ([sample duct report, published by a building department](https://grimsby.ca/media/aswg2son/ductreportexample.pdf)).
- The program makes "a register per room with the needed cfm" once the load is run, and the
  designer sets its size ([ACHR News on Wrightsoft's duct design](https://www.achrnews.com/articles/91788-wrightsoft-corp-ductwork-design-software)).
- Manual D turns room cfm into trunk and branch sizes from friction rate, effective length and
  velocity ([ACCA, Manual D](https://www.acca.org/store/manual-d)); a trunk steps down as branches
  leave it (practice; [ACHR News, room airflow in six steps](https://www.achrnews.com/articles/137148-duct-dynasty-estimate-room-airflow-in-six-steps)).

The rows an HVAC contractor expects for a house:

| Row | Unit | Sizes / what it says |
|---|---|---|
| Equipment schedule: heat pump (tons, SEER2/HSPF2), air handler (cfm, kW strip heat), thermostat | EA | with AHRI no. |
| Room schedule: room, heating and cooling Btuh, supply cfm, register count and size, return | EA, cfm | one row a room |
| Supply trunk by size | LF (or LB/SF of sheet metal) | rectangular, steps down |
| Branch runs by size and material | LF | 6 in, 5 in, 4 in flex or round pipe, R-6/R-8 |
| Fittings: boots, takeoffs, elbows, transitions, plenums | EA | by size |
| Registers and grilles by size | EA | 4 × 10, 4 × 12, 20 × 20 filter grille |
| Return trunk and drops | LF | |
| Refrigerant line set | LF | liquid and suction, e.g. 3/8 and 3/4, suction insulated |
| Condensate drain, secondary pan, pump | LF, EA | 3/4 in PVC |
| Exhaust: bath fans, range hood, dryer vent, whole-house ventilation | EA, LF | cfm, 4 in / 6 in duct |

### E2. Minimums a US house must have, at a glance (IRC 2024, mechanical chapters; IMC and state codes differ)

- **Loads by ACCA Manual J, equipment by Manual S,** M1401.3
  ([IRC 2024 ch. 14](https://up.codes/viewer/general-services-administration/irc-2024/chapter/14/heating-and-cooling-equipment-and-appliances)).
- **Ducts to ACCA Manual D,** M1601.1; factory-made duct listed to UL 181; metal and flex to SMACNA;
  joints sealed with UL 181A/181B tapes and mastics, M1601.4.1
  ([IRC 2024 ch. 16](https://up.codes/viewer/general-services-administration/irc-2024/chapter/16/duct-systems)).
- **Return air** not from a closet, toilet room, kitchen, garage or unconditioned attic (with stated
  exceptions), M1602.2 (same page).
- **Condensate:** drain at 1/8 in per ft, not under 3/4 in; a secondary drain or pan for each coil where
  an overflow would do damage, M1411 (ch. 14 page above).
- **Refrigerant suction line insulated R-3 or better,** M1411.12; supported within 6 ft of the outdoor
  unit, M1411.14 (same page).
- **Local exhaust:** kitchen 100 cfm intermittent or 25 continuous; bath 50 cfm intermittent or 20
  continuous, Table M1505.5; ducted outdoors, not into an attic (M1503.3)
  ([IRC 2024 ch. 15](https://up.codes/viewer/general-services-administration/irc-2024/chapter/15/exhaust-systems)).
- **Whole-house ventilation:** 0.01 × floor area + 7.5 × (bedrooms + 1) cfm, M1505.4.3 (same page).
- **Dryer exhaust:** 4 in metal duct, 35 ft at most less the fittings, backdraft damper, no screen,
  M1502 (same page).
- **Range hood makeup air** over 400 cfm only where an unvented fuel appliance is inside, M1503.6 (same page).
- **Duct insulation and leakage test** (IRC N1103.3 / IECC R403.3): the page was not reached; the
  R-8 attic supply and the leakage limits are **not confirmed** here.

### E3. What the model can hold, row by row

| HVAC row | Today | How |
|---|---|---|
| Heat pump, air handler, thermostat | **yes** as equipment and fixture; thermostat is a starter item (`library/items.csv:55`) but not placed | `Placed`, `model.rs:475` |
| Tons, SEER2, HSPF2, kW, AHRI no. | **cannot** as figures; maker and model as text on the item (`model.rs:782-783`) | model change; text only today |
| Room heating and cooling Btuh, supply cfm | **cannot** | model change |
| Register by room, with size | **yes**: a fixture, "Supply register, 4 × 12" | the room is found by position |
| Register cfm | **cannot** as a figure (the name only) | model change |
| Trunk and branch by size, round or rectangular | **yes** | `SegmentType`, `model.rs:387` |
| Duct material and liner (sheet metal, flex R-8) | **table change**: Material element per size, named on the duct | `MadeOf` |
| Duct bought by sheet-metal SF | **yes**: a duct has `surface_area` SF | `components.rs:304-305` |
| Boots, takeoffs, plenums, transitions | **yes** as fittings (bend, tee, transition) with sizes; a boot or plenum by `what` text | `FittingKind`, `model.rs:509` |
| Supply, return, exhaust as systems | **yes**: Supply Air, Return Air, Exhaust Air | `building.rs:141-143` |
| Outside air, condensate as systems | **cannot** | `building.rs:140-159` |
| Refrigerant line set as two lines | **yes**: two pipes on Refrigerant, 3/8 and 3/4 (today one 7/8 pipe, `sample.rs:462`) | table change |
| Static pressure, friction rate, velocity, effective length | **cannot** | model change |
| Return grille in a closet: flagged | **cannot** (no check) | model change |

### E4. Proposal for the sample house (HVAC)

A ducted heat pump, 2 1/2 ton, with an air handler and 10 kW strip heat in utility 104; supply in a
first-floor soffit and the attic, as today. Loads and airflow are made up and marked
"Assumed: sized by rule of thumb; no load calculation has been done" (as `sample.rs:236` already says).

**Equipment schedule**

| Tag | Thing | What it says | Where |
|---|---|---|---|
| HP-1 | Heat pump, outdoor unit | 2 1/2 ton, 15.2 SEER2, 7.8 HSPF2 (made up), on a 36 × 36 pad | outside east wall (43, 25), as today |
| AH-1 | Air handler, vertical | 1,000 cfm, 10 kW strip heat, filter at the return | utility 104 (19, 25), as today |
| T-1 | Thermostat | programmable, heat pump with aux | living room, on the hall partition at (12, 15.8), 5 ft up |
| EF-1, EF-2 | Bath exhaust fan | 80 cfm at 0.25 in, 4 in duct; EF-2 runs continuous at 60 cfm for whole-house ventilation | bath 103 and bath 203 ceilings |
| RH-1 | Range hood | 250 cfm, 6 in duct to the north wall | kitchen 102 over the range at (4.5, 27.2) |
| DV-1 | Dryer vent | 4 in rigid aluminum, about 6 ft with two elbows, wall cap with damper | utility 104, out the north wall |

Whole-house ventilation worked by hand (M1505.4.3): 0.01 × 2,240 SF + 7.5 × (4 bedrooms + 1) =
22.4 + 37.5 = 59.9, so **60 cfm** continuous: EF-2.

**Rooms, supply and return** (supply sums to 975 cfm of the 1,000 cfm blower)

| Room | Area (about) | Htg / clg Btuh (made up) | Supply cfm | Registers | Branch | Return |
|---|---|---|---|---|---|---|
| Living room 101 | 640 SF | 11,600 / 7,400 | 255 | 3 × ceiling 4 × 12, 85 cfm each | 3 × 6 in | to the first-floor grille |
| Kitchen 102 | 168 SF | 3,100 / 2,700 | 80 | 1 × 4 × 10 | 6 in | none (M1602.2) |
| Bath 103 | 60 SF | 1,200 / 600 | 30 | 1 × 3 × 10 | 4 in | none; exhaust EF-1 |
| Utility 104 | 60 SF | – | 0 | – | – | **the first-floor return grille is here**: keep it (the air handler room, electric heater), name it so |
| Office 105 | 192 SF | 3,600 / 2,900 | 90 | 1 × 4 × 10 | 6 in | door undercut, or a jump duct |
| Bedroom 1 (proposed) | 224 SF | 4,300 / 2,900 | 110 | 1 × 4 × 12 | 6 in | jump duct 10 × 6 to the hall |
| Bedroom 2 (proposed) | 256 SF | 4,800 / 3,200 | 120 | 1 × 4 × 12 | 6 in | jump duct to the hall |
| Second-floor hall (proposed) | 160 SF | 2,100 / 1,300 | 50 | 1 × 4 × 10 | 5 in | **the second-floor return grille, moved here** |
| Bedroom 3 202 | 168 SF | 3,600 / 2,500 | 100 | 1 × 4 × 10 | 6 in | jump duct |
| Bath 203 | 60 SF | 1,200 / 600 | 30 | 1 × 3 × 10 | 4 in | none; exhaust EF-2 |
| Hall closet 204 | 60 SF | – | 0 | – | – | **no return here** (M1602.2); the grille is there today |
| Bedroom 4 205 | 192 SF | 4,000 / 2,800 | 110 | 1 × 4 × 10 | 6 in | jump duct |
| **House** | 2,240 SF | 39,500 / 26,900 | **975** | 12 supply | | 2 returns, 20 × 20 filter grille and 20 × 20 |

Cooling 26,900 Btuh at 0.70 SHR is about 2 1/4 ton; a 2 1/2 ton unit is the next size (made up,
believable for this house).

**The second-floor return grille sits in the hall closet** (`sample.rs:461`, at (21.2, 27.0), which is
in room 204, 14-24 × 22-28): M1602.2 bars a return from a closet. Either move it to the proposed hall,
or leave it and let the model flag it once it can; until then it is a believable VIF finding for the
HVAC seat.

**Duct, by system, size and material** (each size a Material element; made-up $/LF)

| System | Run | Size | Material | About LF |
|---|---|---|---|---|
| Supply Air | first-floor trunk, west | 16 × 8 | galvanized sheet metal, wrapped R-6 in the soffit | 28 |
| Supply Air | first-floor trunk, east | 14 × 8 (steps to 10 × 8 past the office branch) | galvanized, R-6 | 19 |
| Supply Air | riser to the attic, attic trunk | 14 × 8 (12 × 8 today) | galvanized, R-8 in the attic | 50 |
| Supply Air | branches, first floor | 6 in (3), 6 in (2), 4 in (1) | flex R-6 (in the soffit) | 60 |
| Supply Air | branches, second floor | 6 in (4), 5 in (1), 4 in (1) | flex R-8 (attic) | 70 |
| Return Air | returns, as today | 20 × 10 | galvanized, panned joist above the first floor | 19 |
| Return Air | jump ducts, bedrooms | 10 × 6 (or 8 in round) | flex R-8 | 4 × 6 |
| Exhaust Air | bath fans | 4 in | flex R-8 to roof caps (EF-2) and wall cap (EF-1) | 2 × 12 |
| Exhaust Air | range hood | 6 in | galvanized round, sealed | 8 |
| Exhaust Air | dryer vent | 4 in | rigid aluminum | 6 |
| Refrigerant | line set, liquid | 3/8 in | ACR copper | 34 (as the path today) |
| Refrigerant | line set, suction | 3/4 in | ACR copper, R-3 insulation | 34 |
| (no system) | condensate drain | 3/4 in | PVC, to the laundry standpipe by an air gap | 6 |

**Fittings and grilles to count** (fittings at each joint as the model makes them):
12 supply boots (register boxes), 12 supply registers, 2 return grilles (one filter grille at the
air handler), 4 jump duct grille pairs, 1 supply plenum and 1 return plenum on the air handler,
12 branch takeoffs (tees on the trunks; the sample joins branches mid-trunk today with no fitting),
the elbows as drawn, 2 roof caps, 2 wall caps, 1 secondary drain pan under AH-1, and the thermostat.

Made-up prices an HVAC contractor would believe: sheet metal trunk $24-32/LF by size; 6 in flex
R-8 $9.50/LF; boot with register $95; return filter grille $140; bath fan installed $325; range hood
duct and cap $260; heat pump set and charged $6,900; air handler set $3,600; line set $18/LF.

### E5. What the HVAC contractor would still miss (needs the model to grow), most important first

1. **Room loads and supply cfm as figures** (Btuh heating and cooling, cfm per register), summed by
   room and set against the equipment: the first thing the HVAC seat reads.
2. **Equipment figures:** tons, SEER2, HSPF2, cfm, kW, AHRI number on the item, Assumed from a maker's sheet.
3. **Return-air rules and a check** (closet, toilet room, kitchen) as VIF flags; duct friction and
   velocity from the sizes and the cfm.
4. **Condensate and outside air as systems** (and gas, for a furnace house).
5. Duct insulation R-value and leakage test as figures of the run.

---

## Part F. Across the three trades

**What goes in the sample before anything else** (all within today's model or a table change):

1. File each fitting under the division of its system (A3.1): the service elbow goes to 16.
2. Put plumbing fixtures on Sanitary; register, receptacle, light and switch counts by room as above.
3. Name types and materials the trade's way (NM-B 12/2; PEX-A 3/4 in; PVC Sch 40 DWV 3 in;
   galvanized 14 × 8; flex R-8 6 in), each size a priced material with three quotes.
4. One system per circuit, named with its number, breaker and wire, so the electrician's takeoff by
   system reads as a panel schedule.
5. Split the second-floor south bedrooms into bedroom 1, a hall and bedroom 2 (an architect's change:
   it needs a call), so smoke alarms, hall receptacle, returns and registers have rooms to be in.
6. Keep three believable findings on the VIF list on purpose: the kitchen sink with no vent within
   6 ft, the return grille in a closet, and the hot branch to the kitchen sink with no size.

**What the model must grow next, across the three, most important first:** a fixture counted on
every system its connections carry; circuit fields (breaker, poles, wire, AFCI/GFCI) and a panel
schedule; fixture units and cfm as figures with their code tables; gas, condensate and outside air
as systems; code checks (counter receptacles, trap-to-vent, return from a closet) as Assumed VIF
questions.

**Not confirmed from a page:** the panel schedule's columns as any maker prints them; residential
per-fixture rough-in and trim bidding; the IRC table of minimum fixture supply pipe sizes; the IRC
duct insulation and leakage figures (N1103.3); the exact outdoor-entrance lighting wording of NEC
210.70.
