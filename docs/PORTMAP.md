# Port map: the building model against BIMCraft

Every public item of the building model (`crates/world/src/building*.rs` and anything
under `crates/world/src/building/`) and of what draws and edits it
(`crates/world/src/editing*.rs` and anything under `crates/world/src/editing/`) is listed
here once, as **ported** from BIMCraft or as
**ours**. `tools/portmap.sh` checks it and cannot be passed from memory: a ported row's
line has to hold the symbol it names in BIMCraft's source at the pinned commit, and an
"ours" row has to say what was searched for and where.

BIMCraft: https://github.com/IPedrax/bimcraft at
`f202abd85d1cf165325e2f7b250da0b5e51f5b71` (MIT OR Apache-2.0; used here under MIT).

| item | how | BIMCraft symbol | file:line | searched |
|---|---|---|---|---|
| `P3` | ported | `P3` | `crates/core/src/view3d.rs:34` |  |
| `K_LEVEL` | ours |  |  | the saved job's `pl::` keys are this program's (handoff 7.9); `grep -rn pl:: crates/core/src`: nothing |
| `K_WALL` | ours |  |  | the saved job's `pl::` keys are this program's (handoff 7.9); `grep -rn pl:: crates/core/src`: nothing |
| `K_WALL_TYPE` | ours |  |  | the saved job's `pl::` keys are this program's (handoff 7.9); `grep -rn pl:: crates/core/src`: nothing |
| `K_OPENING` | ours |  |  | the saved job's `pl::` keys are this program's (handoff 7.9); `grep -rn pl:: crates/core/src`: nothing |
| `K_OPENING_TYPE` | ours |  |  | the saved job's `pl::` keys are this program's (handoff 7.9); `grep -rn pl:: crates/core/src`: nothing |
| `K_FLOOR` | ours |  |  | the saved job's `pl::` keys are this program's (handoff 7.9); `grep -rn pl:: crates/core/src`: nothing |
| `K_FLOOR_TYPE` | ours |  |  | the saved job's `pl::` keys are this program's (handoff 7.9); `grep -rn pl:: crates/core/src`: nothing |
| `K_SEGMENT` | ours |  |  | the saved job's `pl::` keys are this program's (handoff 7.9); `grep -rn pl:: crates/core/src`: nothing |
| `K_SEGMENT_TYPE` | ours |  |  | the saved job's `pl::` keys are this program's (handoff 7.9); `grep -rn pl:: crates/core/src`: nothing |
| `K_FITTING` | ours |  |  | the saved job's `pl::` keys are this program's (handoff 7.9); `grep -rn pl:: crates/core/src`: nothing |
| `K_CONNECTORS` | ours |  |  | the saved job's `pl::` keys are this program's (handoff 7.9); `grep -rn pl:: crates/core/src`: nothing |
| `K_ROOM` | ours |  |  | the saved job's `pl::` keys are this program's (handoff 7.9); `grep -rn pl:: crates/core/src`: nothing |
| `K_ROOM_LINE` | ours |  |  | the saved job's `pl::` keys are this program's (handoff 7.9); `grep -rn pl:: crates/core/src`: nothing |
| `K_PLACED` | ours |  |  | the saved job's `pl::` keys are this program's (handoff 7.9); `grep -rn pl:: crates/core/src`: nothing |
| `K_SYSTEM` | ours |  |  | the saved job's `pl::` keys are this program's (handoff 7.9); `grep -rn pl:: crates/core/src`: nothing |
| `K_IN_SYSTEM` | ours |  |  | the saved job's `pl::` keys are this program's (handoff 7.9); `grep -rn pl:: crates/core/src`: nothing |
| `Discipline` | ours |  |  | `grep -rn 'enum Discipline' crates/core/src`: nothing; BIMCraft's disciplines are tabs of its window (read `docs/disciplines.md`) |
| `SystemInfo` | ours |  |  | a system as an element with a discipline and a classification; read `model.rs` 1588 to 1612 (a run carries its system's name) and `electrical.rs` 70 to 95 (a `DistributionSystem` is a row of electrical settings: phases, wires, voltages); `grep -n 'struct System' model.rs`: nothing |
| `CLASSIFICATIONS` | ours |  |  | `grep -rn DOMESTICCOLDWATER .` over BIMCraft: nothing; checked against IFC's enumeration in DECISIONS.md call 29 |
| `run_goes_on` | ours |  |  | which classifications of system a kind of run goes on; `grep -rn 'fn run_goes_on' crates/core/src`: nothing (BIMCraft's system is a name on a run, read `model.rs` 1588 to 1612) |
| `InSystem` | ported | `system` | `crates/core/src/model.rs:1605` | a run's system; here a component of its own pointing at a system element |
| `is_segment` | ported | `RUN_CATEGORIES` | `crates/core/src/model.rs:2477` |  |
| `is_opening` | ported | `Door` | `crates/core/src/model.rs:2131` |  |
| `is_placed` | ported | `Component` | `crates/core/src/model.rs:2162` |  |
| `discipline` | ours |  |  | as Discipline: `grep -rn 'enum Discipline' crates/core/src`: nothing |
| `check_system` | ours |  |  | as SystemInfo: `grep -n 'struct System' model.rs`: nothing |
| `check_in_system` | ours |  |  | as SystemInfo: a system here is a path to an element; read `model.rs` 1588 to 1612 |
| `check_whole` | ours |  |  | the tree of paths is ours (handoff 7.8); BIMCraft's references are Guids, read `model.rs` 2060 to 2120 |
| `measures` | ours |  |  | figures with a status and a refusal are ours; four of BIMCraft's rules are applied inside it and cited where they are used (the header of `building.rs` lists them); `grep -c Assumed` in each of model.rs walls.rs runs.rs network.rs rooms.rs schedule.rs family.rs: 0 |
| `rows` | ours |  |  | a flat reading with flags; read `schedule.rs` 940 to 975: its rows carry no status |
| `Shape` | ours |  |  | what a Bevy window draws; read `runs.rs` 153 to 182: BIMCraft's shapes are prisms and tubes for its own egui view |
| `Placement` | ours |  |  | as Shape: read `runs.rs` 153 to 182 |
| `placements` | ours |  |  | the list of what is not drawn, with why; `grep -c -i 'not drawn'` in each of model.rs walls.rs runs.rs network.rs rooms.rs schedule.rs family.rs: 0 |
| `TakeoffLine` | ours |  |  | read `schedule.rs` 368 to 398 and 1036 to 1100: BIMCraft's pipe and conduit schedules carry System, Length and Diameter and can be sorted, grouped and totalled, which is the substance of a takeoff by system and size. Ours is the status on every line, the run with no size kept on a line of its own, and membership of a system that is an element; `grep -c Assumed` in each of model.rs walls.rs runs.rs network.rs rooms.rs schedule.rs family.rs: 0 |
| `SystemTakeoff` | ours |  |  | as TakeoffLine: read `schedule.rs` 368 to 398 and 1036 to 1100 |
| `OpenEnd` | ours |  |  | an open end said for a person, by system; read `network.rs` whole: its `open` is a list of node numbers |
| `Continuity` | ours |  |  | the network read by system; read `network.rs` whole: it has no system as an element to read by |
| `takeoff` | ours |  |  | as TakeoffLine: read `schedule.rs` 368 to 398 and 1036 to 1100; the code is new, the idea of a grouped schedule by system is BIMCraft's and everybody's |
| `storeys_of` | ours |  |  | the storey an element is under in the tree of paths; read `model.rs` 2060 to 2120: BIMCraft's is a `level` Guid on each element |
| `StoreyTotals` | ours |  |  | a storey's walls, floors and rooms added up, each total with a status and what it leaves out. BIMCraft works a wall's net side area itself (`ifc.rs:731`, gross less each opening cut to the wall's height) and its schedules can group and total a field (`schedule.rs` 1036 to 1100); what it has no word for is a total that is flagged: `grep -c Assumed` in each of model.rs walls.rs runs.rs network.rs rooms.rs schedule.rs family.rs ifc.rs: 0 |
| `WallsOfType` | ours |  |  | the walls of one type on one level added up (length, face, net), so a 6 in outside wall and a 4 in partition are two numbers. BIMCraft's schedules (`crates/core/src/schedule.rs`: rows grouped by a field's value, with total fields summed over each group, `schedule.rs:53`) can list walls by type; they are a general table over its own element model and a total there carries no status and does not say what it leaves out. Not ported: this is three sums over this model's figures. `grep -rn 'struct WallsOfType' crates/core/src`: nothing |
| `StoreyByWork` | ours |  |  | a level's walls, faces, footings, floors, doors and windows given three ways (to build, existing to remain, to demolish) by the work mark call 148 put on each thing (call 158); each way is the sum of the same figures the line sums. Not ported: BIMCraft's phasing (`crates/core/src/phasing.rs`) holds a status on an element and filters by it; it adds nothing up. `grep -rn 'struct StoreyByWork' crates/core/src`: nothing |
| `blocks` | ported | `library` | `crates/core/src/family.rs:1975` | the forms of ten of the library's families (base cabinet, wardrobe, WC, washbasin, bathtub, table, chair, bed, sofa, desk), block for block and in the same order, worked for a thing's own width, depth and height; a family with sizes of its own (the WC) is scaled to the thing. Not ported: parameters, types, formulas, connectors, symbols Three more forms in the same function are ours, since the library has no family for them (searched `family.rs` for sink, tank, heater, boiler, heat pump, condenser, air handler: a category for "sink" at line 124, no blocks): a sink as a bowl or two, a water heater as an upright round tank, an outdoor unit as a cabinet under its fan guard |
| `frame` | ported | `layout` | `crates/core/src/timber.rs:70` | a wall's frame from its length, height, openings and stud spacing: bottom plate, two top plates, a stud at each end, kings and jacks beside each opening, a header and a sill, studs on stations at multiples of the spacing and cripples on the same stations above a header and below a sill. Changed: any number of openings and doors (BIMCraft's is one window in an isolated wall); a station stud a king or jack would cut into is left out, not clipped; the header's depth is taken from its span; openings with less than four studs between them are framed as one, under one header, with studs packed between. Not taken: keys, bays, layers |
| `Member` | ported | `BoxXZ` | `crates/core/src/timber.rs:26` | one piece of the frame as a box in the wall's plane (from, to along; bottom, top), with what sort of piece it is in place of BIMCraft's key string |
| `Piece` | ours |  |  | what sort of piece a member is (plate, stud, king, jack, header, sill, cripple) and its name as a framer says it. BIMCraft names each member by a key string ("bottom-plate", "{window}/left-king"); `grep -rn 'enum Piece' crates/core/src`: nothing |
| `dressed` | ours |  |  | dimension lumber's dressed size from its nominal (a 2 is 1 1/2 in, a 6 is 5 1/2 in), by the American Softwood Lumber Standard. BIMCraft is given a thickness and a depth in millimetres; `grep -rn 'fn dressed' crates/core/src`: nothing |
| `named` | ours |  |  | the lumber and spacing a priced framing line names ("Wall framing, 2x6 at 16 in"). BIMCraft is given them as parameters of a request (`timber.rs:14`, `Request`); nothing there reads lumber out of words. Its own `named` (`engine.rs:821`) is another thing: it puts a library entry's name where its GUID was. `grep -rn '2x4\|2x6\|nominal' crates/core/src/timber.rs`: nothing |
| `header_depth` | ours |  |  | a header's depth for its span, by a rule of thumb, where BIMCraft takes `header_height` as a parameter (`timber.rs:22`); `grep -rn 'fn header_depth' crates/core/src`: nothing |
| `HEADER_DEPTH_IS` | ours |  |  | what is said wherever a header's depth is shown (call 175, as built; call 176): it is Assumed and is a rule of thumb to lay out the cripples by, not a size; BIMCraft takes the header's height as a parameter and says nothing of it (`timber.rs:22`); `grep -rn 'span table' crates/`: nothing |
| `tally` | ours |  |  | the frame as drawn, counted: how many of each sort of piece and their lumber added up. BIMCraft returns the layout and counts nothing; `grep -rn 'fn tally' crates/core/src`: nothing |
| `Block` | ported | `Form` | `crates/core/src/family.rs:516` | one block of a form: a box, or a round that fills it. BIMCraft's `Form` is a profile extruded between two formulas; here it is the box that extrusion makes, in feet |
| `Form` | ours |  |  | which of BIMCraft's library families a thing is drawn as: an enum of the ten ported. In BIMCraft a family is data, named by a string and held in a map (`library` returns `BTreeMap<String, Family>`, `family.rs:1975`); `grep -rn 'enum Form ' crates/core/src`: nothing |
| `Made` | ours |  |  | what a block is made of (timber, worktop, porcelain, fabric), for whoever draws it. BIMCraft names a form's material by a string parameter (`"material"`, `family.rs:1982`). (Its own `enum Made`, `view3d/update.rs:271`, is what making a view again found, and is nothing to do with this.) `grep -rn 'Made::Timber' crates/core/src`: nothing |
| `form_of` | ours |  |  | the form a thing's name says it has ("Harbor Vanity 36" is a base cabinet). In BIMCraft a person picks the family when placing a component; nothing there reads a family out of a name. `grep -rn 'fn form_of' crates/core/src`: nothing |
| `ALL` | ours |  |  | every form there is, in one list, for whoever offers them to pick from (the window's "Drawn as" rows, an item library's "Drawn as" column). BIMCraft's families are the keys of the map `library` returns (`family.rs:1975`); it has no list of forms of its own. `grep -rn 'const ALL' crates/core/src/family.rs`: nothing |
| `BOX` | ours |  |  | the word an item says to be drawn as the box of its sizes and nothing else. BIMCraft has no such word: a component there is always a family's forms. Its two `const BOX` are point-cloud test data (`crates/core/src/cloud_tests.rs:32`) and nothing to do with a family. `grep -rn 'const BOX' crates/core/src/family.rs`: nothing |
| `drawn_as` | ours |  |  | reads what an item says it is drawn as: a form by its name, or `BOX`; anything else is refused with what there is. BIMCraft picks a family by its key in the library map and refuses an unknown key in `commands.rs`; nothing there reads a form's name. `grep -rn 'fn drawn_as' crates/core/src`: nothing |
| `storey_totals` | ours |  |  | as StoreyTotals; the wall net area it adds up is worked in `measures`, which refuses an opening that does not fit where BIMCraft cuts it to the wall (`ifc.rs:731`): `grep -c Assumed` in each of model.rs walls.rs runs.rs network.rs rooms.rs schedule.rs family.rs ifc.rs: 0 |
| `Level` | ported | `Level` | `crates/core/src/model.rs:131` |  |
| `COMPUTATION_HEIGHT_FT` | ported | `CUT_HEIGHT` | `crates/core/src/model.rs:43` | 1200 mm there, 4 ft here (DECISIONS.md call 29) |
| `Location` | ported | `Location` | `crates/core/src/model.rs:352` |  |
| `label` | ported | `label` | `crates/core/src/model.rs:387` | `Location::label` |
| `Function` | ported | `Function` | `crates/core/src/model.rs:408` |  |
| `Layer` | ported | `Layer` | `crates/core/src/model.rs:421` |  |
| `WallType` | ported | `WallType` | `crates/core/src/model.rs:2417` |  |
| `FloorType` | ported | `FloorType` | `crates/core/src/model.rs:2426` |  |
| `OpeningType` | ported | `OpeningType` | `crates/core/src/model.rs:2493` |  |
| `Wall` | ported | `Wall` | `crates/core/src/model.rs:249` |  |
| `tall` | ours |  |  | a wall built in code with its usual fields; `grep -n 'fn tall' model.rs`: nothing |
| `up_to` | ours |  |  | as tall: `grep -n 'fn up_to' model.rs`: nothing |
| `line_ft` | ours |  |  | a value held in the unit it was entered in is ours (call 16); read `units.rs` whole: BIMCraft holds millimetres only |
| `Opening` | ported | `Opening` | `crates/core/src/model.rs:827` |  |
| `Floor` | ported | `Floor` | `crates/core/src/model.rs:567` |  |
| `boundary_ft` | ours |  |  | a value held in the unit it was entered in is ours (call 16); read `units.rs` whole: BIMCraft holds millimetres only |
| `Room` | ported | `Room` | `crates/core/src/model.rs:852` |  |
| `RoomLine` | ported | `RoomSeparator` | `crates/core/src/model.rs:216` | a room separation line: two ends on a level. Here it is a thing under its level with its line a `Val`, as a wall's is, so how sure it is and where from go with it (call 152) |
| `point_ft` | ours |  |  | a value held in the unit it was entered in is ours (call 16); read `units.rs` whole: BIMCraft holds millimetres only |
| `MAX_SECTION_FT` | ported | `MAX_CONNECTOR_SIZE` | `crates/core/src/family.rs:396` | the largest size a section may be; 2000 mm there, 20 ft here for a duct |
| `Justify` | ported | `Justify` | `crates/core/src/model.rs:1551` |  |
| `SegmentType` | ported | `RunType` | `crates/core/src/model.rs:2467` |  |
| `round` | ported | `round` | `crates/core/src/model.rs:2471` |  |
| `rectangular` | ported | `depth` | `crates/core/src/model.rs:2469` |  |
| `status` | ours |  |  | `grep -c Assumed` and `grep -c 'enum Status'` in each of model.rs walls.rs runs.rs network.rs rooms.rs schedule.rs family.rs: 0 |
| `round_ft` | ours |  |  | a value held in the unit it was entered in is ours (call 16); read `units.rs` whole: BIMCraft holds millimetres only |
| `rect_ft` | ours |  |  | a value held in the unit it was entered in is ours (call 16); read `units.rs` whole: BIMCraft holds millimetres only |
| `perimeter_ft` | ours |  |  | the distance round a section, for a duct's surface; `grep -n -i perimeter runs.rs`: nothing; `geom.rs:119` is a ring's |
| `said` | ours |  |  | a size said as it was entered; `grep -n 'fn said(' model.rs runs.rs family.rs`: nothing (`sketch.rs:221` has a `said` that says a sketch's faults, another thing) |
| `Segment` | ported | `Run` | `crates/core/src/model.rs:1588` |  |
| `offsets_ft` | ours |  |  | a value held in the unit it was entered in is ours (call 16); read `units.rs` whole: BIMCraft holds millimetres only |
| `Placed` | ported | `Component` | `crates/core/src/model.rs:1616` |  |
| `at_ft` | ours |  |  | a value held in the unit it was entered in is ours (call 16); read `units.rs` whole: BIMCraft holds millimetres only |
| `size_ft` | ours |  |  | a value held in the unit it was entered in is ours (call 16); read `units.rs` whole: BIMCraft holds millimetres only |
| `angle_deg` | ours |  |  | an angle that may be Unknown; read `model.rs` 1616 to 1632: BIMCraft's `angle` is a bare number |
| `FittingKind` | ported | `bend` | `crates/core/src/family.rs:133` | the kinds of a pipe fitting, `family.rs` 132 to 138 |
| `title` | ours |  |  | a fitting's kind said in a takeoff; read `family.rs` 119 to 147: its kinds are words of its file format and their IFC types |
| `Fitting` | ported | `PipeFitting` | `crates/core/src/family.rs:37` | a component of the pipe-fitting category there; an element of its own kind here |
| `ConnectorKind` | ported | `ConnectorKind` | `crates/core/src/family.rs:350` |  |
| `joins` | ours |  |  | which kind of run meets a connector; read `network.rs` whole: its network is of pipes only |
| `for_run` | ours |  |  | as joins: read `network.rs` whole |
| `Domain` | ported | `Domain` | `crates/core/src/family.rs:369` |  |
| `system_classification` | ours |  |  | which of this program's system classifications carries a pipe connector's domain; `grep -rn system_classification crates/core/src`: nothing (BIMCraft's systems are names on runs) |
| `of_system` | ours |  |  | the reverse of `system_classification`; `grep -rn 'fn of_system' crates/core/src`: nothing |
| `Flow` | ported | `Flow` | `crates/core/src/family.rs:382` |  |
| `Connector` | ported | `Connector` | `crates/core/src/family.rs:430` |  |
| `Connectors` | ours |  |  | the connectors as a component on the placed thing; read `family.rs` 430 to 475: there they are a family's list |
| `MAX_CONNECTORS` | ported | `MAX_CONNECTORS` | `crates/core/src/family.rs:698` | 8 a family there, 64 a thing here; the change is in the header of `building/model.rs` |
| `check_level` | ported | `computation_height` | `crates/core/src/model.rs:6498` | a level's elevation and computation height are usable numbers (`model.rs:6497`, `6498`); a storey height above zero and the `Val` rules (a unit, a status, a source) are ours |
| `check_room` | ported | `point` | `crates/core/src/model.rs:6713` | a room's point is a usable point and its number is text (`model.rs:6713`, `6715`); the rest is the `Val` rules |
| `check_room_line` | ours |  |  | a room line is under a level, its two ends are two usable points and are not the same point or closer than a point is told from another. BIMCraft's `room_separator` (`commands.rs:6938`) asks only for at least two points; `grep -rn 'RoomSeparator' crates/core/src` finds no other check of the line |
| `check_wall_type` | ported | `MAX_LAYERS` | `crates/core/src/model.rs:481` | and the layers adding up to the thickness, `model.rs:6245` |
| `check_floor_type` | ported | `MAX_LAYERS` | `crates/core/src/model.rs:481` | as check_wall_type |
| `check_opening_type` | ported | `size` | `crates/core/src/model.rs:6673` | an opening's width and height are above zero (`model.rs:6673`, `6674`; `size`, `7593`); the rest is the `Val` rules |
| `check_wall` | ported | `top_level` | `crates/core/src/model.rs:6585` | a top held to a level or a height tall; and too short to be a wall, `model.rs:7838`. Not taken: refusing a wall whose top is not above its base (header) |
| `check_opening` | ported | `sill` | `crates/core/src/model.rs:6691` | a sill on or over the wall's base |
| `check_floor` | ported | `boundary` | `crates/core/src/model.rs:6603` | a floor has a known type and a boundary of at least three usable points (`model.rs:6601`, `6603`, `7788`); that the boundary does not cross itself is this program's own outline rule (`geom::outline_fault`), and the rest is the `Val` rules |
| `check_segment_type` | ported | `round` | `crates/core/src/model.rs:6266` | a round section has one size; the rest is the `Val` rules |
| `check_segment` | ported | `check` | `crates/core/src/runs.rs:62` | too short to be a run |
| `check_placed` | ported | `point` | `crates/core/src/model.rs:7105` | a component's position, angle and offset are usable numbers (`model.rs:7105` to `7107`); what it is as free text (BIMCraft names a family) and the `Val` rules are ours |
| `check_fitting` | ours |  |  | a fitting's kind is on a fitting; read `family.rs` 28 to 160: there the category is the family's |
| `check_connectors` | ported | `domain` | `crates/core/src/family.rs:445` | only a pipe connector carries a domain |
| `TOLERANCE_FT` | ported | `TOLERANCE` | `crates/core/src/network.rs:23` |  |
| `MAX_TOLERANCE_FT` | ported | `MAX_TOLERANCE` | `crates/core/src/network.rs:25` |  |
| `MAX_POINTS` | ported | `MAX_POINTS` | `crates/core/src/network.rs:27` |  |
| `Joint` | ported | `Joint` | `crates/core/src/network.rs:38` |  |
| `element` | ported | `element` | `crates/core/src/network.rs:48` |  |
| `Node` | ported | `Node` | `crates/core/src/network.rs:57` |  |
| `Edge` | ported | `Edge` | `crates/core/src/network.rs:64` |  |
| `Group` | ported | `Group` | `crates/core/src/network.rs:74` |  |
| `Warning` | ported | `Warning` | `crates/core/src/network.rs:82` |  |
| `Network` | ported | `Network` | `crates/core/src/network.rs:91` |  |
| `network` | ported | `network` | `crates/core/src/network.rs:163` |  |
| `area` | ported | `area` | `crates/core/src/geom.rs:98` | and `Region::area`, `geom.rs:540` |
| `perimeter` | ported | `perimeter` | `crates/core/src/geom.rs:119` | and `Region::perimeter`, `geom.rs:543` |
| `contains` | ported | `contains` | `crates/core/src/geom.rs:124` |  |
| `faces` | ported | `faces` | `crates/core/src/geom.rs:448` |  |
| `Region` | ported | `Region` | `crates/core/src/geom.rs:534` |  |
| `region_in` | ported | `region_in` | `crates/core/src/geom.rs:556` |  |
| `region_holds` | ported | `region_holds` | `crates/core/src/model.rs:316` |  |
| `RoomArea` | ported | `RoomArea` | `crates/core/src/model.rs:2687` |  |
| `Unbound` | ported | `Unbound` | `crates/core/src/model.rs:303` |  |
| `Plan` | ported | `Plan` | `crates/core/src/rooms.rs:18` |  |
| `of_walls` | ported | `plan` | `crates/core/src/rooms.rs:50` |  |
| `bound` | ported | `bound` | `crates/core/src/rooms.rs:109` |  |
| `Geom` | ported | `Geom` | `crates/core/src/runs.rs:81` |  |
| `of` | ported | `of` | `crates/core/src/runs.rs:92` |  |
| `length` | ported | `length` | `crates/core/src/runs.rs:107` |  |
| `plan_length` | ported | `plan_length` | `crates/core/src/runs.rs:112` |  |
| `vertical` | ported | `vertical` | `crates/core/src/runs.rs:117` |  |
| `half` | ported | `half` | `crates/core/src/runs.rs:122` |  |
| `z_span` | ported | `z_span` | `crates/core/src/runs.rs:148` |  |
| `depth` | ported | `depth` | `crates/core/src/walls.rs:153` |  |
| `wall_faces` | ported | `faces` | `crates/core/src/walls.rs:191` |  |
| `centre` | ported | `centre` | `crates/core/src/walls.rs:198` |  |
| `PlanWall` | ours |  |  | a wall as a row of a list, in place of BIMCraft's model and an id; read `walls.rs` 1 to 420: its functions take `&Model` and an `Id` |
| `stacked` | ported | `stacked` | `crates/core/src/walls.rs:204` |  |
| `cap` | ported | `cap` | `crates/core/src/walls.rs:298` |  |
| `centre_line` | ported | `centre_line` | `crates/core/src/walls.rs:348` |  |
| `outline` | ported | `outline` | `crates/core/src/walls.rs:375` |  |
| `UNDO_LIMIT` | ported | `UNDO_LIMIT` | `crates/core/src/engine.rs:103` | the last 200 steps are kept |
| `History` | ported | `undo` | `crates/core/src/engine.rs:160` | an undo stack and a redo stack, each step with the model before it; here the model kept is the saved job's text (header) |
| `before` | ported | `before` | `crates/core/src/engine.rs:386` | the model as it stands before a command runs |
| `record` | ported | `undo` | `crates/core/src/engine.rs:499` | a step is recorded only when the model changed; the oldest goes past the limit; the redo stack is emptied (`engine.rs:497` to `503`) |
| `undo` | ported | `step_back` | `crates/core/src/engine.rs:728` | pop one stack, push what stands now onto the other, name the step |
| `redo` | ported | `step_back` | `crates/core/src/engine.rs:728` | as `undo`, the other way |
| `labels` | ported | `history` | `crates/core/src/engine.rs:272` | the steps' labels, oldest first |
| `Entered` | ours |  |  | how sure a thing being drawn is and who says so; BIMCraft's commands carry no status: `grep -c Assumed` in each of commands.rs engine.rs: 0 |
| `Top` | ours |  |  | a wall's top as a height or a storey, said every time; BIMCraft's `wall` takes `height` or `top_level` and gives a default when neither is said (`commands.rs:7355` to `7362`); `grep -rn 'enum Top' crates/core/src`: nothing |
| `OnWall` | ours |  |  | an opening's place as an offset or a point; BIMCraft's `opening_of` takes `at` or `offset` as JSON fields (`commands.rs:7502`); `grep -rn 'enum OnWall' crates/core/src`: nothing |
| `all_or_nothing` | ported | `transaction` | `crates/core/src/engine.rs:648` | all of a change or none of it; here the job is put back from its saved text |
| `storey` | ported | `level` | `crates/core/src/commands.rs:6422` | a level by name and elevation; a storey height and the `Val` rules are ours |
| `wall_type` | ported | `WallType` | `crates/core/src/commands.rs:11188` | a wall type by its thickness; layers are not taken by this verb |
| `opening_type` | ported | `OpeningType` | `crates/core/src/commands.rs:11206` | a door or window type by width and height; its sill and operation are not taken |
| `segment_type` | ported | `RunType` | `crates/core/src/commands.rs:11243` | a run type round, or wide by deep; its material is not taken |
| `system` | ours |  |  | a system as an element is this program's (HANDOFF_REBASE 7); BIMCraft's is a name on a run (`commands.rs:8799`); `grep -rn 'fn system(' crates/core/src`: nothing |
| `walls` | ported | `wall` | `crates/core/src/commands.rs:7341` | a wall for each pair of points that follow one another, `closed` back to the first. Not taken: a default height or top level |
| `footings` | ported | `strip_footing` | `crates/core/src/commands.rs:8707` | a strip footing for each pair of points that follow one another, `closed` back to the first, as `runs_of` makes one run for each segment of its points (`commands.rs:8776`). Not taken: a default thickness (BIMCraft's isolated footing defaults to 400 mm; here the depth is always said), an end offset, a slope. Held here as a wall is (a line, a type giving the width, the depth), not as a run |
| `footing_type` | ours |  |  | a strip footing's type by its width, held as a wall's type is and marked as a footing's (call 87). BIMCraft's strip footing is a run (`Element::StripFooting(Run)`, read `model.rs` 2148 to 2151) sized by a run type (`commands.rs:11243`), and has no type of its own: `grep -rn FootingType crates/core/src`: nothing |
| `opening` | ported | `opening_of` | `crates/core/src/commands.rs:7473` | a door or window on a wall, at a point taken along it (`along`, `commands.rs:2426`). Not taken: the middle of the wall when no place is said; moving a point past an end to the end |
| `runs` | ported | `runs_of` | `crates/core/src/commands.rs:8776` | a run for each pair of points that follow one another, at a height, on a system. Not taken: a default height of 0 |
| `place` | ported | `stood_of` | `crates/core/src/commands.rs:8662` | a thing stood at a point on a level, so far above it; what it is as text is ours |
| `move_by` | ported | `move_elements` | `crates/core/src/commands.rs:12419` | move by a distance east and north; a wall's openings go with it. Not taken: moving one end; several at once. For a wall, since call 170, it is `move_wall` below |
| `move_wall` | ported | `relocate` | `crates/core/src/commands.rs:11767` | a wall moved takes with it the ends of the walls that meet it (call 170): an end at a moved end goes with it, a moved end on a wall that stays slides along that wall to the new crossing, a door or window keeps its place in the house (its offset worked out again) and goes with its wall when the wall is taken whole; walls that do not join stretch for no one. Ours: an end on the moved wall's span goes by the part of the move square to it (BIMCraft slides it along its own line); a door or window left outside its wall refuses the move, naming it; the reply says what followed, what stands against the wall, and what is marked existing. Not taken: strip footings and glued footings, which BIMCraft's `relocate` stretches too |
| `move_alone` | ours |  |  | a wall (or any one thing) moved with nothing following it, which is what `move_by` did before call 170; `grep -rn 'fn relocate\|fn move_elements' crates/core/src`: BIMCraft's `move` always keeps walls joined and has no way to ask for the plain move (looked at `commands.rs:12419` and `:11767`) |
| `Followed` | ours |  |  | a wall that followed a moved one, and by how much its length changed, for the reply; read `relocate` (`commands.rs:11767`) and `move_elements` (`commands.rs:12419`): `relocate` returns `Result<(), String>`, nothing about what stretched |
| `Moved` | ours |  |  | what a wall's move did besides the wall, said in a builder's words (call 170); read `move_elements` (`commands.rs:12419`): it returns the ids it moved as JSON, nothing of what followed or stood against |
| `Resized` | ours |  |  | a floor whose outline moved with a wall: its plan area before and after, for the reply (call 179, B1); `grep -rn 'struct Resized' crates/core/src`: nothing in BIMCraft; `relocate` (`commands.rs:11767`) moves no floor outline |
| `RoofMoved` | ours |  |  | a roof whose footprint moved with a wall: plan area and surface before and after, for the reply (call 179, B1); `grep -rn 'struct RoofMoved' crates/core/src`: nothing in BIMCraft; `relocate` does not move a roof |
| `read_move` | ours |  |  | reads a move typed as feet "4,0", as lengths, or as directions ("4 ft west"), call 179 B4; `grep -rn 'fn read_move\|east and north' crates/core/src`: BIMCraft's `move` takes dx, dy numbers (`commands.rs:12419`) |
| `way_said` | ours |  |  | a move said as a direction in builders' words ("4 ft west"), call 179 B4; `grep -rn 'fn way_said' crates/core/src`: nothing; `move_elements` (`commands.rs:12419`) reports ids only |
| `reach_cautions` | ours |  |  | a room reaching past its level's floor, and a wall standing off a footing that has no wall on it (call 179, B1); `grep -rn 'reach\|stands off' crates/core/src`: nothing of the kind; `commands.rs` `floor_outline` (2467) makes a floor from walls once and never checks it again |
| `turn` | ported | `rotate` | `crates/core/src/commands.rs:12444` | turn a placed thing by degrees counter-clockwise. Taken: the turn itself, about the thing's own point. Not taken: turning about another point; walls and runs; several at once; a copy |
| `rename_item` | ported | `rename_type` | `crates/core/src/commands.rs:12943` | a library entry called something else: a name another has is refused, and what refers to it follows (there `rename_entry`; here each thing set down from the item is called what the item is). Not taken: a family's types named `family: type`; a rename to the name it has is refused here, where BIMCraft answers that it was done |
| `rename_item_counted` | ours |  |  | `rename_item` that says what it did to each thing set down from the item: how many are set down, how many are called by the new name (the item\'s name, or it and its number, kept), and the names a person gave since, left (call 209 point 2). BIMCraft's `rename_entry` (`commands.rs:13364`) renames the entry in the library and every placed instance that names it, with no number and no hand-given name to keep: `grep -rn 'fn rename_entry' crates` and read it; there is no count of names left |
| `Renamed` | ours |  |  | the count `rename_item_counted` gives back: things set down, called by the new name, and kept by a person's name; `said` words them in a builder's words, the window's sentence and the command line's (call 209 point 2); `grep -rn 'fn rename_entry' crates` in BIMCraft finds the one rename and it returns nothing counted |
| `remove` | ported | `delete` | `crates/core/src/commands.rs:13011` | take an element out, and a wall's doors and windows with it (`commands.rs:13040`) |
| `room` | ported | `room` | `crates/core/src/commands.rs:7909` | a room placed by a point on a level, with a name. Not taken: a number given when none is said |
| `room_lines` | ported | `room_separator` | `crates/core/src/commands.rs:6938` | one room line for each pair of points that follow one another, on a level (the `closed` flag is not taken: a closed ring of room lines is made by giving the first point again) |
| `STEP_FT` | ported | `STEP` | `crates/core/src/snap.rs:19` | what a point with nothing to snap to rounds to; an inch here, 10 mm there (header) |
| `SnapKind` | ported | `Kind` | `crates/core/src/snap.rs:34` | what a point snapped to; curves', scans' and annotation's kinds are not taken |
| `name` | ported | `name` | `crates/core/src/snap.rs:59` | what a snap is called |
| `Snaps` | ported | `Snaps` | `crates/core/src/snap.rs:79` | the snaps in force |
| `none` | ported | `none` | `crates/core/src/snap.rs:104` | no snap at all |
| `Reach` | ported | `Reach` | `crates/core/src/snap.rs:164` | how far a snap reaches, to a point and to a line |
| `Guide` | ported | `Guide` | `crates/core/src/snap.rs:171` | an angle guide through the last point |
| `Found` | ported | `Found` | `crates/core/src/snap.rs:180` | where a pick landed, what it snapped to and which element it came from |
| `Scene` | ported | `Scene` | `crates/core/src/snap.rs:211` | what the plan has to snap to; here it can be written out by hand (header) |
| `segment` | ported | `segment` | `crates/core/src/snap.rs:226` | a straight piece gives its ends, its middle and its line |
| `scene` | ported | `of` | `crates/core/src/snap.rs:267` | the scene of one level's plan; here the walls and runs entered on the storey (header) |
| `corner` | ported | `corner` | `crates/core/src/snap.rs:633` | the angle a new line makes with the one before |
| `snap` | ported | `solve` | `crates/core/src/snap.rs:736` | the solver: a point of the plan, the foot of the perpendicular, an angle guide, a wall's line, else the round step |
| `wall_type_for` | ported | `type_for_size` | `crates/core/src/text.rs:282` | BIMCraft's rule for a text type: the one of that size and nothing else, or a new one named for it. Here the same rule for wall type of this thickness, or a new one named for it |
| `opening_type_for` | ported | `type_for_size` | `crates/core/src/text.rs:282` | BIMCraft's rule for a text type: the one of that size and nothing else, or a new one named for it. Here the same rule for door or window type of this width and height, or a new one named for them |
| `segment_type_for` | ported | `type_for_size` | `crates/core/src/text.rs:282` | BIMCraft's rule for a text type: the one of that size and nothing else, or a new one named for it. Here the same rule for round run type of this size, or a new one named for it |
| `system_of_class` | ported | `type_for_size` | `crates/core/src/text.rs:282` | BIMCraft's rule for a text type: the one of that size and nothing else, or a new one named for it. Here the same rule for job's system of this classification, or a new one named for it |
| `toward` | ported | `toward` | `crates/core/src/draw.rs:304` | a typed length goes from the last point toward the pointer, east when the pointer is on the point |
| `split` | ported | `split` | `crates/core/src/commands.rs:12534` | BIMCraft's is of a wall: cut between the ends, the first piece keeps its identity, the second is new, what hangs on it goes with its piece. Here the same rule for a run; a run with a typed-quantity cost line is refused |
| `Fitted` | ours |  |  | what `fitting` did; `grep -rn 'struct Fitted' crates/core/src`: nothing |
| `fitting` | ours |  |  | a fitting worked out from the runs that meet; `grep -rn 'fn fitting' crates/core/src`: nothing. BIMCraft places a pipe fitting by hand as a component of a family (read `fixtures.rs` 203 to 250 and `family.rs` 132) |
| `PassedOver` | ours |  |  | a joint `fit_all` left; `grep -rn PassedOver crates/core/src`: nothing |
| `fit_all` | ours |  |  | as `fitting`, at every joint; `grep -rn 'fn fit_all' crates/core/src`: nothing |
| `connect` | ours |  |  | a connector made where a run ends at a thing; `grep -rn 'fn connect(' crates/core/src`: nothing. BIMCraft's connectors are drawn in the family (`family.rs`, `Connector`) |
| `connect_at` | ours |  |  | `connect`, for a point picked on the plan; `grep -rn 'fn connect_at' crates/core/src`: nothing |
| `PortSaid` | ours |  |  | what a model brought in says of one connection on a thing (a port): its name, its sort, what it carries, which way it goes (call 200); `grep -rn 'struct PortSaid' crates/core/src`: nothing, and BIMCraft reads no port: `grep -rn 'IFCDISTRIBUTIONPORT' crates/core/src` finds only the line that leaves ports out of what is brought in (`import.rs:63`) |
| `connect_port` | ours |  |  | `connect`, opened to what a file's ports say: told which end of a run, or a place where there is no run, and Assumed, sourced to the file (call 200); `grep -rn 'fn connect_port' crates/core/src`: nothing |
| `Facing` | ported | `direction` | `crates/core/src/family.rs:453` | BIMCraft's connector `direction` (a vector out of the family: the way a pipe leaves it) kept to the six words a tradesman says: back, front, left, right, up, down (call 211) |
| `check_item_connections` | ported | `check_connectors` | `crates/core/src/family.rs:1353` | the rules it holds on a family's connectors (only a pipe has a domain; a place and a size that are lengths, a bound on how many: 8 there, 64 here) applied to an item's rows; a place that is Assumed is ours |
| `ItemConnection` | ours |  |  | a row of an item: where it connects, as across, back and up from the item's sizes; `grep -rn 'item.*connect\|connector' crates/core/src` over BIMCraft: its connectors are a family's (family.rs 430 to 475), never an item's row; BIMCraft's `at` is a formula of a family's parameters in mm, here of width, depth and height |
| `ItemConnections` | ours |  |  | the rows an item holds as a component (`pl::item_connections`); BIMCraft's are on a family: `grep -rn 'item.*connect\|connector' crates/core/src` over BIMCraft: its connectors are a family's (family.rs 430 to 475), never an item's row |
| `K_ITEM_CONNECTIONS` | ours |  |  | the saved job's `pl::` keys are this program's (handoff 7.9); `grep -rn pl:: crates/core/src`: nothing |
| `PLACE_WORDS` | ours |  |  | the three words of a place in a refusal; `grep -rn PLACE_WORDS crates/core/src`: nothing |
| `inches_of` | ours |  |  | a length in feet as inches to the thousandth, for a refusal and a reply; `grep -rn 'fn inches_of' crates/core/src`: nothing |
| `size_in_inches` | ours |  |  | the item's sizes said in inches; `grep -rn 'fn size_in_inches' crates/core/src`: nothing |
| `placed` | ours |  |  | a row's place worked and held to the item's box at its own size; BIMCraft holds no connector to a family's box: `grep -n 'reach\|outside' crates/core/src/family.rs` finds only forms |
| `made` | ours |  |  | the connection a thing set down from an item has; BIMCraft's `component_connectors` (model.rs:3313) works a family's connectors for a component and turns them; here the turn is network.rs's (already ported) and the connection says its item; `grep -rn 'fn made(`grep -rn 'fn made(&self, item' crates/core/src`: nothingself, item' crates/core/src`: nothing |
| `said_at` | ours |  |  | a row said in inches at the item's sizes for a person; `grep -rn 'fn said_at' crates/core/src`: nothing |
| `kind_word` | ours |  |  | what a connection takes, as the table says it; `grep -rn kind_word crates/core/src`: nothing |
| `domain_word` | ours |  |  | what a pipe carries, as the table says it; `grep -rn domain_word crates/core/src`: nothing |
| `flow_word` | ours |  |  | which way a connection goes, as the table says it; `grep -rn flow_word crates/core/src`: nothing |
| `vector` | ours |  |  | a facing as a unit vector in the thing's axes; BIMCraft's `direction` is the vector itself (family.rs:453), here it is one of six words; `grep -rn 'fn vector' crates/core/src`: nothing |
| `thing_axes` | ours |  |  | across, back and up into the thing's own axes: the one function a block's figures and a connection's go through (call 211); BIMCraft's family has no 'back from the back' frame (its y is 0 at the wall and minus the depth at the front): `grep -rn 'fn thing_axes' crates/core/src`: nothing |
| `connection_row` | ours |  |  | a row made from what is typed; `grep -rn 'fn connection_row' crates/core/src`: nothing |
| `connection_row_facing` | ours |  |  | the same row where which way it faces may be said to be nothing (call 214, round 3); `grep -rn 'fn connection_row' crates/core/src`: nothing; BIMCraft's `Connector.direction` is always a vector (`family.rs`), so a connection that says nothing of its facing is this program's own |
| `connection_add` | ours |  |  | a row added to an item, held, and what is set down from the item following; BIMCraft's `family` command changes a copy, checks the whole and refuses leaving the stored one alone (commands.rs:10588, the pattern taken as call 205 took it), and never draws a pipe to a connector (`grep -rn connector` in plumbing.rs, runs.rs, snap.rs: nothing) |
| `connection_set` | ours |  |  | as connection_add, one thing about a row changed; `grep -rn connection_set crates/core/src`: nothing |
| `connection_take` | ours |  |  | as connection_add, a row taken away; `grep -rn connection_take crates/core/src`: nothing |
| `FIELDS` | ours |  |  | the fields of a row a person may change by hand; `grep -rn 'const FIELDS' crates/core/src`: nothing |
| `ConnectionDone` | ours |  |  | what a change to an item's rows did, said alike by the window and the command line; as ShapeChanged; `grep -rn ConnectionDone crates/core/src`: nothing |
| `ConnectionsFollowed` | ours |  |  | what following did on the things set down from an item; `grep -rn ConnectionsFollowed crates/core/src`: nothing |
| `StandsOff` | ours |  |  | a run that stood at a connection and no longer does; BIMCraft has no clash and no run drawn to a connector; `grep -rn StandsOff crates/core/src`: nothing |
| `Standing` | ours |  |  | a connection of a thing in the world and which runs end at it, read from the network (already ported); nothing is stored; `grep -rn 'struct Standing' crates/core/src`: nothing |
| `Near` | ours |  |  | the open connection a run's end stands nearest to and how far; `grep -rn 'struct Near ' crates/core/src`: nothing |
| `WorkedConnection` | ours |  |  | a row worked at the item's sizes; `grep -rn WorkedConnection crates/core/src`: nothing |
| `item_connections_worked` | ours |  |  | an item's rows worked at its own sizes; `grep -rn 'fn item_connections_worked' crates/core/src`: nothing |
| `item_rows` | ours |  |  | the rows an item holds; `grep -rn item_rows crates/core/src`: nothing |
| `connections_outside_their_boxes` | ours |  |  | what `check` says of an item whose rows reach outside its box; as items_outside_their_boxes; `grep -rn connections_outside_their_boxes crates/core/src`: nothing |
| `connections_standing` | ours |  |  | where each connection of a thing stands and what ends at it; read from the network; `grep -rn connections_standing crates/core/src`: nothing |
| `run_end_near_connection` | ours |  |  | the open connection a run that ends inside a thing is nearest to, for the clash's line; BIMCraft has no clash (`grep -rni clash crates/core/src`: two comments) |
| `connection_words` | ours |  |  | what a clash says of a thing's open connection (call 211 point 7); BIMCraft has no clash; `grep -rn connection_words crates/core/src`: nothing |
| `lines` | ours |  |  | what a reply adds about connections left where measured and runs standing off their connection; `grep -rn 'fn lines(&self) -> Vec<String>' crates/core/src`: nothing |
| `away` | ours |  |  | how far away a nearest connection is, as a person says it; `grep -rn 'fn away' crates/core/src`: nothing |
| `ITEM_SIZE_TYPED` | ours |  |  | where an item's size typed in a window comes from, said once (contract 200P); `grep -rn 'ITEM_SIZE_TYPED' crates/core/src`: nothing |
| `HowSized` | ours |  |  | what typing a size on an item did: the item changed, or the check; `grep -rn 'enum HowSized' crates/core/src`: nothing |
| `ItemSizeDone` | ours |  |  | what `item_size` did, for a window and a command line to say alike; `grep -rn 'struct ItemSizeDone' crates/core/src`: nothing |
| `item_size` | ours |  |  | an item's width, depth or height typed: the item changed (Assumed) or the check (Known), what is set down from it following (contract 200P; call 195 step A); `grep -rn 'fn item_size' crates/core/src`: nothing |
| `MAX_CLEARANCE_FT` | ours |  |  | clash detection is this program's; `grep -rni clash crates/core/src`: six lines, two comments (`inquiry.rs:3`, `link.rs:72`) and a variable in `import.rs` (3273 to 3364) for parameter names that collide on import; nothing tests one solid against another. |
| `NEVER_TESTED` | ours |  |  | clash detection is this program's; `grep -rni clash crates/core/src`: six lines, two comments (`inquiry.rs:3`, `link.rs:72`) and a variable in `import.rs` (3273 to 3364) for parameter names that collide on import; nothing tests one solid against another. |
| `Reading` | ours |  |  | a measurement taken on site put on a value is this program's: BIMCraft keeps no certainty on a value. `grep -rniwE 'measured|verified|assumed|certain' crates/core/src/{commands,model,engine,constraints}.rs`: every hit is a dimension line, a room's area or a laser scan's point cloud (`commands.rs:177`, `11550`), none a value marked as measured. What a run's heights are held to is its `justify` (`commands.rs:8794`), which the model here already carries |
| `Measured` | ours |  |  | a measurement taken on site put on a value is this program's: BIMCraft keeps no certainty on a value. `grep -rniwE 'measured|verified|assumed|certain' crates/core/src/{commands,model,engine,constraints}.rs`: every hit is a dimension line, a room's area or a laser scan's point cloud (`commands.rs:177`, `11550`), none a value marked as measured. What a run's heights are held to is its `justify` (`commands.rs:8794`), which the model here already carries |
| `measure` | ours |  |  | a measurement taken on site put on a value is this program's: BIMCraft keeps no certainty on a value. `grep -rniwE 'measured|verified|assumed|certain' crates/core/src/{commands,model,engine,constraints}.rs`: every hit is a dimension line, a room's area or a laser scan's point cloud (`commands.rs:177`, `11550`), none a value marked as measured. What a run's heights are held to is its `justify` (`commands.rs:8794`), which the model here already carries |
| `measure_on_line` | ours |  |  | a measurement taken on site put on a value is this program's: BIMCraft keeps no certainty on a value. `grep -rniwE 'measured|verified|assumed|certain' crates/core/src/{commands,model,engine,constraints}.rs`: every hit is a dimension line, a room's area or a laser scan's point cloud (`commands.rs:177`, `11550`), none a value marked as measured. What a run's heights are held to is its `justify` (`commands.rs:8794`), which the model here already carries |
| `takes` | ours |  |  | a measurement taken on site put on a value is this program's: BIMCraft keeps no certainty on a value. `grep -rniwE 'measured|verified|assumed|certain' crates/core/src/{commands,model,engine,constraints}.rs`: every hit is a dimension line, a room's area or a laser scan's point cloud (`commands.rs:177`, `11550`), none a value marked as measured. What a run's heights are held to is its `justify` (`commands.rs:8794`), which the model here already carries |
| `AGREE_FT` | ours |  |  | how nearly two Known values that say one thing must agree (an eighth of an inch): BIMCraft's level has an elevation and no height of its own (`crates/core/src/model.rs:131`, `pub struct Level`) and keeps no certainty on a value, so it never has two values to reconcile. `grep -rniE 'floor.to.floor|storey_height|level_height' crates/core/src/{commands,model}.rs`: nothing |
| `ClashKind` | ours |  |  | clash detection is this program's; `grep -rni clash crates/core/src`: six lines, two comments (`inquiry.rs:3`, `link.rs:72`) and a variable in `import.rs` (3273 to 3364) for parameter names that collide on import; nothing tests one solid against another. Hard and clearance are the trade's words (DECISIONS.md call 40). |
| `Clash` | ours |  |  | clash detection is this program's; `grep -rni clash crates/core/src`: six lines, two comments (`inquiry.rs:3`, `link.rs:72`) and a variable in `import.rs` (3273 to 3364) for parameter names that collide on import; nothing tests one solid against another. |
| `Clashes` | ours |  |  | clash detection is this program's; `grep -rni clash crates/core/src`: six lines, two comments (`inquiry.rs:3`, `link.rs:72`) and a variable in `import.rs` (3273 to 3364) for parameter names that collide on import; nothing tests one solid against another. |
| `clashes` | ours |  |  | clash detection is this program's; `grep -rni clash crates/core/src`: six lines, two comments (`inquiry.rs:3`, `link.rs:72`) and a variable in `import.rs` (3273 to 3364) for parameter names that collide on import; nothing tests one solid against another. The solid geometry is `parry3d-f64`'s, not written here. |
| `in_the_way` | ours |  |  | what is in the way of a wall that comes down is this program's, worked with the clash test's own shapes (`clashes`' search above stands: `grep -rni clash crates/core/src` finds comments and a variable for names that collide, nothing that tests a solid against another); `grep -rniE 'demolish|in the way|in_the_way' crates/core/src/phasing.rs` finds the phase status only, and no test of what a demolished element had in it. |
| `SET_AGAINST_FT` | ours |  |  | what a clash is called when a thing stands against a wall is this program's (call 175); `grep -rniw 'set against' crates` in BIMCraft: nothing |
| `Hole` | ours |  |  | a hole to cut for a run through a wall or a floor, counted once (call 175); `grep -rn 'struct Hole' crates` in BIMCraft: nothing (`import.rs` has none of the name) |
| `riser` | ours |  |  | one upright piece of a run, from one height to another (call 175, for the demonstration of a hole counted once); BIMCraft's `runs_of` (`commands.rs:8776`) takes points on the plan only, and `grep -rn 'fn riser' crates` finds nothing |
| `wall_type_named` | ours |  |  | the wall type of a given name and thickness, or a new one of that name: what a model this program wrote says each wall's type was called (call 175); `grep -rn 'type_named' crates` in BIMCraft: one closure parameter, `crates/rvt/src/roofs.rs:123`, which names a roof's type on a Revit import and finds none; the rule it falls back to is `wall_type_for` above |
| `opening_type_named` | ours |  |  | as `wall_type_named`, for a door or window type (call 175); `grep -rn 'type_named' crates` in BIMCraft finds only that closure parameter (`crates/rvt/src/roofs.rs:123`) |

## Ported outside the building model

`tools/portmap.sh` covers the building model and its editing only. What else is ported
from BIMCraft at the same commit is listed here by hand, and is checked by its own tests.

- `crates/ifc/src/step.rs`, all of it, from `crates/core/src/step.rs`: the values `V`
  (line 9), `Entity` (24), `File` (30), `parse` (39), the `Parser` (107) and `decode`
  (314), with its three tests (354). Changed: two `if let ... && let ...` chains in
  `decode` are written with `and_then`, because this workspace is on the 2021 edition.
- `crates/ifc/src/lib.rs`, the importer over it, is ours (DECISIONS.md call 47):
  BIMCraft's `import.rs` builds BIMCraft's model and was read, not ported.
- `crates/ifc/src/lib.rs`, a model brought in whole (call 197, contract 197I) is ours, and `tools/portmap.sh` does not read
  it. Searched all of BIMCraft: `grep -rln -i "ifc" crates apps` (76 files) and read `core/src/import.rs`, `core/src/ifc.rs`,
  `core/src/family.rs`, `core/src/ifc/classes.rs`. A fixture, a fitting or furniture is read there as a generic component of
  its class, shape from the body (`import.rs`, `NOT_GENERIC` at 44 to 80 lists the ports among what never comes in as one);
  **no port or relation between a fitting and a run is read anywhere** (`grep -n "IFCRELCONNECTSPORT\|IFCDISTRIBUTIONPORT"
  crates/core/src/import.rs` finds only that exclusion), so a fitting is put here by this program's own change where runs'
  ends meet. A footing whose sort is not strip (or footing beam) is read there as an isolated footing (`import.rs:2424`):
  here a strip and a pad are read by their sorts and every other sort is left out and said; the rule is written fresh. A roof
  there is made again from its slabs' faces (`import.rs:2003`); here from a list this program writes on its own roof
  (`Plumbline_Roof`), by the Roof tool's change, because the faces do not say a pitch or a gable. No code is taken.
- `crates/ifc/src/write.rs` (ports) and `crates/ifc/src/lib.rs` (reading them), and `crates/world/src/editing/join.rs`
  (`connect_port`), call 200 (contract 200P), are ours, and `tools/portmap.sh` does not read them. Searched all of BIMCraft
  (`/home/user/ipedrax/bimcraft`): `grep -rlwi "ports\?\|connectors\?\|RelConnects[A-Za-z]*\|RelNests\|IfcDistributionPort" crates apps
  --include=*.rs` is 36 files, read for what they do with a port or a connector of a model: `core/src/import.rs:52,63` names
  `IFCDISTRIBUTIONPORT` among what is never brought in as a thing (and it is the only place the word is in the tree:
  `grep -rn "IFCDISTRIBUTIONPORT\|IFCRELNESTS\|IFCRELCONNECTS\|DistributionPort\|RelNests" crates apps`); `core/src/ifc.rs:1587-1615`
  writes a placed device's electrical connector as a property set and says in a comment that "a pipe's waits for IFC's ports";
  `family.rs`, `network.rs`, `water.rs` work on connectors in BIMCraft's own model (the network is already ported as
  `building/network.rs`); `rvt/src/pipes.rs` reads a Revit pipe's two connector origins as its line. **No port is written or read
  anywhere in BIMCraft, and no relation between ports.** Nothing is ported; NOTICE unchanged. What a port is and how it is put on an
  element and tied is read from IfcOpenShell's own IFC4 schema and the buildingSMART texts it carries (buildingSMART's own pages
  could not be reached from this machine); IfcOpenShell is run as the checker and never linked.
- `crates/ifc/src/lib.rs`, a model brought in as only its runs and what they serve (call 210, contract 210M: `Bring`, `import_choosing`,
  `ClashCounts`, `ClashChange`, `Brought::not_asked_said`, `Brought::clashes_said`, `one_of`) is ours, and `tools/portmap.sh` does not read it
  (none of these is in `crates/world/src/building*` or `editing*`). Searched all of BIMCraft (`/home/user/ipedrax/bimcraft`):
  `grep -rn "filter\|only\|categories\|disciplines" crates/core/src/import.rs crates/core/src/ifc.rs` finds `filter(...)` on iterators and the
  word "categories" for project parameters (`import.rs:165`, `3271` to `3303`: the categories a user parameter applies to), and no choice of
  what an import brings in; `grep -rn "ImportOptions\|ImportFilter\|IfcOptions" crates` finds nothing; `import::ifc(bytes, name)`
  (`import.rs:1664`) reads the whole file into a model, and its `NOT_GENERIC` list (`import.rs:44` to `80`) is what is never made a thing, not a
  choice. So BIMCraft has nothing to port for the choice; it is written fresh over this program's reader. What is counted after is the model's
  own clash list (`building/clash.rs`: `clashes`, `Clashes::in_the_same_space`, `set_against`, `hole_rows`, `laid_in`), the same one
  `buildos clashes` lists, called before and after. NOTICE unchanged.
- `crates/ifc/src/maker.rs` (call 214, contract 214M: `maker_model`, `MakerModel`, `MadeItem`: a maker's model brought in as items) is ours, and `tools/portmap.sh` does not read it (not in `crates/world/src/building*` or `editing*`). Searched all of BIMCraft (`/home/user/ipedrax/bimcraft`): `grep -rln 'IFCFACETEDBREP\|IFCTRIANGULATEDFACESET\|IFCMAPPEDITEM\|IFCBOUNDINGBOX' crates --include=*.rs` and read `core/src/import.rs` 862 to 1050 (`faces`, `face_set`, `looked`, `body_items`, `chosen`), 617 to 633 (`operator`), 2603 to 2780 (families of furniture, sanitary terminals and proxies) and `import/shapes.rs`. The way a body is found follows BIMCraft's: its "Body" or "Facetation" representation, else any but a line or a footprint; faces of a solid or a shell; a face set's points; a shape through its map and a transformation operator (3D, and non-uniform); a box; a clipped solid as the solid it was cut from; nesting to 16. It is written fresh over this program's own reader (it keeps only the extent of the body) and takes no code, so NOTICE is unchanged. Left, with why: revolved solids, solids swept along a curve, tapered extrusions and advanced B-reps (`import/shapes.rs`, 931 lines): each needs a curved-surface tessellator to find an extent, and a size found by sampling is one nobody can vouch for, so the item comes in with its sizes Unknown, saying the kind; BIMCraft's looks and materials, its triangle cap, its families and types and mirrored finding (this program draws an item as a box). BIMCraft reads no maker, no model number and no connection point from a product (`grep -rn "Manufacturer\|ModelLabel\|ModelReference" crates` finds nothing in `import.rs`; ports are only in its ignore list at `import.rs:64-65`): those are written fresh from IfcOpenShell's own copy of the IFC4 and IFC2x3 schemas and the standard's property-set templates (`Pset_ManufacturerTypeInformation`: `Manufacturer`, `ModelReference`, `ModelLabel`), run as an outside program and never linked.
- `crates/world/src/database.rs` (call 223, contract 223M: `TABS`, `Given`, `TabIn`, `Whole`, `out`, `starter_files`, `bring_in`: every table written out as
  one workbook and brought back whole) is ours, and `tools/portmap.sh` does not read it. Searched all of BIMCraft (`/home/user/ipedrax/bimcraft`):
  `grep -rliE "workbook|xlsx" --include=*.rs .` finds `crates/core/src/xlsx.rs`, whose one function `workbook(name, headings, rows)` (`xlsx.rs:22`) writes ONE
  sheet, used for one schedule (`schedule.rs`, `commands.rs:3635`); it writes no workbook of several tables and reads none. `grep -rniE "all tables|every table|several
  sheets|multiple sheets|add_sheet"` in `xlsx.rs` and `schedule.rs` finds nothing. Nothing is ported; NOTICE unchanged. (`crates/sheets/src/lib.rs` `read_tabs`: a
  workbook's every tab read, also ours.)
- `crates/world/src/pricelist.rs` (call 207, contract 207M: `PriceCell`, `PriceRow`, `PriceList`, `PriceSet`, `price_list`, `set_price`) is
  ours, and `tools/portmap.sh` does not read it. Searched all of BIMCraft (`/home/user/ipedrax/bimcraft`): `grep -rniE "price|\$/|unit_cost|supplier"
  --include=*.rs .` finds a test that renames a user parameter "Cost" to "Price" (`crates/core/src/tests.rs:1041`) and a "Supplier" parameter in
  an import test (`crates/core/src/import.rs:4251`): a name a person gives a parameter, no money, no supplier, no price list. BIMCraft carries none
  (call 196's survey of all of it says the same). Nothing is ported; NOTICE unchanged.
- `crates/world/src/gable.rs` (call 192: a wall under a rake rises to the roof) is ours, and `tools/portmap.sh` does not read
  it. Searched all of BIMCraft: `grep -rli 'gable' crates apps` (21 files: the roof tool's gable ends, `rvt/src/roofs.rs`,
  `core/src/{commands,model,skeleton,sketch,walls,import,ifc}.rs`) and `grep -rli 'attach_top\|top_profile' crates apps`. What is
  there: a wall attached to a roof as a setting typed on the wall (`Wall.attach_top`, `core/src/model.rs:277`; `walls.rs`
  `Bound::of` 526, `Bound::over` 558, `top_at` 667, `heights` 673, `prisms` 720; the gable test at `walls.rs:949`). Nothing finds
  a gable by itself, and none works its area. Not ported as code: BIMCraft's roof is millimetres in convex pieces with a plane
  `z = g.x * x + g.y * y + c`, this program's is `roof::SolidPlane::height_at` in feet, which is the same plane. The one rule
  taken from it, and said in `gable.rs`: where two roof planes cover a point, the lower is the roof's surface there
  (`Bound::over`).
| `floor_type` | ported | `FloorType` | `crates/core/src/commands.rs:11195` | a floor type by its thickness; layers are not taken by this verb |
| `floor_type_for` | ported | `type_for_size` | `crates/core/src/text.rs:282` | the same rule as `wall_type_for`: the floor type of this thickness and nothing else, or a new one named for it |
| `floor` | ported | `floor` | `crates/core/src/commands.rs:7556` | a floor of a type on a level, by a boundary that is given or, with none, by the outline its walls enclose. Not taken: slope, the span arrow, "structural", the sketch; and a courtyard is refused, not cut out (DECISIONS.md call 53) |
| `FloorBy` | ours |  |  | how `floor` is told its boundary: by the walls or by points; BIMCraft reads an optional `points` out of its command's JSON (`commands.rs` 7556 to 7600); `grep -rn 'enum FloorBy' crates/core/src`: nothing |
| `Floored` | ours |  |  | what `floor` did, with what has to be said about it; `grep -rn 'struct Floored' crates/core/src`: nothing |
| `floor_outline` | ported | `floor_outline` | `crates/core/src/commands.rs:2467` | along the centre lines of the walls, the outer outline of the largest piece they make, and the loops standing free inside it. Added: the other pieces the walls make, and how sure the outline is |
| `TO_THE_OUTSIDE` | ours |  |  | the first words of the source of a slab laid to the outside face of its walls (call 455); BIMCraft's `floor_outline` (`commands.rs:2467`) runs on the centre lines only; not searched again here: BIMCraft's source is not on this machine (2026-12-24) |
| `FloorOutline` | ours |  |  | what `floor_outline` found, with its status; since call 455 also the outline at the walls' outside face (`outside`), which a slab takes; BIMCraft returns a pair (`commands.rs:2467`); `grep -rn 'struct FloorOutline' crates/core/src`: nothing |
| `floor_outlines` | ours |  |  | every outline a level's walls make that lies in no other, the largest first, with its walls and the spaces they close; `floor_outline` is the first of them; BIMCraft's source is not on this machine (2026-12-25): not searched |
| `ClosedSpace` | ours |  |  | a space the walls close all round, as a floor over it sees it (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `nearest_gap` | ours |  |  | the two walls whose loose ends come nearest to closing (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `walls_past` | ours |  |  | the walls that run on past a floor's outline, and how far (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `with_holes` | ours |  |  | a floor's outline and its openings as one line round (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `floor_rings` | ours |  |  | that line read back as the outline and each opening (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `area_and_edge` | ours |  |  | a floor's area less its openings, and the length of its edge round it and round them (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `follows` | ours |  |  | whether a floor is laid by its walls and is worked again with them (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `enclosed (of a floor)` | ours |  |  | whether its walls still close round it (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `edge` | ours |  |  | which line of its walls a floor is measured to (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `edge_said` | ours |  |  | the same as it is said beside a figure (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `to_the` | ours |  |  | the same, from the value (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `FloorEdge` | ours |  |  | the saved value of it, where a person said it (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `K_FLOOR_EDGE` | ours |  |  | the key it is saved under (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `check_floor_edge` | ours |  |  | its check (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `OUTSIDE_FACE` | ours |  |  | one of the two lines of the walls (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `CENTER_LINES` | ours |  |  | one of the two lines of the walls (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `TO_THE_CENTERS` | ours |  |  | the first words of the source of a floor laid to the center lines of its walls; BIMCraft's source is not on this machine (2026-12-25): not searched |
| `NO_LONGER_ENCLOSED` | ours |  |  | the words of a floor its walls no longer close round (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `NOW_TAKES_IN` | ours |  |  | the words of a floor whose walls now close round another too (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `ByWalls` | ours |  |  | what is asked of a floor laid by its walls: the point, the spaces left open, the line (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `on_grade_by_words` | ours |  |  | whether a type's words say it lies on the ground (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `slab_by_words` | ours |  |  | whether a type's words are a slab's (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `floors_by_walls_said` | ours |  |  | each floor by its walls with its figures, for the takeoff (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `floors_on_their_walls` | ours |  |  | the walls each such floor is worked from, for the verify list (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `FloorFollowed` | ours |  |  | what became of a floor when its walls changed (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `floors_followed` | ours |  |  | takes what is to be said of them (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `floors_followed_said` | ours |  |  | the same as sentences (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `floor_edge` | ours |  |  | sets which line of its walls a floor is measured to (call 460); BIMCraft's source is not on this machine (2026-12-25): not searched |
| `corners` | ported | `corners` | `crates/core/src/geom.rs:136` | a ring's corners: its points less those on a straight run between their neighbours |
| `room_outlines` | ours |  |  | each room's outline at the faces of its walls, for writing a model out; BIMCraft keeps a room's boundary on the room (`rooms.rs`, read 40 to 120) and this program works it out with the room's figures; `grep -rn 'fn room_outlines' crates/core/src`: nothing |
| `Enclosed` | ours |  |  | every piece a level's walls enclose and the courtyards in them, for telling an outside face; BIMCraft's `floor_outline` (`commands.rs:2467`) returns the largest piece only; `grep -rn 'struct Enclosed' crates/core/src`: nothing |
| `enclosed` | ours |  |  | the pieces and courtyards as `floor_outline` finds them, all of them kept; `grep -rn 'fn enclosed' crates/core/src`: nothing |
| `indoors` | ours |  |  | whether a place is inside a piece and in none of its courtyards, for telling an outside face; BIMCraft has no such test on a floor's outline (`rooms.rs` has `contains` for one ring, ported as `rooms::contains`); `grep -rn 'fn indoors' crates/core/src`: nothing |
| `K_ITEM` | ours |  |  | the saved job's `pl::` keys are this program's (handoff 7.9); `grep -rn pl:: crates/core/src`: nothing |
| `Item` | ours |  |  | a thing to place as its maker's sheet describes it: maker, model, width, depth, height, weight, each with how sure it is and the line of the sheet it came from. BIMCraft's nearest is `Family` (`crates/core/src/family.rs:555`), a parametric solid with types, connectors and a library (`library`, `family.rs:1975`); its values carry no status and no source, and it is not made from a sheet. Not ported here: an item is drawn as a box of its sizes. Porting a family's forms, so a vanity is drawn as a vanity, is recorded in STATUS as the next step for the look. `grep -rni 'cut sheet\|spec sheet\|submittal' crates/core/src`: nothing |
| `check_item` | ours |  |  | the rules for an `Item`; BIMCraft checks a family's values in `family_values_ok` (`model.rs:3232`), against the family's own parameters, which an item does not have; `grep -rn 'fn check_item' crates/core/src`: nothing |
| `item` | ours |  |  | adds an `Item` to the job; BIMCraft's `family` command (`commands.rs:10588`) loads a parametric family, a different thing (see `Item`); `grep -rn 'fn item(' crates/core/src`: nothing |
| `place_item` | ours |  |  | one of an item set on a level, its size the item's and as sure as the item's; BIMCraft places a component by family and type (`commands.rs`, `fn place`), whose size is worked from parameters and carries no source; `grep -rn 'fn place_item' crates/core/src`: nothing |
| `WallFace` | ours |  |  | a wall's face on one room's side: where it lies, which way the room lies from it, the stretches of it clear of corners, and its doors (call 155); BIMCraft hosts a thing on a wall by the wall's id and a distance along it; `grep -rn 'struct WallFace' crates/core/src`: nothing; looked at `commands.rs` `host` (rebar, dormer, railing hosts) and found no face on a room's side |
| `wall_face` | ours |  |  | the face `wall` has on `room`'s side from the room's outline at its walls' faces (`room_outlines`), with the wall's own line, thickness and doors; `grep -rn 'fn wall_face' crates/core/src`: nothing; BIMCraft's `commands.rs` has no wall face on a room's side to stand a thing against |
| `Cabinets` | ours |  |  | what a run of cabinet boxes came to: each box, its middle on the plan, the countertop, the run's length and what is left to the corner (call 155); `grep -rn 'struct Cabinets' crates/core/src`: nothing |
| `box_codes` | ours |  |  | the cabinet box codes a job's tool chest has (furnishings of Division 12 named by letters then figures); `grep -rn 'fn box_codes' crates/core/src`: nothing |
| `cabinets` | ours |  |  | a run of cabinet boxes by their codes, side by side along a wall's face on a room's side, backs to the wall, with one cost line on each and an optional countertop; BIMCraft's `commands.rs` mentions cabinets only as a family or colour (`grep -n -i cabinet crates/core/src/commands.rs`) and has no run along a wall; `grep -rn 'fn cabinets' crates/core/src`: nothing |
| `box_list` | ours |  |  | the boxes named in a run's list: a code, or in square brackets any item by its name (call 157); `grep -rn 'fn box_list' crates/core/src`: nothing; BIMCraft has no run of boxes to name |
| `things_against` | ours |  |  | what is set against a wall's faces and would stand when the wall is gone: things set in place whose plan touches the wall's thickness along its length (call 157); `grep -rn 'fn things_against' crates/core/src`: nothing |
| `set_against_said` | ours |  |  | the sentence for what still stands against a wall that is removed or marked to demolish (call 157); `grep -rn 'fn set_against_said' crates/core/src`: nothing |
| `room_line_unreached` | ours |  |  | the ends of a room line that meet no wall outline and no other room line (call 157); `grep -rn 'fn room_line_unreached' crates/core/src`: nothing; BIMCraft's `to_centre` (`model.rs:7896`) carries an end on to a wall's centre line and says nothing of one that meets none |
| `room_lines_unreached_said` | ours |  |  | the sentences said of room lines just drawn whose ends reach nothing (call 157); `grep -rn 'fn room_lines_unreached_said' crates/core/src`: nothing |
| `ItemPriced` | ours |  |  | what `price_item` priced: the item, the things set from it that took the price, and those with no line of its name (call 157); `grep -rn 'ItemPriced' crates/core/src`: nothing |
| `price_item` | ours |  |  | one unit cost on the cost line named for an item, on every one of it set in the job (call 157); `grep -rn 'fn price_item' crates/core/src`: nothing |
| `item_drawn_as` | ours |  |  | changes what an item is drawn as (a form by its name, `box`, or what its name says), for every one of it placed. In BIMCraft a component's look is its family's and is changed by changing its family or the family's forms; an `Item` here is not a family (see `Item`). `grep -rn 'fn item_drawn_as' crates/core/src`: nothing |
| `item_trade` | ours |  |  | says which of the sixteen divisions an item belongs to: the trade whose library it is kept in. BIMCraft's families have a `Category` (`family.rs`), which is a kind of building element and not a specification division. `grep -rn 'fn item_trade' crates/core/src`: nothing |
| `place_item_said` | ours |  |  | one of an item set down, saying what is not as the item says (call 196). The item takes the assembly it is priced as. BIMCraft's family has parameters (kinds Length, Number, Angle, YesNo and Material: a parameter may name a material, `family.rs:216`) and no price, cost or schedule line anywhere: read `family.rs` 205 to 260 and `schedule.rs` 40 to 70 (a schedule field may be summed, and holds no money); `grep -rniE 'unit_cost|unit price|priced_as|unit_price|per_unit' crates/core/src`: nothing |
| `item_material_name` | ours |  |  | what an item is called in the price list, so that its price has one home (call 196); BIMCraft keeps no price list: `grep -rniE 'unit_cost|unit price|priced_as|unit_price|per_unit' crates/core/src`: nothing |
| `ItemFollowed` | ours |  |  | what an item's "priced as" came to for what is set down from it (call 196): who followed, which lines came off with what was entered on them, what was left and why; `grep -rn 'ItemFollowed' crates/core/src`: nothing |
| `item_priced_as` | ours |  |  | says which assembly an item is priced as, and lets each of it set down follow as it follows the item's sizes (call 196). BIMCraft's family types hold values by parameter name and nothing there costs; a component follows its type by being a component of it, and no assembly of cost lines goes on a type: `grep -rniE 'unit_cost|unit price|priced_as|unit_price|per_unit' crates/core/src`: nothing |
| `kind_said` | ours |  |  | the kind a person names by its word, one or many ("roof planes", "eaves"), matched against the words the program says for its kinds (`Kind::said`, `Kind::plural`) (call 363). BIMCraft's `category` (`commands.rs:2386`) reads a category in any case, singular or plural, by stripping every letter but the alphanumerics and every trailing s; not taken: a kind here is matched by the word the screens give it, so "pieces of equipment" and "low-slope areas" read and nothing typed is matched by its letters alone. `grep -rn 'fn kind_said' crates/core/src`: nothing |
| `type_named` | ours |  |  | a wall, floor, door or window type by its path or its name in any capitals, with the kind drawn of it (call 363); two of one name are refused with both, as items are (`item_by_name`). BIMCraft's `type_param` (`commands.rs:2378`) takes a type by its name for a command and defaults it; nothing there prices a type. `grep -rn 'fn type_named' crates/core/src`: nothing |
| `PricedBy` | ours |  |  | what a "priced as" is said of: a type by its path, or a kind with no type (call 363); BIMCraft has no assembly and no cost line: `grep -rniE 'unit_cost|unit price|priced_as|unit_price|per_unit' crates/core/src`: nothing |
| `RuleFollowed` | ours |  |  | what a type's or a kind's "priced as" came to for what is drawn of it (call 363), in the shape of `ItemFollowed`; `grep -rn 'RuleFollowed' crates/core/src`: nothing |
| `price_as_drawn` | ours |  |  | a thing just drawn given the assembly its type or its kind is priced as, by `Job::apply_as` (call 363 point 5); BIMCraft's elements take their type's parameters and nothing costs; `grep -rn 'fn price_as_drawn' crates/core/src`: nothing |
| `drawn_said` | ours |  |  | the one line a drawing verb says of what it drew and is priced as by a rule (call 363 point 5); `grep -rn 'fn drawn_said' crates/core/src`: nothing |
| `priced_by_rule` | ours |  |  | where a thing's assembly came from when it came by its type or its kind (call 363 point 6), for `show`; `grep -rn 'fn priced_by_rule' crates/core/src`: nothing |
| `type_priced_as` | ours |  |  | says which assembly a wall, floor, door or window type is priced as, and lets each drawn of it follow as an item's set down do (call 363); `grep -rn 'fn type_priced_as' crates/core/src`: nothing |
| `kind_priced_as` | ours |  |  | the same for a kind with no type, held on the job; a kind that has types is refused and its types named (call 363 points 2 and 7); `grep -rn 'fn kind_priced_as' crates/core/src`: nothing |
| `KindApplied` | ours |  |  | what `apply_to_kind` did: each that took the assembly, how many had it, how many had another (call 363 point 9); `grep -rn 'KindApplied' crates/core/src`: nothing |
| `apply_to_kind` | ours |  |  | one assembly put on every one of a kind that has none, once, now, by the road `apply` on one thing takes (call 363 point 9); BIMCraft applies nothing that costs; `grep -rn 'fn apply_to_kind' crates/core/src`: nothing |
| `marked_work` | ours |  |  | what the work does to a thing when it is existing to remain or to demolish, the two a rule leaves as they are and says so (call 367 point 1); BIMCraft has no assembly and no cost line: `grep -rln priced_as /home/user/ipedrax/bimcraft/crates` finds nothing; its phases (`crates/core/src/commands.rs:1838`, `phase_filter`) show a thing as existing, demolished or new but price nothing, so the rule that leaves such a thing alone is ours |
| `kinds_by_kind` | ours |  |  | the kinds a rule can be said of by kind, in a builder's plurals, for the answer to a word that is none of them (call 367 point 6); BIMCraft has no assembly and no cost line: `grep -rln priced_as /home/user/ipedrax/bimcraft/crates` finds nothing; its phases (`crates/core/src/commands.rs:1838`, `phase_filter`) show a thing as existing, demolished or new but price nothing, so the rule that leaves such a thing alone is ours |
| `not_a_rule_word` | ours |  |  | the answer to a word after priced_as that is no item, no type and no kind priced by kind, naming those kinds (call 367 point 6); BIMCraft has no assembly and no cost line: `grep -rln priced_as /home/user/ipedrax/bimcraft/crates` finds nothing; its phases (`crates/core/src/commands.rs:1838`, `phase_filter`) show a thing as existing, demolished or new but price nothing, so the rule that leaves such a thing alone is ours |
| `type_rule_said` | ours |  |  | what a wall, floor, door or window type is priced as, by its path, so `show` can say it (call 367 point 4); BIMCraft has no assembly and no cost line: `grep -rln priced_as /home/user/ipedrax/bimcraft/crates` finds nothing; its phases (`crates/core/src/commands.rs:1838`, `phase_filter`) show a thing as existing, demolished or new but price nothing, so the rule that leaves such a thing alone is ours |
| `kind_rules_said` | ours |  |  | what the job says each kind is priced as, one line a kind, so `show` can say it (call 367 point 4); BIMCraft has no assembly and no cost line: `grep -rln priced_as /home/user/ipedrax/bimcraft/crates` finds nothing; its phases (`crates/core/src/commands.rs:1838`, `phase_filter`) show a thing as existing, demolished or new but price nothing, so the rule that leaves such a thing alone is ours |
| `rule_holders` | ours |  |  | each type and each kind that is priced as a given assembly, so removing it is refused in the words an item's refusal has (call 367 point 3); BIMCraft has no assembly and no cost line: `grep -rln priced_as /home/user/ipedrax/bimcraft/crates` finds nothing; its phases (`crates/core/src/commands.rs:1838`, `phase_filter`) show a thing as existing, demolished or new but price nothing, so the rule that leaves such a thing alone is ours |
| `wall_type_priced` | ported | `type_for_size` | `crates/core/src/text.rs:282` | BIMCraft's rule for a text type: the one of that size, or a new one named for it. Here the wall type of this thickness whose rule is the one a card asks for, or a new one named for the size and the assembly, its rule said by `type_priced_as` (call 378); `grep -rn 'priced_as' crates/core/src`: nothing, BIMCraft prices nothing |
| `opening_type_priced` | ported | `type_for_size` | `crates/core/src/text.rs:282` | as `wall_type_priced`, for a door or window type of this width and height (call 378) |
| `floor_type_priced` | ported | `type_for_size` | `crates/core/src/text.rs:282` | as `wall_type_priced`, for a floor type of this thickness (call 378) |
| `wall_type_priced_now` | ours |  |  | what the Wall tool's card reads left alone: what the type `wall_type_for` would find is priced as, nothing made (call 378 point 2); `grep -rn 'priced_now' crates/core/src`: nothing |
| `opening_type_priced_now` | ours |  |  | the same for a door or window type, by `opening_type_for` (call 378); `grep -rn 'priced_now' crates/core/src`: nothing |
| `floor_type_priced_now` | ours |  |  | the same for a floor type, by `floor_type_for` (call 378); `grep -rn 'priced_now' crates/core/src`: nothing |
| `low_slope` | ours |  |  | a low-slope roof drawn from its outline, its pitch and its deck height (call 139). A low-slope area, its drains and its taper come from roofnerd (call 138, `crates/roofing`). `grep -rnE 'fn low_slope|LowSlope|low.slope' crates`: nothing |
| `drains` | ours |  |  | the roof drains on a low-slope area and the insulation's thickness at them, the tapered layout being roofnerd's (`crates/roofing/src/taper.rs`, from NRCA's *Membrane Roof Systems* ch. 4). BIMCraft has a roof drain as a kind of placed drain (`crates/core/src/family.rs:131`, `Category::Drain`, `roof_drain`, IFC `.ROOFDRAIN.`), a thing set in a model, with no taper laid out to it: `grep -rniE 'fn drains|tapered insul|scupper' crates`: nothing. A roof drain as a placed thing its storm piping runs from is owed (research/roofnerd-port.md) and would be ported from there |
| `mark` | ours |  |  | says what the work does to a thing: existing to remain, to demolish, new, temporary (call 148). The four statuses and their meaning are BIMCraft's `Status` (`crates/core/src/phasing.rs:40`), held here as one mark on each thing (`WorkStatus` in `components.rs`), where BIMCraft works a status out from two phase parameters, `Phase Created` and `Phase Demolished`, against a view's phase (`phasing.rs:192`, `status`). BIMCraft has no one command that marks: `grep -rnE 'fn (mark|demolish|set_phase)' crates/core/src`: nothing; its Demolish tool is in its window (`crates/ui-egui/src/section.rs`) and sets `Phase Demolished` through `modify` |
| `ItsLines` | ours |  |  | what to do with the cost lines of a thing marked existing or to demolish (clear them, or keep them priced as work done to it). BIMCraft carries no cost lines on an element. `grep -rn 'ItsLines' crates/core/src`: nothing |
| `WorkPlace` | ours |  |  | a thing's place under the work (0 to build, 1 existing, 2 to demolish: `view::work_place`, call 158); `grep -rn 'type WorkPlace' crates/core/src`: nothing |
| `LevelWall` | ours |  |  | what a plan set (call 168) takes of one level from the job; BIMCraft's plan pass walks the model's elements and cuts them at the view's height (`render.rs:2607` `draw_plan`, `render.rs:568` `cut_outlines`) and has no such record; `grep -rn 'struct LevelWall' crates/core/src`: nothing |
| `LevelOpening` | ours |  |  | what a plan set (call 168) takes of one level from the job; BIMCraft's plan pass walks the model's elements and cuts them at the view's height (`render.rs:2607` `draw_plan`, `render.rs:568` `cut_outlines`) and has no such record; `grep -rn 'struct LevelOpening' crates/core/src`: nothing |
| `LevelThing` | ours |  |  | a cabinet, fixture, piece of equipment or furnishing set in place, as the outline of its footprint, for a plan set (call 179 D3); BIMCraft's plan pass draws each placed thing as its shape with its pens (`render.rs:2607` `draw_plan`) and has no such record; `grep -rn 'struct LevelThing' crates/core/src`: nothing |
| `LevelRoomLine` | ours |  |  | a room line of a level, for a plan set to draw (call 182); BIMCraft draws no room line on a plan sheet (its plan pass walks walls, openings and placed things); `grep -rn 'struct LevelRoomLine' crates/core/src`: nothing |
| `levels_from_the_lowest` | ours |  |  | a job's levels, lowest first, for a plan set's sheets to be numbered through (call 182); `grep -rn 'fn levels_from_the_lowest' crates/core/src`: nothing |
| `LevelRoom` | ours |  |  | what a plan set (call 168) takes of one level from the job; BIMCraft's plan pass walks the model's elements and cuts them at the view's height (`render.rs:2607` `draw_plan`, `render.rs:568` `cut_outlines`) and has no such record; the rooms as they stood are found among the walls that stand (BIMCraft finds rooms among what the phase shows, `phasing.rs`); `grep -rn 'struct LevelRoom' crates/core/src`: nothing |
| `LevelPlan` | ours |  |  | what a plan set (call 168) takes of one level from the job; BIMCraft's plan pass walks the model's elements and cuts them at the view's height (`render.rs:2607` `draw_plan`, `render.rs:568` `cut_outlines`) and has no such record; `grep -rn 'struct LevelPlan' crates/core/src`: nothing |
| `level_named` | ours |  |  | a level as typed, its path or its name; `grep -rn 'fn level_named' crates/core/src`: nothing |
| `level_plan` | ours |  |  | reads a level as a plan set draws it; `grep -rn 'fn level_plan' crates/core/src`: nothing |
| `K_COLUMN` | ours |  |  | the saved job's `pl::` keys are this program's (handoff 7.9); `grep -rn pl:: crates/core/src`: nothing |
| `is_framing` | ours |  |  | which kinds are a beam, a post or a pad footing (call 164); BIMCraft says which run categories may stand (`may_stand`, `runs.rs:15`) and keeps a column and a footing as `Element` variants, with no one name for the three; `grep -rn 'fn is_framing' crates/core/src`: nothing |
| `Stood` | ported | `Column` | `crates/core/src/model.rs:1526` | a post and a pad footing: a point on plan, a type, a height and how far its base is above its level's floor (a pad footing is a column laid flat: its height its thickness, its base its top less that, `commands.rs:8674`). Not taken: `angle`, `top_level`, `room_bounding`, `params`. The type is a `SegmentType` of the category Post or PadFooting |
| `check_column` | ported | `Column` | `crates/core/src/model.rs:1526` | a column's top is above its base, and a footing's thickness is above zero (`commands.rs:8674`); the `Val` rules around them |
| `MAX_BEAM_SLOPE_DEG` | ported | `MAX_SLOPE` | `crates/core/src/model.rs:72` | the steepest a beam may slope, 75 degrees; past it, what stands is a post (`runs.rs:71`) |
| `framing_type` | ported | `RunType` | `crates/core/src/commands.rs:11243` | a type for a beam (a `RunType`), a post or a pad footing (BIMCraft's `ColumnType`, `model.rs:2456`, width, depth and round); a weight per foot on a beam's type is ours, typed with its unit: `grep -rn 'weight' crates/core/src/runs.rs crates/core/src/model.rs`: nothing for a member (BIMCraft has no weight of any member but rebar) |
| `beams` | ported | `beam` | `crates/core/src/commands.rs:8703` | a beam for each pair of points that follow one another (`chain`, `commands.rs:8743`, as `runs_of`), its heights held to its top as BIMCraft's beams are (`default_justify`, `runs.rs:57`); refused as `runs::check` refuses (`runs.rs:62-76`), with the very same point twice said as "stood on end" before "too short". The height is always said |
| `post` | ported | `stood_of` | `crates/core/src/commands.rs:8662` | a structural column: a point, a type, a height and a base offset. With no height it stands to its level's height, Assumed and said so (BIMCraft stands it to the level above, `top_param`, `commands.rs:8631`) |
| `pad` | ported | `stood_of` | `crates/core/src/commands.rs:8662` | the footing branch of `stood_of`: a column laid flat, `base_offset = top - thickness` (`commands.rs:8686`). Not taken: the default thickness of 400 mm; here the thickness is always said |
| `FRAMING_NOT_TESTED` | ours |  |  | what `clashes` says once of framing (call 164); the clash test is ours: `grep -rni clash crates/core/src` finds two comments and a variable |
| `has_framing` | ours |  |  | whether a job has a beam, a post or a pad footing, so a report says what is not tested of them; `grep -rni clash crates/core/src` finds two comments and a variable (as `FRAMING_NOT_TESTED`) |
| `K_JOISTS_SPAN` | ours |  |  | the saved job's `pl::` keys are this program's (handoff 7.9); `grep -rn pl:: crates/core/src`: nothing |
| `NOT_COUNTED` | ours |  |  | what is not in a count of joists or rafters (call 165); `grep -rn 'doubled members' crates/`: nothing |
| `named_with` | ours |  |  | the lumber and spacing a priced line names, for the words that say which member it is (framing, stud; joist; rafter): `named` with its words given (call 165). As `named`: `grep -rn '2x4\|2x6\|nominal' crates/core/src/timber.rs`: nothing |
| `MEMBER_THICKNESS_FT` | ours |  |  | a joist or rafter is 1 1/2 in thick; BIMCraft lays out nothing across a floor or a roof: `grep -rn 'joist' crates/core/src/timber.rs`: nothing |
| `SHORTEST_PIECE_FT` | ours |  |  | a piece under 6 in is not a piece (call 165); `grep -rn 'joist' crates/core/src/timber.rs`: nothing |
| `ON_THE_EDGE_FT` | ours |  |  | an edge runs with the members, and a mark is on an edge, within 1/16 in (call 180, C1); `grep -rn 'ON_THE_EDGE' crates/` in BIMCraft: nothing |
| `Across` | ours |  |  | what is laid across an outline: the length of each member; `grep -rn 'struct Across' crates/`: nothing |
| `count` | ours |  |  | how many members; `grep -rn 'struct Across' crates/`: nothing |
| `total` | ours |  |  | the lengths of the members added; `grep -rn 'struct Across' crates/`: nothing |
| `longest` | ours |  |  | the longest member; `grep -rn 'struct Across' crates/`: nothing |
| `rim_length` | ours |  |  | the true length of every edge the members' ends meet (call 180, C2; it was each edge measured square to the joists); `grep -rn 'fn rim_length' crates/`: nothing |
| `members_across` | ours |  |  | joists across a floor and rafters across a roof plane, on the spacing's multiples from one end as `timber.rs` lays a wall's studs (`layout`, `crates/core/src/timber.rs:70`, already ported as `framing::frame`); BIMCraft lays out nothing across a floor or a roof (`research/structure-port-survey.md`): `grep -rn 'fn members_across' crates/`: nothing |
| `JoistsSpan` | ours |  |  | which way a floor's joists run, with how sure that is; `grep -rn 'struct JoistsSpan' crates/`: nothing |
| `SHORT_WAY` | ours |  |  | one of the two ways joists run; `grep -rn 'joists_span' crates/`: nothing |
| `LONG_WAY` | ours |  |  | one of the two ways joists run; `grep -rn 'joists_span' crates/`: nothing |
| `read` | ours |  |  | the words typed for the way joists run (`JoistsSpan::read`); `grep -rn 'fn read' crates/core/src/timber.rs`: nothing |
| `check_joists_span` | ours |  |  | the checks of `JoistsSpan`; `grep -rn 'fn check_joists_span' crates/`: nothing |
| `members_placed` | ours |  |  | the members `members_across` counts, each with its two ends on the plan, for a window to draw (call 177); `grep -rn 'fn members_placed' crates/`: nothing, and BIMCraft lays out nothing across a floor or a roof (as `members_across`) |
| `Frame` | ours |  |  | the joists of a floor and the rafters of a roof plane a priced line names, placed (call 177); `grep -rn 'struct Frame' crates/` in BIMCraft: nothing |
| `frames` | ours |  |  | every floor with joists named and every roof plane with rafters named, laid by `members_placed` the way the counts lay them; `grep -rn 'fn frames' crates/` in BIMCraft: nothing |
| `trade_word` | ours |  |  | what a classification of system is called in a size ("waste", "cold water", "supply"); `grep -rni 'cold water' crates/core/src`: only the classification names, no trade word (call 177) |
| `run_tag` | ours |  |  | a run called by its size and what it carries ("3 in waste", "16 x 8 supply"); `grep -rn 'fn run_tag' crates/` in BIMCraft: nothing (call 177) |
| `in_the_same_space` | ours |  |  | the clashes a window counts: two things in each other by more than they could be set to, not a hole and not a thing set against a wall (call 177); the clash test is ours: `grep -rni clash crates/core/src` finds two comments and a variable |
| `set_against` | ours |  |  | what stands against a wall by no more than two inches, listed apart (call 175, handed to the window by call 177); `grep -rniw 'set against' crates` in BIMCraft: nothing |
| `hole_rows` | ours |  |  | each hole to cut once, for a window's list (call 175, call 177); `grep -rn 'struct Hole' crates` in BIMCraft: nothing |
| `laid_in` | ours |  |  | the runs that lie in a floor or a wall along their length, apart from holes (call 179, C5); `grep -rniE 'laid in|cast in' crates/core/src` in BIMCraft: nothing |
| `drawn_faults` | ours |  |  | what may not be drawn: an opening past its wall's end or over another, two floors of a level in each other, two beams, posts or pads in one place (call 179, B5 and B6); the opening's fit is `model.rs:6678` as the wall's figures already have it; `grep -rniE 'over each other|in one place|overlap' crates/core/src/model.rs crates/core/src/commands.rs` in BIMCraft: no such check on floors, beams or columns |
| `rooms_of` | ours |  |  | the room each clash and each hole is in, or "outside any room" (call 177); `grep -rni 'clash' crates/core/src` finds two comments and a variable |
| `storey_of_pair` | ours |  |  | the storey a clash is on, one rule for the room of a clash and the level an issue list says (call 228); `grep -rn -i 'bcf\|viewpoint' crates` over BIMCraft: no hit on the format (the hits are the word "issue" for a bug report, read `crates/core/src/bridge.rs:1` and `crates/ui-egui/src/control.rs:1`); BIMCraft has no clash |
| `extent` | ours |  |  | the box that holds a placed thing's solids, for the view an issue list gives (call 228); `grep -rn -i 'bcf\|viewpoint' crates` over BIMCraft: nothing of the format; its section box (`crates/ui-egui/src/section_box.rs`) is a box that cuts the window's view, not the extent of a thing |
| `depth_listed` | ours |  |  | how far two things are in each other as the clash list writes it, said by one function for the list and the issue list (call 228); BIMCraft has no clash; `grep -rn -i 'bcf\|viewpoint' crates` over BIMCraft: nothing of the format |
| `SHARPEST_CORNER_DEG` | ours |  |  | the corner under which a carried line is cut square; BIMCraft's `MITRE` (`crates/core/src/draw.rs`) is a reach of 50 offsets, about 1 degree, past which its offset refuses: `grep -rn 'SHARPEST' crates/core/src`: nothing; the lead's 15 degrees (call 190) |
| `carried_out` | ported | `offset_poly` | `crates/core/src/draw.rs:379` | a line of points moved to its left or right, corners where the moved stretches meet (also `offset` in `crates/core/src/stairs.rs:182`, the bisector form). Searched all of BIMCraft: `grep -rln -i 'offset\|location.line\|justif' crates apps` is 162 files; the ones that offset a line of points are `draw.rs` (`offset`, `offset_poly`), `stairs.rs` (`offset`), `ui-egui/src/draw.rs` (`offset_line`, one line); the walls' location line (`walls.rs`, `tests.rs:3677`) is where a wall stands against its line, not an offset of clicks. Changed: lines of points only (BIMCraft's also moves arcs); a corner under 15 degrees is cut square, where BIMCraft's refuses past a reach of 50 offsets |
| `word` | ours |  |  | a block's material said as the word a shape table writes (timber, worktop, porcelain, fabric, steel, enamel); BIMCraft names a form's material by a string parameter (`family.rs`, `"material"`); `grep -rn 'fn made_word' crates/core/src`: nothing |
| `FIGURES` | ours |  |  | the six figures of a block as the shape table's headings say them; `grep -rn 'const FIGURES' crates/core/src`: nothing. In BIMCraft a form is a profile and two formulas (`Form`, `family.rs:516`); a block of six figures is the box that extrusion makes |
| `figures` | ours |  |  | a block's six formulas in the order the headings name them; `grep -rn 'fn block_figures' crates/core/src`: nothing |
| `Compiled` | ours |  |  | a block with its six formulas read, ready to be worked for a size; BIMCraft reads a formula each time it works one (`eval`, `family.rs:1003`); `grep -rn 'struct Compiled' crates/core/src`: nothing |
| `MOST_BLOCKS` | ours |  |  | the most blocks a shape may have, 64; BIMCraft's `MAX_FORMS` is 256 a family (`family.rs:696`): `grep -rn 'const MOST_BLOCKS' crates/core/src`: nothing |
| `MOST_SHAPES` | ours |  |  | the most shapes of its own a job carries, 500; a family's own bound is `MAX_FORMS`; `grep -rn 'const MOST_SHAPES' crates/core/src`: nothing |
| `compile` | ours |  |  | reads every figure of a shape and works it once, so that a figure that is no length is refused where it is brought in; BIMCraft checks a family's formulas in `validate.rs`, against its parameters, which a shape does not have; `grep -rn 'fn compile_shape' crates/core/src`: nothing |
| `check` | ours |  |  | refuses a shape that cannot be drawn: a figure that is no length, a name that is not width, depth or height; as `compile`; `grep -rn 'fn check_shape' crates/core/src`: nothing |
| `starter` | ours |  |  | the shapes the program ships with, `library/shapes.csv` read once, as the starter assemblies are; BIMCraft's library is code that builds each family as JSON (`library`, `family.rs:1975`); `grep -rn 'fn starter_shapes' crates/core/src`: nothing |
| `starter_named` | ours |  |  | a starter shape by its name; `grep -rn 'fn starter_named' crates/core/src`: nothing |
| `starter_blocks` | ours |  |  | a starter shape worked for a thing's size, from its rows; the window's `forms::blocks` calls it; `grep -rn 'fn starter_blocks' crates/core/src`: nothing |
| `find` | ours |  |  | a shape by its name: the job's own, then the program's; BIMCraft finds a family by its key in the library map and refuses an unknown key in `commands.rs`; `grep -rn 'fn find_shape' crates/core/src`: nothing |
| `check_drawn_as` | ours |  |  | what an item says it is drawn as, checked against the shapes there are, naming the shape and what there is when it is none; as `drawn_as`, which it widens to the job's own shapes; `grep -rn 'fn check_drawn_as' crates/core/src`: nothing |
| `csv_rows` | ours |  |  | the rows of a CSV table, for the starter shape table, which the world crate reads without the sheets crate; `grep -rn 'fn csv_rows' crates/core/src`: nothing |
| `worked` | ours |  |  | a shape worked for a thing's width, depth and height, block by block, each figure a length in feet; BIMCraft works a form's two formulas against a family's parameters (`eval`, `family.rs:1003`) and sweeps a profile; `grep -rn 'fn worked_shape' crates/core/src`: nothing |
| `CHECK_SIZES` | ours |  |  | the three sizes a shape is worked at when it is brought in, to hold every block inside the item's box (call 198, ruling 3); BIMCraft bounds a family's forms in `family/bounds.rs` for its own parameters; `grep -rn 'const CHECK_SIZES' crates/core/src`: nothing |
| `faults` | ours |  |  | each block of a shape that cannot be used, by its place and why, so a table says which row; `grep -rn 'fn shape_faults' crates/core/src`: nothing |

**Call 194 (not a public item of the building model, so not a row).** `formula::ABOVE`, the figure `corner_board_length_above_<entry>` (a wall's corner boards above a height the line enters), is ours. Searched all of BIMCraft (`/home/user/ipedrax/bimcraft`): `grep -rli 'wainscot\|corner_board\|cornerboard\|water.table\|water_table' .` over crates and apps (rs, ts, md, toml) finds no file, and `grep -rli 'corner.board\|fascia\|soffit' .` only two Italian translation files (`translations/ui/it.po`, `translations/project/it.po`): no corner board, no trim that stops at a wainscot or a base course, no figure for either. Nothing ported; NOTICE unchanged.

**Call 204 (not a public item of the building model, so not a row).** `gable::top_over` and `trim::height_at_end`: a wall's height at one of its ends, for a corner board as tall as its wall is there. Searched all of BIMCraft (`/home/user/ipedrax/bimcraft`): `grep -rniE 'corner.?board|cornerboard' .` finds no file, and `grep -rniE 'casing|fascia|baseboard|moulding|molding' crates --include=*.rs` finds no trim piece either, so there is no trim that follows a wall's profile to port. What is there is `walls.rs:667 top_at(m, w, s)`: a wall's top at the point `s` mm along its centre line, read from the roof it is attached to (`attach_top`, `Bound::at`). The idea (a wall's top at a place along it) is the same; the arithmetic is ours and reads the model's own top line (call 192's, `gable::gables`), worked nowhere else, by interpolation between its points. Nothing ported; NOTICE unchanged.

**Call 204, point 5 (a beam and a column read from a model; not public items of the building model, so not rows).** `Reader::beam` (crates/ifc/src/lib.rs) and the block that brings in `IFCBEAM` and `IFCCOLUMN`. Searched all of BIMCraft (`/home/user/ipedrax/bimcraft`): `grep -rln 'IFCBEAM\|IFCCOLUMN' crates --include=*.rs` lists `import.rs`, `ifc.rs`, `runs.rs`, `ifc/classes.rs` and tests. What is there: `import.rs:2524-2610` reads a beam (and `import.rs:1656` `COLUMNS` a column) as a run from the points of its body (`r.body(b)`) and the direction it is extruded (`r.extrusion(b)`, `run_in`), takes its section from them, finds a type of that section within 0.05 (`same`) or makes one called "Imported w x d", and keeps the heights on the justify line the file says. Nothing is ported: this program reads the swept solid's own rectangle (its `IFCRECTANGLEPROFILEDEF` and the direction and length it is pushed: the reader here already has `Reader::pushed`), refuses a section that is round, turned about its length or sloped (a beam here is a level rectangle), makes the type by `ed::framing_type` (width and depth to the exact figure, found again by it), and holds a beam to its top as `ed::beams` does. The idea taken is BIMCraft's: a beam is its body's line and section, a column is a body stood upright. NOTICE unchanged.

**Call 198, what BIMCraft's `Family` is and what the shape table takes of it.** A family there (`family.rs:555`) is parameters
(`Parameter`, `family.rs:216`, a value or a formula over the others), types (each type's values), forms and connectors. A form (`Form`,
`family.rs:516`) is a profile in a plane swept between two formulas (or turned about an axis, or a mesh), made of a material by name,
with a `visible` formula; each figure is an `Expr` (`family.rs:233`: a number, or a formula string in millimetres) read by `eval`
(`family.rs:1003`, with `if`, `and`, `or`, `min`, `max` and comparisons). The shape table takes a block as a box or an upright round
between six formulas (the box a form's extrusion makes, as `Block` already is), each a formula in the item's own width, depth and height
in the language a cost line's quantity is written in (which gains `min` and `max`, and a size written with its unit), and a material by
name. It leaves what call 198 point 7 leaves: a profile or a turn (a sloped or turned block), a shape's own parameters, types, connectors,
and the body written to the BIM file. **Taken, narrowed (ruling 1):** a form's `visible` (`family.rs` `Form.visible`, the bed's pillows `Width > 1200`) as a block's "There when": one comparison (`>`, `>=`, `<`, `<=`) of two formulas, read in the shape (`shape.rs`, `read_cond`) and not in the formula language, which gains no comparison (a cost line `net_area > 100 SF` is refused as before). The bed's pillows and the sink's wall between two bowls are rows with it.
`grep -rn 'fn shapes_in' crates/core/src`: nothing.

| `whole` | ours |  |  | a block the whole size of the item, of a material, always there: what a block added starts as (call 205); `grep -rn 'fn whole_form' crates/core/src`: nothing (BIMCraft adds a form from JSON the caller writes, `forms` in `commands.rs` `family`, 10588 to 10710) |
| `worked_block` | ours |  |  | one block of a shape worked for a size, so a change can say what the block it made reads; `grep -rn 'fn worked_block' crates/core/src`: nothing |
| `BlockSet` | ours |  |  | what one block's setting changes (a figure, its form, its material, its "There when"); BIMCraft patches a form by merging JSON over it (`patch_part`, `commands.rs:10879`), which a block of six named figures does not need; `grep -rn 'enum BlockSet' crates/core/src`: nothing |
| `ShapeChanged` | ours |  |  | what a change to a shape did and what follows, for a window and a command line to say alike, as `family_changes` (`commands.rs:10852`) says what a family's change did; `grep -rn 'struct ShapeChanged' crates/core/src`: nothing |
| `shape_name_free` | ours |  |  | the one place that says which names a new shape may not have (empty, the plain box, a starter's, one the job has), as `family` refuses a rename onto a name another family has (`commands.rs:10778`); `grep -rn 'fn shape_name_free' crates/core/src`: nothing |
| `follows` | ours |  |  | what follows a change to a shape, said: how many items are drawn as it and how many things set down follow, as `ItemSizeDone` says its followers; `grep -rn 'fn follows' crates/core/src`: nothing |
| `inches_said` | ours |  |  | a length in feet said as inches to the thousandth, as `buildos items` says a block; `grep -rn 'fn inches_said' crates/core/src`: nothing |
| `block_said` | ours |  |  | one block said at a size, as `buildos items` says it; `grep -rn 'fn block_said' crates/core/src`: nothing |
| `keep_shape_as` | ours |  |  | an item's shape copied into the job under a new name and the item drawn as the copy; BIMCraft has no duplicate-a-family command, a family is read and sent again under another `name` (`family`, `commands.rs:10588`, `was.clone().unwrap_or_default()` at 10700); `grep -rn 'fn keep_shape_as' crates/core/src`: nothing |
| `shape_block_add` | ours |  |  | a block added to a job's own shape, checked as a shape is on the way in, refused leaving the job as it was; BIMCraft adds a form by sending `forms` and checks the whole family with `problems` before storing it (`commands.rs:10700` to 10780); `grep -rn 'fn shape_block_add' crates/core/src`: nothing |
| `shape_block_set` | ours |  |  | a block's figure, form, material or condition set, checked the same way; BIMCraft's is `patch_part` (`commands.rs:10879`), by id; a block has none, so it is by its number; `grep -rn 'fn shape_block_set' crates/core/src`: nothing |
| `shape_block_take` | ours |  |  | a block taken away by its number, as `take_part` (`commands.rs:10906`) takes a form by its id; `grep -rn 'fn shape_block_take' crates/core/src`: nothing |

**Call 205, what BIMCraft's `family` command gives the shape's changes.** It changes a copy, asks `problems` of the whole and refuses with the stored family
untouched, and reports what changed (`family_changes`). The shape's changes do the same: a copy, `Shape::check`, `all_or_nothing`, a `ShapeChanged` that says
what follows. Not taken: ids and GUIDs, `keep_parts`, merging JSON, `dry_run`. The window is not changed.
| `SetDown` | ours |  |  | what is set down on one level, by kind, counted by the model for a level's totals (call 197 point 10); BIMCraft's plan pass draws each placed thing (`render.rs:2607` `draw_plan`) and counts none by level and kind; `grep -rn 'struct SetDown' crates/core/src`: nothing |
| `SetDownKind` | ours |  |  | one kind of thing set down on a level, with its names, how sure, how many are not priced and how many cannot be drawn; `grep -rn 'struct SetDownKind' crates/core/src`: nothing |
| `not_priced` | ours |  |  | how many things set down on a level have nothing priced on them, by the rule `view::pricing` counts by; `grep -rn 'fn not_priced' crates/core/src`: nothing |
| `not_drawn` | ours |  |  | how many things set down on a level have no shape because their size is not known; `grep -rn 'fn not_drawn' crates/core/src`: nothing |
| `RoomFigures` | ours |  |  | a room's floor area and receptacles as the model works them, read before and after a model is brought in (call 206 point 3); BIMCraft's rooms are found when asked and not held for comparison; `grep -rn 'struct RoomFigures' crates/core/src`: nothing |
| `room_figures` | ours |  |  | every room's floor area and receptacles, the job's figures worked out again first; `grep -rn 'fn room_figures' crates/core/src`: nothing |
| `RoomMoved` | ours |  |  | a room whose figures are not what they were, with the area and the receptacles before and after; `grep -rn 'struct RoomMoved' crates/core/src`: nothing |
| `rooms_moved` | ours |  |  | the rooms whose figures differ between two readings, at the cent; `grep -rn 'fn rooms_moved' crates/core/src`: nothing |
| `item_fits` | ours |  |  | an item held to the shape it is drawn as at its own sizes, so that no block stands outside its box (call 206 point 2); BIMCraft bounds a family's forms for its own parameters (`family/bounds.rs`); `grep -rn 'fn item_fits' crates/core/src`: nothing |
| `items_outside_their_boxes` | ours |  |  | every item of a job that stands outside its shape's box at its own sizes, for `check` to say of a job saved before; `grep -rn 'fn items_outside' crates/core/src`: nothing |
| `shapes_under_starter_names` | ours |  |  | every shape of a job's own held under a starter shape's name, for `check` to say of a job saved in the hours between two commits of 2026-11-24; `grep -rn 'fn shapes_under' crates/core/src`: nothing |
| `check_at` | ours |  |  | a shape worked at one item's own sizes and held to its box, naming the item, the block and how far it reaches; the three sizes of `check` are what a table is tried at; `grep -rn 'fn check_at' crates/core/src`: nothing |
| `TradeFollowed` | ours |  |  | how many lines moved, on how many things set down from an item, when the item's trade changed (call 206 point 6); BIMCraft has no item with a trade, its components follow their type by being its components; `grep -rn 'struct TradeFollowed' crates/core/src`: nothing |
| `item_trade_followed` | ours |  |  | an item's trade changed, the lines on what is set down from it that took its trade following it, and how many said; `grep -rn 'fn item_trade_followed' crates/core/src`: nothing |
| `trade_follow` | ours |  |  | what the lines on what is set down from an item do when its trade has gone from one division to another (the item already says the new one); `grep -rn 'fn trade_follow' crates/core/src`: nothing |
| `prices_that_go` | ours |  |  | the prices an item or a material carries, which go with it when it is taken out, said in the price list's words; BIMCraft's family types hold values by parameter name and nothing there is priced; `grep -rn 'fn prices_that_go' crates/core/src`: nothing |
| `OverConnection` | ours |  |  | a run that passes over a thing's connection with no fitting (call 213 point 3), for `takeoff` to name; BIMCraft draws no run to a connector; `grep -rn OverConnection crates/core/src`: nothing |
| `Asked` | ours |  |  | who is asking for an item's size to be typed, the window or the command line (call 213 point 5); `grep -rn 'enum Asked' crates/core/src`: nothing |
| `typed_source` | ours |  |  | where a size typed on an item says it was typed, by who asked (call 213 point 5); `grep -rn typed_source crates/core/src`: nothing |
| `item_size_asked` | ours |  |  | `item_size` told who is asking: at the command line the same size again changes nothing (call 213 points 5 and 6); `grep -rn 'fn item_size_asked' crates/core/src`: nothing |
| `item_size_known` | ours |  |  | an item's size given as measured, with where from, Known (call 213 point 6); `grep -rn 'fn item_size_known' crates/core/src`: nothing |
| `turned_said` | ours |  |  | how far a thing is turned said from 0 up to 360 degrees (call 213 point 7); `grep -rn 'fn turned_said' crates/core/src`: nothing |
| `StandsHow` | ours |  |  | what a change to an item did to how a run's end stands from a connection: now off, still off, now joined (call 213 point 2); `grep -rn StandsHow crates/core/src`: nothing |
| `run_joined_and_inside` | ours |  |  | a run joined to a connection of a thing that goes on inside it, and how far, for the clash's line (call 213 point 3); BIMCraft has no clash (`grep -rni clash crates/core/src`: two comments) |
| `connection_set_how` | ours |  |  | `connection_set` told who is asking and how sure and where from, for a size typed on a connection (call 213 point 9); `grep -rn 'fn connection_set_how' crates/core/src`: nothing |
| `check_for` | ours |  |  | a shape held at each item's own size first and then at the sizes a shape is tried at, and a block with no thickness or written backwards refused (call 213 points 14 and 15); BIMCraft checks the whole family on change (`family_changes`) and has no such order; `grep -rn 'fn check_for' crates/core/src`: nothing |

**Call 219 (contract 219M), what BIMCraft's `script_dry_run`, `move`, `copy` and Find give how tools feel.** BIMCraft tries a script and takes it back (`engine.rs:602`: keep the project, run all or none, put back what was kept, answer made, changed, removed); that shape is written afresh for one change and in a builder's words, with the clash test asked of what the change touches. Its `copy` (`commands.rs:1219`, `duplicate` 12198) copies elements by an offset with the doors and windows of copied walls: that rule is taken, written here for this model's elements. Its `move` slides a door or window along its host wall; nothing there moves one to another wall. It has no array and no search of a job's things (its Find, `ui-egui/src/find.rs`, lists commands and views); the every-word rule is the last rank here. No BIMCraft text is copied; `NOTICE` is unchanged.
| `Change` | ours |  |  | one change that makes or moves a thing, to be tried or made (call 219 point 2); BIMCraft tries a script of commands (`script_dry_run`, `engine.rs:602`); `grep -rnw 'enum Change' crates/core/src`: nothing |
| `HowTall` | ours |  |  | how tall a wall tried is to be: so tall, or held to a level; `grep -rn 'enum HowTall' crates/core/src`: nothing |
| `AtOpening` | ours |  |  | where along its wall a door or window tried goes: a distance, or a point on the plan; `grep -rn 'enum AtOpening' crates/core/src`: nothing |
| `ChangeDone` | ours |  |  | what a change made or moved, by path, for the clash test to be asked about it; `grep -rnw 'struct ChangeDone' crates/core/src`: nothing |
| `apply` | ours |  |  | a `Change` made for real, by the functions a verb goes by; BIMCraft runs commands by name from a script; `grep -rn 'fn apply(job' crates/core/src`: nothing |
| `WouldMake` | ours |  |  | a thing a change would make, as the job would call it, with the figures the model works out for it; `grep -rn 'struct WouldMake' crates/core/src`: nothing |
| `Trouble` | ours |  |  | something a change would be in the same space as, set against, lie in or cut a hole in, how sure that is; `grep -rn 'struct Trouble' crates/core/src`: nothing |
| `Tried` | ours |  |  | what a try found: what it would make, the clashes, the holes, the refusal, in a builder's words; BIMCraft's answer is JSON made, changed, removed and warnings (`script_dry_run`); `grep -rn 'struct Tried' crates/core/src`: nothing |
| `try_change` | ours |  |  | one change tried and the job put back as it was kept (saved text, next path, history untouched); the shape of `script_dry_run` (`engine.rs:602`: keep, run all or none, put back, answer) written afresh; `grep -rn 'fn try_change' crates/core/src`: nothing |
| `OpeningTo` | ours |  |  | where a door or window is to be moved: along its wall, to a distance on a wall, to the point on a wall nearest a place; BIMCraft slides an opening along its host and never to another (`commands.rs:1211`); `grep -rn 'enum OpeningTo' crates/core/src`: nothing |
| `FaceChange` | ours |  |  | a wall's face less openings before and after a change; `grep -rn 'struct FaceChange' crates/core/src`: nothing |
| `OpeningMoved` | ours |  |  | where a moved opening stands, how clear of each end of its wall, and each wall's face; `grep -rn 'struct OpeningMoved' crates/core/src`: nothing |
| `move_opening` | ours |  |  | a door or window moved along its wall or into another wall, refused where it would run past an end or lie over another opening, saying by how much; BIMCraft slides along the host (`relocate`, `commands.rs:11767`); `grep -rn 'fn move_opening' crates/core/src`: nothing |
| `wall_ends` | ours |  |  | the two ends of a wall's line as a builder names them, "west end" and "east end"; `grep -rnw 'fn wall_ends' crates/core/src`: nothing |
| `Copied` | ours |  |  | what a copy was made of and what was not carried, said in a builder's words; BIMCraft's `copy` returns the copies' ids (`commands.rs:12198`); `grep -rn 'struct Copied' crates/core/src`: nothing |
| `copy_by` | ours |  |  | a thing copied by an offset, Assumed, with the doors and windows of a copied wall; the rule of `duplicate` (`commands.rs:12198`) written for this model's elements; `grep -rn 'fn copy_by' crates/core/src`: nothing |
| `copy_row` | ours |  |  | a row of copies, each a step farther, all or none; BIMCraft has no array: `grep -rn '"array"' crates/core/src/commands.rs`: nothing |
| `row_said` | ours |  |  | how far a row of copies reaches, in a builder's words; `grep -rn 'fn row_said' crates/core/src`: nothing |
| `NameFound` | ours |  |  | one thing or one estimate line found by name, with its level; BIMCraft's Find lists commands and views (`ui-egui/src/find.rs`); `grep -rnw 'struct NameFound' crates/core/src`: nothing |
| `nothing_said` | ours |  |  | what is said where nothing was found; `grep -rn 'fn nothing_said' crates/core/src`: nothing |
| `find_names` | ours |  |  | every level, room, thing, type, item, system and material whose name fits the words, in rank order; `grep -rn 'fn find_names' crates/core/src`: nothing |
| `find_lines` | ours |  |  | the lines of the estimate whose description fits the words; `grep -rn 'fn find_lines' crates/core/src`: nothing |
| `find_in_job` | ours |  |  | names, then lines of the estimate: one search; the every-word rule is BIMCraft's `matches` (`ui-egui/src/find.rs:29`), the rest is ours; `grep -rnw 'fn find_in_job' crates/core/src`: nothing |
| `where_said` | ours |  |  | where a moved opening stands and how clear it is of each end of its wall, in a builder's words; `grep -rnw 'fn where_said' crates/core/src`: nothing |
| `fits` | ours |  |  | whether a tried change would be made and would be in the same space as nothing; `grep -rn 'impl Tried' crates/core/src`: nothing |
| `HEADINGS` | ours |  |  | the headings of the table of cabinet rules; BIMCraft's family types are named parameters, not a table of rules: `grep -rn 'const HEADINGS' crates/core/src`: nothing |
| `FROM_NUMBER` | ours |  |  | the cell a width or height has where the code's number gives it; `grep -rn 'FROM_NUMBER' crates/core/src`: nothing |
| `ON_THE_FLOOR` | ours |  |  | the cell of a box that stands on the floor; `grep -rn 'ON_THE_FLOOR' crates/core/src`: nothing |
| `MOST_RULES` | ours |  |  | the most cabinet rules of its own a job carries, 200; `grep -rn 'MOST_RULES' crates/core/src`: nothing |
| `Is` | ours |  |  | what a cabinet box is to a cabinet maker (a base, a wall box, a tall box, a filler); BIMCraft's family has a category (`family.rs` `Category`) and no such kinds; `grep -rn 'enum Is' crates/core/src`: nothing |
| `a` | ours |  |  | `Is` with its "a" in front, for a sentence; as Is, `grep -rn 'enum Is' crates/core/src`: nothing |
| `Reads` | ours |  |  | how the figures after a cabinet code's letters read (the width, or the width then the height); a size in BIMCraft comes from a named parameter of a type (`family.rs` `types`, `parameters`, `resolve`) and nothing there reads a size out of a name; `grep -rn 'enum Reads' crates/core/src`: nothing |
| `Rule` | ours |  |  | one family of cabinet boxes: its letters, what it is, how its number reads, its sizes, where it stands, what it is drawn as, the widths stocked, how sure and where from. In BIMCraft a family has types, each a value for each named parameter (`family.rs:555` `Family`); a code that carries its size in its name and a rule to read it is not there; `grep -rnw 'struct Rule' crates/core/src`: nothing |
| `read_code` | ours |  |  | a cabinet code split into its letters and its figures; `grep -rn 'fn read_code' crates/core/src`: nothing |
| `hung_ft` | ours |  |  | how far up a box named by a code hangs by its rule, in feet; `grep -rn 'fn hung_ft' crates/core/src`: nothing |
| `reading` | ours |  |  | how a rule's number reads, with an example, said as a cabinet maker says it; `grep -rn 'reads four digits' crates/core/src`: nothing (a `fn reading` there is a session's own, `engine.rs:559`) |
| `number` | ours |  |  | the width and the height a rule reads out of a code's figures; BIMCraft reads no size out of a name (`family.rs` `resolve` takes a parameter's value, never a type's name); `grep -rn 'width then the height' crates/core/src`: nothing |
| `make` | ours |  |  | the item of the tool chest a rule makes for a code, every size Assumed and saying the rule; `grep -rn 'made-to-order' crates/core/src`: nothing (a `fn make` there makes a mesh, `view3d/fragments.rs:31`) |
| `cells` | ours |  |  | a rule as the cells of its table row; `grep -rn 'fn cells(&self' crates/core/src`: nothing |
| `from_cells` | ours |  |  | a rule read from the cells of a table row; `grep -rn 'fn from_cells' crates/core/src`: nothing |
| `effective` | ours |  |  | the cabinet rules in force: the program's with the job's own in their places; `grep -rn 'fn effective' crates/core/src`: nothing |
| `rule_for` | ours |  |  | the rule for a code's letters; `grep -rn 'fn rule_for' crates/core/src`: nothing |
| `ask` | ours |  |  | a code the tool chest has not, asked for: made by its rule or refused in a cabinet maker's words; `grep -rn 'fn ask' crates/core/src`: nothing |
| `WIDEST` | ours |  |  | the widest box a rule makes, 96 in, a sheet's length (call 225); `grep -rn 'WIDEST' crates/core/src`: nothing |
| `called` | ours |  |  | the name each drawn thing goes by in the clash list, by path, from the one `said` rule the clashes are named with (call 229: the parts of the house written as glTF are named by it); BIMCraft has no clash. Where BIMCraft's own glTF writer (`crates/core/src/gltf.rs`, found by `grep -rln -i 'gltf\|glb\|mesh_export\|obj_export' crates`: `crates/core/src/gltf.rs`, `commands.rs`, `lib.rs`, `ui-egui/src/lib.rs`, `ui-egui/src/tests.rs`) names a node it uses the element's id; ours uses the name a builder knows it by |

**Call 233 (contract 233M), starter shapes for appliances and small devices: nothing ported.** BIMCraft was searched for what it has for a receptacle, a switch, a luminaire, a refrigerator and a dishwasher (`grep -rln -i "receptacle\|outlet\|refrigerator\|dishwasher\|luminaire\|light_fixture" crates`: thirty files, read through): `crates/core/src/family.rs` has `Category::Outlet`, `Category::Switch` and `Category::Lighting` (lines 42 to 151) only to name an IFC class (`IFCOUTLET .POWEROUTLET.`) and to tell an electrical device from other things; its `library` (line 1975) holds the ten families the forms already follow and no family, no block and no size for any device or appliance; `symbol_set.rs`, `graphics.rs`, `demand.rs`, `loads.rs` and the rest speak of luminaires and outlets as drawing symbols, loads and layers. There is nothing there whose proportions could be ported, so the fourteen new forms (range, refrigerator, dishwasher, laundry machine, air handler, panelboard, receptacle, switch, ceiling light, recessed light, smoke alarm, thermostat, register, shower base) are ours, rows of `library/shapes.csv` worked as the other thirteen are (`forms.rs`, `shape.rs`), sized from published sizes (`research/device-sizes.md`). `NOTICE` is unchanged.
