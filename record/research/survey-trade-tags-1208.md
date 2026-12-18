# What the model holds for each trade's tags (a worker's survey for piece R, 2026-12-08)

Read-only, from the code of 561de21; nothing was run. Call 295 is what it is for. The worker's notes follow as written.

(Read-only. Nothing run: no cargo, no tools/, no demos/. Paths below are from the folder `plumbline/`.)

## 0. How `plumbline sixteen` builds its house
- crates/cli/src/main.rs:191-200: `"sixteen" => sample::house_priced()`; `"house" => sample::house()`.
- crates/world/src/sample.rs:660 `house_priced()` = `house()` (sample.rs:226-568) + made-up cost lines on everything (division by division) + a foundation (sample.rs:798-819).
- house() holds: 2 storeys (first floor 0-10 ft, second 10-19 ft), 40 x 28 ft; outside walls (type "Outside wall, 6 in"), partitions ("Partition, 4 1/2 in"), "wet wall" ("Wet wall, 6 in"), doors/windows, 5 rooms a floor, a hip roof (4 planes, 6:12, 1 ft overhang by the footprint points [-1,-1]..[41,29], eave_height 19 ft; solve::new_roof, sample.rs:~297), 9 Systems (Supply air, Return air, Refrigerant, Cold water, Hot water, Sanitary, Vent, Power, Lighting; sample.rs:303-311), runs, placed things ("thing" closure, sample.rs:~371), connectors.
- house() does NOT hold: any Item (no `Item {` in sample.rs: the Items list is empty until "starter items" are brought in, crates/app/src/bring.rs:241 `starter_items`), any Beam, Post, PadFooting, any Switch, any Joist/Rafter line, any Header as a thing.
- Foundation added by house_priced (sample.rs:798-819): a storey "foundation" at -4 ft, height 4 ft; footing type named "footing 24 in x 12 in" (`ed::footing_type(.., "24 in")`), wall type named "foundation wall, 8 in concrete" (8 in); 4 strip footings (closed ring 0,0-40,28; depth "12 in") and 4 foundation walls (Top::Height "4 ft"); cost lines "Concrete footing, in place" (volume, $450/CY) and "Foundation wall, 8 in concrete, formed and placed" (face_area, $38/SF).

## 1. ELECTRICAL

### (a) Held by the model
- Cable / conduit / duct / pipe run = one `Segment` per straight piece: crates/world/src/building/model.rs:~420 `Segment { type_name: Val<String> (path of a Type), line: Val<[P2;2]>, offset: Val<Len>, end_offset: Option<Val<Len>>, justify }`.
- Its size is its TYPE: model.rs:375-385 `SegmentType { category: Kind, width: Val<Len>, depth: Option<Val<Len>>, round: bool, weight_per_foot: Option<Val<f64>> }`. A size is a length only: `Val<Len>` (value, unit, status Known/Assumed/Unknown, source). round => width is a diameter (`round_ft()` model.rs:~397); else width x depth (`rect_ft()`). `said()` (model.rs:~410) writes "`{d} round`", "`{w} × {d}`" or "size unknown".
- NO notion of conductor size/count (12-2, 14-2, AWG, number of conductors, amps, voltage, breaker) anywhere in SegmentType, Segment, Placed or Connector. The only trace is a source note on the sample's cable: sample.rs:~507 `"the jacket of a 12-2 cable, roughly; the cable is not specified"`.
- Cable run is classified by its system: `InSystem(Val<String>)` -> `SystemInfo { discipline, classification: String }` (building.rs:135, 220). Classification strings "Power", "Lighting" -> trade words (to_draw.rs `trade_word`, ~line 255).
- Receptacles, panel, meter, lights are PLACED THINGS: `Kind::Equipment` / `Kind::Fixture` with `Placed { what: Val<String>, at: Val<P2>, offset: Val<Len>, angle: Option<Val<f64>>, size: Val<P3>, item: Option<String> }` (model.rs:~485-500), plus `Connectors(Vec<Connector>)` (model.rs:603-636; Connector.size is a pipe's nominal diameter only; ConnectorKind::Power exists), plus `InSystem`. `Placed.item` points to an `Item` (model.rs:758) when set down from one; the sample leaves it None.
- Items library has electrical items: library/items.csv "16 Electrical": "Panelboard, 200 A" (equipment), "Duplex receptacle", "Switch", "Ceiling light", "Recessed light, 6 in", "Smoke alarm" (fixtures). Forms exist for them: crates/world/src/building/forms.rs:115-116 `Form::Receptacle`, :134 ALL list incl. Panelboard, Receptacle, Switch, CeilingLight, RecessedLight, SmokeAlarm, Thermostat, Register; names at forms.rs:158-163.
- But `forms::form_of(name)` (forms.rs:191-236, 34 words) names NO electrical word (no receptacle, panel, switch, light, meter, register, air handler): a placed thing with no `item` whose NAME is "receptacle, kitchen" is drawn as a plain BOX. A form is drawn only via an Item's `form` field (to_draw.rs ~450-460) or these name words (sink, water heater, tank, heat pump, condenser, outdoor unit, vanity, cabinet, wardrobe, closet, water closet, toilet, wc, lavatory, basin, bathtub, tub, bath, table, chair, bed, sofa, desk, ...).
- Receptacle COUNT (Call 147, DECISIONS.md:5080): a Room figure `receptacles` (EA), derived (room_figures.rs:340 `room_receptacles`, :491, :733-759; components.rs:295 lists it among Room measures). NEC 210.52(A): floor line of each wall cut at doors into runs; a run >= 2 ft needs one outlet per 12 ft of it or part; always Assumed ("fireplaces, stationary appliances and fixed cabinets not drawn; bathroom/hall/foyer/kitchen counters have rules of their own, not worked"). It is a count on a ROOM, not placed things; not tied to the placed "receptacle, ..." things. Window use: crates/app/src/tools.rs:323-360 says it in a room-change message ("..., and needs N receptacles (was M)"); no tag, no drawing.

### (b) What `sixteen` gives
- Equipment: "meter" (Meter socket, 200 A; size 0.4 x 1.0 x 1.3 ft Known) and "panel" (Panelboard, 200 A; 0.35 x 1.2 x 2.6 ft) on system Power (sample.rs:~499-500).
- Conduit: "service entrance", 2 in round Known, 2 pieces, on Power.
- Cables: 4 runs x 4 pieces = 16 pieces (tests/call279.rs:12-19): "kitchen circuit" (Power), "living circuit" (Power), "first-floor lights" (Lighting), "second-floor lights" (Lighting). Each has a type "Cable ... round" at 0.4 in diameter, ASSUMED (source: jacket of a 12-2 cable, roughly). So a cable HAS a size in the model (a jacket diameter, Assumed) but no conductor size.
- Fixtures: "receptacle, kitchen", "receptacle, living" (Duplex receptacle, 0.25 x 0.1 x 0.4 ft Known), "light, living", "light, hall" (Ceiling light, 1 x 1 x 0.2 ft). NO switch. 1 panel, 1 meter.
- Each has Connectors (Power, Flow In/Out) listed sample.rs:~519-541 (panel has 4: Kitchen circuit, Living circuit, First-floor lights, Second-floor lights).
- Priced in sixteen: "Cable, pulled" $2.25/LF (div 16), "Conduit, installed" $7.25/LF, receptacle $145, light $185, panel $2,900, meter $650 ("Set and connected", sample.rs:~775-790).
- Rooms: each has a `receptacles` figure (Assumed).

### (c) Where the tag is composed, exact strings
- Model composes it, ONCE, in `building::placements` -> `Placement.tag: Option<String>` (to_draw.rs:~217-232 field doc; assembled to_draw.rs:~478-496). Window only writes it: panels.rs:2474 `fn size_tags` (doc comment 2468-2473).
- Cable: to_draw.rs:~482-487: "A cable is not read by its jacket (call 279) ... a cable's size is its conductors, which the model does not hold. So it is given no size." -> `run_tag(Some("cable"), None, None, class)`. `run_tag` (to_draw.rs:~268-284). Results: Power -> `"power, size not known"`; Lighting -> `"lighting, size not known"`; no system -> `"cable, size not known"` (tests call279.rs:30). Format string `"{word}, size not known"` (to_draw.rs:288).
- Conduit: to_draw.rs:~297-309 `conduit_tag` -> `"2 in conduit, power"` (size `{inches_said} in`, or `{w} x {d}` for rect; `"{size} conduit, {word}"`; `"{size} conduit"` with no system; `"conduit, {word}, size not known"`; `"conduit, size not known"`). Test call284.rs:13-18.
- Pipe/duct rule for comparison (run_tag): round -> `"{d} in {word}"` (e.g. `3/4 in cold water`), rect -> `"{w} x {d} {word}"` (`16 x 8 supply`, no unit), a vertical sanitary pipe >= 3 in -> `"... stack"` (`3 in waste stack`).
- Placed things (receptacle, panel, meter, light): `Placement.tag` is None (type_name None for non-run kinds, to_draw.rs:~474). The WINDOW composes their words: panels.rs:2559-2566 `format!("{}, {}", p.name, units::size_said(*size))` for `Kind::Equipment | Kind::Fixture` with `p.discipline != Discipline::Architecture`, drawn over the thing's top (`at[2] + size[2]`), coloured by system. units::size_said (units.rs:794-802): inches to the sixteenth with " in" at the end if every side < 8 ft, else feet-inches. Then through `theme::spoken` (panels.rs:2640-ish, theme.rs:314).
  - Examples (computed from sample sizes, not run): `meter, 4 13/16 × 12 × 15 5/8 in`; `panel, 4 3/16 × 14 3/8 × 31 3/16 in`; `receptacle, kitchen, 3 × 1 3/16 × 4 13/16 in`; `light, living, 12 × 12 × 2 3/8 in`.
- So the Electrical view (trades.rs:67-73 "Plumbing" | "HVAC" | "Electrical": ghost on, sizes on, only that discipline on; said: "Electrical: the rest of the house shown as glass, sizes on.") DOES draw and tag the panel, meter, receptacles and lights (as boxes, with the name+size tag), but a receptacle/light/panel is a box in the sample (no form by name). Tag gating: Sizes layer on -> all (if >= TAG_LEAST 24 dots across, nav.rs:131, 134); Sizes off -> only the selected thing and the one filling the middle (nav.rs:~186-191 `name_without_layer`, >= 48 dots), by `tags.retain(|t| t.5.is_some())` (panels.rs:2549-2551).
- Selected placed thing: name pill panels.rs:~2830-2846 ("The selected element ... its name on it" + a true_length/net_area/plan_area figure if it has one).
- A system's panel lists "Runs by size" as `"{Kind}, {size}"` from `SegmentType::said` (panels.rs:3929), e.g. `Cable, 0.4 in round`-style (not checked verbatim), and "Equipment and fixtures" as count lists (panels.rs:3965-3971).

### (d) NOT held at all
Conductor size/number/gauge (12-2, 14-2), cable type (NM-B), amperage/voltage/breaker/circuit number, a switch in the sample, any link receptacle-count (room figure) <-> placed receptacle things, a form-by-name for receptacle/panel/light/switch/meter, a size on a Connector other than pipe diameter.

## 2. HVAC (Mechanical)

### (a) Held
- Equipment/fixtures as Placed things (see Q1 (a)); ducts as Segments with a SegmentType (round diameter, or width x depth) on a Supply/Return/Exhaust/Refrigerant System. Item library (library/items.csv, "15 Mechanical"): "Air handler" (form air handler), "Heat pump, outdoor unit", "Water heater, 50 gal", "Supply register, 4 x 10", "Return grille, 20 x 20", "Thermostat" (form thermostat). No capacity, tonnage, CFM, BTU, airflow field anywhere on Placed/Item/Segment/Connector.
- Classification words (to_draw.rs `trade_word`): "Supply Air"->supply, "Return Air"->return, "Exhaust Air"->exhaust, "Refrigerant"->refrigerant.

### (b) sixteen
- Equipment: "air handler" ("Air handler, vertical", 2 x 2.5 x 5 ft ASSUMED, at 19,25 on first floor, system Supply air), "heat pump" ("Heat pump, outdoor unit", 3 x 3 x 3 ft ASSUMED, at 43,25 outside the house, system Refrigerant). Priced $4,300 and $7,800.
- Fixtures: 5 "register, living west|middle|east|kitchen|office" + 4 "register, bedroom 1..4" ("Ceiling register, 4 x 10", 0.83 x 0.33 x 0.12 ft) and "return grille, first floor" / "return grille, second floor" ("Return grille, 20 x 20"). $85 each.
- Ducts (all sizes ASSUMED, RULE = "sized by rule of thumb; no load calculation has been done"): rect trunks 16x8 (first-floor trunk, west), 14x8 (east), 12x8 (riser to the attic, attic trunk), return 20x10 (return riser, first-floor return); round 6 in branches (5 first floor + 4 second floor). Refrigerant "line set": pipe 7/8 in round Known.
- Drawn: yes, as Boxes (air handler = box: name has no form word; heat pump = outdoor-unit form via name "heat pump"; registers/grilles = boxes).

### (c) Tags
- Equipment/fixtures: same window-composed `"{name}, {size_said}"` (panels.rs:2559-2566): `air handler, 24 × 30 × 60 in`; `heat pump, 36 × 36 × 36 in`; `register, living west, 9 15/16 × 3 15/16 × 1 7/16 in`; `return grille, first floor, 20 × 1 13/16 × 20 in` (computed, not run). They show with the HVAC trade button (trades.rs "HVAC": mechanical on, ghost, sizes on; message "HVAC: the rest of the house shown as glass, sizes on.") or the Mechanical layer + Sizes + See through.
- Ducts: model tags, from SegmentType `round`/`rect` + system classification (to_draw.rs run_tag): `"16 x 8 supply"`, `"14 x 8 supply"`, `"12 x 8 supply"`, `"6 in supply"`, `"20 x 10 return"`, refrigerant line `"7/8 in refrigerant"`. Not marked Assumed in the tag (status shows only in the "Known, Assumed, Unknown" view via wash colour, scene.rs build.wash).
- Fittings (elbows) get no tag (tag None, not Equipment/Fixture).
- Layers list entry: panels.rs:1514-1521 `layer(c, theme::discipline_name(d) ... )`: "Mechanical" (theme.rs:842-850: Architectural, Mechanical, Electrical, Plumbing), with a count `snap.counts`; hidden for a trade with 0.

### (d) NOT held
Capacity/tonnage/CFM/BTU/SEER/static pressure, a duct's airflow or velocity, register/grille air quantity, equipment model, load calc (sample says none done), refrigerant line pair (one pipe only), thermostat/zone in sample.

## 3. PLUMBING

### (a) Held
- Fixtures/equipment are Placed things (Kind::Fixture, Kind::Equipment) with `Placed.what: Val<String>` ("Bathtub, 5 ft", "Water closet", "Lavatory", "Kitchen sink, double bowl", "Water heater, 50 gal"), size P3, Connectors with `domain: Option<Domain>` (Cold/Hot/Waste) and `size: Option<Val<Len>>` (nominal diameter).
- Runs: pipes with round diameter type; classification Domestic Cold Water/Hot Water/Sanitary/Vent.

### (b) sixteen
- "water heater" (Equipment, "Water heater, 50 gal", 2x2x5 ft ASSUMED, system Hot water, first floor).
- Per floor n=1,2: "lavatory n" (Lavatory 1.6x1.3x0.6), "water closet n" (1.3x2.2x2.4), "tub n" ("Bathtub, 5 ft", 2.5x5x1.6); first floor: "kitchen sink" ("Kitchen sink, double bowl", 2.75x1.8x0.7). All Known sizes except the water heater. Total 8 fixtures + 1 heater. Priced ($640 default; water heater $2,100).
- Drawn in the Plumbing view: YES; as forms by name ("tub" -> bathtub, "water closet" -> WC, "lavatory" -> washbasin, "kitchen sink" -> sink, "water heater" -> tank; forms.rs:191-236).
- Pipes (sizes Known): water service 1 in; cold main/water heater/riser/header 3/4; kitchen cold 1/2; fixture branches 1/2; hot 3/4, 1/2; wastes 3 in (WC), 1 1/2 (lav), 2 (tub, kitchen sink); soil stack 3 in; building drain 4 in; vent 2 in; ONE pipe with no size: "hot to the kitchen sink" (Section::NotOnPlan "drawn on the plan with no size", sample.rs:~447).

### (c) Tags
- Pipes (model): `"1 in cold water"`, `"3/4 in cold water"`, `"1/2 in cold water"`, `"3/4 in hot water"`, `"1/2 in hot water"`, `"3 in waste"`, `"3 in waste stack"` (vertical sanitary >= 3 in; tests call284.rs:19), `"1 1/2 in waste"`, `"2 in waste"`, `"4 in waste"`, `"2 in vent"`, and for the unsized one `"hot water, size not known"` (scene.rs:1359 comment; tests call177.rs:30).
- Fixtures: a NAME tag exists: `"{name}, {size}"`, composed in the window at panels.rs:2559-2566 (the only place in the window): e.g. `tub 1, 30 × 60 × 19 3/16 in`; `water closet 1, 15 5/8 × 26 3/8 × 28 13/16 in`; `lavatory 1, 19 3/16 × 15 5/8 × 7 3/16 in`; `kitchen sink, 33 × 21 5/8 × 8 3/8 in`; `water heater, 24 × 24 × 60 in` (computed). Which switch: Sizes (doc.show.sizes) writes every one from >= 24 dots across; with Sizes off the selected one and the one filling the middle of the view get it (>= 48 dots). Also needs `see_in(doc)` = See through || Framing || !ground (panels.rs:2465-2467) and not plan, not walk (panels.rs:2481). The Plumbing trade button sets all of that (trades.rs:67-73).
- Other "name" places in the window: a selected placed thing's pill (panels.rs ~2830: name + a figure); on plan, a box's code or an appliance's name inside its box (panels.rs ~2680-2705, only for `snap.boxes` codes and Division 11 item names, Architecture view); a name label for all placed things that is `Label`/`Detail { tag: false }`-style is in `label_shown` NAME_LEAST 48 dots (nav.rs:129-132).
- Architecture-discipline placed things (Furnishing; Equipment/Fixture with no system or an Architecture system) get NO name+size tag from size_tags (the `p.discipline != Discipline::Architecture` guard).

### (d) NOT held
Fixture unit count (DFU/WSFU), trap size, vent size per fixture, pipe material (copper/PEX/PVC) or schedule, slope/fall of a waste line, water heater capacity beyond the name "50 gal", fixture-to-run link beyond Connectors (named connection, not a count), a fixture's rough-in dimensions.

## 4. FRAMING

### (a) Held
- A wall's studs: NO struct field. Size and spacing are READ OUT OF THE TEXT of a priced line/material/assembly: crates/world/src/building/framing.rs:99-146 `named(words)` = `named_with(words, ["framing","stud"])` -> `Option<(depth_ft, spacing_ft)>` ("Wall framing, 2x6 at 16 in" -> 5 1/2 in at 16 in; "2x4 @ 24 in. o.c." -> 3 1/2 in at 24 in; only 2x4/2x6/2x8/2x10/2x12 via `dressed()` framing.rs:86; spacing accepted 8-48 in). Plumbing it: finish.rs:322 `framing_of`, :335 `wall_texts` (cost lines not off + MadeOf + Condition); result in `WallDress.framing: Option<(f64,f64)>` (finish.rs:~827, `snap.dress.walls`). "framing_lines" and "framing_unread" counted beside it (finish.rs:819-827).
- Joists and rafters: also text: finish.rs:329 `members_named(texts, &["joist"] | &["rafter"])`. A floor's joist DIRECTION: `JoistsSpan(Val<String>)` (model.rs:291) "the short way"/"the long way" (consts model.rs:~293) held on the Floor; none -> Assumed short way in the count (derive), and no frame is laid in the window.
- Frame placed (for the window): crates/world/src/building/frames.rs:17-35 `Frame { path, kind (Floor|RoofPlane), storey, depth (ft), spacing (ft), members: Vec<[P2;2]>, rim, said: bool }`, built by `frames()` frames.rs:38. `said:false` = joists named but direction not said; no members laid. Which level: `Frame.storey` for a floor (by `tree.storey_of`), None for a roof plane.
- Headers: not a field or an element. Derived in `framing::frame()` (framing.rs:172): depth by rule of thumb `header_depth(span)` (framing.rs:159: 2x6 to 4 ft, 2x8 to 6, 2x10 to 8, 2x12 beyond), ASSUMED; the constant `HEADER_DEPTH_IS` = "Assumed: a rule of thumb used to lay out the cripples, not a size: an engineer or a span table sizes a header" (framing.rs:152) is used only in carries.rs:985 (the question "What size is the header over {name}? It is drawn {drawn} deep (...)"). Pieces enum (framing.rs:32) Stud, King, Jack, Cripple, Sill, Header, BottomPlate, TopPlate; counts: figures.rs:488 names `studs`(EA), `plate_length`(LF), `header_length`(LF), `sill_length`(LF) on a framed wall (refused with a reason where an opening does not fit).
- Beam/Post/PadFooting: Segment/Stood with a SegmentType (width, depth, weight_per_foot for a beam) via put.rs:~104-195 `framing_type`, `beams`, `post`, `pad`.

### (b) sixteen
- Outside walls (names ending " wall") carry line "Wall framing, 2x6 at 16 in" => (5 1/2 in, 16 in). Partitions (hall partition, partition at 14/24, wet wall) carry "Partition framing, 2x4 at 16 in" => (3 1/2 in, 16 in). Foundation walls: none. (sample.rs:~690-700.)
- Floors: only "Floor framing and subfloor" (no 'joist') / ground floor "Concrete slab on grade" => NO joist frame; NO JoistsSpan on any floor; therefore no "joists: direction not said" tag in sixteen.
- Roof: "Roof sheathing", "Standing seam roofing" (no 'rafter') => NO rafter frames.
- No beams, posts, pads in sixteen. Headers exist only inside each framed wall's layout (above doors/windows).

### (c) Tags today
- Studs, plates, headers, cripples are drawn as lumber boxes under Framing (scene.rs:1025-1033: `framing::frame(length, height, &spans, spacing)`; piece colour theme::lumber(); no text). NO tag for stud size/spacing, header size, joists or rafters size/spacing.
- Rafters under Framing: scene.rs:1522-1543 (boxes, thick = MEMBER_THICKNESS_FT 1 1/2 in, depth = frame.depth). Joists: scene.rs:~1437-1470. No text.
- Only text: panels.rs:2808-2827 (Framing + Architecture on, 3D): for each `snap.frames` floor with `!f.said` the tag `"joists: direction not said"` (panels.rs:2821), amber, at the floor's centroid.
- Beam/Post (Framing on): `tag` = type's NAME (to_draw.rs:~474-476 `_ if type_name.is_some() => type_name`), drawn panels.rs:2575 `(Shape::Run, Kind::Beam | Kind::Post)` coloured theme::lumber(). Not composed from fields.
- Layers list: panels.rs:1488-1495 "Framing" row, count = framed walls + frames + beams/posts (hex 8C7B6B). Trades button "Framing" (trades.rs:53-60): "Framing: the walls as their frames, with the joists, rafters, beams and posts, the rest of the house shown as glass, sizes on."
- Job/Wall panel rows (not tags): wall figures `studs`, `plate_length`, `header_length`, `sill_length`; Plane `rafters`, `rafter_length`, `rafter_longest` (components.rs:263).

### (d) NOT held
Stud/joist/rafter size or spacing as a field (only parsed from text of a priced line's words; wall first-line-wins), species/grade, header size/ply/bearing/king/jack counts as fields, a joist/rafter line as an element, rafter overhang tails/birdsmouth, direction for rafters (derived from pitch), joist level other than the floor's storey, hangers/blocking/bridging (explicitly not in the count, members.rs:1-20), corner/intersection extra studs (figures.rs:488 note).

## 5. FOUNDATION

### (a) Held
- Strip footing: `Kind::Footing` element carrying a `Wall` component (model.rs:212): `type_name: Val<String>` (-> a `WallType` with `footing:true`), `line: Val<[P2;2]>`, `height: Option<Val<Len>>` = DEPTH (put.rs:298 `Wall::tall(.., deep)`), `base_offset: Option<Val<Len>>` ("top, above its level's floor"). WIDTH = type's `WallType.thickness: Val<Len>` (model.rs:176-184, shown as "footing width", to_draw.rs rows ~47-53). THICKNESS in the usual sense = its depth. Volume is a figure (figures.rs:~535-560, Kind::Footing measures "volume" CY).
- Foundation wall: a `Kind::Wall` (Wall component) on a below-ground storey; `height` (4 ft in sixteen, `Top::Height`), thickness = `WallType.thickness` (8 in). Its text for concreteness: finish.rs:281 `concrete_wall_in` (a line saying e.g. "Foundation wall, 8 in concrete, ...") -> `WallDress.concrete`.
- Pad footing: `Kind::PadFooting` + `Stood { type_name: Val<String>, at: Val<P2>, base_offset: Val<Len>, height: Val<Len> }` (model.rs:1011-1022; `height` of a pad = its THICKNESS; "top" computed = base+thickness, to_draw.rs rows ~100-110). Pad SIZE (plan width x depth, or round) = its type's `SegmentType` (width/depth/round) made by put.rs:`framing_type`. `put::pad(job, storey, type, at, thickness, top)` (put.rs:~178).
- Post tied to its pad: NO. `Stood` has no reference to a pad or a footing; only a clash/duplicate check by plan position (faults.rs:268-286: two posts, or two pads, in one place) and `check_column`. carries.rs (call 176) is about walls only.

### (b) sixteen
- Foundation level at -4 ft; 4 strip footings (24 in wide x 12 in deep, concrete, Known source "sample plan S-101"), 4 foundation walls (8 in x 4 ft). NO pad footing, NO post, NO beam.

### (c) Tags (composed where, exact)
- NOT composed from the fields. The tag is the TYPE'S NAME as a person typed it: to_draw.rs:~474-476 `type_name = tree.names[type path]`; `_ if type_name.is_some() => (type_name.map(str::to_string), false)`. In sixteen: footing tag = `"footing 24 in x 12 in"` (the name given at sample.rs:809), wall tag = `"foundation wall, 8 in concrete"` (sample.rs:810). Strings "24 x 12 in", "8 in concrete" in the brief are not literal in the code; "Pad 36 x 36" is a TYPE NAME used by a demo (DECISIONS.md:10209, Call 232), not generated.
- Window: panels.rs:2570-2580 in `size_tags`: Footing -> `Shape::Wall` middle at `base + height/2`, colour theme::concrete(); foundation Wall (storey elevation < -0.5, or `dress.walls[..].concrete`) -> same; PadFooting `Shape::Box` at its top; each only `if under` (= !doc.show.ground, the Foundation button: ground away + ghost + sizes on; trades.rs:44-52 "Foundation: the ground taken away, the footings and foundation walls solid and the house above them shown as glass, sizes on."). Other walls wear none.
- Footing/pad/wall "tag" appears only if a type has a name; a pad needs `rect_ft()` (width & depth known) to be drawn at all (to_draw.rs: "its type's width and depth are not known" -> listed in not_drawn).

### (d) NOT held
Footing reinforcement, key, steps; footing width/depth as words; pad->post (or post->beam, wall->footing) link; footing-under-wall link beyond sharing a line/level (a foundation wall "stands on it" because its top is at the level floor, put.rs:279); soil bearing; concrete strength; anchor bolts.

## 6. ROOF

### (a) Held / worked
- Per plane: derive.rs `plane_measures` (derive.rs:~563-610): `plan_area`, `slope_factor`, `surface_area` (SF), `squares` (SQ = surface_area/100), (`rafters`, `rafter_length`, `rafter_longest` only where named). Components.rs:261-265 lists them.
- Per line (Eave, Rake, Hip, Ridge, Valley, Headwall, ... `ROOF_LINES` derive.rs:435): `true_length` (LF); `overhang` is a figure on an Eave or Rake ONLY where a priced line of it names it (derive.rs:228-232, 301-303; trim.rs:54 `OVERHANG`, GIVEN_WHERE_NAMED trim.rs:68). In sixteen the eave "Soffit ... true_length * overhang" line names it.
- Whole roof: derive.rs:166-190 (Call 134) `roof_measures` (derive.rs:~440-490): `surface_area`, `squares`, `eave_length`, `rake_length`, `hip_length`, `ridge_length`, `valley_length`, `headwall_length`, each "added up" from planes/lines (0 if none, as sure as planes). View struct: world view.rs:459-475 `RoofTotals { surface: Sum, lines: Vec<(Kind,Sum)>, surface_by_work, lines_by_work, facets, predominant_pitch, pitch_note }` from `view::roof_totals` (view.rs:571). `RoofTotals` has no overhang and no total LF "perimeter".
- Roof overhang as a whole: NOT a field. In the sample it is only implied by the footprint outline being 1 ft outside the walls (sample.rs:~293: footprint [-1,-1]..[41,29]) and `eave_height 19 ft`.

### (b) sixteen
- Hip roof, 4 planes ("plane 1".."plane 4"), 6:12, eave at 19 ft: 4 eaves, 4 hips, 1 ridge (hip roof: rakes 0, valleys 0). Priced "Roof sheathing" $2.30/SF, "Standing seam roofing" $14/SF per plane; eave "Gutter", "Fascia, 1x8 cedar", "Soffit, ... true_length * overhang"; ridge "Steel ridge beam", "Ridge cap and vent"; hip "Hip cap".

### (c) Where shown, exact words
- Roof panel when nothing is selected: the Job panel `summary()` panels.rs:3774, roof block panels.rs:~3855-3893: heading `"Roof"` (or `"Roof: {name}"`); stats `"Surface"` (SF), `"Squares"`, `"Predominant pitch"` (`"6:12"`, or `"not said"`), `"Roof planes"` (count); notes "No predominant pitch: ...", "No surface total: N of M planes have no area."; then per kind `listed(swatch(line_colour), kind_name, count, total)`: rows "Eave", "Hip", "Ridge", (Rake, Valley if any) with member count and total LF, then "No length worked out / drawn broken" if a line has no length.
- The same in the estimate/sheet window "Roof" tab: sheet.rs:~300-350 `roof_summary` (cards "Surface" under "on the slope", "Squares" under "100 SF each", "Predominant pitch" under "most of the surface", "Roof planes"; then a card with a swatch + `"{Kind}  ·  {members}"` + total for each line kind), and the lines table sheet.rs:~410-455 `lines` (title "Eaves, hips and ridges" etc.; columns Name, Kind (with colour swatch), On the tape, Length). The Layers "Roof" row shows `snap.planes.len()` as its count (panels.rs:1503).
- Tag on a plane: panels.rs:2746-2780: three words in separate pieces and `Named { name: "Tag {words}" }` with `words = [name, area, pitch].join(", ")`: `tag_name()` (model.rs:738: "plane 4" -> `"Plane 4"`; a plane with its own name keeps it), area `amount(Some(a), 0, "SF")` -> e.g. `"97 SF"` (or `"no area"`), pitch `theme::pitch_text` -> `"6:12"` (view::pitch_said, view.rs:478). Example `Plane 4, 97 SF, 6:12`. A status dot is added when the plane is not Known (red `no area` if no area). Shown only when `!roof_dressed || doc.plan || a roof thing is selected` (panels.rs:2743-2746): in sixteen the roof is dressed (standing seam, all planes have area) so the plane tags WAIT until a plane/line/roof is selected or the plan is shown.
- Roof line lengths: each line's length is written at its middle as `units::feet_as_ft_in(length, 16)` (panels.rs:2625-2648), coloured line_colour(kind) when Known (else figure_ink(status)), only for a selected plane/line or on plan, roof on and not ghost.
- Whole-roof totals NOT on any tag. Overhang NOT shown anywhere in the app (no match in crates/app/src for "overhang").

### Edge colours (crates/app/src/theme.rs:141-155 `line_colour`)
- Eave 0x1B8A5A (green); Rake 0x8A5A2B (brown); Ridge 0xC026D3 (purple/magenta; comment: "Not red: red is Unknown ... a ridge is not a warning"); Hip 0xE07B00 (orange); Valley 0x1F6FEB (blue); PitchBreak 0x7A7F1A; Headwall 0x0F8B8D; Parapet 0x475569; else 0x5A6676. A line with no length is drawn red and broken (scene.rs:1545-1558); under "Known, Assumed, Unknown" a line takes the status colour instead (scene.rs:1553 comment: "an orange hip read as Assumed there").
- KEY: there is NO legend drawn over the 3D view. The colours are named only through swatches beside each kind in the Job panel roof block (panels.rs:3883 `listed(p, fonts, Some(theme::line_colour(*kind)), kind_name, ...)`), in the sheet's roof cards (sheet.rs:341) and the sheet's line table (sheet.rs:451). Roof lines are drawn only when `!show.ghost` (scene.rs:1559-1566).

### (d) NOT held
A whole-roof overhang figure, total perimeter, a roof's total of rake+eave, waste factor in the roof panel, a roof legend on the model, area/SQ on a plane tag (area SF is there; squares are not), per-pitch breakdown beyond the predominant pitch.

## 7. ITEMS LIST

- Rows built: crates/app/src/model.rs:899-914 `s.items`: `Vec<(path, name, Kind, size_text, division_number)>` from every `(Node, Item)` in the job. `kind` = `Item.category` (model.rs:758; a `Kind`). `size` = `units::size_said(it.size_ft())` ("24 × 30 × 60 in") or the reason a size is not known.
- Row drawn: panels.rs:1752-1800: line 1 = name; line 2 = `format!("{}, {size}", kind.said())` (panels.rs:~1795). The kind word is `Kind::said()` (components.rs:144-153): `Furnishing` -> "furnishing" (stem, components.rs:208), `Equipment` -> "equipment", `Fixture` -> "fixture". The coloured spot: Furnishing -> theme::casework(), Equipment -> theme::equipment(), else theme::porcelain().
- Order/grouping: sorted by division number with "no trade said" (0) last, then by name, then path (model.rs:~910: `all.sort_by(|a,b| (a.4==0).cmp(&(b.4==0)).then(a.4.cmp(&b.4)).then(a.1.cmp(&b.1)).then(a.0.cmp(&b.0)))`); grouped under a header per division ("11 Equipment", "12 Furnishings", "15 Mechanical", "16 Electrical" via `Division::of_number(...).number() + title()`; "No trade said" for none) (panels.rs:1755-1759). NOT sorted or grouped by kind. Kinds inside a group are mixed: "15 Mechanical" has fixtures AND equipment; "16 Electrical" fixtures AND equipment.
- library/items.csv (57 rows; counted by reading the Kind column): `furnishing` 35, `fixture` 13, `equipment` 9. By trade/kind: 12 Furnishings/furnishing 35; 15 Mechanical/fixture 8, 15 Mechanical/equipment 3; 11 Equipment/equipment 5; 16 Electrical/fixture 5, 16 Electrical/equipment 1 ("Panelboard, 200 A"). (Columns: Item, Trade, Kind, Drawn as, Width/Depth/Height each with how-sure and where-from, Maker, Model, Weight, Priced as, Unit cost.)
- In `plumbline sixteen`: the Items list is EMPTY (no Item entities) until `bring::starter_items` (bring.rs:241) is run from the window.
- Not held: a rule that a list row says anything but kind + size (no trade word in the row itself: the trade is the group header).

## 8. "N things not priced"

- Composed: crates/app/src/clusters.rs:492-494 `pub fn not_priced_said(n, noun) -> format!("{} not priced", view::so_many(n, noun))`; used clusters.rs:436 (`not_priced_said(n, "thing")`) and :439 (`not_priced_said(n, "line")`); strings "1 thing not priced", "3 things not priced", "1 line not priced", "2 lines not priced" (tests panels.rs:4750-4753). `n` for things = `snap.pricing.not_priced.iter().map(|x| x.1).sum()` (clusters.rs:430); n for lines = `snap.estimate.job_cost.left_out.len()` (clusters.rs:431).
- What it counts: world view.rs:699 `Pricing.not_priced: Vec<(Kind, usize)>` built in `view::pricing` (view.rs:964-985): every element for which `view::nothing_priced_on` (view.rs:956: no Cost lines, no Allowance, not Work=Existing) AND (`kind.priced_by().is_some()` or kind is Door/Window/Fitting/Fixture/Furnishing/Equipment): count by kind. Keeps NO paths/names, only (Kind, count).
- Lists of WHICH: none for the whole job. Closest:
  - Estimate sheet (crates/app/src/sheet.rs:1127-1133): `view::not_priced_said` (view.rs:875) one sentence: "nothing is priced on {n} thing(s) that could be ({kinds}): {it is|they are} in no line and no total above" (kinds like "2 furnishings, 1 door").
  - sheet.rs:988-997 `set_down_said`: "{kinds} {is|are} set down and not priced." (placed kinds only; also shown when the estimate is empty, sheet.rs:1007).
  - Building tab, "Set down on this level" (sheet.rs:587-610): per level, each kind with ALL its names (`SetDownKind.names`, takeoffs.rs:~357-372, one line per kind: "{n} furnishings: name, name,..."), plus the model's line "{kinds} {is|are} set down and not priced." (`SetDown::said`, takeoffs.rs:~385-402; `not_priced` is a COUNT per kind, `names`/`paths` hold every thing set down, priced or not). So names of unpriced things are NOT separated from priced ones.
  - Item panel note (crates/world/src/building/model.rs:~783 `priced_as`): a thing set down from an item with no `priced_as` "is said to be set down and not priced".
  - sheet.rs:249, 261: the Estimate tab shows an "unpriced" mark when any placed kind is unpriced.
- sixteen: by the code every Wall, Door, Window, Floor, Room, RoofPlane, Eave, Ridge, Hip, Fitting, Duct, Pipe, Conduit, Cable, Fixture, Equipment, Footing and foundation Wall gets a line (sample.rs:~690-800), so no things should be counted unpriced (not run; Valley/Rake/Parapet/Headwall do not exist on it).

## Gaps that cut across (for R's contract)
- Nowhere does the model hold: conductor size, capacity/airflow, stud/joist/rafter size as a field, header size, pad<->post tie, whole-roof overhang, a list of which things are unpriced.
- The only name+size tag for a placed thing is panels.rs:2559-2566 (Equipment/Fixture, non-Architecture discipline); Furnishings and anything on no system/Architecture get none. All other tags are model strings from `building::placements` (`Placement.tag`, to_draw.rs).
- Tag visibility rules: `see_in` (panels.rs:2465), `Sizes` (`doc.show.sizes`), size on screen `TAG_LEAST` 24 dots / `NAME_LEAST` 48 dots (nav.rs:131-134), dedupe/overlap in `place_labels` (panels.rs ~4240-4290; `nav::settle`, `nav::larger_first`).
- Trade buttons: crates/app/src/trades.rs:11 `TRADES = ["All","Foundation","Framing","Outside","Plumbing","HVAC","Electrical","Inside"]`.

FINISHED
