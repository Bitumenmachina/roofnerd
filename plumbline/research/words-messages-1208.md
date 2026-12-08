# Messages the program says to a person, 2026-12-08

Inventory of messages (replies to an action or a state, hints, questions, teaching paragraphs), per source file. Letters: the quoted template counted with each {placeholder} as 8. Columns: message, when it is said, file:line, letters, what it must still carry, proposed line, what is dropped and where a person can still find it. Where several messages share one source line, each has its own row. "x" in a proposed line stands for a figure.


## crates/app/src/tools.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| Click the start, then each corner. Type a length to go that far. Shift keeps it square. Esc ends. | Wall tool chosen (hint line) | crates/app/src/tools.rs:123 | 97 | nothing: it only teaches | Wall: click start, then corners. | Shift/Esc/type-a-length: tool help, keys |
| Click the place on a wall. | Door/opening tool chosen | crates/app/src/tools.rs:124 | 26 | nothing: it only teaches | Click a wall. |  |
| Click anywhere on the level. The floor fills the outline its walls enclose. | Floor tool chosen | crates/app/src/tools.rs:126 | 75 | nothing: it only teaches | Click inside the walls. | rule of how it fills: manual |
| Click inside the room, then type its name. | Room tool chosen | crates/app/src/tools.rs:127 | 42 | nothing: it only teaches | Click inside the room, then name it. |  |
| Parts two rooms where no wall stands: click each end. Esc ends. | Room-line tool chosen | crates/app/src/tools.rs:128 | 63 | nothing: it only teaches | Click each end. |  |
| Click a wall's face, on the room's side. The run starts where you click; type another start in Starts at. Then type the boxes, like B18 SB36 B24. Esc ends. | Cabinet-run tool chosen | crates/app/src/tools.rs:129 | 155 | nothing: it only teaches | Click a wall face, then type boxes: B18 SB36 B24. | where the run starts, Starts-at: field has it |
| Click each corner of the roof's outline, then the first again to close it. | Roof tool chosen | crates/app/src/tools.rs:130 | 74 | nothing: it only teaches | Click each corner; click the first to close. |  |
| Click a point on it, then where that point goes; or press on it and drag. | Move tool chosen | crates/app/src/tools.rs:131 | 73 | nothing: it only teaches | Click a point, then where it goes. | drag alternative: manual |
| Click where a run ends at a fixture or a piece of equipment. | Run-end tool chosen | crates/app/src/tools.rs:133 | 60 | nothing: it only teaches | Click the fixture or equipment. |  |
| Click the two ends of a dimension on the drawing, then type the dimension. | Scale tool chosen | crates/app/src/tools.rs:134 | 74 | nothing: it only teaches | Click two ends, type the dimension. |  |
| Click a place on the drawing, then where that place is on the plan. | Line-up tool chosen | crates/app/src/tools.rs:135 | 67 | nothing: it only teaches | Click a place, then its place on the plan. |  |
| {s:?} is less than nothing | Typed size is negative (error) | crates/app/src/tools.rs:244 | 29 | the value rejected | {s} is below zero. | nothing |
| {s:?} is nothing: a size is more than that | Typed size is zero | crates/app/src/tools.rs:245 | 45 | the value rejected | {s} is zero. | nothing |
| {:?} is not a wall's thickness: that is written like 6 in. A wall's length is typed after its first corner is clicked | Wall thickness typed wrong | crates/app/src/tools.rs:258 | 121 | value rejected, a format | {s}: not a thickness. Use 6 in. | how length is typed after first corner: manual |
| {:?} is not a system a {} goes on. There are: {} | System typed does not suit item | crates/app/src/tools.rs:273 | 64 | value, valid list | {s} is not a system for {item}: {list}. | nothing |
| \"{}\" is not a size; write it along x across x up in feet, like 2 x 1.5 x 3 | Size typed unreadable | crates/app/src/tools.rs:293 | 82 | format | {s}: not a size. Use 2 x 1.5 x 3 ft. | nothing |
| {name} is now {} SF (was {}), and needs {} receptacles (was {}) | Rooms edited; area and receptacle count changed | crates/app/src/tools.rs:358 | 89 | old and new area and count (figures) | {name}: {n} SF (was {n}), {n} receptacles (was {n}). | nothing |
| {name} is now {} SF (was {}) | Room area changed | crates/app/src/tools.rs:359 | 42 | old and new SF | {name}: {n} SF (was {n}). | nothing |
| {name} is still {} SF, and needs {} receptacles (was {}) | Receptacle count changed | crates/app/src/tools.rs:360 | 76 | old and new count | {name}: {n} SF, {n} receptacles (was {n}). | nothing |
| {carries}. Say which: Take its lines off, or Keep its lines priced, as work done to it (paint, a patch, taking it down). | Question: delete a thing that carries priced lines | crates/app/src/tools.rs:374 | 119 | how many lines it carries; two choices | {carries}. Take its lines off, or keep them priced? | "as work done to it (paint, a patch, taking it down)": the lines' own names |
| take the {} in handthis is the bench, where nothing is drawn. Back to the house (Esc) first | Tool used on the bench | crates/app/src/tools.rs:395 | 97 | where it is | Not on the bench. Go back to the house first. | nothing |
| Add a level to draw on first: its name, the elevation of its floor, and floor-to-floor. | No level to draw on | crates/app/src/tools.rs:423 | 87 | what is missing: a level | No level. Add one first. | its fields (name, elevation, floor-to-floor): the Level form |
| movenothing is selected. Click what is to be moved first. | Move with no selection | crates/app/src/tools.rs:434 | 57 | nothing selected | Nothing selected. | nothing |
| set a scaleline upthis level has no drawing. Add one first. | Tool used on a level with no drawing | crates/app/src/tools.rs:436 | 59 | no drawing on level | No drawing on this level. | nothing |
| {}: this is what it will place. Type over anything to change it. Enter, then click on the plan. | Tool picked again after use (fields filled with last values) | crates/app/src/tools.rs:480 | 101 | tool name | {tool}: last values filled. Enter, then click. | Type-over: manual |
| {}: type each value, Tab to the next. Enter, then click on the plan. | Tool picked first time | crates/app/src/tools.rs:480 | 74 | tool name | {tool}: type values, Enter, then click. | Tab: manual |
| {} in hand. | Tool picked | crates/app/src/tools.rs:484 | 17 | tool name | {tool} in hand. | nothing |
| an item takes a name, a kind, and its width, depth and height | New item typed without enough fields | crates/app/src/tools.rs:516 | 61 | what an item takes | Item needs name, kind, width, depth, height. | nothing |
| {other:?} is not a kind of item: an item is equipment, a fixture or a furnishing | Item kind wrong | crates/app/src/tools.rs:521 | 79 | value, valid kinds | {kind}: not an item kind. Equipment, fixture or furnishing. | nothing |
| Added the item {name:?}: its sizes are Assumed, as typed, until they are checked against its maker's sheet. Its trade is not said yet: pick it under Trade, on the right. It is under Items, on the left: click it there, then click where one stands. | Item added from the typed line | crates/app/src/tools.rs:537 | 246 | name; sizes Assumed; trade not set | Item added: {name}. Sizes Assumed. Trade not set. | where to pick trade and click to place: Items panel, manual |
|  The one set down is called that too. | Rename: other placed copies share the name | crates/app/src/tools.rs:557 | 37 | 1 other placed copy renamed | 1 placed copy renamed too. | nothing |
|  The {n} set down are called that too. | Rename: n other placed copies renamed | crates/app/src/tools.rs:558 | 43 | count | {n} placed copies renamed too. | nothing |
| The item is now called {:?}.{also} | Item renamed | crates/app/src/tools.rs:560 | 40 | new name | Item renamed {name}. | nothing |
| {text:?} is not a form a block can have: it is a box or a round | Block form typed wrong | crates/app/src/tools.rs:590 | 63 | value, valid forms | {text}: use box or round. | nothing |
| {text:?} is not something a block is made of: it is {} | Block material typed wrong | crates/app/src/tools.rs:592 | 60 | value, valid | {text}: not a block material. {list}. | nothing |
| a level takes a name, the elevation of its floor, and floor-to-floor, like Ground, 0 ft, 9 ft | New level typed wrong | crates/app/src/tools.rs:662 | 93 | what a level takes | Level needs name, floor elevation, floor-to-floor: Ground, 0 ft, 9 ft. | nothing |
| Added level {:?}. It is the level drawn on. | Level added | crates/app/src/tools.rs:668 | 47 | name | Level added: {name}. Now drawing on it. | nothing |
| nothing is selected. Click what the line is on first | Cost line with nothing selected | crates/app/src/tools.rs:690 | 52 | nothing selected | Select a thing first. | nothing |
| {rate:?} is not a production rate; write how fast the work goes, like 40 SF/hr or 0.025 hr/SF | Production rate typed wrong | crates/app/src/tools.rs:708 | 93 | value, format | {rate}: not a rate. Use 40 SF/hr. | nothing |
| {} is in-house work, priced by the hour: say how fast it goes after the cost type, like {} at 40 SF/hr (or 0.025 hr/SF) | Labor line missing rate | crates/app/src/tools.rs:716 | 131 | cost type labor needs a rate | Labor needs a rate, like 40 SF/hr. | nothing |
| {} is not priced by the hour: leave the rate off, or make it labor | Rate typed on a non-labor line | crates/app/src/tools.rs:717 | 72 | rate not allowed | Only labor takes a rate. | nothing |
| a cost line takes what it is, what it is priced by, and its cost type, like Siding labor, net area, labor at 40 SF/hr | Cost line typed wrong | crates/app/src/tools.rs:723 | 117 | what a line takes | Line needs what, priced by, cost type: Siding labor, net area, labor. | nothing |
|  Its quantity, {}, is Assumed: entered on screen, until it is measured. | Cost line quantity flag | crates/app/src/tools.rs:729 | 77 | quantity is Assumed (typed) | Quantity Assumed. | where typed: the value's panel |
| Added to {on}: {:?}, {}, with no price yet.{typed} Click its price on the sheet's Estimate tab and type it. | Cost line added with no price | crates/app/src/tools.rs:730 | 122 | line name, unit; no price yet | Line added: {name}, {unit}. No price. | where to type the price: Estimate tab |
| {}: from here. Click the next point, or type a length. | Point-to-point tool after first click | crates/app/src/tools.rs:800 | 60 | tool name | {tool}: next point, or type a length. |  |
| (?) | Tool misuse | crates/app/src/tools.rs:815 | 3 | what draws point to point | Only walls and runs go point to point. | nothing |
|  Face is chosen, and no scan lies under this point: the wall is laid on its center line. | Wall face chosen but no scan under point | crates/app/src/tools.rs:833 | 88 | wall laid on center line | No scan here; wall on center line. | nothing |
| a {} goes in a wall. Click on one. | Wall-hosted item with no wall picked | crates/app/src/tools.rs:841 | 40 | needs a wall | {item} goes in a wall. | nothing |
| Connected {thing} to {run}, at its connection {which}. | Run end connected | crates/app/src/tools.rs:854 | 59 | thing, run, which end | {thing} connected to {run}, {end}. | nothing |
| Added {}, the floor inside this level's walls. | Floor added | crates/app/src/tools.rs:863 | 52 | name | Floor added: {name}. | nothing |
| Room: type its name, like Kitchen. | Room tool, waiting for name | crates/app/src/tools.rs:876 | 34 | nothing: it only teaches | Room name, like Kitchen. |  |
| Room line: from here. Click the other end. | Room-line tool after first click | crates/app/src/tools.rs:883 | 42 | nothing: it only teaches | Room line: click the other end. |  |
| Added {}. It does not run from wall to wall, so it parts nothing yet. | Room line placed, not wall to wall | crates/app/src/tools.rs:894 | 75 | name; parts nothing yet | {name} added. Parts no rooms yet. | nothing |
| Added {}. It parts two rooms where no wall stands. | Room line placed, parts rooms | crates/app/src/tools.rs:896 | 56 | name | {name} added. Parts two rooms. | nothing |
| Cabinets: the run starts where you click, {} along {wall}, in {room}; type another start in Starts at. Type the boxes, like B18 SB36 B24 (an appliance by its name in square brackets, like [Dishwasher]), then Enter. | Cabinet-run tool, after click | crates/app/src/tools.rs:909 | 224 | where run starts (ft-in), wall, room | Cabinets: start {ft-in} along {wall}, {room}. Type boxes, Enter. | how to name appliances in brackets: manual |
| add that cornerit is the one just clicked. Click the next, or the first again to close the outline. | Roof tool, a corner clicked is the same one | crates/app/src/tools.rs:921 | 99 | reason | Same corner. Click the next, or the first to close. | nothing |
| Roof: {n} corner{}. Click the next{}., or the first again to close it | Roof corners count | crates/app/src/tools.rs:925 | 86 | count | Roof: {n} corners. Click the next. | close with first: manual |
| {why}. The corners clicked are kept: set it right and click the first corner again, or press Esc to let them go | Roof outline cannot close | crates/app/src/tools.rs:935 | 114 | why; corners kept | {why}. Corners kept; click the first again, or Esc. | nothing |
| Scale: from here. Click the other end of the dimension. | Scale tool after first click | crates/app/src/tools.rs:946 | 55 | nothing: it only teaches | Scale: click the other end. |  |
| Scale: type the dimension between the two points. | Scale tool after second click | crates/app/src/tools.rs:950 | 49 | nothing: it only teaches | Scale: type the dimension. |  |
| Line up: from here. Click where that place is on the plan. | Line-up tool after first click | crates/app/src/tools.rs:958 | 58 | nothing: it only teaches | Line up: click its place on the plan. |  |
| the first point is not on a drawing | Scale/line-up tool misused | crates/app/src/tools.rs:967 | 35 | first point off the drawing | First point is off the drawing. | nothing |
| {} is lined up: that place on it is ({}, {}) on the plan | Drawing lined up | crates/app/src/tools.rs:971 | 74 | drawing name; its coordinates | {drawing} lined up at ({x}, {y}). | nothing |
| . NOT MOVED: {} traced over it where it lay before; check {} against the sheet1 thing{} things | Line-up moved a trace? flag | crates/app/src/tools.rs:975 | 112 | what was NOT moved | NOT MOVED: {trace} stays at old place; check against sheet. | nothing: it carries a flag |
| Move: from here. Click where it goes. | Move tool after first click | crates/app/src/tools.rs:985 | 37 | nothing: it only teaches | Move: click where it goes. |  |
| {} still starts at ({}, {}): click the next corner, or press Esc to let it go.The run of wallsThe run | Roof outline: corner position | crates/app/src/tools.rs:1028 | 119 | where the corner is | {roof} at ({x}, {y}): next corner, or Esc. |  |
| the walls and the faces do not agree on how many there are | Check fault | crates/app/src/tools.rs:1169 | 58 | walls and faces count differ | Walls and faces differ in count. | nothing |
| traced by its face over the scan {} | Wall laid by scan | crates/app/src/tools.rs:1179 | 41 | which scan | Laid by face on scan {n}. | nothing |
| outside the line clickedinside the line clicked | Wall side phrase | crates/app/src/tools.rs:1195 | 47 | where it is | outside the line | nothing |
| on the room's side of the line clicked | Wall side phrase | crates/app/src/tools.rs:1198 | 38 | where it is | room side | nothing |
| on the side away from the room | Wall side phrase | crates/app/src/tools.rs:1198 | 30 | where it is | away from room | nothing |
| Laid by the scan's face: the wall's body is {}, so its center is {} off the line clicked (half the type's {}). If that is the wrong side, press Other side. | Wall laid by scan face | crates/app/src/tools.rs:1205 | 173 | offset; type's half thickness | Laid by scan face; center {x} off the line. Other side? | "half the type's {}" and the button name: manual |
| The scan cannot tell which side the room is on: the wall's body is laid to the right of the way you clicked. If that is the wrong side, press Other side. | Scan cannot tell room side | crates/app/src/tools.rs:1206 | 153 | wall laid right of the click | Room side unknown; laid right of the line. Other side? | nothing |
| The scan shows both faces of this wall: {} between the faces, and the type is {}. The center line is laid between the faces. | Scan shows both faces | crates/app/src/tools.rs:1207 | 136 | gap between faces, type thickness | Both faces on scan: {x}; type {x}. Centered. | nothing |
| The scan shows no face here: the wall is laid on the line clicked. | No face on scan | crates/app/src/tools.rs:1208 | 66 | wall laid on the line clicked | No scan face here; laid on the line. | nothing |
| Wall: from here. Click the next point, or type a length. | Wall tool after first click | crates/app/src/tools.rs:1242 | 56 | nothing: it only teaches | Wall: click next point, or type a length. |  |
| Wall: from here, on the scan's face. Click the next point, or type a length. | Wall tool after first click, on the scan | crates/app/src/tools.rs:1245 | 76 | on scan face | Wall: on scan face. Next point, or length. |  |
| Wall: from here, on {wall}, which stands on the scan's face. Click the next point, or type a length. | Wall tool, starting on a wall that stands on a scan | crates/app/src/tools.rs:1248 | 102 | which wall | Wall: from {wall}, on scan face. Next point, or length. |  |
| Wall: from here. The scan shows no face here: this point stays where you clicked. Click the next point, or type a length. | Wall tool, no scan face here | crates/app/src/tools.rs:1250 | 121 | point stays where clicked | Wall: no scan face; point kept. Next point, or length. |  |
|  {} was typed along the scan's face; the wall is {} to its corner. | Typed length along scan face | crates/app/src/tools.rs:1296 | 78 | length typed, wall length | {x} typed along scan face; wall {x} to corner. | nothing |
|  The scan shows no face along {} of it: a doorway, or what the scanner did not see. | No scan face along part of wall | crates/app/src/tools.rs:1303 | 89 | why: doorway or unseen | No scan face along {x}: doorway, or not seen. | nothing |
| {} is now {} long, where it meets this wall | Wall shortened where it meets | crates/app/src/tools.rs:1311 | 55 | wall name, new length | {wall} now {x} long at this wall. | nothing |
| lay the walls on the other sideno wall has been laid by a scan's face | Other side requested, nothing to do | crates/app/src/tools.rs:1339 | 69 | reason | No wall laid by scan face. | nothing |
| lay the walls on the other sidethose walls have been changed since they were laid. Undo back to where they were laid and press Other side again, or trace them again | Other side requested, walls changed since | crates/app/src/tools.rs:1345 | 164 | reason | Walls changed since laid. Undo, or trace again. | nothing |
| lay the walls on the other sidethey are laid on the center line, which has no other side. Press Face to lay them by the face first | Other side requested, walls on center line | crates/app/src/tools.rs:1350 | 130 | reason | On center line; no other side. | nothing |
| Laid on the other side: {single} wall{} of this run now {} {}, so {} center{} {} {} off the line clicked (half the type's {}).has its bodyhave their bodiesitstheirare | Walls relaid on the other side | crates/app/src/tools.rs:1364 | 214 | how many, offset, half thickness | {n} walls now {x} off the line (half of {x}). | nothing |
| laid the walls on the other side | (prefix of refusal) | crates/app/src/tools.rs:1368 | 32 | the verb | Can't lay walls on the other side: | nothing |
| lay the walls on the other side | (prefix of refusal) | crates/app/src/tools.rs:1371 | 31 | the verb | Can't lay walls on the other side: | nothing |
| Laid again {way}: no wall of this run moved. | Laid again, nothing moved | crates/app/src/tools.rs:1407 | 47 | way | Laid again {way}: nothing moved. | nothing |
| Laid again {way}: {count} wall{} of this run moved{} {}, and the corners still meet. up to | Laid again, some moved | crates/app/src/tools.rs:1409 | 112 | count, distance | Laid again {way}: {n} walls moved {x}. Corners meet. | nothing |
| the plan is not ready: click again | Plan not ready for click | crates/app/src/tools.rs:1427 | 34 | reason | Plan not ready. Click again. | nothing |
| click on a wall's face, on the room's side of it | Cabinet-run tool clicked off a wall face | crates/app/src/tools.rs:1440 | 48 | what to click | Click a wall face, on the room side. |  |
| {wall} has no room on either side that it closes: {why} | Wall closes no room | crates/app/src/tools.rs:1457 | 60 | wall, why | {wall}: closes no room. {why}. | nothing |
| {wall} has no room beside it: name the room first with the Room tool | Wall has no room beside it | crates/app/src/tools.rs:1458 | 70 | wall | {wall}: no room beside it. Name the room first. | nothing |
| that is not on the face of {wall} any room has: click on the room's side of it | Click is not on a room face | crates/app/src/tools.rs:1462 | 80 | wall | Not on {wall}'s room face. | nothing |
| set the runclick a wall's face first | Cabinet run: no wall clicked | crates/app/src/tools.rs:1477 | 36 | what to click | Click a wall face first. | nothing |
| Set {} along {wall}, in {room}: a run of {} ft, from {} ft to {} ft along the wall; {} ft left to the corner. | Cabinet run set | crates/app/src/tools.rs:1498 | 143 | length, start, end, left to corner (ft) | Run {x} ft on {wall}, {room}: {x} to {x} ft; {x} left. | nothing |
| \nCountertop: {} ft long by 25 1/2 in deep, 34 1/2 in up; {} SF, front edge {} LF. | Cabinet countertop line | crates/app/src/tools.rs:1511 | 100 | length, depth, height, SF, LF | Countertop {x} ft, {x} SF, edge {x} LF. | 25 1/2 in deep, 34 1/2 in up: item sheet |
| {}. The list above the field has the boxes and the appliances this job has. | Cabinet-run field message | crates/app/src/tools.rs:1523 | 81 | nothing: it only teaches | List shows this job's boxes and appliances. | nothing |
| set it beside this jobtwo other layouts are set beside it already, the most. Take one away first | Layout limit | crates/app/src/tools.rs:1536 | 96 | two already set beside | Two layouts open already. | nothing |
| {name} cannot be read: {e}{name}: {why} | Layout file unreadable | crates/app/src/tools.rs:1539 | 51 | name, error | {name}: cannot be read. {e} | nothing |
| Set {title} beside this job: the table is on the sheet, under Layouts. Nothing is written to either file. | Layout set beside job | crates/app/src/tools.rs:1545 | 106 | title; nothing written | {title} set beside this job. Nothing saved. | where the table is: Layouts on the sheet |
| Keep this as another layout: type its title, then Enter. Esc lets go. | Layout save prompt | crates/app/src/tools.rs:1599 | 69 | nothing: it only teaches | Layout title, then Enter. | Esc: manual |
| keep this as another layoutit needs a title: type one, then Enter | Layout refused | crates/app/src/tools.rs:1609 | 65 | why | Layout needs a title. | nothing |
| keep this as another layouttwo other layouts are set beside this job already, the most. Take one away first | Layout refused | crates/app/src/tools.rs:1612 | 107 | why | Two layouts open already. | nothing |
| keep this as another layouta job is kept here under that title already. Give this layout another title | Layout refused | crates/app/src/tools.rs:1620 | 102 | why | A job has that title. Use another. | nothing |
| Kept a copy of this job as {title}, beside it, and set it beside this one: the table is on the sheet, under Layouts. Open another layout opens it to be changed; this job's own file is as it was. | Layout kept | crates/app/src/tools.rs:1634 | 195 | title; job's own file unchanged | Layout {title} saved and set beside this job. | "Open another layout opens it to be changed; this job's file is as it was": manual |
| Save this job first, then open the other layout. | Opening a layout before the job is saved | crates/app/src/tools.rs:1650 | 48 | what to do first | Save this job first. | nothing |
| Opened {title}. The other layouts are as they were; set one beside this to compare. | Layout opened | crates/app/src/tools.rs:1664 | 84 | title | Opened {title}. | nothing |
| Took {title} away from beside this job. Its file is as it was. | Layout taken away | crates/app/src/tools.rs:1678 | 63 | title | {title} removed from beside this job. | nothing |
| use that lengtha length is more than nothing | Length typed zero | crates/app/src/tools.rs:1708 | 44 | rule | Length must be above zero. | nothing |
| mark itnothing was typed. Type what the tape or the laser reads, or same if it is as drawn. | Field entry, nothing typed | crates/app/src/tools.rs:1747 | 91 | what to type | Type the reading, or "same" if as drawn. |  |
| Added {path}: {} plane{}, {pitch} on every side, eaves at {eaves}. | Roof added | crates/app/src/tools.rs:1828 | 82 | path, planes, pitch, eaves | Roof added: {n} planes, {pitch}, eaves {x}. | nothing |
| a room has a name. Type it, like Kitchen. | Room name missing | crates/app/src/tools.rs:1838 | 41 | what to type | Room needs a name. | nothing |
| click inside the room first | Room click outside | crates/app/src/tools.rs:1839 | 27 | what to click | Click inside the room first. | nothing |
| {} SF inside its walls. If that is more than the room, a wall round it does not close: draw it to meet. Click inside the next room, or Esc. | Room added, area given | crates/app/src/tools.rs:1850 | 145 | SF; hint on a possibly open wall | {x} SF inside walls. If too much, a wall is open. | "Click inside the next room, or Esc": manual |
| It has no area yet: {why}. | Room added, no area | crates/app/src/tools.rs:1853 | 29 | why | No area: {why}. | nothing |
| Click inside the next one, or Esc. | Room added, next | crates/app/src/tools.rs:1854 | 34 | nothing: it only teaches | Next room, or Esc. |  |
| the first point is not on a drawing | Scale: first point off drawing | crates/app/src/tools.rs:1871 | 35 | reason | First point is off the drawing. | nothing |
| {}: {} between the two points; the drawing is {} wide | Scale set | crates/app/src/tools.rs:1875 | 71 | distance between points, drawing width | {x} between points; drawing {x} wide. | nothing |
| . NOT MOVED: {} traced at the scale it had before; check {} against the sheet1 thing{} thingsthem | Scale set, trace not moved flag | crates/app/src/tools.rs:1877 | 115 | what was NOT moved | NOT MOVED: {trace} kept old scale; check against sheet. | nothing: carries a flag |
| click the two ends of a dimension first | Scale: no dimension | crates/app/src/tools.rs:1883 | 39 | what to click | Click the two ends first. | nothing |
| say what is in the walltype it in words, like a 2 in drain and two cables, or nothing | Field entry, items to type | crates/app/src/tools.rs:1929 | 85 | how | Type it: 2 in drain, two cables, or nothing. |  |
| {said}. Assumed: entered on screen, until it is looked at in the field. | Value entered on screen | crates/app/src/tools.rs:1936 | 73 | the value; Assumed | {said}. Assumed. | "entered on screen, until it is looked at in the field": the value's panel |
| {} {unit}, with no price on it | Line on a thing with no price | crates/app/src/tools.rs:1956 | 38 | quantity, unit | {x} {unit}, no price. | nothing |
| Took {description:?} off {name}: {stood}. Undo puts it back. | Line taken off | crates/app/src/tools.rs:1959 | 56 | description, thing, how it stood | {line} taken off {name}. | "Undo puts it back": Undo |
| Selected all {n} {what}{} on {name}. Work and Delete act on all of them; Esc lets go.{unmarked} | All of a kind selected | crates/app/src/tools.rs:1980 | 108 | count, kind, thing | {n} {kind} selected on {name}. | "Work and Delete act on all of them; Esc lets go": manual |
| deletenothing is selected. Click what is to be deleted first. | Delete, nothing selected | crates/app/src/tools.rs:2019 | 61 | nothing selected | Nothing selected. | nothing |
| Deleted {name}. {} traced over it {} where {} and still {} so.1 thing{n} thingsstaysstayit wasthey weresayssay | Deleted with traces left over | crates/app/src/tools.rs:2034 | 141 | name; what stays traced | {name} deleted. {n} traces stay. | nothing |
| Deleted {}, and {} with it.thing | Deleted with others | crates/app/src/tools.rs:2037 | 44 | name, what went with it | {name} deleted, and {what}. | nothing |
| Move: let go over a panel, where there is no place on the plan. Click where it goes, or press on it and drag again. | Move dropped over a panel | crates/app/src/tools.rs:2160 | 115 | why, what to do | Dropped on a panel. Click where it goes. | "press on it and drag again": manual |
| Nothing was placed: the {}'s sizes are still open. {}Press Enter first, then click.Still to be typed: {}.  | Placed without sizes | crates/app/src/tools.rs:2179 | 124 | which sizes still open | Not placed: {list} still to type. | "Press Enter first, then click": manual |
| Nothing was placed: the length typed is not set yet. Press Enter to go that far toward the pointer, or Esc to let the length go. | Placed without Enter | crates/app/src/tools.rs:2187 | 128 | length not set | Not placed: press Enter to set the length. | Esc to let it go: manual |
| Nothing was set: the run's boxes are not entered yet. Press Enter to set the run, or Esc to let it go, then click the next wall. | Run set without boxes | crates/app/src/tools.rs:2192 | 128 | boxes not entered | Not set: type the boxes, then Enter. | nothing |

## crates/app/src/main.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| cannot read {path}: {e} | Opening a job fails | crates/app/src/main.rs:184 | 30 | path, reason | Can't read {path}: {e} | nothing |
| {named} is not a roof in {path} | Roof named is not in file | crates/app/src/main.rs:197 | 34 | name, path | No roof {named} in {path}. | nothing |
| Took the recovered work. It is not saved yet: Save keeps it. | Recovered work taken | crates/app/src/main.rs:204 | 60 | not saved yet | Recovered work taken. Not saved. | "Save keeps it": Save |
| A new job, not yet saved. Next, at the top left, says where to start. | New job started | crates/app/src/main.rs:206 | 69 | nothing: it only teaches | New job. Not saved. | where Next is: the Next step panel |
| Opened. Figures in the file did not match its geometry for {} and were worked out again. | Opened a job whose stored figures disagreed with its geometry | crates/app/src/main.rs:209 | 94 | which figures were recomputed | Opened. Figures for {n} reworked from geometry. | nothing |
| (?) | Check fault | crates/app/src/main.rs:295 | 3 | what is missing | No 3D view. | nothing |
| There is no {} on the bench. Back to the house (Esc) first.walkplan | Bench item missing | crates/app/src/main.rs:316 | 73 | item | No {item} on the bench. | nothing |
| On foot. W A S D to walk, drag with the right button to look around, V to come out. | Walk mode entered | crates/app/src/main.rs:325 | 83 | nothing: it only teaches | Walking. W A S D, right-drag to look, V to exit. |  |
| On plan: {}, north is up. A plan is of one level: Page Up and Page Down go to the others, and All levels shows the roof from above.{} T again for 3D. | Plan view entered | crates/app/src/main.rs:386 | 161 | north up; one level; how to change level | Plan: north up. Page Up and Page Down change level. | "All levels shows the roof from above": the switch's own label |
| On plan: north is up.{} T again for 3D. | Plan view entered | crates/app/src/main.rs:387 | 45 | north up | Plan: north up. | nothing |
| no roof plane is selected. Click one, or press Shift and Tab. | Pitch edit, no roof plane selected | crates/app/src/main.rs:394 | 61 | what to select | Select a roof plane. | nothing |
| the selection is no longer in the job | Selection gone | crates/app/src/main.rs:395 | 37 | reason | Selection no longer in the job. | nothing |
| {sel} is a {}; pitch and eave are changed on a roof plane | Pitch edit on a wrong kind | crates/app/src/main.rs:398 | 66 | selected thing, kind | {sel} is a {kind}; pitch is set on a roof plane. | nothing |
| {sel} was drawn by its own outline, not worked out from a roof's footprint: its pitch and its eave are not changed in this window yet | Pitch edit on a roof drawn by outline | crates/app/src/main.rs:400 | 136 | reason | {sel} is drawn by outline; pitch and eave can't be set. | nothing |
| {sel} is a line; select the plane whose pitch or eave is to change | Pitch edit on a line | crates/app/src/main.rs:401 | 69 | reason | {sel} is a line. Select the plane. | nothing |
| \nEdge {edge} was {}, Known ({}). It is now {}, Assumed: what was measured is no longer what is drawn. Measure it again, or undo. | Roof edge moved; edge was Known, is Assumed | crates/app/src/main.rs:448 | 149 | edge, was value (Known and source), now Assumed | Edge {edge}: was {x} Known ({src}), now {x} Assumed. Measure again or undo. | nothing: carries the flag |
| \nThe roof's footprint was Known ({points_from}). With an edge moved here it is Assumed: what was measured is no longer what is drawn. Measure it again, or undo. | Roof footprint was Known, now Assumed | crates/app/src/main.rs:453 | 156 | Known to Assumed, source | Footprint was Known ({src}); now Assumed. Measure again or undo. | nothing |
| \nLost with them: the assembly or cost lines on {} | Roof change drops assembly or cost lines | crates/app/src/main.rs:458 | 56 | what was lost | Lost with them: {lines}. | nothing |
| {what} on edge {edge} of {roof_path}. The roof is now {}; its eaves, hips, valleys and ridges follow{more}plane | Roof edge edited | crates/app/src/main.rs:485 | 120 | what, edge, roof, new size | {what} on edge {edge} of {roof}. Now {size}; eaves, hips, valleys, ridges follow. | which follow: roof model |
| Not closed: the job has changes that are not saved. Save ({}), or close again to leave without saving them. | Close with unsaved changes | crates/app/src/main.rs:516 | 113 | how | Not closed: unsaved changes. Save, or close again to leave. | nothing |
| Not saved: there is recovered work beside this job. Take the recovered work, or leave it, first. | Open with recovered work beside | crates/app/src/main.rs:537 | 96 | what to do first | Not saved: recovered work exists. Take it or leave it first. | nothing |
| that edge has no pitch | Roof edge has no pitch | crates/app/src/main.rs:561 | 22 | reason | That edge has no pitch. | nothing |
|  What is being typed is not in it yet: Enter sets it. | Typed value not yet entered | crates/app/src/main.rs:712 | 53 | Enter sets it | Not entered yet. Press Enter. | nothing |
| {}: {} is still to be typed. Then Enter, and click on the plan. | Tool fields incomplete | crates/app/src/main.rs:766 | 75 | which field | {tool}: {field} still to type. | "Then Enter, and click on the plan": manual |
| Cost line: {name} is still to be typed. Enter adds the line once all three are in. | Cost line fields incomplete | crates/app/src/main.rs:770 | 84 | which field | Cost line: {field} still to type. | "Enter adds the line once all three are in": manual |
| New item: {name} is still to be typed. Enter adds the item once all five are in. | New item fields incomplete | crates/app/src/main.rs:774 | 82 | which field | New item: {field} still to type. | "once all five are in": manual |
| Where the run starts along the wallThe boxes' codes, like B18 SB36 B24A field | Field hint | crates/app/src/main.rs:777 | 77 | nothing: it only teaches | Start along wall. |  |
| Where the run starts along the wallThe boxes' codes, like B18 SB36 B24A field | Field hint | crates/app/src/main.rs:777 | 77 | nothing: it only teaches | Box codes: B18 SB36 B24. |  |
| Cabinets: {name} is still to be typed. Enter sets the run once both are in. | Cabinet fields incomplete | crates/app/src/main.rs:778 | 77 | which field | Cabinets: {field} still to type. | nothing |
| Its nameThe elevation of its floorFloor-to-floorA field | Field hint | crates/app/src/main.rs:782 | 55 | nothing: it only teaches | Floor elevation. |  |
| Add level: {name} is still to be typed. Enter adds the level once all three are in. | Level fields incomplete | crates/app/src/main.rs:783 | 85 | which field | Level: {field} still to type. | nothing |
| Length let go. The start is kept: click the next corner or type a length, or Esc again to let go of the start. | Length cleared in wall tool | crates/app/src/main.rs:859 | 110 | start kept | Length cleared. Next corner, or Esc to drop the start. |  |
|  The same line on {} had none and takes it too. | Production rate also applied to same line elsewhere | crates/app/src/main.rs:921 | 53 | which assembly line got it | Same line on {x} had none; set too. | nothing |
|  The same line on {} had none: they take it too. | Production rate also applied to same line elsewhere (plural) | crates/app/src/main.rs:922 | 54 | how many | Same line on {n} had none; set too. | nothing |
| {also} It is carried in the price as an allowance, and noted as one, until this is given cost lines (Assembly, or Add cost line). | Allowance with no cost lines | crates/app/src/main.rs:929 | 131 | carried as allowance | Carried as allowance until cost lines are added. | "noted as one": the line's own mark |
| {sel}: {}{of} set to {said}.{also}production rate | Value set | crates/app/src/main.rs:930 | 66 | selection, field, value | {sel}: {field} set to {value}. | nothing |
| set that stretch-outset that production rateprice it by thatset that price | Rate set refused (prefix) | crates/app/src/main.rs:933 | 74 | verb | Can't set that production rate. | nothing |
| {path}: {what} set to {said}. {large} | Value set with size flag | crates/app/src/main.rs:1010 | 44 | path, field, value, large | {path}: {field} set to {value}. {large} | nothing |
| {path}: {what} set to {said}. | Value set | crates/app/src/main.rs:1011 | 35 | path, field, value | {path}: {field} set to {value}. | nothing |
| {path}: material set to {:?}, which is not a material of this job. The lines made of it have no figure. | Material set to one not in the job | crates/app/src/main.rs:1014 | 109 | material; lines have no figure | {path}: {material} not in this job. Its lines have no figure. | nothing |
| Let go. Click a new start, or Esc again to put the tool away. | Tool field cleared a second time | crates/app/src/main.rs:1040 | 61 | what to do | Cleared. New start, or Esc to put the tool away. |  |
| {first}\nA second reading came straight after that one and was not used. One reading to a value: click the next value, then shoot. | Second laser reading arrives straight after another | crates/app/src/main.rs:1071 | 131 | one reading to a value; second not used | Second reading ignored. One reading to a value. | where to click for next value: manual |
| {first}\nA second reading came straight after that one and was not used. One reading to a value: click the next value, then shoot. | Second laser reading (variant) | crates/app/src/main.rs:1083 | 131 | same | Second reading ignored. One reading to a value. | nothing |
| No run is started yet, so the boxes typed were not set. Click the wall's face where the run starts, on the room's side, then type the boxes, like B18 SB36 B24. | Laser reading, cabinet boxes typed with no run started | crates/app/src/main.rs:1086 | 159 | boxes not set | Boxes not set. Click the wall face first. | where run starts: manual |
| A reading came in with no value picked to take it, and was not used. Click the value first (in the panel on the right), then shoot or type. | Laser reading arrives with no value picked | crates/app/src/main.rs:1088 | 139 | reading not used | Reading not used. Pick a value first. | nothing |
| a {} has no area or length an allowance could be a rate on | Allowance set on a thing with no area or length | crates/app/src/main.rs:1178 | 64 | why | {kind} has no area or length for an allowance. | nothing |
| {sel} has no cost line to price. Give it an assembly first. | Price next line, none to price | crates/app/src/main.rs:1180 | 62 | selection | {sel}: no cost lines. Add an assembly first. | nothing |
| every cost line of {sel} has a price already. This prices the next line that has none; a price that is there is changed on the estimate sheet. | Price next line, all priced | crates/app/src/main.rs:1183 | 145 | selection; what the action does | {sel}: all lines priced. Change prices on the sheet. | nothing |
| turned by hand in the model | Turn reason | crates/app/src/main.rs:1219 | 27 | why it was turned | turned by hand | nothing |
| its width runs east and west, as it was set down | Facing phrase | crates/app/src/main.rs:1224 | 48 | orientation | width runs east-west, as set | nothing |
| its width runs north and south | Facing phrase | crates/app/src/main.rs:1225 | 30 | orientation | width runs north-south | nothing |
| its width runs east and west, turned about | Facing phrase | crates/app/src/main.rs:1226 | 42 | orientation | width runs east-west, turned | nothing |
| Turned {name} a quarter: {faces}. It is in the same space as {what}. | Thing turned a quarter, in clash | crates/app/src/main.rs:1229 | 73 | name, faces, what it touches | {name} turned. Faces {faces}; clashes with {what}. | nothing |
| Turned {name} a quarter: {faces}. It is clear of everything. | Thing turned a quarter, clear | crates/app/src/main.rs:1230 | 63 | name, faces | {name} turned. Faces {faces}; clear. | nothing |
| switch labor{sel} has no labor line | Labor switch, none | crates/app/src/main.rs:1246 | 38 | selection | {sel}: no labor line. | nothing |
| {sel}: {line:?} switched {}.off | Labor switched | crates/app/src/main.rs:1251 | 40 | selection, line, state | {sel}: {line} labor {on/off}. | nothing |
| switch labor{sel} has {} labor lines. One of several is switched on the estimate sheet. | Labor switch, several | crates/app/src/main.rs:1255 | 96 | selection, count | {sel}: {n} labor lines. Switch on the sheet. | nothing |
| click where it starts first, then a number is a lengthclick where it goes | Number typed before a start | crates/app/src/main.rs:1270 | 73 | rule | Click a start first; a number is a length. | nothing |
| {} is in hand: {first}. A number typed now is not another tool. To change tools, click the tool, or press Esc first. | Number typed while a tool is in hand | crates/app/src/main.rs:1271 | 123 | tool, first point | {tool} in hand. Click another tool, or Esc, to change. | nothing |
| Whole job shows the job from outside. On foot there is no outside: press V to come out first. | Whole-job view requested while walking | crates/app/src/main.rs:1328 | 93 | why | Walking has no outside. Press V first. | nothing |
| give an assemblynothing is selected. Click a wall, a floor, a room, a roof plane, a door or a window first | Assembly with nothing selected | crates/app/src/main.rs:1370 | 106 | what to select | Select a wall, floor, room, roof plane, door or window. | nothing |
| The list of assemblies is put away. | Assembly list closed | crates/app/src/main.rs:1380 | 35 | state | Assembly list closed. | nothing |
| Pick an assembly for this {a} from the list on the right. | Assembly list open | crates/app/src/main.rs:1383 | 62 | nothing: it only teaches | Pick an assembly for this {a}. |  |
| give an assemblythis job has no assembly that goes on a {a}. In the job's menu, under Bring in, Starter assemblies brings in a set for a whole house | No assembly for kind | crates/app/src/main.rs:1385 | 153 | where to get them | No assembly for {a}. Import the starter assemblies. | menu path: manual |
|  {} of the assembly it had came off: {}. | Assembly swapped; old lines came off | crates/app/src/main.rs:1417 | 52 | how many; which | {n} of the old assembly came off: {list}. | nothing |
|  So {} {}: the same lines on each.are | Assembly applied to several | crates/app/src/main.rs:1439 | 49 | how many | Same lines on {n} {kind}. | nothing |
|  So {} {}: the same lines on each. {} of the same roof had lines of its own and is as it was.are | Assembly applied, shared roof | crates/app/src/main.rs:1440 | 114 | how many; lines of its own kept | Same lines on {n} {kind}; {n} with own lines unchanged. | nothing |
|  {} of the same roof had lines of its own and is as it was. | Roof had lines of its own | crates/app/src/main.rs:1441 | 65 | count | {n} of the same roof had own lines; unchanged. | nothing |
| {called} is now {name:?}: {} added.{off}{money}{roof}{shared} | Assembly applied | crates/app/src/main.rs:1444 | 73 | what called; name; lines added; money; shared | {called} now {name}: {n} lines added.{off}{money}{roof} | nothing |
| \n{} it already had {} the new assembly's quantity, and kept its price, its waste and how it is ordered:now reads asnow read as | Assembly swap kept entered lines (header) | crates/app/src/main.rs:1462 | 139 | lines kept; price, waste, ordering kept | {n} kept their price, waste, and order unit: | nothing |
| \n  {}: {} to {} ({} to {}) | Assembly swap line detail | crates/app/src/main.rs:1464 | 57 | line, old qty to new qty |   {line}: {x} to {x} ({unit} to {unit}) | nothing |
| \n{} it already had {} left as {}:waswereit isthey are | Assembly swap left lines as they were (header) | crates/app/src/main.rs:1468 | 72 | lines left | {n} left as {state}: | nothing |
| \n  {}: left as entered, {} ({}); the new assembly writes {}, which comes to {} | Line left as entered; new assembly writes another figure | crates/app/src/main.rs:1471 | 109 | line, entered qty, source, what new writes and its cost | {line}: kept {x} ({source}); assembly writes {x}, {$}. | nothing |
| \n  {}: left as it was, {} ({}): the assembly it had is not in this job, so what it wrote cannot be compared with this line; the new assembly writes {}, which comes to {} | Line left as it was; old assembly not in job | crates/app/src/main.rs:1472 | 200 | line, old, what new writes | {line}: kept {x} ({source}); old assembly missing. New writes {x}, {$}. | nothing |
| \n  {}: left as it was, {} ({}): the new assembly's quantity comes out in another unit than this line is priced and ordered in, and a price does not carry from one to the other; the new assembly writes {}, which comes to {} | Line left as it was; units differ | crates/app/src/main.rs:1473 | 253 | line, old, what new writes | {line}: kept {x}; unit differs from new ({x}, {$}). | "a price does not carry from one to the other": the rule is in the manual |

## crates/app/src/bring.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| Brought in the {} \u{201c}{}\u{201d}: {} read, {} set on the job. | A price list, assemblies, estimate or table brought in | crates/app/src/bring.rs:56 | 93 | kind, name, rows read, rows set | Imported {kind} "{name}": {n} read, {n} set. | nothing |
| \n{} the same as the job already has{one} is{} are | Import: rows identical to the job | crates/app/src/bring.rs:64 | 65 | count | {n} already in job. | nothing |
| \nNot used, row {row}: {why} | Import: row skipped | crates/app/src/bring.rs:67 | 34 | row number, why | Row {n} skipped: {why}. | nothing |
| \nNot read: {} above the headingslinelines | Import: lines above headings | crates/app/src/bring.rs:73 | 48 | count | {n} lines above headings skipped. | nothing |
| \nNot read: the column {c:?} | Import: unknown column | crates/app/src/bring.rs:76 | 31 | column name | Column "{c}" skipped. | nothing |
| bring it inno file was named. Type the file's name, or drop the file on this window. | Import with no file named | crates/app/src/bring.rs:110 | 84 | how to name one | No file named. | "Type the file's name, or drop the file": the Import list |
| {file}, brought in on screen | File imported, shown on screen | crates/app/src/bring.rs:116 | 30 | file | {file} imported. | nothing |
| {file}: there are no words on its first page to read. A scanned sheet is a picture of words: place the thing with Fixture or Equipment and type its sizes | Maker's sheet has no words (scanned) | crates/app/src/bring.rs:124 | 155 | file; cannot read; what to do | {file}: no text to read (scanned). Add the item by hand. | "A scanned sheet is a picture of words": nothing needed |
| {file}: \u{201c}{called}\u{201d} does not say what kind of thing it is. Type its kind after the file's name: {file}, fixture (or equipment, or furnishing) | Maker's sheet does not say what the thing is | crates/app/src/bring.rs:131 | 162 | file, product name; what to type | {file}: kind unknown. Add fixture, equipment or furnishing after the name. | nothing |
| Made an item from {file}: {called}, {}. | Item made from a maker's sheet | crates/app/src/bring.rs:135 | 47 | file, name, trade | Item from {file}: {name}, {trade}. | nothing |
| \nRead off the sheet, each Assumed until it is checked: {}.{what} {value} | Item made from a sheet: sizes read | crates/app/src/bring.rs:137 | 82 | which sizes; Assumed | Sizes from sheet, Assumed: {list}. | nothing |
| \nNot on the sheet, and Unknown until entered: {}. | Item made from a sheet: what sheet lacks | crates/app/src/bring.rs:140 | 56 | which sizes; Unknown | Not on sheet, Unknown: {list}. | nothing |
| \nIts trade is not said yet: pick it under Trade, on the right, with the item selected. | Item trade not set | crates/app/src/bring.rs:144 | 87 | where to set | Trade not set. | where to pick: Trade, in the item's panel |
| \nIt is in the tool chest (Cabinets and items, then All items): click it there, then click where one stands. | Item is in the list | crates/app/src/bring.rs:146 | 108 | where it is | In Items. | how to place it: manual |
| Brought in the designer's model \u{201c}{}\u{201d} ({}): {}.{n} {} | IFC model imported | crates/app/src/bring.rs:151 | 99 | name, kind, summary | Imported model "{name}" ({kind}): {summary}. | nothing |
| {} is a table. Say what it is: click Price list, Assemblies, Prior estimate or Tool chest file, in the job's menu, under Bring in. | A table file whose kind is not known | crates/app/src/bring.rs:216 | 136 | file; what to choose | {file}: table of unknown kind. Choose Price list, Assemblies, Estimate or Items. | menu path: manual |
| The starter assemblies are already in this job. Click a wall, a floor, a room or a roof plane, then Assembly. | Starter assemblies already in job | crates/app/src/bring.rs:229 | 109 | what to do | Starter assemblies already in this job. | "Click a wall... then Assembly": manual |
| brought in the starter assemblies | Undo label | crates/app/src/bring.rs:232 | 33 | label | starter assemblies imported | nothing |
| Brought in {} starter assemblies: walls, floors, rooms, roofs, doors, windows and runs, with no prices. Click one of those on the model, then Assembly. | Starter assemblies brought in | crates/app/src/bring.rs:233 | 157 | count; no prices | {n} starter assemblies imported, no prices. | list of kinds; what to click: manual |
| bring in the starter assemblies | Undo label | crates/app/src/bring.rs:235 | 31 | label | import starter assemblies | nothing |
|  {} is in the job already and was left as it is here. | Starter import: one already in job | crates/app/src/bring.rs:247 | 59 | name | {x} already in job; left as is. | nothing |
|  {n} are in the job already and were left as they are here: what was changed on them is kept. | Starter import: several already in job | crates/app/src/bring.rs:248 | 98 | count; edits kept | {n} already in job; your changes kept. | nothing |
| The starter tool chest is already in this job, and each item was left as it is here. They are in the tool chest (Cabinets and items, then All items): click one, then click where one stands. | Starter items already in job | crates/app/src/bring.rs:251 | 189 | where they are | Starter items already in this job. | "each item was left as it is here"; where they are: Items list |
| brought in the starter tool chest | Undo label | crates/app/src/bring.rs:254 | 33 | label | starter items imported | nothing |
| Brought in {} starter items, trade by trade, at typical sizes: each size is Assumed until the product is chosen.{} They are in the tool chest (Cabinets and items, then All items): click one, then click where one stands; Change opens it to be changed. | Starter items brought in | crates/app/src/bring.rs:255 | 262 | count; trade by trade; sizes Assumed | {n} starter items. Sizes Assumed until product is chosen. | where they are, how to place, Change: manual |
| bring in the starter tool chest | Undo label | crates/app/src/bring.rs:257 | 31 | label | import starter items | nothing |
| {shown} is a job: what is written out is not written over a job | Export target is a job file | crates/app/src/bring.rs:279 | 64 | rule | {shown} is a job file; not overwritten. | nothing |
| Wrote {shown}, beside the job: the building as a BIM model (IFC4, lengths in feet). In it: {}.{n} {} | IFC written | crates/app/src/bring.rs:287 | 118 | file; units; what is in it | {shown} exported: IFC4, feet. {contents}. | "beside the job": file location is in the file list |
| Wrote {shown}, beside the job: nothing is to verify in the field, so it has its headings and no rows. | VIF sheet written, empty | crates/app/src/bring.rs:301 | 102 | file; nothing to verify | {shown} exported: nothing to verify. | nothing |
| Wrote {shown}, beside the job: {n} to verify in the field, the most dollars first, each with where it is, what to do, a box to tick and a blank for what was found. Print it, take it to the job, and type what was measured back in here. | VIF sheet written | crates/app/src/bring.rs:301 | 240 | file; how many; order; columns | {shown} exported: {n} to verify, by dollars. | "a box to tick and a blank... type back in here": manual |
| Wrote {shown}, beside the job: the job's tool chest, {} under their headings. Open it, change a size or add an item, and bring it back in with Tool chest file, under Bring in.itemitems | Items table written | crates/app/src/bring.rs:306 | 191 | file; count | {shown} exported: {n} items. | "Open it, change a size... bring it back": manual |
| Wrote {shown}, beside the job: the estimate's lines as values, {} under their headings.linelines | Estimate lines written as values | crates/app/src/bring.rs:312 | 103 | file; count | {shown} exported: {n} lines, values. | nothing |
| the materials to quote, with none of our prices | Lens description | crates/app/src/bring.rs:316 | 47 | what it is | materials to quote, no prices | nothing |
| the subcontract scope, with none of our prices | Lens description | crates/app/src/bring.rs:317 | 46 | what it is | subcontract scope, no prices | nothing |
| the lines, the budget and what is to verify, with no overhead, profit or price | Lens description | crates/app/src/bring.rs:318 | 78 | what it is | lines, budget, items to verify; no overhead, profit or price | nothing: states what is left out |
| the estimate, its amounts, recap and price as formulas | Lens description | crates/app/src/bring.rs:319 | 54 | what it is | estimate with formulas | nothing |
| Wrote {shown}, beside the job: {said}. {}: {}{}.sheetsheets; {formulas} of its figures are formulas | Workbook written | crates/app/src/bring.rs:323 | 118 | file; lens; counts; formulas | {shown} exported: {lens}. {n}: {n}; {n} formulas. | nothing |
|  The job has no lines yet: the file has its headings and nothing under them. | Workbook written, no lines | crates/app/src/bring.rs:330 | 76 | file has headings only | No lines yet; headings only. | nothing |
|  It takes the place of the {shown} that was there. | Workbook replaced an earlier file | crates/app/src/bring.rs:333 | 51 | replaced | Replaced earlier {shown}. | nothing |
| If that is not the size of the house, choose the other measure at the head of the list and bring it in again. | Scan size doubtful | crates/app/src/bring.rs:380 | 109 | which measure to choose | Not the house size? Choose the other measure and import again. | nothing |
| bring in the scanno file was named. Pick the scan from the list, or drop the file on this window. | Scan with no file | crates/app/src/bring.rs:386 | 97 | how to name one | No scan named. | "Pick from the list, or drop": the Import list |
| bring in the scanthis job has no level for it to be a scan of. Add a level first. | Scan with no level | crates/app/src/bring.rs:395 | 81 | reason | No level for a scan. Add one first. | nothing |
| Brought in the scan {called:?}: {} points, measured in {}, Assumed.\nfeetmeters | Scan brought in | crates/app/src/bring.rs:424 | 89 | name, points, unit; Assumed | Scan "{name}" imported: {n} points, {unit}. Assumed. | nothing |
| On plan, where it is cut, it is about {} by {}. | Scan size | crates/app/src/bring.rs:425 | 59 | width and depth | Plan cut about {x} by {x}. | nothing |
| the way the house is shortest | Scan axis rule | crates/app/src/bring.rs:430 | 29 | what it was based on | shortest side up | nothing |
| \nWhich way is up was read from the scan. | Scan up direction read | crates/app/src/bring.rs:431 | 41 | read from scan | Up read from scan. | nothing |
| \nWhich way is up is not clear from the scan. If the house looks to be lying on its side, press the button below. | Scan up direction unclear | crates/app/src/bring.rs:433 | 113 | what to do | Up unclear. If on its side, flip. | nothing |
| \nIt leaned {} in 10 ft and was levelled by its own floor. | Scan levelled | crates/app/src/bring.rs:448 | 64 | tilt | Leaned {x} in 10 ft; levelled to floor. | nothing |
| \nFloor to ceiling reads about {} on the scan. It is not given to the level: measure the level's height if you take it. | Scan ceiling height read, not given to level | crates/app/src/bring.rs:452 | 125 | height; not applied | Ceiling about {x}. Not applied to the level. | nothing |
| \nIts floor shows and no ceiling does: no height read. | Scan has floor, no ceiling | crates/app/src/bring.rs:457 | 54 | no height read | Floor found, no ceiling. No height. | nothing |
| \nNo floor shows in it: it is cut {} above its lowest point. | Scan has no floor | crates/app/src/bring.rs:458 | 66 | cut height | No floor found; cut {x} above lowest point. | nothing |
| \nIt is cut {} above the floor, as a plan is. | Scan cut above floor | crates/app/src/bring.rs:462 | 51 | cut height | Cut {x} above floor. | nothing |
| \nLeft off the sheet: {} stray points at that height, each alone in its square foot of plan. | Scan strays dropped | crates/app/src/bring.rs:464 | 98 | how many left off | {n} stray points left off. | nothing |
| \nIt is a drawing under the level on show, to scale and in the scan's own place: trace over it as over any plan. | Scan is an underlay | crates/app/src/bring.rs:466 | 112 | how it lies | Underlay, to scale, in the scan's place. | nothing |
| \nOnly where its points are is kept: not its colors, and not the surface drawn over them. | Scan keeps points only | crates/app/src/bring.rs:468 | 89 | what is not kept | Points only; no color or surface. | nothing: states what was left out |
| there is already something called | Undo/duplicate fault | crates/app/src/bring.rs:494 | 33 | reason | already exists | nothing |
| It is already in, under the plan. Undo takes it out. | Scan already in | crates/app/src/bring.rs:495 | 52 | reason | Already imported. | nothing |
| no point of it is at that heightbring in the scan{why}. {OTHER_MEASURE} | Scan: no points at height | crates/app/src/bring.rs:497 | 67 | reason | No points at that height. | nothing |
| Estimate workbook, under Write out | Where the workbook is written | crates/app/src/bring.rs:507 | 34 | menu path | Estimate workbook, under Export | nothing |
| write it out with `export estimate`write it out with {WHERE} | Hint | crates/app/src/bring.rs:508 | 61 | how | Export with `export estimate` | nothing |
| written out as a workbook | Undo label | crates/app/src/bring.rs:510 | 25 | label | exported as workbook | nothing |

## crates/app/src/clusters.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| Show See throughShow SizesShow Known, Assumed, UnknownShow Clashes | Switch tooltip | crates/app/src/clusters.rs:175 | 66 | nothing: it only teaches | Show Known, Assumed, Unknown |  |
| {} Known, {} Assumed, {} Unknown | Count of flags | crates/app/src/clusters.rs:417 | 50 | Known, Assumed, Unknown counts | {n} Known, {n} Assumed, {n} Unknown | nothing: must keep |
| {questions} to verify, ${} riding | VIF count | crates/app/src/clusters.rs:449 | 36 | questions; dollars riding | {n} to verify, ${n} | nothing |
| Next: {what} \u{b7} {done} of {of} done | Next step line | crates/app/src/clusters.rs:488 | 51 | what is next, done of total | Next: {what} - {n} of {n} done | nothing |
| The next step is put away. It is under Help, in the job's menu. | Next step put away | crates/app/src/clusters.rs:524 | 63 | where it is | Next step closed. Under Help. |  |
| Nothing has been said yet. | Message strip empty | crates/app/src/clusters.rs:642 | 26 | nothing yet | No messages. | nothing |
| Tilt as I zoom in is on: the view leans over as the wheel brings it down, and rights itself going out. | Tilt switch on | crates/app/src/clusters.rs:811 | 102 | how it behaves | Tilt on zoom: on. | how it behaves: manual |
| Tilt as I zoom in is off: the wheel keeps the angle you left the view at. | Tilt switch off | crates/app/src/clusters.rs:811 | 73 | how it behaves | Tilt on zoom: off. | nothing |

## crates/app/src/model.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| Nothing was picked: a value is still being typed. Press Enter to set it or Esc to let it go, then click. | Pick while typing | crates/app/src/model.rs:565 | 104 | what to do | Value still being typed. Enter or Esc first. | nothing |
| The level was not added: its fields were let go. | Level form cancelled | crates/app/src/model.rs:582 | 48 | nothing changed | Level not added. | nothing |
| The item was not added: its fields were let go. | Item form cancelled | crates/app/src/model.rs:583 | 47 | nothing changed | Item not added. | nothing |
| The item keeps its name: the new one was let go. | Rename cancelled | crates/app/src/model.rs:584 | 48 | nothing changed | Name kept. | nothing |
| The shape is as it was: what was typed was let go. | Shape edit cancelled | crates/app/src/model.rs:585 | 50 | nothing changed | Shape unchanged. | nothing |
| The shape was not kept: its name was let go. | Shape save cancelled | crates/app/src/model.rs:586 | 44 | nothing changed | Shape not saved. | nothing |
| The cost line was not added: its fields were let go. | Cost line form cancelled | crates/app/src/model.rs:587 | 52 | nothing changed | Line not added. | nothing |
| The drawing was not added: its file was let go. | Drawing form cancelled | crates/app/src/model.rs:588 | 47 | nothing changed | Drawing not added. | nothing |
| Nothing was brought in: the file's name was let go. | Import form cancelled | crates/app/src/model.rs:589 | 51 | nothing changed | Nothing imported. | nothing |
| What was being typed was let go, and nothing was changed. | Typing cancelled | crates/app/src/model.rs:593 | 57 | nothing changed | Nothing changed. | nothing |
| Only the item is on the bench. Back to the house (Esc) to pick anything else. | Bench pick | crates/app/src/model.rs:603 | 77 | why | Bench holds only the item. Esc to go back. | nothing |
| {called} was not marked {}: its question was left unanswered, and nothing was changed. | Question left unanswered | crates/app/src/model.rs:611 | 92 | thing, status | {thing} not marked {status}. Nothing changed. | nothing |
| Took {path} out of what is selected. {} | Selection narrowed | crates/app/src/model.rs:637 | 47 | path, remaining | {path} deselected. {x} | nothing |
| Took {path} out of what is selected. {} | Selection narrowed | crates/app/src/model.rs:640 | 47 | path, remaining | {path} deselected. {x} | nothing |
| {n} things are selected. | Selection count | crates/app/src/model.rs:663 | 29 | count | {n} selected. | nothing |
| not solved{}: its planes could not be worked out{}: worked out, with a note | Roof plane figure fault | crates/app/src/model.rs:1082 | 87 | plane | {plane}: planes not worked out. | nothing |
| comes to,extension:the line has no pricethe line has no quantity | Line with no quantity | crates/app/src/model.rs:1093 | 64 | reason | No quantity. | nothing |
| Scan {scan}, cut {} above the floor: {} 0 in | Scan line in a list | crates/app/src/model.rs:1124 | 58 | scan, cut height, text | Scan {scan}, cut {x} above floor: {text} | nothing |
| {thing}, taken from {}{}: {}, page {p} | Source line | crates/app/src/model.rs:1125 | 62 | thing, from where | {thing}, from {source}: {text} | nothing |
| {name}: {} figures are not worked out | Figures not worked out | crates/app/src/model.rs:1146 | 45 | name, count | {name}: {n} figures not worked out. | nothing |
| {}, and {} more for the same reason | More of the same reason | crates/app/src/model.rs:1156 | 47 | text, count | {text}, and {n} more. | nothing |

## crates/app/src/plans.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| the page could not be read: reading it stopped part way. The file may be damaged; print it to a new PDF, or save the picture again, and add it again | PDF page unreadable | crates/app/src/plans.rs:191 | 148 | why; file may be damaged | Page unreadable; file may be damaged. | "print it to a new PDF..." : manual |
| The drawing {path}: its page is read ({})it is a scan: there are no drawn lines on it to snap to{} drawn lines to snap to | Drawing read | crates/app/src/plans.rs:222 | 135 | path, page size, lines to snap to | {path}: page read ({size}). {n} lines to snap to. | nothing |
| The drawing {path}: its page is read ({})it is a scan: there are no drawn lines on it to snap to{} drawn lines to snap to | Drawing is a scan | crates/app/src/plans.rs:222 | 135 | no lines to snap to | Scan: no lines to snap to. | nothing |
| ; {} not read from it: select the drawing to see what1 thing{} things | Drawing partly read | crates/app/src/plans.rs:224 | 81 | how much not read | {n} not read; select the drawing to see. | nothing |
| ; ITS FILE HAS CHANGED since the drawing was made from it | Drawing file changed | crates/app/src/plans.rs:227 | 57 | flag | FILE CHANGED since the drawing was made. | nothing: flag |
| Brought in the scan {name:?} | Scan imported | crates/app/src/plans.rs:239 | 28 | name | Scan "{name}" imported. | nothing |
| No straight line 2 ft long or more shows on its sheet: trace it by eye. | No straight line on sheet | crates/app/src/plans.rs:242 | 71 | none | No straight line 2 ft or more. Trace by eye. | nothing |
| Its sheet shows 1 straight line 2 ft long or more, for the Wall tool to land on. | One straight line | crates/app/src/plans.rs:243 | 80 | 1 | 1 straight line, 2 ft or more, to snap to. | nothing |
| Its sheet shows {n} straight lines 2 ft long or more, for the Wall tool to land on. | Straight lines | crates/app/src/plans.rs:244 | 88 | count | {n} straight lines, 2 ft or more, to snap to. | nothing |
| {path}: its page cannot be shown: {why} | Page cannot be shown | crates/app/src/plans.rs:255 | 44 | path, why | {path}: page can't be shown: {why}. | nothing |
| {} {}. Put it back beside the job, or take this drawing out and lay the file again from where it is nowthe file | Drawing file moved | crates/app/src/plans.rs:280 | 123 | what to do | {file} {state}. Put it back or re-add the drawing. | nothing |
| its page is {} by {} in the file, and the drawing was made at {} by {} | Page size differs from drawing | crates/app/src/plans.rs:286 | 94 | sizes | Page now {x} by {x}; drawing was {x} by {x}. | nothing |
| is there, and this program is not allowed to open it | File not allowed | crates/app/src/plans.rs:302 | 52 | permission | Not allowed to open the file. | nothing |
| add the drawingthis job has no level for it to be a plan of. Add a level first. | Plan with no level | crates/app/src/plans.rs:316 | 79 | reason | No level for a plan. Add one first. | nothing |
| name the plan's file: a PDF, a PNG or a JPEG | Plan file not named | crates/app/src/plans.rs:329 | 44 | what is accepted | Name a PDF, PNG or JPEG. | nothing |
| {file} {}. Name it as it lies from the job's folder, like plans/a-1.pdf | Plan file not found | crates/app/src/plans.rs:335 | 79 | file; how to name | {file} {state}. Use a path from the job folder. | example path: manual |
| the file's name has letters this cannot use | Plan file name has odd letters | crates/app/src/plans.rs:336 | 43 | reason | File name has letters not allowed. | nothing |
| the file laid under the plan on screen | Undo label | crates/app/src/plans.rs:345 | 38 | label | plan added | nothing |
| Added drawing {name:?}. It has no scale yet: click Set scale, then the two ends of one dimension on it.{} | Drawing added; no scale | crates/app/src/plans.rs:349 | 111 | name; no scale yet | Drawing "{name}" added. No scale. | "click Set scale, then the two ends of one dimension": manual |
|  This page of this file was already under this level: there are two of it now. | Page already under the level | crates/app/src/plans.rs:349 | 78 | duplicate | Page already on this level; now two. | nothing |
| cannot find the job's folder: {e} | Job folder missing | crates/app/src/plans.rs:366 | 38 | reason | No job folder: {e} | nothing |
| the plan file's path is not text this program can keep | Path not text | crates/app/src/plans.rs:377 | 54 | reason | Plan path can't be saved. | nothing |
| {} has no scale: set it from one dimension before tracing over it | Drawing has no scale | crates/app/src/plans.rs:404 | 71 | what to do | {drawing} has no scale. Set it first. | "from one dimension before tracing over it": manual |

## crates/app/src/scene.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| click on the floor or the ground, where it is to stand | Item picked, waiting for a click | crates/app/src/scene.rs:2487 | 54 | nothing: it only teaches | Click the floor or ground. |  |
| there is no level to stand it on: add a level first | Item placed with no level | crates/app/src/scene.rs:2488 | 51 | reason | No level. Add one first. | nothing |
| 0 ftset down by hand in the model | Undo label | crates/app/src/scene.rs:2491 | 33 | label | placed by hand | nothing |
| Set one down, but it cannot be drawn or tested for clashes yet: {why}. Select it under Items and measure what is missing; this one will follow. | Item placed but cannot be drawn or tested yet | crates/app/src/scene.rs:2503 | 146 | why; what is missing | Placed. Not drawn or checked for clashes: {why}. | "Select it under Items and measure what is missing": manual |
| Set one down on {level_name}. It is in the same space as {what}. Pick it up to move it: press on it and carry it. Q turns it a quarter. | Item placed, in clash | crates/app/src/scene.rs:2507 | 133 | level, what it clashes with | Placed on {level}. Clashes with {what}. | how to move it and Q turns it: manual |
| Set one down on {level_name}. Pick it up to move it: press on it and carry it. Q turns it a quarter. | Item placed, clear | crates/app/src/scene.rs:2508 | 96 | level | Placed on {level}. | how to move and turn: manual |
| Can't move {name} there: {why} | Move refused | crates/app/src/scene.rs:2575 | 35 | name, why | Can't move {name} there: {why} | nothing |
| {name}: in the same space as {what}. Keep going, or let go and it stands here. | During a drag, in clash | crates/app/src/scene.rs:2583 | 82 | name, what it clashes with | {name}: clashes with {what}. | "Keep going, or let go and it stands here": manual |
| {name}: clear of everything. Let go and it stands here. | During a drag, clear | crates/app/src/scene.rs:2584 | 57 | name | {name}: clear. | nothing |
| Moved {name} {went}. It is in the same space as {what}. | Item moved, in clash | crates/app/src/scene.rs:2598 | 61 | name, how far, what | {name} moved {x}. Clashes with {what}. | nothing |
| Moved {name} {went}. It is clear of everything. | Item moved, clear | crates/app/src/scene.rs:2599 | 51 | name, how far | {name} moved {x}. Clear. | nothing |

## crates/app/src/screen.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| Lettering shown smaller to fit. A larger window brings it back. | Lettering shrunk to fit | crates/app/src/screen.rs:612 | 63 | why | Lettering reduced to fit. | "A larger window brings it back": manual |
| A recovery copy could not be kept beside this job. Save as you go. | Recovery copy cannot be kept | crates/app/src/screen.rs:678 | 66 | consequence | No recovery copy kept. Save as you go. | nothing |
| The lettering is as large as it goes. | Lettering size at limit | crates/app/src/screen.rs:690 | 37 | which end | Lettering at largest. | nothing |
| The lettering is as small as it goes. | Lettering size at limit | crates/app/src/screen.rs:690 | 37 | which end | Lettering at smallest. | nothing |
| No room for larger lettering in a window this size. Make the window larger first. | Lettering cannot grow | crates/app/src/screen.rs:692 | 81 | reason | Window too small for larger lettering. | nothing |
| Lettering set one step {}.largersmaller | Lettering changed | crates/app/src/screen.rs:695 | 45 | direction | Lettering one step {up/down}. | nothing |
| Left it. The job is as it was last saved; the recovered work stays beside it until the job is saved. | Recovered work left | crates/app/src/screen.rs:725 | 100 | job as last saved | Recovered work left. Job as last saved. | "the recovered work stays beside it until the job is saved" |

## crates/app/src/second.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| Draw in the model window. This window is for looking. | Draw attempted in the estimate window | crates/app/src/second.rs:781 | 53 | where to draw | Draw in the model window. | nothing |

## crates/app/src/bench.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| On the bench: {name}, {sizes}. Nothing of the house is drawn here. Type a size on its panel and everything set down from it follows. Back to the house, or Esc, goes back to where you were. | Item opened on the bench | crates/app/src/bench.rs:275 | 191 | name, sizes | Bench: {name}, {sizes}. Edit a size on its panel. | what follows from it; how to go back: manual |
| On the bench: {name}, which cannot be drawn yet: {why}. Type what is missing on its panel. Back to the house, or Esc, goes back to where you were. | Item on the bench cannot be drawn | crates/app/src/bench.rs:282 | 151 | name, why; what is missing | Bench: {name}, can't be drawn: {why}. | nothing |

## crates/app/src/trades.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| All: every switch as the job opens. | View switch hint: All | crates/app/src/trades.rs:28 | 35 | what All does | All: every switch as opened. | nothing |
| All: every switch as it was before a trade was pressed. | View switch hint: All after a trade | crates/app/src/trades.rs:28 | 55 | what All does | All: every switch as before the trade. | nothing |
| Foundation: the ground taken away, the footings and foundation walls solid and the house above them shown as glass, sizes on. | Foundation view hint | crates/app/src/trades.rs:62 | 125 | what is shown | Foundation: footings and walls solid, rest glass. | nothing |
| Framing: the walls as their frames, with the joists, rafters, beams and posts, the rest of the house shown as glass, sizes on. | Framing view hint | crates/app/src/trades.rs:72 | 126 | what is shown | Framing: frames, joists, rafters, beams, posts; rest glass. | nothing |
| Outside: the house as it will be built. | Outside view hint | crates/app/src/trades.rs:75 | 39 | what is shown | Outside: house as built. |  |
| {trade}: the rest of the house shown as glass, sizes on. | Trade view hint | crates/app/src/trades.rs:83 | 57 | trade | {trade}: rest of house glass. | nothing |
| Inside: the roof off and the level looked into, with its finishes. | Inside view hint | crates/app/src/trades.rs:88 | 66 | what is shown | Inside: roof off, finishes shown. | nothing |

## crates/app/src/panels.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| The rest is under What was said. | Message strip, long message cut | crates/app/src/panels.rs:311 | 32 | where the rest is | More in Messages. | nothing |
| Work from {} was kept beside this job and never saved. Take it, or leave it and keep the job as it was last saved. | Recovered work offered at open | crates/app/src/panels.rs:456 | 120 | what it is; choices | Recovered work found. Take it, or keep job as last saved. | nothing |
| Looking straight down, north up.North is up. | Plan view label | crates/app/src/panels.rs:757 | 44 | nothing: it only teaches | Plan, north up. |  |
| out to the walls' center lines | Area basis label | crates/app/src/panels.rs:797 | 30 | what a figure is measured to | to wall center lines | nothing |
| The sun card goes no later than 6:00 pm. | Sun hour limit | crates/app/src/panels.rs:804 | 40 | rule | Sun card ends at 6:00 pm. | nothing |
| The sun card goes no earlier than 6:00 am. | Sun hour limit | crates/app/src/panels.rs:805 | 42 | rule | Sun card starts at 6:00 am. | nothing |
| The sun stands {:.0} degrees high, in the {point}. | Sun card | crates/app/src/panels.rs:827 | 54 | height, direction | Sun {n} degrees high, {point}. | nothing |
| The sun is below the horizon: no light from it. | Sun card, below horizon | crates/app/src/panels.rs:827 | 47 | no light | Sun below horizon. | nothing |
| Worked for a site {} degrees north: the job holds no site yet. | Sun card, no site | crates/app/src/panels.rs:850 | 68 | latitude assumed | Worked for {n} degrees north; no site in job. | nothing |
| \u{2039}  Back to this job's folder\u{2039}  Up to the folder above\u{2039}  Back to {} | Picker back link | crates/app/src/panels.rs:984 | 99 | where | Back to job folder | nothing |
| \u{2039}  Back to this job's folder\u{2039}  Up to the folder above\u{2039}  Back to {} | Picker up link | crates/app/src/panels.rs:984 | 99 | where | Up one folder | nothing |
| Picked {stem}: it has {n} pages. Pick the page to trace over from the list. | Import picker: multi-page PDF | crates/app/src/panels.rs:1033 | 82 | name; pages; what to pick | {stem}: {n} pages. Pick one. |  |
| Picked {stem}. Enter brings it in. | Import picker: file picked | crates/app/src/panels.rs:1037 | 36 | name | {stem} picked. Press Enter. |  |
| No {what} here. Look in a folder{}., or go back | Import picker: nothing found | crates/app/src/panels.rs:1043 | 55 | what; where | No {what} here. | nothing |
| More than fit in this list: type the start of the name, or go into a folder. | Import picker: list too long | crates/app/src/panels.rs:1046 | 76 | what to do | List is long. Type the start of the name. | nothing |
| {more}Enter brings it in. Esc cancels. | Import picker: ready | crates/app/src/panels.rs:1082 | 40 | how | {more} Enter to import, Esc to cancel. |  |
| {stem} has {n} pages. Pick the one to trace over. | Import picker: pages | crates/app/src/panels.rs:1096 | 56 | name; count | {stem}: {n} pages. Pick one. |  |
| More pages than fit in this list: type the page's number after the comma in the field below, then Enter. | Import picker: many pages | crates/app/src/panels.rs:1108 | 104 | how to pick | Too many pages to list. Type the number after the comma. | nothing |
| Pick the plan (a PDF or a picture of it), or drop it on this window. | Import plan prompt | crates/app/src/panels.rs:1113 | 68 | what is accepted | Pick the plan: PDF or picture. Or drop it here. | nothing |
| Click the price list (a table or a workbook) to bring it in, or drop it on this window. | Import price list prompt | crates/app/src/panels.rs:1124 | 87 | what is accepted | Pick the price list: table or workbook. | "or drop it on this window" |
| Click the model to bring it in, or drop it on this window. | Import model prompt | crates/app/src/panels.rs:1125 | 58 | what is accepted | Pick the model. | nothing |
| Click the maker's sheet (a PDF) to make it an item to place, or drop it on this window. | Import maker's sheet prompt | crates/app/src/panels.rs:1126 | 87 | what it becomes | Pick the maker's sheet (PDF) to make an item. | nothing |
| Click the scan of the house to bring it in, or drop it on this window. It is laid under the plan on show, to trace over. | Import scan prompt | crates/app/src/panels.rs:1127 | 120 | where it goes | Pick the scan. It lies under the plan. | nothing |
| Click it (a table or a workbook) to bring it in, or drop it on this window. | Import table prompt | crates/app/src/panels.rs:1128 | 75 | what is accepted | Pick the table or workbook. | nothing |
| A supplier's name can follow a comma.  | Import hint | crates/app/src/panels.rs:1153 | 38 | supplier's name after a comma | Supplier after a comma. | nothing |
| If its name does not say what it is, say after a comma: fixture, equipment or furnishing.  | Import hint | crates/app/src/panels.rs:1154 | 90 | kind after comma | Kind after a comma: fixture, equipment or furnishing. | nothing |
| Add a levelPress Levels at the lower right, then Add level. Type its name, the elevation of its floor, and floor-to-floor. | First-job step: add a level | crates/app/src/panels.rs:1229 | 122 | how | Add a level: name, floor elevation, floor-to-floor. | where the Levels button is: the panel |
| Add a drawing (optional: walls are drawn)Add a drawing and set its scale | First-job step title | crates/app/src/panels.rs:1235 | 72 | title | Add a plan (optional) and set scale | nothing |
| In the job's menu press Bring in, then Add drawing, and pick the plan from the list (PDF, PNG or JPEG), or drop the file on this window. | First-job step: add drawing | crates/app/src/panels.rs:1236 | 136 | how | Add a plan: PDF, PNG or JPEG. | menu path |
| Press Layers, then Set scale, then click the two ends of one dimension on the drawing, and type the dimension. | First-job step: set scale | crates/app/src/panels.rs:1236 | 110 | how | Set scale: click two ends of a known dimension, type it. | Layers button |
| Draw the wallsClick Wall in the bar at the bottom, or press 1. Type its thickness and height, then click each corner. | First-job step: walls | crates/app/src/panels.rs:1238 | 117 | how | Wall: type thickness and height, click corners. | key 1 |
| A door is in; no window yet. Click Window, then click the place on a wall. | First-job step: door/window | crates/app/src/panels.rs:1243 | 74 | state; what next | Door in. Add a window. | nothing |
| A window is in; no door yet. Click Door, then click the place on a wall. | First-job step: door/window | crates/app/src/panels.rs:1244 | 72 | state; what next | Window in. Add a door. | nothing |
| Click Door or Window, then click the place on a wall. | First-job step: door/window | crates/app/src/panels.rs:1245 | 53 | what to do | Add a door or window on a wall. | nothing |
| Add the floor and name the rooms | First-job step title | crates/app/src/panels.rs:1248 | 32 | title | Floor and rooms | nothing |
| Click Room, click inside a room, and type its name. | First-job step: room | crates/app/src/panels.rs:1248 | 51 | how | Room: click inside, type a name. | nothing |
| Click Floor, then anywhere on the level. Then Room, for each room. | First-job step: floor | crates/app/src/panels.rs:1248 | 66 | how | Floor: click the level. Then Room for each. | nothing |
| Add the roofClick Roof. Type its pitch and eave height, then click each corner of its outline and the first again. | First-job step: roof | crates/app/src/panels.rs:1249 | 114 | how | Roof: pitch, eave height, then corners. | nothing |
| Run the ducts, pipes and wiring | First-job step title | crates/app/src/panels.rs:1250 | 31 | title | Ducts, pipes, wiring | nothing |
| Click Duct, Pipe, Conduit or Cable, then click along its run. Equipment and Fixture stand where you click. | First-job step: trades | crates/app/src/panels.rs:1250 | 106 | how | Duct, Pipe, Conduit or Cable: click along the run. | nothing |
| Price itCost lines are on, with no price yet. On the sheet's Estimate tab click a line's unit cost and type it; or click the thing here and press U. Bring in, Price list brings a supplier's prices.In the job's menu, under Bring in, Starter assemblies gives the job a set to price with. Then click a wall or a roof plane, Assembly, and pick one; or Allowance for a price per SF. The sheet window shows the estimate. | First-job step: price | crates/app/src/panels.rs:1251 | 414 | how | Lines have no price. Type unit costs on the Estimate tab. | U key; where price lists come from: manual |
| Price itCost lines are on, with no price yet. On the sheet's Estimate tab click a line's unit cost and type it; or click the thing here and press U. Bring in, Price list brings a supplier's prices.In the job's menu, under Bring in, Starter assemblies gives the job a set to price with. Then click a wall or a roof plane, Assembly, and pick one; or Allowance for a price per SF. The sheet window shows the estimate. | First-job step: assemblies | crates/app/src/panels.rs:1251 | 414 | how | Import starter assemblies, then Assembly on a wall or roof. | Allowance for a price per SF; sheet window shows the estimate: manual |
| Verify in field{unsure} to verify. The sheet's Verify in field tab lists them by the dollars riding on each. Click one, click a value marked Measure, and type what the tape or laser reads. | First-job step: verify | crates/app/src/panels.rs:1252 | 188 | count; where the list is | {n} to verify. See Verify in field. | "Click one, click a value marked Measure, type the reading": manual |
| Tab or Enter to the next. Enter on the last adds it. Esc cancels. | Form footer | crates/app/src/panels.rs:1333 | 65 | how | Tab or Enter for next. Esc cancels. | nothing |
| Add level: type its name, the elevation of its floor, and floor-to-floor. | Level form hint | crates/app/src/panels.rs:1339 | 73 | what to type | Level: name, floor elevation, floor-to-floor. | nothing |
|  The work inside is tagged when the house is seen through (X) or its frame is shown. | Trade panel note | crates/app/src/panels.rs:1411 | 84 | where work inside is shown | Work inside shows with X-ray or frame on. | nothing |
| Some of it is inside: See through (X) shows it. | Hidden layer note | crates/app/src/panels.rs:1550 | 47 | where it is | Some is inside. See through (X). | nothing |
| its file has changed since it was added | Drawing file changed | crates/app/src/panels.rs:1594 | 39 | flag | File changed since added. | nothing |
| No plan under this level. Bring one in from the job's menu. | No plan under level | crates/app/src/panels.rs:1612 | 59 | where to add | No plan under this level. | "Bring one in from the job's menu" |
| Add drawing: pick the plan from the list, or drop the file on this window. | Add drawing prompt | crates/app/src/panels.rs:1636 | 74 | how | Pick a plan, or drop the file here. | nothing |
| {}: click the file in the list to bring it in, or drop it on this window. | Import prompt | crates/app/src/panels.rs:1659 | 79 | kind | {kind}: pick the file, or drop it here. | nothing |
| Tab or Enter to the next. Enter on the last adds it. Esc cancels. | Form footer | crates/app/src/panels.rs:1742 | 65 | how | Tab or Enter for next. Esc cancels. | nothing |
| New item: type what it is called, its kind (equipment, fixture or furnishing), and its width, depth and height. | New item hint | crates/app/src/panels.rs:1748 | 111 | what to type | Item: name, kind, width, depth, height. | nothing |
| take it in handthis is the bench, where nothing is set down. Back to the house (Esc) first. Change, on the right of its row, puts another item on the bench | Bench note, tool used on bench | crates/app/src/panels.rs:1765 | 155 | why; what Change does | Not on the bench. Esc to go back. | "Change, on the right of its row, puts another item on the bench" |
| {called} in hand: click where one stands. Click it here again to put it away. | Item in hand | crates/app/src/panels.rs:1781 | 77 | name | {item} in hand. Click to place; click again to put away. | nothing |
| No items yet. Bring in the Starter tool chest (the job's menu, Bring in), or make one with New item. | No items | crates/app/src/panels.rs:1819 | 100 | how to get | No items. Import starter items, or New item. | nothing |
| This job has no cabinet boxes to set. Bring the starter tool chest in first (in the job's menu, Bring in, Starter tool chest). Esc cancels. | Cabinet run with no cabinet boxes in job | crates/app/src/panels.rs:1994 | 139 | how | No cabinet boxes. Import starter items first. | nothing |
| Appliances{}   (type one with its brackets) | Cabinet run field hint | crates/app/src/panels.rs:2002 | 49 | nothing: it only teaches | {list}; type with brackets. |  |
| Marks on the planDW dishwasher \u{b7} REF refrigerator \u{b7} RNG range \u{b7} WASH washer \u{b7} DRY dryer; any other name is written as it is | Cabinet code key | crates/app/src/panels.rs:2004 | 159 | codes | DW dishwasher, REF refrigerator, RNG range, WASH washer, DRY dryer; others as typed. | nothing |
| KeyB base \u{b7} SB sink base \u{b7} DB drawer base \u{b7} W wall (width, then height) \u{b7} T tall \u{b7} F filler \u{b7} BLB blind corner \u{b7} LS turning corner \u{b7} the number is the width in inches | Cabinet code key | crates/app/src/panels.rs:2005 | 238 | codes | B base, SB sink base, DB drawer base, W wall, T tall, F filler, BLB blind, LS turning; number is inches. | nothing |
| The walls just laid by the scan's face | Undo label | crates/app/src/panels.rs:2109 | 38 | what | walls laid by scan face | nothing |
| Tab to the next. Enter, then click on the plan. Esc cancels. | Field hint | crates/app/src/panels.rs:2192 | 60 | how | Tab for next. Enter, then click. | nothing |
| Toward the pointer, like 24 ft or 12' 6\". Enter sets it. | Field hint: length | crates/app/src/panels.rs:2193 | 57 | example | Like 24 ft or 12' 6". Enter sets it. | nothing |
| As the drawing says it, like 41' 3\" or 30 ft. Enter sets it. | Field hint: dimension | crates/app/src/panels.rs:2194 | 61 | example | Like 41' 3" or 30 ft. | nothing |
| Like Kitchen. Enter adds the room. | Field hint: room | crates/app/src/panels.rs:2195 | 34 | example | Like Kitchen. Enter adds it. | nothing |
| A box by its code, an appliance by its name in square brackets. Enter sets the run. Esc cancels. | Field hint: run | crates/app/src/panels.rs:2196 | 96 | how | Box code, or appliance in [brackets]. Enter sets the run. | nothing |
| Out is +, like 1' 6\" or -6 in | Field hint | crates/app/src/panels.rs:2344 | 30 | example | Out is +, like 1' 6" or -6 in. | nothing |
| Dollars per SF or LF, like 28 or $28.00 | Field hint: allowance rate | crates/app/src/panels.rs:2345 | 39 | example | $ per SF or LF, like 28. | nothing |
| Dollars for what the line is priced in, like 31.50 | Field hint: unit cost | crates/app/src/panels.rs:2346 | 50 | example | $ per pricing unit, like 31.50. | nothing |
| A figure of the thing, a number, or the two worked together, like face area x 1.10 | Field hint: priced-by | crates/app/src/panels.rs:2347 | 82 | example | A figure, a number, or both: face area x 1.10. | nothing |
| The girth of the piece, like 24 in or 2 ft | Field hint: girth | crates/app/src/panels.rs:2348 | 42 | example | Girth, like 24 in. | nothing |
| How fast your crew does it, like 40 SF/hr or 0.5 hr/EA | Field hint: production rate | crates/app/src/panels.rs:2349 | 54 | example | Crew rate, like 40 SF/hr. | nothing |
| Its number, 1 to 16, like 7 for Thermal and Moisture Protection | Field hint: division | crates/app/src/panels.rs:2350 | 63 | example | Division 1 to 16, like 7. | nothing |
| A material of the job, by name | Field hint: material | crates/app/src/panels.rs:2351 | 30 | how | Material in the job, by name. | nothing |
| A percentage of the job cost, like 12 | Field hint: overhead | crates/app/src/panels.rs:2352 | 37 | example | Percent of job cost, like 12. | nothing |
| A percentage of cost and overhead, like 8 | Field hint: profit | crates/app/src/panels.rs:2353 | 41 | example | Percent of cost plus overhead, like 8. | nothing |
| height above its levelLike bottom 7' 10 3/4\", or same | Field hint: elevation | crates/app/src/panels.rs:2355 | 54 | example | Like bottom 7' 10 3/4", or same. | nothing |
| As the tape or laser reads, or same | Field hint: field reading | crates/app/src/panels.rs:2356 | 35 | how | Tape or laser reading, or same. | nothing |
| A name of its own, like Wall oven, 27 in | Field hint: name | crates/app/src/panels.rs:2359 | 40 | example | Own name, like Wall oven, 27 in. | nothing |
| A name of its own, like vanity with a panel. The item is drawn as it from then on | Field hint: shape name | crates/app/src/panels.rs:2360 | 81 | example | Own name, like vanity with panel. | "The item is drawn as it from then on" |
| A starter shape is not changed: keep it as a new shape first, then change that | Starter shape not editable | crates/app/src/panels.rs:2362 | 78 | what to do first | Starter shape: keep a copy first. | nothing |
| A length in width, depth and height, like height - 6 in or -width / 2 + 2 in | Field hint: shape size | crates/app/src/panels.rs:2364 | 76 | example | Like height - 6 in. | nothing |
| timber, worktop, porcelain, fabric, steel or enamel | Field hint: shape material | crates/app/src/panels.rs:2366 | 51 | list | timber, worktop, porcelain, fabric, steel, enamel. | nothing |
| A comparison, like width >= 30 in, or none for every size | Field hint: condition | crates/app/src/panels.rs:2367 | 57 | example | Like width >= 30 in; or none. | nothing |
| In words, like a 2 in drain and two cables, or nothing | Field hint: in the wall | crates/app/src/panels.rs:2371 | 54 | example | Like 2 in drain, two cables, or nothing. | nothing |
| It is lying on its side: stand it up | Item on its side | crates/app/src/panels.rs:2915 | 36 | state | Lying on its side. Stand it up. | nothing |
| It is lying on its side: stand it up | Item on its side | crates/app/src/panels.rs:2916 | 36 | state | Lying on its side. Stand it up. | nothing |
| Cost line: type what it is, what it is priced by, and its cost type. Enter on the last adds it. | Cost line form hint | crates/app/src/panels.rs:3175 | 95 | how | Cost line: what, priced by, cost type. | nothing |
| Priced by is one of its own figures (below), a formula, or a measure you type, like 60 SF, which is Assumed until it is measured. A cost type is material, subcontract or general; or in-house work with how fast it goes: labor at 40 SF/hr, fabrication, supervision. Tab or Enter to the next; Enter on the last adds the line. Esc cancels. | Cost line form help paragraph | crates/app/src/panels.rs:3204 | 335 | what each field is | Priced by: a figure, formula, or a typed measure (60 SF, Assumed). Cost type: material, subcontract, general, labor at 40 SF/hr, fabrication, supervision. | nothing: it only teaches; manual |
| This job has no materials yet. Bring in, Price list brings a supplier's, each with its price. | No materials | crates/app/src/panels.rs:3234 | 93 | where from | No materials. Import a price list. | nothing |
| {pick}: Enter makes it of this. | Material pick | crates/app/src/panels.rs:3240 | 33 | which | {pick}: Enter to use it. | nothing |
| Click one to change to it. Lines the two share keep their prices; the rest of the old one's come off. | Assembly pick, swap | crates/app/src/panels.rs:3254 | 101 | what carries over | Same-line prices carry; the rest come off. | nothing |
| Click one. Its cost lines go on, each to be priced on the sheet. | Assembly pick | crates/app/src/panels.rs:3254 | 64 | what happens | Click one. Lines come on, unpriced. | nothing |
| Rename: type what the item is called. Enter sets it. | Rename item hint | crates/app/src/panels.rs:3352 | 52 | how | Item name. Enter sets it. | nothing |
| Took the item {called:?} out of the job. Undo brings it back. | Item deleted | crates/app/src/panels.rs:3361 | 59 | name | Item "{name}" deleted. | "Undo brings it back": Undo |
| Each of it set down takes the lines of {a:?}. | Assembly on item | crates/app/src/panels.rs:3377 | 48 | assembly | Each placed gets lines of {a}. | nothing |
| Not priced: what is set down from it is in no line and no total until it is priced as an assembly. | Item has no assembly: not priced | crates/app/src/panels.rs:3378 | 98 | what is left out of every line and total | Not priced: no assembly, in no line or total. | nothing: states what is left out |
| This job has no assembly that goes on this kind of thing. In the job's menu, under Bring in, Starter assemblies brings in a set. | No assembly for item kind | crates/app/src/panels.rs:3393 | 128 | where to get | No assembly for this. Import starter assemblies. | nothing |
| Click one: each of this item set down takes its lines. | Assembly pick for item | crates/app/src/panels.rs:3395 | 54 | what happens | Click one. Each placed takes its lines. | nothing |
| Click one. Every one of this item already placed is drawn that way, inside the box of its sizes. | Shape pick for item | crates/app/src/panels.rs:3425 | 96 | what happens | Click one. All placed items change. | "inside the box of its sizes" |
| {called} is drawn as {name}, the job's own shape, wherever one stands. | Item drawn as job shape | crates/app/src/panels.rs:3445 | 72 | item, shape | {item} drawn as {shape}, job's shape. | nothing |
| {called} is drawn as a {name}, wherever one stands. | Item drawn as a shape | crates/app/src/panels.rs:3446 | 53 | item, shape | {item} drawn as {shape}. | nothing |
| {called} is drawn as its name says, wherever one stands. | Item drawn by name | crates/app/src/panels.rs:3447 | 56 | item | {item} drawn by its name. | nothing |
| Which trade's item it is: where it is listed, and in a tool chest written out. | Trade pick help | crates/app/src/panels.rs:3464 | 78 | what it affects | Trade: where it is listed, and in the items table. | nothing |
| {called} is an item of Division {at}. | Item division | crates/app/src/panels.rs:3474 | 41 | item, division | {item}: Division {n}. | nothing |
| It is drawn as a plain box of its sizes: nothing to change here. Under Drawn as, below, a shape can be picked for it. | Item drawn as plain box | crates/app/src/panels.rs:3496 | 117 | nothing to change | Plain box of its sizes. Pick a shape below. | nothing |
| Keep as a new shape: type what it is called. The item is drawn as the copy, and the copy is the job's own to change. Enter sets it. | Shape keep hint | crates/app/src/panels.rs:3532 | 131 | what happens | Name the copy. Enter sets it. | "The item is drawn as the copy" |
| A starter shape is kept as the job's own before it is changed: its figures are shown here and not typed. | Starter shape rule | crates/app/src/panels.rs:3537 | 104 | why locked | Starter shape: copy it to change. | nothing |
| Click a block to outline it on the bench and read its figures. | Shape block hint | crates/app/src/panels.rs:3544 | 62 | how | Click a block to outline it. | nothing |
| In the wall: type what runs inside it, in words, like a 2 in drain and two cables, or nothing. Enter sets it. | In-wall field hint | crates/app/src/panels.rs:3598 | 109 | example | What runs in the wall: 2 in drain, two cables, or nothing. | nothing |
| No scale yet. Click Set scale, then the two ends of one dimension on it. Nothing is traced over this drawing until then. | Drawing with no scale | crates/app/src/panels.rs:3621 | 120 | how; nothing traced until set | No scale. Set it before tracing. | "click Set scale, then two ends": manual |
| Its page cannot be shown: {why} | Drawing page cannot be shown | crates/app/src/panels.rs:3632 | 34 | why | Page can't be shown: {why}. | nothing |
| The file has changed since this drawing was added. What was traced over it may no longer lie on it. | Drawing file changed | crates/app/src/panels.rs:3636 | 99 | flag; traces may not lie on it | File changed since added. Traces may be off. | nothing: flag |
| Nothing on it to snap to.1 straight line to snap to.{n} straight lines to snap to. | Drawing snap lines | crates/app/src/panels.rs:3638 | 87 | count | {n} straight lines to snap to. | nothing |
| Nothing is drawn yet. Next steps, at the top left, says where to start. | Empty job, summary panel | crates/app/src/panels.rs:3776 | 71 | where to start | Nothing drawn. See Next. | nothing |
| No surface total: {} of {} planes have no area. | Surface total incomplete | crates/app/src/panels.rs:3879 | 59 | planes lacking area | No total: {n} of {n} planes have no area. | nothing: states what is left out |
| joined lengthjoined lengthseach is runs joined end to end, through fittings | Run description | crates/app/src/panels.rs:3947 | 75 | how runs are built | runs joined end to end, through fittings | nothing |
| join with no fittingjoins with no fittinga run meets another along its length | Run description | crates/app/src/panels.rs:3949 | 77 | how runs meet | a run meets another along its length | nothing |
| Work (Existing, To demolish, New work) and Delete act on all that are selected. Every other button acts on this one only. Esc lets go of them all. | Multi-select panel | crates/app/src/panels.rs:3989 | 146 | what buttons do | Work and Delete act on all selected. Others, on one. | Esc: manual |
| Parts two rooms where no wall stands. It is not built and not priced. | Room line, not built and not priced | crates/app/src/panels.rs:3992 | 69 | states what is left out | Not built, not priced. | nothing: states what is left out |
| the line \"Priced on its cost line, below. | Price source | crates/app/src/panels.rs:4150 | 42 | where priced | Priced on its cost line. | nothing |
| pricequote: Not typed here: it is what the price list says. To change it, bring in a price list with the new price (Bring in, Price list). | Price not typed here | crates/app/src/panels.rs:4189 | 138 | why; where to change | Price comes from the price list. | "bring in a price list with the new price": manual |

## crates/app/src/sheet.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| no figuretoo small to say in {} ({n} planes) | Roof planes too small to give a figure | crates/app/src/sheet.rs:322 | 55 | count | Too small to say in {unit} ({n} planes). | nothing |
| no total{} of {n} have no figure | Roof planes with no figure | crates/app/src/sheet.rs:323 | 43 | count | {n} of {n} have no figure. | nothing |
| This job has no levels: no walls or floors are entered. | Takeoff table, no levels | crates/app/src/sheet.rs:464 | 55 | reason | No levels. No walls or floors. | nothing |
| No walls, floors or rooms are drawn on this level. | Takeoff table empty for level | crates/app/src/sheet.rs:476 | 50 | reason | Nothing drawn on this level. | nothing |
| Footings, {}: their length, and their concrete | Footing table heading | crates/app/src/sheet.rs:526 | 52 | what is counted | Footings, {x}: length and concrete. | nothing |
| Set down on {level_name}: {said} | Placed item note | crates/app/src/sheet.rs:596 | 30 | level, said | Placed on {level}: {said} | nothing |
| Clashes could not be worked out: {why} | Clash list failure | crates/app/src/sheet.rs:617 | 41 | why | Clashes not worked out: {why}. | nothing |
| Clashes have not been worked out. | Clash list not run | crates/app/src/sheet.rs:618 | 33 | state | Clashes not run. | nothing |
| {field} to verify in the field | Clash header | crates/app/src/sheet.rs:633 | 31 | count | {n} to verify | nothing |
| Where: room; east, north, up | Clash row key | crates/app/src/sheet.rs:641 | 28 | how Where reads | Where: room; east, north, up. |  |
| Nothing is in the same space as anything else: {} things tested. | No clashes | crates/app/src/sheet.rs:668 | 70 | things tested | No clashes in {n} items. | nothing |
| Set against: not clashesSet into it by | Not clashes heading | crates/app/src/sheet.rs:674 | 38 | what these are | Set against: not clashes. | nothing |
| {}  ·  {field} to verify in the field | Clash header with count | crates/app/src/sheet.rs:678 | 44 | count | {n} to verify | nothing |
| Through a wall or a floor: holes to cut | Penetration heading | crates/app/src/sheet.rs:679 | 39 | what these are | Penetrations: holes to cut. | nothing |
| , through {} pieces of the run | Penetration detail | crates/app/src/sheet.rs:695 | 36 | how many pieces | through {n} pieces of the run | nothing |
| Laid in a floor or a wall: no hole to cut | Laid in floor or wall heading | crates/app/src/sheet.rs:707 | 41 | no hole | Laid in floor or wall: no hole. | nothing |
| everything with a shape was; what follows never is | Clash completeness note | crates/app/src/sheet.rs:710 | 50 | what was tested | All shaped items tested; later ones never are. | nothing: states what is left out |
| {n} with no shape; and what follows never is | Clash completeness note | crates/app/src/sheet.rs:711 | 49 | what was not tested | {n} items have no shape; not tested. | nothing: states what is left out |
| Nothing to verify: every value that can be measured is Known, and no clash is a question. | Nothing to verify | crates/app/src/sheet.rs:736 | 89 | state | Nothing to verify: all Known, no clash questions. | nothing |
| {} riding  ·  {} of the estimate, each counted once | Dollars riding on VIF list | crates/app/src/sheet.rs:739 | 63 | dollars, share of estimate | {$} riding, {n}% of estimate. | nothing |
| nothing priced rides on these yet | VIF no priced items | crates/app/src/sheet.rs:740 | 33 | state | Nothing priced rides on these. | nothing |
| {riding}  ·  {} more with no price yet | Dollars riding, some unpriced | crates/app/src/sheet.rs:743 | 44 | dollars; count unpriced | {$} riding; {n} more unpriced. | nothing: states what is left out |
| The clashes are not on this list: they could not be worked out ({why}). | VIF list without clashes | crates/app/src/sheet.rs:781 | 74 | why clashes missing | Clashes not run ({why}). | nothing: states what is left out |
| Try a job two ways and set the layouts side by side. Keep this job as another layout, change either one, and set them side by side: each is a job kept in this job's folder. Rooms are matched by name. Setting side by side writes nothing; keeping a layout writes only the new one. | Layouts introduction | crates/app/src/sheet.rs:792 | 278 | what layouts are | Layouts: save a copy of the job and compare the two side by side. | "each is a job kept in this job's folder; rooms matched by name; writes nothing": manual |
| Keep this as another layout | Button hint | crates/app/src/sheet.rs:794 | 27 | label | Keep as another layout | nothing |
| Set beside another layout | Button hint | crates/app/src/sheet.rs:801 | 25 | label | Compare with a layout | nothing |
| Two other layouts are set beside this one, which is the most. Take one away to set another. | Layouts at limit | crates/app/src/sheet.rs:808 | 91 | rule | Two layouts open. Remove one first. | nothing |
| ITS TITLE (A COPY OF THIS JOB IS KEPT UNDER IT, BESIDE THIS ONE) | Layout title heading | crates/app/src/sheet.rs:819 | 64 | what it does | LAYOUT TITLE (A COPY IS KEPT) | nothing |
| Enter keeps it and sets it beside this job. Esc lets go. | Layout title footer | crates/app/src/sheet.rs:821 | 56 | how | Enter saves. Esc cancels. | nothing |
| Beside this one: {title} | Layout shown | crates/app/src/sheet.rs:830 | 25 | title | Beside this: {title} | nothing |
| PICK THE LAYOUT, FROM THIS JOB'S FOLDER | Layout pick heading | crates/app/src/sheet.rs:847 | 39 | where from | PICK A LAYOUT | nothing |
| PICK THE JOB TO OPEN, FROM THIS JOB'S FOLDER | Job pick heading | crates/app/src/sheet.rs:847 | 44 | where from | PICK A JOB | nothing |
| This job has changes that are not saved: Save first ({}), then pick. | Unsaved job when picking | crates/app/src/sheet.rs:849 | 74 | what to do | Unsaved changes. Save first. | nothing |
| No other job is kept here. Keep this one as another layout, then pick it. | No other job in folder | crates/app/src/sheet.rs:852 | 73 | what to do | No other job here. Save a layout first. | nothing |
| No other layout is set beside this one. Press Keep this as another layout, or Set beside another layout and pick a job. | No layouts set | crates/app/src/sheet.rs:888 | 119 | what to do | No other layout set. | nothing |
| ~ Assumed   ? Unknown   (no mark) Known | Flag legend | crates/app/src/sheet.rs:900 | 39 | Known, Assumed, Unknown | ~ Assumed   ? Unknown   no mark Known | nothing: must keep |
| Flags: {flagged}. A figure a layout has none of reads none; one with no value reads no figure, and its difference is not worked. | Flags line in layouts | crates/app/src/sheet.rs:901 | 127 | flagged; how none and no figure read | Flags: {n}. None = absent; no figure = no value, no difference. | nothing: states what is left out |
| This job and the layouts beside it{} layouts | Layouts table heading | crates/app/src/sheet.rs:902 | 50 | what it is | This job and its layouts | nothing |
| Layouts row / {} / {} / {diff} /  | Layouts row | crates/app/src/sheet.rs:937 | 47 | values | Layouts row | nothing |
| needs bothneeds overhead and profit | Needs overhead and profit | crates/app/src/sheet.rs:976 | 35 | why not shown | needs overhead and profit | nothing |
| {} {} set down and not priced.are | Items placed not priced | crates/app/src/sheet.rs:996 | 45 | count, kind | {n} {kind} placed, not priced. | nothing: states what is left out |
| Nothing in this job has a cost line or an allowance. | Nothing priced | crates/app/src/sheet.rs:1006 | 52 | state | Nothing priced. | nothing |
| ${} of it rests on something assumed | Assumed dollars | crates/app/src/sheet.rs:1029 | 42 | dollars resting on Assumed | {$} Assumed | nothing: must keep |
| Allowances{things}, no cost lines yet | No cost lines yet | crates/app/src/sheet.rs:1065 | 37 | things | {things}: no lines yet. | nothing |
| Allowances{things}, none with a figureno figure | No figure on things | crates/app/src/sheet.rs:1066 | 47 | things | {things}: no figure. | nothing |
| Job costno line with a cost type comes to a figureno figure | No line comes to a figure | crates/app/src/sheet.rs:1071 | 59 | state | No line comes to a figure. | nothing |
| Overheadof the job costof the job cost and overhead | Percent basis | crates/app/src/sheet.rs:1100 | 51 | what the percent is of | % of job cost and overhead | nothing |
| {}{who}: {why}Left out of the job cost:  | Left out heading | crates/app/src/sheet.rs:1148 | 52 | what is left out | Left out of job cost: | nothing: states what is left out |
| and {} more left out of the job cost, each marked on its line below | Left out, more | crates/app/src/sheet.rs:1154 | 73 | count | and {n} more left out, marked on their lines. | nothing: states what is left out |
| switched off, out of every total: {}: {:?} ({}) | Line switched off | crates/app/src/sheet.rs:1158 | 63 | division, line, state | Off, not in totals: {div}: {line} ({state}) | nothing |
| ; 1 line of the job cost is in no division | One line in no division | crates/app/src/sheet.rs:1167 | 42 | count | 1 line in no division. | nothing |
| ; {n} lines of the job cost are in no division | Lines in no division | crates/app/src/sheet.rs:1168 | 51 | count | {n} lines in no division. | nothing |
| By division{with_work} of 16 with work in them{aside} | Divisions with work | crates/app/src/sheet.rs:1170 | 51 | count of 16 | {n} of 16 divisions have work. | nothing |
| In no division: in the job cost, and in none of the sixteen | In no division | crates/app/src/sheet.rs:1199 | 59 | what it means | In no division: in job cost, in none of the 16. | nothing |
| Allowances: carried in the job cost as allowances, in none of the sixteen | Allowances heading | crates/app/src/sheet.rs:1211 | 73 | what it means | Allowances: in job cost, in no division. | nothing |
| The estimate, by item{}, added up from the {} belowitemline | Subtotal from detail | crates/app/src/sheet.rs:1222 | 71 | figure | {$}, from the lines below | nothing |
| Production rate of {} on {} | Production rate label | crates/app/src/sheet.rs:1359 | 39 | rate, on what | Rate {rate} on {thing} | nothing |
| {path}: {line:?} switched {}.off | Labor switched | crates/app/src/sheet.rs:1373 | 40 | path, line, state | {path}: {line} labor {state}. | nothing |
| no cost type: it is in no column and no row of the recap{} (it comes to {}) | Line with no cost type | crates/app/src/sheet.rs:1438 | 87 | what it means | No cost type: in no column or row of the recap. | nothing: states what is left out |
| Labor: labor, fabrication and supervision. Sub, general: subcontract and general conditions. | Cost type key | crates/app/src/sheet.rs:1459 | 92 | definitions | Labor: labor, fabrication, supervision. Sub, general: subcontract, general conditions. | nothing |
| Suppliers, side by side{} lines made of a material | Lines by material | crates/app/src/sheet.rs:1480 | 56 | count | {n} lines of this material | nothing |
| {s} leaves out {who}: {why} | Lens leaves things out | crates/app/src/sheet.rs:1526 | 38 | lens; who; why | {lens} leaves out {who}: {why} | nothing: states what is left out |
| Nothing in this job has an allowance or a cost line. Select something in the model and press B to give it an allowance. | Nothing priced; empty allowance table | crates/app/src/sheet.rs:1538 | 119 | what to do | Nothing priced. Select a thing, press B for an allowance. | nothing |
| Allowance against detail{} items | Table heading | crates/app/src/sheet.rs:1541 | 38 | label | Allowance against detail | nothing |
| ${} of it rests on something assumed | Assumed dollars | crates/app/src/sheet.rs:1592 | 42 | dollars resting on Assumed | {$} Assumed | nothing: must keep |
| Allowancesnothing has an allowance that comes to a figure | Nothing comes to a figure | crates/app/src/sheet.rs:1604 | 57 | state | No allowance has a figure. | nothing |
| Detailnothing has a detail that is whole | No whole detail | crates/app/src/sheet.rs:1605 | 40 | state | No detail is complete. | nothing |
| Like for like: nothing has both an allowance and a whole detail | Like for like | crates/app/src/sheet.rs:1609 | 63 | state | Like for like: none have both. | nothing |
| the detail is ${} {}{pct}overunder | Detail vs allowance | crates/app/src/sheet.rs:1617 | 49 | dollars, percent | Detail {$} {over/under} ({n}%) | nothing |
| Like for like, over the {n} with both: allowances ${}, detail ${}: {said} | Like for like summary | crates/app/src/sheet.rs:1619 | 92 | count; allowance, detail, difference | Like for like, {n} with both: allowance {$}, detail {$}, {diff}. | nothing |
| Not priced at all: {n} that could be ({}) | Not priced at all | crates/app/src/sheet.rs:1627 | 52 | count; which | Not priced: {n} ({list}). | nothing: states what is left out |
| This job has no {} systems. | No systems | crates/app/src/sheet.rs:1638 | 33 | kind | No {kind} systems. | nothing |

## crates/world/src/editing/boxes.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| a name in square brackets is not closed: [{} | Cabinet run typed, bracket not closed | crates/world/src/editing/boxes.rs:47 | 50 | the bad text | Unclosed bracket: [{x} | nothing |
| a pair of square brackets has no name in it | Cabinet run typed, empty brackets | crates/world/src/editing/boxes.rs:51 | 43 | reason | Empty brackets. | nothing |
| {:?} has a square bracket in the middle of it: a name with a space or a comma goes whole in brackets, like [Range, 30 in] | Cabinet run name has a bracket in the middle | crates/world/src/editing/boxes.rs:58 | 125 | the name; example | {name}: bracket inside a name. Use [Range, 30 in]. | nothing |
| a run needs boxes: give their codes, like \"B18 SB36 B24\" | Cabinet run with no boxes | crates/world/src/editing/boxes.rs:87 | 58 | what to give; example | Run needs boxes, like B18 SB36 B24. | nothing |
| a run starts so far along the wall from its first end: that is not less than nothing | Run start negative | crates/world/src/editing/boxes.rs:93 | 84 | rule | Start can't be below zero. | nothing |
| {why}. It has no boxes: bring the starter items in first{why}. It has: {have} | Cabinet code not found, no boxes in job | crates/world/src/editing/boxes.rs:129 | 85 | why; what to do | {why}. No boxes: import starter items first. | nothing |
| {code} is not in the tool chest, and it has no boxes: bring the starter items in first | Cabinet code not in items, no boxes | crates/world/src/editing/boxes.rs:136 | 88 | code | {code} not in items. Import starter items first. | nothing |
| {code} is not in the tool chest. It has: {have} | Cabinet code not in items | crates/world/src/editing/boxes.rs:136 | 51 | code; what it has | {code} not in items. Items: {have}. | nothing |
| wall boxes hang over the counter and base boxes stand under it: set them as two runs | Run mixes wall and base boxes | crates/world/src/editing/boxes.rs:150 | 84 | rule | Wall and base boxes: set as two runs. | nothing |
| the wall boxes of one run hang at one height, and these hang at different heights by their rules: set them as two runs | Wall boxes at different heights | crates/world/src/editing/boxes.rs:155 | 118 | rule | Wall boxes hang at different heights: two runs. | nothing |
| a countertop goes over base boxes, and a run of wall boxes has none | Countertop with no base boxes | crates/world/src/editing/boxes.rs:159 | 67 | rule | Countertop needs base boxes. | nothing |
| a countertop goes over base boxes, and this run has none | Countertop with no base boxes | crates/world/src/editing/boxes.rs:162 | 56 | rule | No base boxes for a countertop. | nothing |
| {called} is to demolish: boxes set against a wall that is coming down would be left standing with nothing behind them. Set the run along a wall that stays | Run along wall to demolish | crates/world/src/editing/boxes.rs:167 | 154 | why; what to do | {wall} is to be demolished. Use a wall that stays. | nothing |
| {} does not have a clear face at {} along it: its face on {} runs clear from {said} | Run past the clear face | crates/world/src/editing/boxes.rs:174 | 103 | wall; where clear | No clear face at {x}; clear from {x}. | nothing |
| a run of {} from {} reaches {} along {}, {} past the corner of {} at {} | Run reaches past corner | crates/world/src/editing/boxes.rs:177 | 113 | run, from, reach, past | Run reaches {x} past the corner of {wall}. | nothing |
| a run of {} from {} crosses {door}, which is in {} from {} to {}: a door is no place for boxes | Run crosses a door | crates/world/src/editing/boxes.rs:180 | 126 | run, door, where | Run crosses {door} ({x} to {x}). | nothing |
| {} {hangs_or_stands} from {} to {} along {} and from {} up to {} high, across {called} ({window}), which is in {} from {} to {} and from {} up to {} high{} | Box across a window | crates/world/src/editing/boxes.rs:191 | 218 | box, where, window, where | {box} crosses {window} ({x} to {x}, {x} up). | nothing |
| : a base box fits under a window only where the sill is at or above its top ({}), and this sill is lower | Base box under a window | crates/world/src/editing/boxes.rs:203 | 110 | rule | Base box under window: sill must clear its top ({x}). | nothing |
| : a wall box does not hang across a window | Wall box across window | crates/world/src/editing/boxes.rs:203 | 42 | rule | Wall box can't cross a window. | nothing |
| : a tall box does not stand in front of a window | Tall box in front of window | crates/world/src/editing/boxes.rs:203 | 48 | rule | Tall box can't stand at a window. | nothing |
| wall boxes hang with their bottoms {} up, {} over a 36 in counter; the maker's catalog decides | Wall box height note | crates/world/src/editing/boxes.rs:237 | 106 | heights; source | Wall boxes hang {x} up, {x} over a 36 in counter. Maker's catalog governs. | nothing |
| {name} would stand in {other_name} ({other_path}){}: set the run clear of it. A run that turns an inside corner starts off the corner by what the other run fills (24 in for base boxes) | Run clashes with another | crates/world/src/editing/boxes.rs:270 | 184 | name, other, what to do | {name} would stand in {other}. Move it clear (24 in off a corner run). | nothing |
| a countertop goes over base boxes, and this run has none | Countertop with no base boxes | crates/world/src/editing/boxes.rs:277 | 56 | rule | No base boxes for a countertop. | nothing |
| a tall box stands in the middle of the base boxes, and a countertop does not go over it: set the countertop by hand | Tall box in base run | crates/world/src/editing/boxes.rs:288 | 115 | rule | Tall box in base run. Set countertop by hand. | nothing |
| {} stands taller than a countertop in the middle of the base boxes, and a countertop does not go over it: set the countertop by hand | Tall box in base run | crates/world/src/editing/boxes.rs:288 | 138 | box; rule | {box} taller than countertop in base run. Set countertop by hand. | nothing |
| a countertop over the base boxes: as long as they are, 25 1/2 in deep (a 1 1/2 in overhang at the front), 1 1/2 in thick, 34 1/2 in up; the maker's catalog decides | Countertop basis note | crates/world/src/editing/boxes.rs:293 | 163 | length, depth, overhang, thickness, height; source | Countertop: run length, 25 1/2 in deep, 1 1/2 in thick, 34 1/2 in up. Maker's catalog governs. | nothing |

## crates/world/src/editing/changes.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| the distance to move by is not a figure | Move distance bad | crates/world/src/editing/changes.rs:31 | 39 | rule | Distance is not a figure. | nothing |
| {path}'s line is not known, so it cannot be moved | Move: line unknown | crates/world/src/editing/changes.rs:42 | 51 | path | {path}: line unknown. Can't move. | nothing |
| {path}'s line is not known, so it cannot be moved | Move: line unknown | crates/world/src/editing/changes.rs:48 | 51 | path | {path}: line unknown. Can't move. | nothing |
| where {path} is is not known, so it cannot be moved | Move: place unknown | crates/world/src/editing/changes.rs:54 | 53 | path | {path}: place unknown. Can't move. | nothing |
| {path}'s line is not known, so it cannot be moved | Move: line unknown | crates/world/src/editing/changes.rs:60 | 51 | path | {path}: line unknown. Can't move. | nothing |
| {path}'s point is not known, so it cannot be moved | Move: point unknown | crates/world/src/editing/changes.rs:66 | 52 | path | {path}: point unknown. Can't move. | nothing |
| {kind:#} is not moved this way; a wall, a run, a fixture, equipment, a fitting, a room or a room line is | Move wrong kind | crates/world/src/editing/changes.rs:72 | 104 | kind; which can | {kind} can't be moved. Walls, runs, fixtures, equipment, fittings, rooms and room lines can. | nothing |
| turning it by {} degrees changes nothing | Turn by nothing | crates/world/src/editing/changes.rs:92 | 46 | rule | Turn of {n} degrees changes nothing. | nothing |
| {kind:#} is not turned this way; a fixture, a piece of equipment or a furnishing is | Turn wrong kind | crates/world/src/editing/changes.rs:95 | 83 | kind | {kind} can't be turned. Fixtures, equipment and furnishings can. | nothing |
| a fitting lies along the run it joins, and is not turned by hand | Turn a fitting | crates/world/src/editing/changes.rs:98 | 64 | rule | A fitting follows its run; not turned. | nothing |
| how far {path} is turned is not known, so it cannot be turned from there | Turn: angle unknown | crates/world/src/editing/changes.rs:100 | 74 | path | {path}: turn unknown. Can't turn. | nothing |
| {} set against it still {}: {}{more}; move or remove {} | Delete refused: things set against it | crates/world/src/editing/changes.rs:136 | 81 | what, how many | {n} still against it: {list}. Move or remove first. | nothing |
| {path} is solved from {}'s footprint and would come back: change the footprint, or remove {} (in the window, Whole roof on the plane's panel picks it) | Delete roof plane refused | crates/world/src/editing/changes.rs:154 | 164 | path; how to remove | {path} comes from {roof}'s footprint. Change the footprint, or remove {roof}. | "in the window, Whole roof on the plane's panel picks it" |
| {path} is the plane {} lie on: remove those first | Delete refused: planes lie on it | crates/world/src/editing/changes.rs:163 | 57 | path | {path}: planes lie on it. Remove them first. | nothing |
| {path} is the type of {}: give {} another type, or remove {}, firstthemthem | Delete type refused | crates/world/src/editing/changes.rs:181 | 95 | path; what uses it | {path} is the type of {n}. Give them another, or remove them first. | nothing |
| {} set down from {path}: take {} out of the job firstone is{} arethem | Delete refused: things set from it | crates/world/src/editing/changes.rs:191 | 89 | path; count | {n} set from {path}. Remove them first. | nothing |
| {path} is what {} {} made of: give {} another material firstarethem | Delete material refused | crates/world/src/editing/changes.rs:199 | 87 | path; what uses | {path} is the material of {n}. Change them first. | nothing |
| {path} is what {} {} priced as: price {} as something else firstarethem | Delete refused: priced as | crates/world/src/editing/changes.rs:208 | 91 | path | {path} prices {n}. Price them otherwise first. | nothing |
| {path} is the assembly of {}: give {} another firstthem | Delete assembly refused | crates/world/src/editing/changes.rs:216 | 69 | path | {path} is the assembly of {n}. Give them another first. | nothing |
| its {} in the price list {} with it: {}; bring {} in again to price it1 price{n} priceswentwentthem | Delete: prices lost | crates/world/src/editing/changes.rs:267 | 128 | what in the price list goes | Its {x} in the price list go with it: {list}. Import again to price. | nothing |
| {path} is {kind:#}, which is not a thing that is built: walls, doors, windows, floors, footings, roofs, runs and things set in place are marked | Mark wrong kind | crates/world/src/editing/changes.rs:293 | 145 | kind; which can | {kind}: not built. Walls, doors, windows, floors, footings, roofs, runs, items can be marked. | nothing |
| {p} carries {}, and {why}. Say which: take its lines off, or keep them priced as work done to it (paint, a patch, taking it down)cost line | Question: delete a thing carrying cost lines | crates/world/src/editing/changes.rs:326 | 152 | what it carries; why; two choices | {p} carries {x}. Take its lines off, or keep them priced? | "as work done to it (paint, a patch, taking it down)" |
| ; its {} kept and priced, as work done to itcost line | Delete: lines kept as work | crates/world/src/editing/changes.rs:346 | 59 | count | {n} kept, priced as work done to it. | nothing |
| ; it carries no cost lines: give it its assembly or its lines again | Delete: no cost lines | crates/world/src/editing/changes.rs:352 | 67 | what to do | No cost lines. Add an assembly. | nothing |
| Is it bearing, and what is in it? Both are on the field list. | Field list question | crates/world/src/editing/changes.rs:378 | 61 | what is on the field list | Bearing? Contents? See field list. | nothing |
| Is it bearing? That is on the field list. | Field list question | crates/world/src/editing/changes.rs:379 | 41 | what is on the field list | Bearing? See field list. | nothing |
| What is in it? That is on the field list. | Field list question | crates/world/src/editing/changes.rs:380 | 41 | what is on the field list | Contents? See field list. | nothing |

## crates/world/src/editing/connections.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {thing} is under no level whose floor height is known | Height unknown | crates/world/src/editing/connections.rs:87 | 54 | thing | {thing}: level floor unknown. | nothing |
| {thing}'s height above its level is not known | Height unknown | crates/world/src/editing/connections.rs:89 | 46 | thing | {thing}: height above level unknown. | nothing |
| how far {thing} is turned is not known | Turn unknown | crates/world/src/editing/connections.rs:90 | 39 | thing | {thing}: turn unknown. | nothing |
| {typed:?} is not an item of the job; `plumbline items <file>` lists them | Item named is not in job | crates/world/src/editing/connections.rs:124 | 71 | name | {item} not in items. | `plumbline items <file>` lists them: the Items list |
| {name}: {why}, so where it connects cannot be worked | Connection cannot be worked | crates/world/src/editing/connections.rs:158 | 57 | name, why | {name}: {why}; connection unknown. | nothing |
| {} [{}] is {} {}'s {} connection (it was {}) | Connection changed | crates/world/src/editing/connections.rs:237 | 80 | which; before | {thing} [{x}]: {conn} connection moved (was {x}). | nothing |
| 1 run now stands off its connection: {} | One run stands off its connection | crates/world/src/editing/connections.rs:277 | 45 | which | 1 run off its connection: {run} | nothing |
| {} runs now stand off their connections: {} | Runs stand off connections | crates/world/src/editing/connections.rs:278 | 55 | count | {n} runs off their connections: {list} | nothing |
| 1 run still stands off its connection: {} | One run still off | crates/world/src/editing/connections.rs:282 | 47 | which | 1 run still off its connection: {run} | nothing |
| {} runs still stand off their connections: {} | Runs still off | crates/world/src/editing/connections.rs:283 | 57 | count | {n} runs still off their connections: {list} | nothing |
| 1 run is now joined to its connection: {} | One run now joined | crates/world/src/editing/connections.rs:287 | 47 | which | 1 run now joined: {run} | nothing |
| {} runs are now joined to their connections: {} | Runs now joined | crates/world/src/editing/connections.rs:288 | 59 | count | {n} runs now joined: {list} | nothing |
| {thing_name} [{thing}]: its {} connection was measured ({}) and stays where it was measured | Connection measured, stays | crates/world/src/editing/connections.rs:434 | 100 | thing, which, value | {thing}: {conn} connection measured ({x}); kept. | nothing |
| {run} does not end at a connection of {thing_name}: its end is {} from the nearest one that is open, the {} connection ({} it). A run is joined where it stands at the connection (its end there, or passing over it), not where it is near: draw its end to the connection | Run does not end at a connection | crates/world/src/editing/connections.rs:582 | 284 | run, thing, how far, which connection | {run} doesn't reach {thing}: {x} from {conn}. Draw its end to the connection. | "A run is joined where it stands...": the rule is in the manual |
| {}: {why}, so where it is cannot be worked yet | Connection place cannot be worked | crates/world/src/editing/connections.rs:693 | 55 | why | {name}: {why}. | nothing |
| {name:?} has no connection called {:?}: it has none yet | No connection called | crates/world/src/editing/connections.rs:727 | 59 | name, which | {name} has no connection {x}. | nothing |
| {name:?} has no connection called {:?}: its connections are {} | No connection called | crates/world/src/editing/connections.rs:729 | 72 | name, which, list | {name}: no connection {x}. Has: {list}. | nothing |
| {value:?} is not something a connection takes: pipe, duct, conduit or power | Connection takes wrong thing | crates/world/src/editing/connections.rs:739 | 74 | value; list | {v}: not pipe, duct, conduit or power. | nothing |
| the {shown_name} connection takes a {} now | Connection kind set | crates/world/src/editing/connections.rs:740 | 44 | name, kind | {conn} connection: {kind}. | nothing |
| {value:?} is not something a pipe carries: cold, hot, waste, vent, storm or gas | Pipe carries wrong thing | crates/world/src/editing/connections.rs:743 | 78 | value; list | {v}: not cold, hot, waste, vent, storm or gas. | nothing |
| the {shown_name} connection carries {} nownothing said | Connection carries set | crates/world/src/editing/connections.rs:744 | 56 | name, carries | {conn} connection carries {x}. | nothing |
| {value:?} is not a way a connection goes: in, out or both | Direction wrong | crates/world/src/editing/connections.rs:747 | 56 | value; list | {v}: not in, out or both. | nothing |
| the {shown_name} connection goes {} now | Direction set | crates/world/src/editing/connections.rs:748 | 41 | name, direction | {conn} connection goes {x}. | nothing |
| the {shown_name} connection's {} is {value} now | Connection field set | crates/world/src/editing/connections.rs:757 | 50 | name, field, value | {conn} connection {field}: {v}. | nothing |
| {value:?} is not a way a connection faces: back, front, left, right, up or down, or none | Facing wrong | crates/world/src/editing/connections.rs:764 | 87 | value; list | {v}: not back, front, left, right, up, down or none. | nothing |
| the {shown_name} connection faces {} now | Facing set | crates/world/src/editing/connections.rs:767 | 42 | name, direction | {conn} connection faces {x}. | nothing |
| the {shown_name} connection says nothing of which way it faces now | Facing cleared | crates/world/src/editing/connections.rs:768 | 62 | name | {conn} connection: no facing. | nothing |
| the {shown_name} connection's size: {why} | Connection size refused | crates/world/src/editing/connections.rs:775 | 40 | name, why | {conn} connection size: {why}. | nothing |
| the {shown_name} connection's size is Assumed: a size on a connection is Known only where somebody measures it on the thing, and a measurement of a connection is not taken here | Connection size set, Assumed | crates/world/src/editing/connections.rs:777 | 172 | name; Known only if measured on the thing | {conn} size Assumed; only a measurement on the item makes it Known. | nothing |
| typed {}; not checked against the maker's sheet | Connection size source | crates/world/src/editing/connections.rs:781 | 53 | typed; not checked | Typed. Not checked against maker's sheet. | nothing |
| the {shown_name} connection's size is {} nownot said | Connection size set | crates/world/src/editing/connections.rs:788 | 54 | name, size | {conn} connection size {x}. | nothing |
| {other:?} is not something a connection has: {} | Connection field wrong | crates/world/src/editing/connections.rs:790 | 52 | field; list | {x}: not a connection field. {list}. | nothing |
| {name:?} has no connection called {:?}{}: it has none: its connections are {} | No connection called | crates/world/src/editing/connections.rs:801 | 93 | name, which | {name}: no connection {x}. | nothing |

## crates/world/src/editing/copies.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {} is a copy of {}{with}; its place is Assumed, and says it was copied | Copy made, place Assumed | crates/world/src/editing/copies.rs:44 | 84 | name, source, with what | {name}: copy of {from}{with}. Place Assumed, copied. | nothing |
| where it is is not known, so it cannot be copied to a new place | Copy: place unknown | crates/world/src/editing/copies.rs:66 | 63 | rule | Place unknown. Can't copy. | nothing |
| its line is not known, so it cannot be copied to a new place | Copy: line unknown | crates/world/src/editing/copies.rs:73 | 60 | rule | Line unknown. Can't copy. | nothing |
| {from_name} is marked {}; the copy is new work | Copy of existing | crates/world/src/editing/copies.rs:124 | 49 | status | {from} is {status}; copy is new work. | nothing |
| what is known to be inside {from_name} is not carried: the copy's inside is not known until it is opened | Copy: contents not carried | crates/world/src/editing/copies.rs:129 | 101 | what is not carried | Contents of {from} not copied; unknown until opened. | nothing |
| a row of no copies makes nothing: say how many | Row of no copies | crates/world/src/editing/copies.rs:145 | 46 | rule | Say how many copies. | nothing |
| {times} copies in a row is more than this makes at once (500) | Too many copies | crates/world/src/editing/copies.rs:148 | 62 | limit | {n} copies is over the limit of 500. | nothing |
| a copy is set down where the thing is: say how far to copy it | Copy needs a distance | crates/world/src/editing/copies.rs:168 | 61 | rule | Say how far to copy. | nothing |
| {from_name} has {dropped} {} made by a run or a model: the copy is joined to nothingconnectionconnections | Copy not joined | crates/world/src/editing/copies.rs:202 | 107 | what was dropped | {from} had {n} {x} from a run or model. Copy joined to nothing. | nothing |
| the copy of {from_name} is joined to nothing: fit it where it meets a run | Copy joined to nothing | crates/world/src/editing/copies.rs:222 | 70 | what to do | Copy of {from} joined to nothing. Fit it to a run. | nothing |
| a door or window of the wall is not there | Opening missing | crates/world/src/editing/copies.rs:247 | 41 | reason | Opening is not there. | nothing |
| a door or window has no place in its wall | Opening has no place | crates/world/src/editing/copies.rs:250 | 41 | reason | Opening has no place in its wall. | nothing |
| {from_name} is a {} in a wall: it is copied with its wall, or moved to another wall; to put one more in a wall, make it there | Copy of opening | crates/world/src/editing/copies.rs:263 | 128 | what to do | {from} is a {kind} in a wall. Copy the wall, or move it. | "to put one more in a wall, make it there" |
| {from_name} is a fitting, made where runs meet: copy the runs and fit them | Copy of fitting | crates/world/src/editing/copies.rs:264 | 71 | what to do | {from} is a fitting. Copy the runs and fit them. | nothing |
| {other:#} is not copied; a wall, a footing, a run, a fixture, a piece of equipment or a furnishing is | Copy wrong kind | crates/world/src/editing/copies.rs:265 | 100 | which can | {kind} can't be copied. Walls, footings, runs, fixtures, equipment, furnishings can. | nothing |
| {times} {}, each {} farther than the last ({} from the first to the last)copycopies | Row of copies made | crates/world/src/editing/copies.rs:272 | 102 | count, spacing, span | {n} {kind}, {x} apart ({x} first to last). | nothing |

## crates/world/src/editing/floors.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| a floor's outline has at least three corners | Floor outline too few corners | crates/world/src/editing/floors.rs:36 | 44 | rule | Floor needs 3 corners. | nothing |
| no walls enclose an area on {called}: draw the walls round the floor first, or give the floor by its corners | No walls enclose an area | crates/world/src/editing/floors.rs:41 | 108 | level; what to do | No enclosed area on {level}. Draw walls first, or give corners. | nothing |
| the walls on {called} enclose {} inside the floor's outline, and a floor here has no hole yet: give the floor by its corners, round {} | Floor has a hole | crates/world/src/editing/floors.rs:44 | 146 | level; area; what to do | Walls on {level} enclose {x} inside; floor has no hole. Give corners. | nothing |
| the walls on {called} enclose {} apart from this one, and this floor is the largest only: each of the others is a floor of its own, given by its cornersanother outline{} other outlines | Several enclosures | crates/world/src/editing/floors.rs:50 | 196 | level; area | Walls on {level} enclose {x} more. This floor is the largest; give each other by corners. | nothing |
| the outline of the walls on {called} ({}) | Floor outline basis | crates/world/src/editing/floors.rs:52 | 47 | what it is | outline of walls on {level} ({x}) | nothing |
| {there} is already on this outline on {called}: a second floor there would be counted twice | Floor duplicate | crates/world/src/editing/floors.rs:63 | 92 | where | Floor already there on {level}: would count twice. | nothing |
| {path}: its end at {},{} meets no wall and no room line: it parts nothing until it does | Room line meets no wall | crates/world/src/editing/floors.rs:115 | 101 | path, where | {path}: end meets no wall or room line. Parts nothing. | nothing |

## crates/world/src/editing/history.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| the step cannot be taken back: the job as it was does not load ({why}) | Undo not possible | crates/world/src/editing/history.rs:80 | 73 | why | Can't undo: earlier job doesn't load ({why}). | nothing |

## crates/world/src/editing/find.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| type a name, or a word of onenothing in the job is called {:?}, and no line of the estimate has it | Search no match | crates/world/src/editing/find.rs:53 | 102 | text | Nothing called {text}. | nothing |

## crates/world/src/editing/items.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| an item needs a name: what the thing is called | Item with no name | crates/world/src/editing/items.rs:12 | 46 | rule | Item needs a name. | nothing |
| Division {} {}the division their assembly gives them | Division note | crates/world/src/editing/items.rs:72 | 64 | where division comes from | Division from its assembly. | nothing |
| {:?} goes on {}, and an item of this kind is {}a {} or  | Item kind wrong for assembly | crates/world/src/editing/items.rs:176 | 77 | name, assembly | {item} goes on {x}; this item is {kind}. | nothing |
| {typed:?} names {} assemblies ({}); use the path | Assembly name ambiguous | crates/world/src/editing/items.rs:180 | 59 | name, count | {typed}: {n} assemblies. Use the path. | nothing |
| {name} is priced as {typed:?}, and this job has no such assembly that goes on it: the {} is set down and not priced | Item priced as a missing assembly | crates/world/src/editing/items.rs:229 | 122 | item; assembly; not priced | {item}: no assembly {typed} for it. Placed, not priced. | nothing: states what is left out |
| {is}; nothing changes, and none is set down yet | Item unchanged, none placed | crates/world/src/editing/items.rs:267 | 51 | state | Unchanged. None placed. | nothing |
| {is}; nothing changes, and the 1 set down from it keeps it | Item unchanged, 1 placed | crates/world/src/editing/items.rs:268 | 62 | state | Unchanged; 1 placed keeps it. | nothing |
| {is}; nothing changes, and the {n} set down from it keep it | Item unchanged, many placed | crates/world/src/editing/items.rs:269 | 68 | count | Unchanged; {n} placed keep it. | nothing |
| {by}; none is set down yet, and each set down after takes it | Item changed, none placed | crates/world/src/editing/items.rs:278 | 64 | state | {by}. None placed yet. | nothing |
| {by}; none of the {} set down from it changed | Item changed, none changed | crates/world/src/editing/items.rs:279 | 55 | count | {by}. None of {n} placed changed. | nothing |
| it was set in a run and carries its own line named for the item | Placed item has line named for the item | crates/world/src/editing/items.rs:342 | 63 | reason | Set in a run; has its own line. | nothing |
| {} items are called {:?}: {}; give the one to set down by its number{name} ({path}) | Item name ambiguous | crates/world/src/editing/items.rs:461 | 103 | count, name, list | {n} items called {name}: {list}. Use its number. | nothing |
| {item} is not an item: an item is made from a maker's sheet, or entered by its sizes | Not an item | crates/world/src/editing/items.rs:471 | 86 | rule | {x} is not an item. | nothing |
| None of the {n} set down is called that. | Rename: none of the placed called that | crates/world/src/editing/items.rs:509 | 45 | count | None of {n} placed are called that. | nothing |
| {m} of the {n} set down are called that too. | Rename: some of the placed called that | crates/world/src/editing/items.rs:510 | 54 | counts | {m} of {n} placed are called that too. | nothing |
|  1 has a name a person gave it and keeps it: {}. | Rename: name kept by a person | crates/world/src/editing/items.rs:514 | 54 | count; which | 1 has its own name: {x}. | nothing |
|  {n} have names a person gave them and keep them: {}. | Rename: names kept by a person | crates/world/src/editing/items.rs:515 | 64 | count; which | {n} have their own names: {list}. | nothing |
| an item needs a name: what the thing is called | Item with no name | crates/world/src/editing/items.rs:535 | 46 | rule | Item needs a name. | nothing |
| another item is called {name:?} already | Item name taken | crates/world/src/editing/items.rs:546 | 39 | name | Another item is called {name}. | nothing |
| typed in the window; not yet checked against its maker's sheet | Item size source | crates/world/src/editing/items.rs:633 | 62 | typed in the window; not checked | Typed in window. Not checked against maker's sheet. | nothing |
| typed at the command line; not yet checked against its maker's sheet | Item size source | crates/world/src/editing/items.rs:649 | 68 | typed on the command line; not checked | Typed at command line. Not checked against maker's sheet. | nothing |
| To make it Known, say how sure and where from: plumbline set <file> \"{name}\" {what} \"{now}\" --status Known --source \"<who measured, or with what>\" | How to make a size Known (command line) | crates/world/src/editing/items.rs:695 | 159 | command to use | Known needs who measured and how: --status Known --source "<who>". | exact command text |
| {name}: {what} {now} is checked: Known, checked on site. | Size checked, Known | crates/world/src/editing/items.rs:697 | 63 | name, what, value; Known, checked on site | {name}: {what} {value} Known, checked on site. | nothing |
| {name}: {what} is {now} already: nothing changed. Typing a size again is not a check. {how_to_know}. | Size typed again, nothing changed | crates/world/src/editing/items.rs:699 | 102 | name, what, value | {name}: {what} already {value}. Retyping is not a check. | "{how_to_know}": the value's panel |
|  Its name still reads {old}: Rename item changes it. | Item name still reads old | crates/world/src/editing/items.rs:708 | 55 | old name | Name still reads {old}. | Rename item: the Items panel |
| To check it, type {now} again on its {what}: that makes it Known, checked on site. | How to check a size | crates/world/src/editing/items.rs:712 | 87 | what; value | To check: type {value} again for {what}. | nothing |
| {name}: {what} is now {now}{note}. Assumed: {}. {follow} {check}{renamed} | Item size set | crates/world/src/editing/items.rs:715 | 88 | name, what, value, Assumed, follow | {name}: {what} {value}. Assumed: {why}. | nothing: carries flag |
| an item has a width, a depth and a height: {other:?} is none of them | Item field wrong | crates/world/src/editing/items.rs:750 | 67 | rule; value | {x}: item has width, depth, height. | nothing |
| {name} has no {what} to be the same as: type the size | Item size absent | crates/world/src/editing/items.rs:770 | 57 | name, what | {name} has no {what} to match. Type the size. | nothing |
| a size is Known where somebody measured it, and a measurement says where it is from: add --source \"<who measured, or with what>\" | Known needs a source | crates/world/src/editing/items.rs:820 | 130 | rule | Known needs a source: --source "<who>". | nothing |
| an item has a width, a depth and a height: {other:?} is none of them | Item field wrong | crates/world/src/editing/items.rs:829 | 67 | rule | {x}: item has width, depth, height. | nothing |
| {item} is not an item of this job: price takes an item's name, like B18 | Price of unknown item | crates/world/src/editing/items.rs:916 | 73 | rule | {item} is not an item here. Use its name, like B18. | nothing |
| {price:?} is a price per {}, and a countertop is priced by the LF of its front edge or by the SF of its top: write it like $80/LF or $62/SF | Countertop price unit wrong | crates/world/src/editing/items.rs:926 | 144 | price; unit; fix | {price} is per {unit}. Countertop is $/LF of edge or $/SF of top. | nothing |
| {thing} cost line {name:?} is made of the item itself, so its price is the item's and not the line's: give it in a price list (plumbline import prices, a row named {name:?}) or in the item table's Unit cost column, and each of it set down takes it | Item line has no own price | crates/world/src/editing/items.rs:936 | 248 | where to enter | {thing} {line}: priced by the item. Enter its price in a price list or the Unit cost column. | command text |

## crates/world/src/editing/join.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {path} is {kind:#}, not a duct, a pipe, a conduit or a cable | Fitting on a non-run | crates/world/src/editing/join.rs:70 | 62 | path, kind | {path} is {kind}, not a run. | nothing |
| {path} is under no level whose floor height is known | Level floor unknown | crates/world/src/editing/join.rs:77 | 54 | path | {path}: level floor unknown. | nothing |
| {path}'s height above its level is not known | Height unknown | crates/world/src/editing/join.rs:81 | 46 | path | {path}: height unknown. | nothing |
| {run}'s line is not known, so it cannot be cut | Cut: line unknown | crates/world/src/editing/join.rs:106 | 49 | run | {run}: line unknown. Can't cut. | nothing |
| {run} runs straight up and down: there is no length along the plan to cut it at | Cut a vertical run | crates/world/src/editing/join.rs:110 | 82 | run | {run} runs straight up. Can't cut along the plan. | nothing |
| {run} has a cost line, {:?}, whose quantity is a typed number ({}): cut in two it would be counted on both pieces. Take the line off or make its quantity a formula first | Cut would count a typed quantity twice | crates/world/src/editing/join.rs:126 | 182 | run, line, quantity; what to do | {run}: line {x} has a typed quantity ({x}); cut, it counts twice. Remove it or use a formula. | nothing |
| {run}'s height above its level is not known, so it cannot be cut | Cut: height unknown | crates/world/src/editing/join.rs:145 | 67 | run | {run}: height unknown. Can't cut. | nothing |
| nothing meets at {place}: a fitting goes where runs meet | Fitting with nothing there | crates/world/src/editing/join.rs:230 | 57 | place | Nothing meets at {place}. | nothing |
| {} joints are both at {place}, {} ft above the floor, and which is meant cannot be said here: put each fitting on before the other run is drawn to that place and  | Two joints at one place | crates/world/src/editing/join.rs:238 | 175 | count, place, height | {n} joints at {place}, {x} up. Fit each before drawing the other run. | nothing |
| {} joints lie over one another at {place}, at {} above the floor: say which with a height and  | Joints over one another | crates/world/src/editing/join.rs:241 | 107 | count, place, height | {n} joints overlap at {place}, {x} up. Give a height. | nothing |
| more than {MOST_SPLITS} runs pass through {place}: that is not one fitting | Too many runs at a place | crates/world/src/editing/join.rs:252 | 70 | limit | More than {n} runs at {place}: not one fitting. | nothing |
| cables meet at {place}: a cable is not joined by a fitting | Cables meet | crates/world/src/editing/join.rs:260 | 59 | place | Cables at {place}: no fitting. | nothing |
| {element} is already the fitting at {place} | Already a fitting | crates/world/src/editing/join.rs:269 | 43 | element, place | {element} is already the fitting at {place}. | nothing |
| {element} is joined at {place} by its connection: a fitting joins runs' ends to each other | Joined by connection | crates/world/src/editing/join.rs:270 | 90 | element, place | {element} joins at {place} by its connection. | nothing |
| only {run} ends at {place}: a fitting joins two, three or four runs' ends | One run at a place | crates/world/src/editing/join.rs:278 | 77 | run, place | Only {run} ends at {place}. Fitting joins 2 to 4 runs. | nothing |
| {} runs' ends meet at {place}: a fitting joins two, three or four | Too many runs | crates/world/src/editing/join.rs:279 | 72 | count, place | {n} runs end at {place}. Fitting joins 2 to 4. | nothing |
| {} and {} leave {place} the same way, one over the other | Two runs leave the same way | crates/world/src/editing/join.rs:305 | 69 | runs, place | {a} and {b} leave {place} the same way. | nothing |
| {} and {} are in line at {place} and the size of one is not known, so this is a coupling or a transition and it cannot be told which: say which, or give the runs their size | Coupling or transition unclear | crates/world/src/editing/join.rs:326 | 185 | runs, place; what to do | {a} and {b} in line at {place}; size unknown. Say which, or give sizes. | nothing |
| what meets at {place} makes a {}, not a {}: {} runs' ends meet there | Fitting kind mismatch | crates/world/src/editing/join.rs:334 | 87 | place, kind, count | {place} makes a {kind}: {n} runs end there. | nothing |
| runs on the systems {} meet at {place}: a fitting is on one system and  | Runs of different systems | crates/world/src/editing/join.rs:340 | 78 | systems, place | Systems {x} meet at {place}. A fitting is on one system. | nothing |
| {}; put where {} meet; which {} is bought is not specified | Fitting not specified | crates/world/src/editing/join.rs:346 | 76 | what it is | {x}. Put where runs meet. Product not specified. | nothing |
| drawn at its run's size; the fitting is not specified | Fitting size | crates/world/src/editing/join.rs:372 | 53 | what | Run's size. Fitting not specified. | nothing |
| a run it joins is drawn on the plan with no sizea run it joins is drawn on the plan with no size | Run size unknown | crates/world/src/editing/join.rs:375 | 96 | what | A run it joins has no size on the plan. | nothing |
| a {:?} has no connection that joins it | No connection joins it | crates/world/src/editing/join.rs:377 | 42 | kind | {kind}: no connection joins it. | nothing |
| degturned to lie along the first run it joins | Fitting turned | crates/world/src/editing/join.rs:397 | 45 | what | Turned along the first run. | nothing |
| two runs of one size meet in line here, which is most often one run drawn in two pieces: a coupling is put only where it is asked for | Runs in line | crates/world/src/editing/join.rs:468 | 133 | what to do | Two runs of one size in line: likely one run. Coupling only if asked. | nothing |
| {thing} is {kind:#}: a run is joined to a fixture or a piece of equipment, and runs to each other by a fitting | Run joined to wrong kind | crates/world/src/editing/join.rs:490 | 111 | thing, kind | {thing} is {kind}. Runs join fixtures or equipment, or each other by fitting. | nothing |
| {thing} is on {on}, a {class} system: a {} is not joined to it (a {} goes on: {}) | Run not for system | crates/world/src/editing/join.rs:500 | 105 | thing, system, what goes | {thing}: {system} system. A {x} doesn't join it ({x} does). | nothing |
| {thing} is under no level whose floor height is known | Level floor unknown | crates/world/src/editing/join.rs:505 | 54 | thing | {thing}: level floor unknown. | nothing |
| {thing}'s height above its level is not known | Height unknown | crates/world/src/editing/join.rs:507 | 46 | thing | {thing}: height unknown. | nothing |
| how far {thing} is turned is not known | Turn unknown | crates/world/src/editing/join.rs:508 | 39 | thing | {thing}: turn unknown. | nothing |
| {thing}'s size is not known, so whether {run} reaches it cannot be told | Size unknown | crates/world/src/editing/join.rs:509 | 75 | thing, run | {thing}: size unknown; can't tell if {run} reaches it. | nothing |
| neither end of {run} is at {thing}: its ends are at ({}, {}) and ({}, {}) | Run ends elsewhere | crates/world/src/editing/join.rs:530 | 101 | run, ends | {run} ends elsewhere: ({x},{x}) and ({x},{x}). | nothing |
| a {:?} has no connection that joins it | No connection joins it | crates/world/src/editing/join.rs:533 | 42 | kind | {kind}: no connection joins it. | nothing |
| {run} ends at the {} connection of {name}: it is joined there already, by where it ends | Run already joined | crates/world/src/editing/join.rs:539 | 98 | run, connection, name | {run} already joined at {conn} of {name}. | nothing |
| {thing} already has a connection where {run} ends | Connection already taken | crates/world/src/editing/join.rs:541 | 53 | thing, run | {thing} already has a connection where {run} ends. | nothing |
| {thing} is {kind:#}: a connection is put on a fixture or a piece of equipment | Connection on wrong kind | crates/world/src/editing/join.rs:599 | 78 | thing, kind | {thing} is {kind}. Connections go on fixtures or equipment. | nothing |
| {path} has two ends: {end} is not one of them | Run end wrong | crates/world/src/editing/join.rs:606 | 50 | path, end | {path} has two ends; {end} is not one. | nothing |
| {thing} is under no level whose floor height is known | Level floor unknown | crates/world/src/editing/join.rs:614 | 54 | thing | {thing}: level floor unknown. | nothing |
| {thing}'s height above its level is not known | Height unknown | crates/world/src/editing/join.rs:616 | 46 | thing | {thing}: height unknown. | nothing |
| how far {thing} is turned is not known | Turn unknown | crates/world/src/editing/join.rs:617 | 39 | thing | {thing}: turn unknown. | nothing |
| a {:?} has no connection that joins it | No connection joins it | crates/world/src/editing/join.rs:627 | 42 | kind | {kind}: no connection joins it. | nothing |
| {thing} already has a connection where {}{} endsthis one is | Connection already there | crates/world/src/editing/join.rs:632 | 72 | thing, where | {thing} already has a connection at {x}. | nothing |
| {}; the file ties it to the end of {path} | File ties it to run end | crates/world/src/editing/join.rs:648 | 49 | description, path | {x}; tied to the end of {path}. | nothing |
| no fixture or equipment of a known size stands at {place} | No item at the place | crates/world/src/editing/join.rs:704 | 58 | place | No item of known size at {place}. | nothing |
| {} runs end and {} things stand at {place}: which is meant cannot be told from a point; they are joined by naming the thing and the run | Several things at the place | crates/world/src/editing/join.rs:705 | 148 | counts, place | {n} runs and {n} items at {place}. Name the item and run. | nothing |

## crates/world/src/editing/measure.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {name} solved again: its {} and the eaves, hips, valleys and ridges between them followplane | Roof solved again | crates/world/src/editing/measure.rs:76 | 100 | name, what follows | {name} re-solved; eaves, hips, valleys, ridges follow. | nothing |
| {gone} is gone, and what was priced on it with it{gone} is gone | Thing gone, with its lines | crates/world/src/editing/measure.rs:78 | 67 | name | {name} deleted, with its priced lines. | nothing |
| {name}: {what} is {}, measured ({was}) | Value measured | crates/world/src/editing/measure.rs:116 | 51 | name, what, value, was | {name}: {what} {value}, Known (was {was}). | nothing: carries flag |
| {name}'s {what} is not one length, so one measurement does not give it; move it to where it is, then say \"same\" | Measure same on a non-length | crates/world/src/editing/measure.rs:118 | 117 | name, what; rule | {name}: {what} isn't one length. Move it, then say "same". | nothing |
| {name}'s {what} is not known, so there is nothing for it to be the same as; measure it | Same without a value | crates/world/src/editing/measure.rs:121 | 90 | name, what | {name}: {what} unknown; measure it. | nothing |
| {name}'s {what} is not known, so there is nothing for it to be the same as | Same without a value | crates/world/src/editing/measure.rs:130 | 78 | name, what | {name}: {what} unknown. Nothing to match. | nothing |
| a measurement says who measured it, or with what; give its source | Measurement needs a source | crates/world/src/editing/measure.rs:164 | 65 | rule | Source needed: who measured, or with what. | nothing |
| {name} is not a run: only a run's height is measured to its bottom, its center or its top | Height basis wrong | crates/world/src/editing/measure.rs:173 | 91 | name; rule | {name} isn't a run. Only runs take bottom, center, top. | nothing |
| {name} no longer meets {}: {} where {} and did not move with it. Measure or move {} too, or the takeoff will count open ends there and the clash list will show them in each other | Moved piece left open ends | crates/world/src/editing/measure.rs:188 | 204 | name, what; consequence | {name} no longer meets {x}: {x} didn't move with it. Measure or move it too. | "or the takeoff will count open ends...": consequence is in the clash and takeoff lists |
| {name} has no entered value to measure | No entered value | crates/world/src/editing/measure.rs:200 | 40 | name | {name}: nothing entered to measure. | nothing |
| {name} has no entered value called {what:?}; it has: {} | No such entered value | crates/world/src/editing/measure.rs:200 | 63 | name, what, list | {name}: no {what}. Has: {list}. | nothing |
| this measurement puts the floor above lower than walls on this level that stand to their own height, so they would run up into the walls above ({why}). Measure those walls' heights first, or hold their tops to the level above, and then measure this | Floor measure conflicts with walls | crates/world/src/editing/measure.rs:207 | 251 | why; what to do | This puts the floor lower than walls above ({why}). Measure those walls first. | nothing |
| a measurement says who measured it, or with what; give its source | Measurement needs a source | crates/world/src/editing/measure.rs:220 | 65 | rule | Source needed: who measured, or with what. | nothing |
| {who} has no cost line to measure a value of | No cost line | crates/world/src/editing/measure.rs:226 | 47 | who | {who}: no cost line to measure. | nothing |
| {who} has no cost line described as {line:?} (it has: {}) | No such cost line | crates/world/src/editing/measure.rs:228 | 66 | who, line, list | {who}: no line {line}. Has: {list}. | nothing |
| {who}'s line {line:?} has no entered value to measure | Line has no entered value | crates/world/src/editing/measure.rs:231 | 56 | who, line | {who} {line}: nothing entered to measure. | nothing |
| {who}'s line {line:?} has no entered value called {name:?}; it has: {named} | Line has no such value | crates/world/src/editing/measure.rs:231 | 79 | who, line, name, list | {who} {line}: no {name}. Has: {list}. | nothing |
| {who}'s {name} on {line:?} is not known, so there is nothing for it to be the same as; measure it | Same without a value | crates/world/src/editing/measure.rs:239 | 102 | who, name, line | {who} {name} on {line}: unknown. Nothing to match. | nothing |
| {who}: {name} on {line:?} is {}, measured ({was}) | Line value measured | crates/world/src/editing/measure.rs:263 | 63 | who, name, line, value, was | {who}: {name} on {line} {value}, Known (was {was}). | nothing: carries flag |
| {what} {typed} for {name}: {why}; move the connection first (change its Up, Back or Across figure), then type the size | Connection size refused | crates/world/src/editing/measure.rs:421 | 126 | what, typed, name, why | {what} {typed} for {name}: {why}. Move the connection first. | nothing |
| {at} is one of it and is now that size | Size set for copies | crates/world/src/editing/measure.rs:426 | 42 | at; size | {at} now {size}. | nothing |
| {name} slopes, and its heights are held to its {}: a measurement to its {} at one end would leave the other end a guess. Measure to its {}, or work the height out and enter that | Sloped height measure refused | crates/world/src/editing/measure.rs:496 | 197 | name, basis; rule | {name} slopes; heights follow {basis}. Measure to {basis}, or enter the height. | nothing |
| {name}'s size is not known, so its center cannot be worked from its {}; give its type a size first, or measure to its center | Center can't be worked | crates/world/src/editing/measure.rs:503 | 132 | name, basis | {name}: size unknown; center can't be worked. Give a size or measure to center. | nothing |
| {name}'s height is now held to its {} (it was held to its {}) | Height basis changed | crates/world/src/editing/measure.rs:505 | 75 | name, new, old | {name} height now held to {new} (was {old}). | nothing |
| \"same\" is said of {name}'s height as it is held, to its {}; leave the line out | Same for height | crates/world/src/editing/measure.rs:509 | 88 | name, basis | "Same" applies to {name}'s height at {basis}. Leave the line out. | nothing |
| only {name}'s height is measured to its bottom, its center or its top | Height basis wrong | crates/world/src/editing/measure.rs:519 | 71 | name | Only {name}'s height takes bottom, center or top. | nothing |
| {name}'s scale is set from two points on the sheet and the dimension between them: tape that dimension on site; if it is as the sheet says, say \"same\"; if it is not, set the scale again from what the tape read | Scale set from two points; how to confirm | crates/world/src/editing/measure.rs:563 | 213 | name; how to confirm | {name}: scale from two sheet points. Tape that dimension; say "same" or reset. | nothing |
| {why}. How an edge of a roof rises is read with a pitch gauge: type it like 7:12, or say \"same\" | Pitch needs a reading | crates/world/src/editing/measure.rs:585 | 100 | why; how | {why}. Read pitch with a gauge: 7:12, or "same". | nothing |
| {name}: {what} is {}:12, measured ({was}) | Pitch measured | crates/world/src/editing/measure.rs:593 | 54 | name, what, rise, was | {name}: {what} {x}:12, Known (was {was}). | nothing: carries flag |
| {} puts the eaves at or below the job's zero, where the lowest floor usually is: if that is not where they are, measure again | Eaves at or below zero | crates/world/src/editing/measure.rs:614 | 131 | value | Eaves at or below zero: {x}. Measure again if not. | nothing |
| pitchit is held on the roof this plane is solved from ({roof_name}), as how its edge {} risesit is held on the roof this plane is solved from ({roof_name}): every plane of that roof has the one eave height | Eave held on roof | crates/world/src/editing/measure.rs:642 | 205 | roof; edge | Held on {roof}, as edge {x} rises. | nothing |
| pitchit is held on the roof this plane is solved from ({roof_name}), as how its edge {} risesit is held on the roof this plane is solved from ({roof_name}): every plane of that roof has the one eave height | Eave held on roof | crates/world/src/editing/measure.rs:642 | 205 | roof | Held on {roof}: all planes share one eave height. | nothing |
| {} stands {} by its own height: that is {} above {above}'s floor now. Measure its height, or hold its top to {above} | Level height conflict | crates/world/src/editing/measure.rs:687 | 136 | level, above, value | {level} stands {x} by its own height: {x} above {above}'s floor. Measure its height, or hold its top to {above}. | nothing |
| the eave height of {} is its own value and did not move with the floor: check it against the walls under it | Eave unmoved with floor | crates/world/src/editing/measure.rs:698 | 113 | level | Eave height of {level} didn't move with the floor. Check against the walls. | nothing |
| the level height is not a length this program can use | Level height bad | crates/world/src/editing/measure.rs:710 | 53 | rule | Level height is not a length. | nothing |
| no floor above was moved: {name}'s own floor is not known | No floor above moved | crates/world/src/editing/measure.rs:712 | 59 | name | No floor above moved: {name}'s floor unknown. | nothing |
| {n}'s floor is not known and was left so | Floor unknown, left | crates/world/src/editing/measure.rs:718 | 45 | n | {n}'s floor unknown; left. | nothing |
| {name}'s floor is at {} ({}) and {next_name}'s floor is Known at {} ({}): that is {} floor to floor, and this measurement says {}. One of the three is wrong, and the program does not pick | Three floor figures disagree | crates/world/src/editing/measure.rs:732 | 222 | floors, heights | {name} floor {x} ({x}), {next} floor {x} ({x}): {x} apart; measure says {x}. One is wrong. | "the program does not pick": rule in manual |
| {next_name}'s floor is Known at {}; this puts it at {}, within an eighth of an inch, and it was left where it is | Floor already near | crates/world/src/editing/measure.rs:742 | 121 | next, value | {next} floor Known at {x}; this is {x}, within 1/8 in. Left. | nothing |
| {next_name}'s floor is now at {}, {}; it was at {} | Next floor moved | crates/world/src/editing/measure.rs:755 | 65 | next, new, old | {next} floor now {x}, {src} (was {x}). | nothing |
| {n}'s floor is Known at {} ({}), and this measurement puts the floor below it at {}: one of them is wrong, and the program does not pick | Floors disagree | crates/world/src/editing/measure.rs:766 | 159 | n, Known value, source, value | {n} floor Known at {x} ({x}); this puts the one below at {x}. One is wrong. | nothing |
| {n}'s floor is Known at {} and was left there, with every floor above it | Floor left | crates/world/src/editing/measure.rs:768 | 83 | n | {n} floor Known at {x}; left, with all above. | nothing |
| {n}'s floor is now at {}; it was at {} | Floor moved | crates/world/src/editing/measure.rs:777 | 55 | n, new, old | {n} floor now {x} (was {x}). | nothing |
| {below_name}'s floor is Known at {} ({}) and its level height is Known at {} ({}): that puts {name}'s floor at {}, and this says {}. One of the three is wrong, and the program does not pick | Three floor figures disagree | crates/world/src/editing/measure.rs:798 | 223 | floors, heights | {below} floor {x}, level height {x}: puts {name} at {x}; this says {x}. One is wrong. | nothing |
| {below_name}'s floor and {name}'s floor ({source}) | Basis text | crates/world/src/editing/measure.rs:811 | 48 | names, source | {below} floor and {name} floor ({source}) | nothing |
| {below_name}'s level height is now {}, {}: the way up from its floor to this one; it was {}not known | Level height set | crates/world/src/editing/measure.rs:814 | 114 | below, height, source, was | {below} level height now {x}, {src} (was {x}). | nothing |
| {name}'s floor ({source}) and {above_name}'s floor | Basis text | crates/world/src/editing/measure.rs:832 | 48 | names, source | {name} floor ({source}) and {above} floor | nothing |
| {name}'s level height is now {}, {}: the way up from this floor to {above_name}'s; it was {}not known | Level height set | crates/world/src/editing/measure.rs:835 | 117 | name, height, source, was | {name} level height now {x}, {src} (was {x}). | nothing |

## crates/world/src/editing/put.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {kind:#} is not a beam, a post or a pad footing | Wrong kind for beam/post/pad | crates/world/src/editing/put.rs:95 | 47 | kind | {kind} isn't a beam, post or pad footing. | nothing |
| lb/ftlbs/ftlb/lflbs/lfplf#/ft#/lf{text:?} is a weight per foot with no unit: write it like \"18 lb/ft\" or \"18 lb/LF\" | Weight per foot without unit | crates/world/src/editing/put.rs:104 | 119 | typed; example | {x}: needs a unit, like 18 lb/LF. | nothing |
| {storey}'s height is not known, so a post has nothing to stand to: say how tall it is with --height | Post with no level height | crates/world/src/editing/put.rs:151 | 99 | storey; what to do | {storey} height unknown. Give post height. | nothing |
| stands to its level's height: nobody said how tall it is (the level's: {}) | Post stands to level height | crates/world/src/editing/put.rs:153 | 80 | nobody said how tall; level's height | Post to level height ({x}); height not given. | nothing |
| stands on its level's floor: no base was given | Post stands on floor | crates/world/src/editing/put.rs:158 | 46 | no base given | Post on floor; no base given. | nothing |
| a pad footing's thickness and top are lengths this program converts | Pad footing size not a length | crates/world/src/editing/put.rs:177 | 67 | rule | Pad thickness and top: not lengths. | nothing |
| {classification:?} is not a kind of system; there are: {} | System kind wrong | crates/world/src/editing/put.rs:194 | 53 | value; list | {x}: not a system. {list}. | nothing |
| {level}'s floor is not above {storey}'s: a wall on {storey} cannot have its top held to it | Wall top held to a floor not above | crates/world/src/editing/put.rs:222 | 91 | level, storey | {level} floor is not above {storey}. Can't hold the wall top to it. | nothing |
| {type_path} is the type of {path}, {kind:#}: {wanted:#} needs a type of its own ({}) | Type missing | crates/world/src/editing/put.rs:265 | 87 | type path, path, kind, wanted | {type} is the type of {path}. {wanted} needs its own type ({x}). | nothing |
| {type_path} was made as {} type: {wanted:#} needs a type of its own ({})a footing'sa wall's | Type made as other | crates/world/src/editing/put.rs:269 | 98 | type, kind, wanted | {type} made as {kind}. {wanted} needs its own. | nothing |
| a footing's depth has to be more than nothing | Footing depth | crates/world/src/editing/put.rs:292 | 45 | rule | Footing depth must be above zero. | nothing |
| {wall} is to demolish: {kind:#} is not set in a wall that is coming down. Mark the wall existing or new first, or draw the new wall it goes in | Opening in a wall to demolish | crates/world/src/editing/put.rs:320 | 144 | wall, kind; what to do | {wall} is to be demolished. Mark it existing or new, or draw the new wall. | nothing |
| {wall}'s line is not known, so a point cannot be placed along it | Point on a wall: line unknown | crates/world/src/editing/put.rs:325 | 66 | wall | {wall}: line unknown. Can't place along it. | nothing |
| the point ({}, {}) falls {} along {wall}, which is {} long: it is not on the wall | Point off the wall length | crates/world/src/editing/put.rs:330 | 107 | point, along, length | Point ({x}, {x}) is {x} along {wall}, which is {x} long. | nothing |
| the point ({}, {}) is {} off the middle of {wall}, which is {} thick: it is not on the wall | Point off the wall | crates/world/src/editing/put.rs:345 | 117 | point, off, thickness | Point ({x}, {x}) is {x} off {wall}, {x} thick. | nothing |
| {kind:#} is not a duct, a pipe, a conduit or a cable | Wrong kind: run | crates/world/src/editing/put.rs:366 | 52 | kind | {kind} isn't a duct, pipe, conduit or cable. | nothing |
| {kind:#} is not a duct, a pipe, a conduit or a cable | Wrong kind: run | crates/world/src/editing/put.rs:388 | 52 | kind | {kind} isn't a duct, pipe, conduit or cable. | nothing |
| {kind:#} is not a fixture, a piece of equipment or a furnishing | Wrong kind: placed thing | crates/world/src/editing/put.rs:417 | 63 | kind | {kind} isn't a fixture, equipment or furnishing. | nothing |
| the thickness is not a length this program converts | Size not a length | crates/world/src/editing/put.rs:455 | 51 | what | Thickness isn't a length. | nothing |
| the thickness is not a length this program converts | Size not a length | crates/world/src/editing/put.rs:473 | 51 | what | Thickness isn't a length. | nothing |
| the width is not a length this program converts | Size not a length | crates/world/src/editing/put.rs:486 | 47 | what | Width isn't a length. | nothing |
| the height is not a length this program converts | Size not a length | crates/world/src/editing/put.rs:486 | 48 | what | Height isn't a length. | nothing |
| the thickness is not a length this program converts | Size not a length | crates/world/src/editing/put.rs:498 | 51 | what | Thickness isn't a length. | nothing |
| the width is not a length this program converts | Size not a length | crates/world/src/editing/put.rs:513 | 47 | what | Width isn't a length. | nothing |
| the height is not a length this program converts | Size not a length | crates/world/src/editing/put.rs:513 | 48 | what | Height isn't a length. | nothing |
| the size is not a length this program converts | Size not a length | crates/world/src/editing/put.rs:528 | 46 | what | Size isn't a length. | nothing |
| a low-slope area is an outline of 3 corners or more; {} given | Low-slope outline | crates/world/src/editing/put.rs:586 | 67 | rule; given | Low-slope area needs 3 or more corners; {n} given. | nothing |
| {area}: a pitch of {pitch} is a steep roof, not a low-slope one (a low-slope roof is 2:12 or less); draw it with `roof` | Low-slope: pitch too steep | crates/world/src/editing/put.rs:595 | 122 | area, pitch; rule | {area}: {pitch} is steep, not low-slope (2:12 or less). | "draw it with `roof`" |
| {area} is {kind:#}; only a low-slope area takes roof drains | Drains on wrong kind | crates/world/src/editing/put.rs:609 | 61 | area, kind | {area} is {kind}; drains go on low-slope areas. | nothing |
| {area} has no outline to put drains on | No outline for drains | crates/world/src/editing/put.rs:612 | 40 | area | {area}: no outline. | nothing |
| the drain at {},{} is on the edge of {area}: {} | Drain on edge | crates/world/src/editing/put.rs:617 | 67 | where, area, reason | Drain at {x},{x} is on the edge of {area}: {why}. | nothing |
| the drain at {},{} is not on {area}: a drain goes inside the area's outline | Drain off the area | crates/world/src/editing/put.rs:620 | 89 | where, area | Drain at {x},{x} is outside {area}. | nothing |

## crates/world/src/editing/shapes.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| No item is drawn as it, so nothing set down follows. | Shape: no item drawn as it | crates/world/src/editing/shapes.rs:67 | 52 | state | No item uses it. | nothing |
| {n} things set down from {them} follow | Shape: placed things follow | crates/world/src/editing/shapes.rs:75 | 45 | count, them | {n} placed follow {them}. | nothing |
| {}: kept as a new shape from {from}: its {}, word for word.block | Shape kept | crates/world/src/editing/shapes.rs:83 | 78 | name, from; figures | {name}: shape kept from {from}. | nothing |
| {}{}: across {} to {}; back {} to {}; up {} to {}, round | Block extents | crates/world/src/editing/shapes.rs:114 | 104 | across, back, up | {name}: across {x} to {x}; back {x} to {x}; up {x} to {x} | nothing |
| {name:?} is a starter shape, and a starter shape is not changed (every job's items may be drawn as it): keep it as a new shape first, then change that | Starter shape not changed | crates/world/src/editing/shapes.rs:119 | 150 | name; what to do | {name} is a starter shape. Keep a copy, then change it. | nothing |
| a shape has to be called something, with no space at either end of its name | Shape name rule | crates/world/src/editing/shapes.rs:127 | 75 | rule | Shape needs a name, no spaces at the ends. | nothing |
| {BOX:?} is the plain box and is not a name for a shape | Shape name is the box | crates/world/src/editing/shapes.rs:130 | 55 | name | {name} is the plain box. | nothing |
| {name:?} is a starter shape's name: a job's own shape may not take it; call the shape something else | Shape name taken by a starter | crates/world/src/editing/shapes.rs:133 | 100 | name | {name} is a starter shape name. Use another. | nothing |
| the job has a shape called {:?} already; call this one something else | Shape name taken | crates/world/src/editing/shapes.rs:136 | 73 | name | Shape {name} already exists. | nothing |
| no shape called {name:?}: the job has no shape of its own yet; keep an item's shape as a new shape first | No shape of that name | crates/world/src/editing/shapes.rs:151 | 104 | name; what to do | No shape {name}. Keep an item's shape first. | nothing |
| no shape called {name:?}: the job's own shapes are {} | No shape of that name | crates/world/src/editing/shapes.rs:153 | 59 | name, list | No shape {name}. Job shapes: {list}. | nothing |
| {:?} is a starter shape's name, and this job holds a shape of its own under it, which is drawn ahead of the starter's: keep it under another name (plumbline shape <file> keep \"<an item drawn as it>\" \"<new name>\"), so that the name is the starter's again | Job shape hides a starter | crates/world/src/editing/shapes.rs:196 | 261 | name; what to do | {name} is a starter name; job shape ahead of it. Keep under another name. | command text |
| not there at these sizes (its \"There when\" does not hold) | Block not there at these sizes | crates/world/src/editing/shapes.rs:235 | 59 | condition | Not at these sizes ("There when" fails). | nothing |
| block {n}: shape {:?} has {}, numbered from 1block | Block missing | crates/world/src/editing/shapes.rs:269 | 65 | n, shape, count | Block {n}: shape {name} has {x}, from 1. | nothing |
| shape {:?} has {} blocks already; a shape has at most {} | Too many blocks | crates/world/src/editing/shapes.rs:279 | 72 | shape, count, limit | {name}: {n} blocks; most is {n}. | nothing |
| block {n} added, the whole size of the item, made of {} until its figures are typed | Block added | crates/world/src/editing/shapes.rs:284 | 94 | n; what it is made of | Block {n} added: whole size, {material}. | nothing |
| a block has six figures, numbered 0 to 5: there is no figure {n} | Block figure out of range | crates/world/src/editing/shapes.rs:297 | 69 | n | No figure {n}; figures run 0 to 5. | nothing |
| shape {:?} would have no blocks: a shape keeps at least one block. To draw the item as something else, change its Drawn as (a column of the item table, or Drawn as on the item's panel) | Shape would have no blocks | crates/world/src/editing/shapes.rs:334 | 188 | shape; what to do | {name} needs at least one block. Change Drawn as instead. | nothing |
| block {block} taken away; the blocks after it are numbered one less | Block removed | crates/world/src/editing/shapes.rs:337 | 68 | block; renumbering | Block {n} removed; later ones renumbered. | nothing |
| {item_name} is drawn as a box: a box is its sizes and has no shape to keep; draw it as a shape first | Item drawn as box | crates/world/src/editing/shapes.rs:351 | 97 | name; what to do | {item} is a box: no shape to keep. | nothing |
| {item_name} is drawn as {said:?}, which is not a shape the job has | Item drawn as unknown shape | crates/world/src/editing/shapes.rs:354 | 63 | item, name | {item}: no shape {name} in job. | nothing |
| {item_name} is drawn as a box, its name saying nothing else: a box has no shape to keep | Item drawn as box by name | crates/world/src/editing/shapes.rs:358 | 84 | item | {item} is a box: no shape to keep. | nothing |
| a job carries at most {MOST_SHAPES} shapes | Too many shapes | crates/world/src/editing/shapes.rs:362 | 37 | limit | Job holds {n} shapes at most. | nothing |

## crates/world/src/editing/slide.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {} is now {} in {}: {} clear of the {} and {} clear of the {} | Opening moved | crates/world/src/editing/slide.rs:78 | 103 | name, where, clear distances | {name} now {x} in {wall}: {x} from {x}, {x} from {x}. | nothing |
| {} is not a wall: a door or a window goes in a wall | Opening on non-wall | crates/world/src/editing/slide.rs:151 | 57 | name | {name} isn't a wall; doors and windows go in walls. | nothing |
| {}'s line is not known, so nothing can be placed along it | Wall line unknown | crates/world/src/editing/slide.rs:152 | 63 | name | {name}: line unknown. | nothing |
| {} has no length to place anything along | Wall has no length | crates/world/src/editing/slide.rs:155 | 46 | name | {name} has no length. | nothing |
| {} is to demolish: {} is not moved into a wall that is coming down. Mark the wall existing or new first | Opening in a wall to demolish | crates/world/src/editing/slide.rs:158 | 115 | name | {name} is to be demolished. Mark it existing or new first. | nothing |
| the distance to move it by is not a figure | Move distance bad | crates/world/src/editing/slide.rs:164 | 42 | rule | Distance is not a figure. | nothing |
| {name} is moved by nothing along its wall | Moved by nothing | crates/world/src/editing/slide.rs:167 | 43 | name | {name} moved by nothing. | nothing |
| where {name} is along its wall is not known, so it cannot be moved from there | Place along wall unknown | crates/world/src/editing/slide.rs:169 | 79 | name | {name}: place along wall unknown. | nothing |
| {name}'s distance along its wall is held in a unit this cannot move it in | Distance unit not movable | crates/world/src/editing/slide.rs:170 | 75 | name | {name}: distance unit can't be moved. | nothing |
| the wall is {} long, {name} is {} wide and its middle would be {} from the {} | Opening wider than wall | crates/world/src/editing/slide.rs:190 | 103 | wall length, width, from | Wall {x} long, {name} {x} wide; middle {x} from {x}. | nothing |
| {name} would run {} past the {} of {}: {sizes} | Opening runs past wall end | crates/world/src/editing/slide.rs:192 | 67 | name, how far, end, wall, sizes | {name} runs {x} past the {end} of {wall}: {sizes}. | nothing |
| {name} would run {} past the {} of {}: {sizes} | Opening runs past wall end | crates/world/src/editing/slide.rs:195 | 67 | name, how far, end, wall, sizes | {name} runs {x} past the {end} of {wall}: {sizes}. | nothing |
| {name} would lie over {} in {} by {}: an opening is clear of every other opening in its wall | Opening over another | crates/world/src/editing/slide.rs:219 | 112 | name, other, by | {name} overlaps {other} by {x}. Openings must be clear. | nothing |
| it is called {new_name} on its new level: {} is called {} there | Opening renamed on new level | crates/world/src/editing/slide.rs:237 | 73 | new name; other | Called {new} on its new level; {x} is called {x} there. | nothing |

## crates/world/src/editing/stretch.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| say how far, like \"4 ft west\", \"3 ft 6 in north and 2 ft east\", or \"4,0\" (feet east, feet north) | Move typed wrong | crates/world/src/editing/stretch.rs:167 | 102 | examples | Say how far: 4 ft west, 3 ft 6 in north and 2 ft east, or 4,0. | nothing |
| {part:?} has no direction: give each distance a direction, like \"4 ft west\", or give both as feet, like \"4,0\" | Distance without direction | crates/world/src/editing/stretch.rs:190 | 113 | part; examples | {part}: needs a direction, like 4 ft west, or 4,0. | nothing |
| {typed:?} gives two distances along the one way (east and west, or north and south): give one | Two distances along one way | crates/world/src/editing/stretch.rs:199 | 92 | typed | {typed}: two distances on one axis. Give one. | nothing |
| {typed:?} is not a move: say it as a direction, like \"4 ft west\", or as feet east and feet north, like \"4,0\" | Move not understood | crates/world/src/editing/stretch.rs:206 | 111 | typed; examples | {typed}: not a move. Like 4 ft west, or 4,0. | nothing |
| {} followed: its edge on {} went with it, {} now {} | Wall followed | crates/world/src/editing/stretch.rs:255 | 75 | name, edge, how far | {name} followed: edge on {x} moved, now {x}. | nothing |
| {} followed: its edge over {} went with it, plan area {} now {}{surface} | Floor followed | crates/world/src/editing/stretch.rs:266 | 95 | name, edge; new area | {name} followed: edge over {x} moved; area now {x}. | nothing |
| {} followed: its end on {} went with it | Wall followed | crates/world/src/editing/stretch.rs:269 | 51 | name, end | {name} followed: end on {x} moved. | nothing |
| the corner of {} and {me} is open, {} apart | Corner open | crates/world/src/editing/stretch.rs:281 | 59 | names; gap | Corner of {x} and {x} open, {x} apart. | nothing |
| {} {} against {me} and {} not moved: {}{more} | Wall not moved | crates/world/src/editing/stretch.rs:291 | 75 | names; why | {x} {x} against {me}; not moved: {why}. | nothing |
| {} is marked existing: as moved, it is not as it stands. | Moving an existing thing | crates/world/src/editing/stretch.rs:299 | 62 | status | {x} is existing: as moved, it is not as it stands. | nothing |
| {} would run into {}, a wall it does not meet, if moved {}: {can}. Move it that far or less, or take {} out of the way first | Move would run into a wall | crates/world/src/editing/stretch.rs:511 | 151 | name, other, distance, limit | {x} would hit {other} if moved {x}: {limit}. Move less or clear it. | nothing |
| {path}'s line is not known, so it cannot be moved | Move: line unknown | crates/world/src/editing/stretch.rs:568 | 51 | path | {path}: line unknown. Can't move. | nothing |
| {} cannot stay on {}, which runs the same way it does: move it alone, or move {} first | Wall can't stay on parallel wall | crates/world/src/editing/stretch.rs:592 | 104 | name, other; what to do | {x} can't stay on {x}, same direction. Move it alone. | nothing |
| {}'s end would no longer meet {}: that far, it runs past the end of it. Move it alone, or move {} as well | Wall end would miss | crates/world/src/editing/stretch.rs:600 | 123 | name, other | {x}'s end would miss {x}: runs past its end. Move it alone. | nothing |
| {} does not move: both its ends are held by the walls they meet ({}), and it is pushed along its own length. Move it alone to take its ends off them | Wall held by both ends | crates/world/src/editing/stretch.rs:618 | 160 | name, walls | {x} held at both ends by {x}. Move it alone. | nothing |
| {} [{opath}] would no longer lie within {}, which would be {} long ({how_far}) | Opening would leave wall | crates/world/src/editing/stretch.rs:686 | 96 | opening, wall, length | {x} [{x}] would leave {wall}, now {x} long ({how_far}). | nothing |
| the move is not made: {}. Move it alone, or move the opening first | Move refused | crates/world/src/editing/stretch.rs:694 | 72 | why | Not moved: {why}. | nothing |
| {} follows {} and would cross {}, a wall it does not meet, if {} were moved {}: move it less, or take {} out of the way first | Move would cross a wall | crates/world/src/editing/stretch.rs:710 | 161 | names, distance | {x} follows {x} and would cross {x} if moved {x}. Move less or clear it. | nothing |
| {}'s line is not known, so it cannot be moved | Move: line unknown | crates/world/src/editing/stretch.rs:730 | 51 | path | {path}: line unknown. Can't move. | nothing |
| {what} lies along {wall} and runs past the end of it: it was left where it is, and would turn if moved | Edge past wall end | crates/world/src/editing/stretch.rs:820 | 106 | what, wall | {x} runs past the end of {wall}; left, would turn if moved. | nothing |
| {fp}'s line is not known, so it cannot be moved | Move: line unknown | crates/world/src/editing/stretch.rs:849 | 51 | path | {path}: line unknown. Can't move. | nothing |
| {} was left where it was: its edge along {wall} is {} off it, more than {} ft | Floor edge left | crates/world/src/editing/stretch.rs:878 | 97 | name, wall, distance, limit | {x} left: edge on {wall} is {x} off, over {x} ft. | nothing |
| {} has an edge along {wall} that runs past the end of it: it was left where it is, and would turn if moved | Edge past wall end | crates/world/src/editing/stretch.rs:884 | 114 | name, wall | {x}: edge on {wall} runs past its end; left. | nothing |
| {} was left where it was: its edge over {wall} is {} outside it, more than {} ft | Floor edge left | crates/world/src/editing/stretch.rs:927 | 100 | name, wall, distance, limit | {x} left: edge over {wall} is {x} out, over {x} ft. | nothing |
| {} has an edge over {wall} that runs past the end of it: it was left where it is, and would turn if moved | Edge past wall end | crates/world/src/editing/stretch.rs:933 | 113 | name, wall | {x}: edge over {wall} runs past its end; left. | nothing |
| the distance to move by is not a figure | Move distance bad | crates/world/src/editing/stretch.rs:1058 | 39 | rule | Distance is not a figure. | nothing |

## crates/world/src/editing/trying.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| it fits: in the same space as nothing, and no hole to cut | Try: it fits | crates/world/src/editing/trying.rs:241 | 57 | state | Fits: no clash, no hole to cut. | nothing |
| whether it clashes could not be worked out: {why} | Try: clash not worked | crates/world/src/editing/trying.rs:314 | 52 | why | Clash check failed: {why}. | nothing |
| {a} would be in the same space as {b}{by} | Try: would clash | crates/world/src/editing/trying.rs:334 | 55 | a, b, by | {a} would clash with {b}{by}. | nothing |
| the job could not be put back as it was ({why}) | Try: could not restore | crates/world/src/editing/trying.rs:362 | 50 | why | Job couldn't be restored: {why}. | nothing |

## crates/world/src/units.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| a feet-and-inches length is exactly two numbers: [feet, inches] | Feet-inches length wrong count | crates/world/src/units.rs:63 | 63 | rule | Feet and inches: two numbers. | nothing |
| has no unit; say which it is ({taken}). A number with no unit is never read as feet | Number with no unit | crates/world/src/units.rs:85 | 84 | accepted units | No unit. Use {units}. | "A number with no unit is never read as feet": nowhere needed, the refusal says it |
| is in {unit:?}, which is metric; this program takes US measurements only ({taken}) and does not convert metric | Metric unit | crates/world/src/units.rs:88 | 111 | unit; accepted | {unit}: metric not taken. Use {units}. | nothing |
| is in {unit:?}, which is not a unit this program knows; it takes {taken} and reads nothing else as feet | Unknown unit | crates/world/src/units.rs:90 | 104 | unit; accepted | {unit}: unknown unit. Use {units}. | nothing |
| has {feet} for its feet; in a feet-and-inches length the feet are a whole number and the rest goes in the inches | Feet not whole | crates/world/src/units.rs:108 | 114 | value; rule | {x} ft: feet must be whole with inches. | nothing |
| has {inches} for its inches; in a feet-and-inches length the inches are less than 12 | Inches over 12 | crates/world/src/units.rs:111 | 84 | value; rule | {x} in: must be under 12. | nothing |
| has feet and inches of opposite signs; a length below zero carries the minus on both | Signs differ | crates/world/src/units.rs:114 | 84 | rule | Feet and inches: same sign. | nothing |
| is a [feet, inches] pair but its unit is {unit:?}; the unit for a pair is \"ft-in\" | Pair with wrong unit | crates/world/src/units.rs:119 | 83 | unit; rule | Pair needs unit ft-in, not {unit}. | nothing |
| has the unit \"ft-in\" but is a single number; write it as [feet, inches] | ft-in single number | crates/world/src/units.rs:120 | 73 | rule | ft-in needs feet and inches. | nothing |
| is in \"ft-in\"; plan coordinates are plain numbers in \"ft\" or \"in\" | ft-in on a plan coordinate | crates/world/src/units.rs:141 | 71 | rule | Plan coordinates are ft or in. | nothing |
| has a fraction that is not two whole numbers | Bad fraction | crates/world/src/units.rs:268 | 44 | rule | Bad fraction. | nothing |
| has the fraction {n}/{d}; a fraction is in halves, quarters, eighths, sixteenths, thirty-seconds or sixty-fourths. Write anything else as a decimal | Fraction not allowed | crates/world/src/units.rs:271 | 157 | n/d; allowed | {n}/{d}: use halves to 64ths, or a decimal. | nothing |
| has the fraction {n}/{d}; a fraction is more than nothing and less than one | Fraction out of range | crates/world/src/units.rs:274 | 85 | n/d | {n}/{d}: must be between 0 and 1. | nothing |
| is too small a number to hold; it would be stored as zero | Number too small | crates/world/src/units.rs:307 | 57 | rule | Too small; would be zero. | nothing |
| has both a decimal point and a fraction; use one or the other | Decimal and fraction | crates/world/src/units.rs:316 | 61 | rule | Use a decimal or a fraction, not both. | nothing |
| {whole_text:?} {}feet (25.5 ft), inches (306 in) or feet and inches (25' 6 1/2\") | Length format list | crates/world/src/units.rs:348 | 81 | examples | 25.5 ft, 306 in, or 25' 6 1/2" | nothing |
| has a part of an inch before the inch mark and a fraction after it; write one or the other | Part inch and fraction | crates/world/src/units.rs:365 | 90 | rule | Use inches or a fraction, not both. | nothing |
| is not a measurement this program can read; write it like 25.5 ft, 306 in, 12-6 (twelve feet six) or 25' 6 1/2\" | Length not read | crates/world/src/units.rs:378 | 112 | examples | Not a length. Use 25.5 ft, 306 in, 12-6, or 25' 6 1/2". | nothing |
| {typed:?} has a character that is not part of a measurement | Stray character | crates/world/src/units.rs:394 | 58 | typed | {typed}: stray character. | nothing |
| has no unit: is it {t} ft or {t} in? Type the unit with it. A number with no unit is never read as feet (a laser has to be set to send its unit with the reading) | Number with no unit (laser) | crates/world/src/units.rs:413 | 171 | asks unit | No unit: {t} ft or {t} in? | "a laser has to be set to send its unit": manual |
| has a comma, and 1,234 is a thousand to one reader and one and a bit to another; write the decimal with a point, like 25.5 ft, and no comma in the thousands (a laser can be set to send a point) | Comma in number | crates/world/src/units.rs:415 | 193 | rule; example | Comma not accepted. Use a point: 25.5 ft. | "a laser can be set to send a point" |
| has feet after the inches; write twelve feet six as 12-6, 12' 6\" or 12 ft 6 in | Feet after inches | crates/world/src/units.rs:425 | 79 | rule; example | Feet before inches: 12-6 or 12' 6". | nothing |
| has a part of a foot and inches as well; write the feet as a whole number, or the whole length as decimal feet | Part foot and inches | crates/world/src/units.rs:438 | 110 | rule | Feet must be whole when inches follow. | nothing |
| has {inches} inches after the feet; the inches of a feet-and-inches length are less than 12 | Inches over 12 | crates/world/src/units.rs:441 | 91 | value | {x} in after feet: must be under 12. | nothing |
| has a minus on the inches; a length below zero carries its minus in front (-2' 6\"), and the dash in 25'-6\" goes hard against the feet mark | Minus on inches | crates/world/src/units.rs:464 | 140 | rule; example | Minus goes in front: -2' 6". | nothing |
| has a part of a foot and inches as well; write the feet as a whole number, or the whole length as decimal feet | Part foot and inches | crates/world/src/units.rs:483 | 110 | rule | Feet must be whole when inches follow. | nothing |
| has {inches} inches after the feet; the inches of a feet-and-inches length are less than 12 | Inches over 12 | crates/world/src/units.rs:486 | 91 | value | {x} in after feet: must be under 12. | nothing |
| {typed:?} is not a measure; a measure is a number and one of {}, like 60 SF, 24 LF, 2 CY, 3 SQ or 4 EA | Not a measure | crates/world/src/units.rs:534 | 107 | typed; units | {typed}: not a measure. Like 60 SF, 24 LF, 2 CY, 3 SQ, 4 EA. | nothing |
| {typed:?} has a comma that is not a thousands mark; write 1,200 or 1200, and a part of a unit with a point | Comma in measure | crates/world/src/units.rs:548 | 105 | typed; example | {typed}: comma. Use 1,200 or 1200. | nothing |
| {typed:?} is below zero; a measure is zero or more | Measure below zero | crates/world/src/units.rs:559 | 49 | typed | {typed}: below zero. | nothing |
| a pitch is the rise in inches for 12 of run: write 6, 6:12 or 1/4:12 | Pitch format | crates/world/src/units.rs:597 | 68 | rule | Pitch: rise in 12. Write 6, 6:12 or 1/4:12. | nothing |
| {typed:?} has a character that is not part of a pitch; {how} | Pitch stray character | crates/world/src/units.rs:607 | 62 | typed | {typed}: stray character in pitch. | nothing |
| {typed:?} could be a rise of {bare} in 12 or a rise of {} in {}; write the rise with its run, like {bare}:12; {how} | Pitch ambiguous | crates/world/src/units.rs:622 | 133 | typed; options | {typed}: rise of {x} in 12 or {x} in {x}? Write {x}:12. | nothing |
| {typed:?} is not a pitch this program can read; {how} | Pitch not read | crates/world/src/units.rs:631 | 55 | typed | {typed}: not a pitch. | nothing |
| {text:?} is a price per {unit}, and this is priced per {wanted}; a price does not carry from one unit to another | Price unit differs | crates/world/src/units.rs:664 | 114 | text, unit, wanted | {text} is per {unit}; this is per {wanted}. Prices don't convert. | nothing |
| {text:?} has a comma that is not a thousands mark; write thousands as 1,250 or 1250, and a decimal with a point, like 1.25 | Comma in price | crates/world/src/units.rs:670 | 122 | text; example | {text}: comma. Use 1,250 or 1250. | nothing |
| {text:?} is not a price; write it as a number of dollars, like 4.25 or $4.25/{wanted} | Not a price | crates/world/src/units.rs:673 | 85 | text; example | {text}: not a price. Like 4.25 or $4.25/{unit}. | nothing |
| {text:?} is below zero; a price is zero or more | Price below zero | crates/world/src/units.rs:675 | 47 | text | {text}: below zero. | nothing |
| {typed:?} has a character that is not part of a number | Number stray character | crates/world/src/units.rs:684 | 53 | typed | {typed}: stray character. | nothing |

## crates/world/src/check.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {what}: a coordinate is not a place a job can have: it is not a figure, or it is more than 1,000,000 ft either way | Check: coordinate out of range | crates/world/src/check.rs:39 | 116 | what; rule | {what}: coordinate not a figure, or over 1,000,000 ft. | nothing |
| {what}: is blank; mark it Unknown if nobody has it | Check: blank value | crates/world/src/check.rs:47 | 52 | what; rule | {what}: blank. Mark Unknown if nobody has it. | nothing |
| {path}: {kind:#} cannot carry an outline; only a roof plane or a low-slope area can | Check: outline on wrong kind | crates/world/src/check.rs:54 | 85 | path, kind | {path}: {kind} can't have an outline. | nothing |
| {path} eave height: is not a place a job can have: it is not a figure, or it is more than 1,000,000 ft either way | Check: eave height out of range | crates/world/src/check.rs:76 | 115 | path | {path} eave: not a figure, or over 1,000,000 ft. | nothing |
| does not lie along any one edge of the outline | Check: eave not along an edge | crates/world/src/check.rs:117 | 46 | rule | Eave doesn't lie along one edge. | nothing |
| is too short to tell which edge of the outline it lies along | Check: eave too short | crates/world/src/check.rs:123 | 60 | rule | Eave too short to place on an edge. | nothing |
| part of the outline lies on the low side of it; the eave is the plane's lowest edge, and the plane rises one way from it | Check: eave on high side | crates/world/src/check.rs:129 | 120 | rule | Outline falls below the eave. | nothing |
| {path}: {kind:#} cannot carry a footprint; only a Roof can | Check: footprint on wrong kind | crates/world/src/check.rs:138 | 60 | path, kind | {path}: {kind} can't have a footprint. | nothing |
| {path} eave height: is not a place a job can have: it is not a figure, or it is more than 1,000,000 ft either way | Check: eave out of range | crates/world/src/check.rs:143 | 115 | path | {path} eave: not a figure, or over 1,000,000 ft. | nothing |
| {path} footprint: has {} points and {} edge rises; each edge, from one point to the next, has one | Check: footprint edges | crates/world/src/check.rs:153 | 111 | path, counts | {path}: {n} points, {n} edge rises; need one per edge. | nothing |
| {path} footprint: edge {} is {:.4} ft long; an edge under {MIN_FOOTPRINT_EDGE_FT} ft (about 1/4 in) is a slip of the trace, not a wall. Take one of its points out | Check: footprint edge too short | crates/world/src/check.rs:163 | 158 | path, edge, length | {path}: edge {n} is {x} ft, under 1/4 in. Remove a point. | nothing |
| {path} footprint: point {} is {:.4} ft off the straight line between its neighbours; a kink that small would get a hip or a valley of its own. Put it on the line, or take it out | Check: footprint kink | crates/world/src/check.rs:170 | 188 | path, point, off | {path}: point {n} is {x} ft off line. Move it onto the line or remove it. | nothing |
| {what}: a sloping edge has a pitch above zero; an edge that does not slope is a gable | Check: edge without pitch | crates/world/src/check.rs:181 | 87 | what | {what}: sloping edge needs a pitch, or is a gable. | nothing |
| {what}: {x} in 12 is steeper than {MAX_PITCH} in 12, which is a wall; make it a gable | Check: pitch too steep | crates/world/src/check.rs:184 | 89 | what, pitch | {what}: {x} in 12 is a wall. Make it a gable. | nothing |
| {what}: {x} in 12 is flat; a roof is solved from slopes of {MIN_FOOTPRINT_PITCH} in 12 or more, and a flat roof is a low-slope area | Check: pitch flat | crates/world/src/check.rs:187 | 125 | what, pitch | {what}: {x} in 12 is flat. Use a low-slope area. | nothing |
| {what}: its unit is {:?}; a pitch is in {U_PITCH:?} and a gable has none | Check: pitch unit wrong | crates/world/src/check.rs:193 | 75 | what, unit | {what}: pitch unit {unit} wrong. | nothing |
| {path}: {kind:#} is not something the solver makes | Check: solver kind | crates/world/src/check.rs:203 | 52 | path, kind | {path}: {kind} not made by the solver. | nothing |
| {path}: is marked as solved but does not say from which roof | Check: solved from unknown roof | crates/world/src/check.rs:206 | 62 | path | {path}: solved from no roof. | nothing |
| {path}: {kind:#} cannot carry a pitch; only a roof plane or a low-slope area can | Check: pitch on wrong kind | crates/world/src/check.rs:213 | 82 | path, kind | {path}: {kind} can't carry a pitch. | nothing |
| {path} pitch: {shown} in 12 is steeper than {MAX_PITCH} in 12, which is a wall, not a roof plane | Check: pitch too steep | crates/world/src/check.rs:222 | 96 | path, pitch | {path}: {x} in 12 is a wall, not a roof. | nothing |
| {path}: {kind:#} cannot take roof drains; only a low-slope area can | Check: drains on wrong kind | crates/world/src/check.rs:233 | 69 | path, kind | {path}: {kind} can't take drains. | nothing |
| {path} drains: none given; a low-slope area with no drains has no taper record | Check: no drains | crates/world/src/check.rs:238 | 80 | path | {path}: no drains; no taper. | nothing |
| {path} drains: the drain at {},{} is given twice (two drains closer than 1 in are one drain) | Check: drain given twice | crates/world/src/check.rs:246 | 106 | path, place | {path}: drain at {x},{x} twice. | nothing |
| {path} thickness at the drain: must be zero or more | Check: drain thickness negative | crates/world/src/check.rs:253 | 53 | path | {path}: drain thickness below zero. | nothing |
| {path} thickness at the drain: {} in is more than 24 in of insulation at the low point; a thickness at the drain is given in inches, like 1/2 in | Check: drain thickness too big | crates/world/src/check.rs:256 | 152 | path, thickness | {path}: {x} in over 24 in at the drain. Give inches, like 1/2 in. | nothing |
| {path}: {kind:#} is not a thing that is built, so it is not existing, new or to demolish | Check: status on wrong kind | crates/world/src/check.rs:270 | 90 | path, kind | {path}: {kind} has no existing/new/demolish. | nothing |
| {path}: {kind:#} is not a wall; bearing and what is in the wall are said of a wall | Check: bearing on a non-wall | crates/world/src/check.rs:279 | 84 | path, kind | {path}: {kind} isn't a wall; no bearing or contents. | nothing |
| {path} in the wall: says nothing; write what runs in it (\"nothing\" if nothing does), or leave it unknown | Check: nothing said in the wall | crates/world/src/check.rs:287 | 108 | path; what to do | {path}: contents blank. Write contents, "nothing", or leave Unknown. | nothing |
| {path} line ends: the two ends are the same point | Check: line ends same | crates/world/src/check.rs:302 | 51 | path | {path}: both ends are one point. | nothing |
| {path} line: names a plane with a blank path | Check: blank plane path | crates/world/src/check.rs:306 | 46 | path | {path}: line names a blank plane. | nothing |
| {path} line: a parapet lies on no plane, but this one names {} | Check: parapet on a plane | crates/world/src/check.rs:309 | 70 | path, plane | {path}: parapet lies on no plane; names {x}. | nothing |
| {path}: the height of a {} is not set this way. It is given when the thing is drawn, or comes from its level; what was measured on site is put on with `plumbline measure`. Only a parapet carries a height of its own that is set here | Check: height not set this way | crates/world/src/check.rs:316 | 239 | path, kind; where | {path}: {kind} height is not set here. Measure it. | "what was measured is put on with `plumbline measure`" |
| {path} height: is not a length a job can have: it is not a figure, or it is more than 1,000,000 ft | Check: height out of range | crates/world/src/check.rs:323 | 100 | path | {path} height: not a figure, or over 1,000,000 ft. | nothing |
| {path}: {kind:#} cannot carry an allowance; it has no area or length a rate could be on | Check: allowance on wrong kind | crates/world/src/check.rs:344 | 89 | path, kind | {path}: {kind} can't have an allowance; no area or length. | nothing |
| $/{unit}{why} (a {} is priced by its {}, in {unit}) | Allowance basis | crates/world/src/check.rs:347 | 70 | why; kind, basis, unit | {why} ({kind} priced by {basis}, in {unit}). | nothing |
| {what}: is more than $1,000,000,000 a unit, which is not a price | Check: price absurd | crates/world/src/check.rs:352 | 66 | what | {what}: over $1,000,000,000 a unit. | nothing |
| {path}: {kind:#} cannot carry cost lines; they go on what is built, or on the job for general conditions{} (an assembly's own lines are what it is) | Check: cost lines on wrong kind | crates/world/src/check.rs:361 | 155 | path, kind | {path}: {kind} can't carry cost lines. | nothing |
| {path} cost code: needs both a scheme and a code; mark it Unknown if it has not been coded | Check: cost code incomplete | crates/world/src/check.rs:366 | 92 | path | {path}: cost code needs scheme and code. Mark Unknown if none. | nothing |
| {path} cost line {:?}: its description starts or ends with a space; a line is known by its description, and a space nobody can see makes two lines out of one | Check: line description has a space | crates/world/src/check.rs:374 | 163 | path, description | {path} line {x}: description starts or ends with a space. | nothing |
| {path} cost line {:?}: its description holds a character nobody can see (U+{:04X}); two lines could look the same and be different | Check: line description invisible character | crates/world/src/check.rs:377 | 138 | path, description | {path} line {x}: description has an invisible character. | nothing |
| {path}: has two cost lines described as {:?} and {:?}; a line is known by its description, so each one on an element is different in more than capitals and spacing | Check: duplicate lines | crates/world/src/check.rs:381 | 173 | path, a, b | {path}: lines {a} and {b} differ only in case or spacing. | nothing |
| {what} stretch-out: must be more than zero; it is the width of the flat sheet. Mark it Unknown if nobody has it | Check: stretch-out zero | crates/world/src/check.rs:388 | 113 | what | {what} stretch-out: must be above zero. Mark Unknown if nobody has it. | nothing |
| {what} stretch-out: is not a length a job can have: it is not a figure, or it is more than 1,000,000 ft | Check: stretch-out out of range | crates/world/src/check.rs:391 | 105 | what | {what} stretch-out: not a figure, or over 1,000,000 ft. | nothing |
| {named}: is a [feet, inches] pair with no unit; the unit for a pair is \"ft-in\" | Check: pair without unit | crates/world/src/check.rs:406 | 81 | named | {named}: feet and inches need unit ft-in. | nothing |
| {named}: is not a usable measure; it is a number of {}, zero or more | Check: not a measure | crates/world/src/check.rs:414 | 75 | named; unit | {named}: not a measure; number of {unit}, zero or more. | nothing |
| {named}: is not a length a job can have: it is not a figure, or it is more than 1,000,000 ft | Check: not a length | crates/world/src/check.rs:419 | 93 | named | {named}: not a length. | nothing |
| {what}: carries a stretch-out that its quantity, {:?}, does not use. A stretch-out turns a length (LF) into an area: give the quantity as a length times stretch_out, and the stretch-out with it, in one step (at the command line: set ... quantity \"plan_length * stretch_out\" --with \"stretch_out=19 1/2 in\") | Check: stretch-out not used | crates/world/src/check.rs:429 | 315 | what, quantity; command | {what}: stretch-out unused by quantity {x}. Use length times stretch_out. | command text |
| {what}: carries {unused:?}, which its quantity, {:?}, does not use; a value the formula does not read would sit on the line unused | Check: unused value | crates/world/src/check.rs:432 | 134 | what, name, quantity | {what}: {x} unused by quantity {x}. | nothing |
| {what}: its waste has to be a percentage from 0 to 1000 | Check: waste range | crates/world/src/check.rs:438 | 57 | what | {what}: waste is 0 to 1000 percent. | nothing |
| {what}: its order unit {:?} is not a usable name for what is bought (sheet, lb, box) | Check: order unit | crates/world/src/check.rs:443 | 90 | what, unit | {what}: order unit {x} not usable (sheet, lb, box). | nothing |
| {what}: its hours are rounded up to whole hours; hours are not bought whole | Check: hours rounded | crates/world/src/check.rs:447 | 77 | what | {what}: hours rounded up to whole hours. | nothing |
| {what}: its production rate has to be more than nothing (and no more than a billion) | Check: production rate range | crates/world/src/check.rs:451 | 86 | what | {what}: production rate must be above 0. | nothing |
| {what}: its order conversion has to be more than zero (and no more than a billion) | Check: order conversion range | crates/world/src/check.rs:451 | 84 | what | {what}: order conversion must be above 0. | nothing |
| {what}: is made of the element's material and also carries an order factor; how it is ordered is the material's | Check: material and order factor | crates/world/src/check.rs:458 | 113 | what | {what}: material line takes the material's order factor. | nothing |
| {what}: is made of the element's material and also carries a unit cost; its price is the material's, or its item's: give the price there (a price list brought in, or the material's own price), not on the line | Check: material and unit cost | crates/world/src/check.rs:461 | 210 | what | {what}: material line takes the material's price. | nothing |
| {what}: is made of the element's material, so its cost type is Material | Check: material cost type | crates/world/src/check.rs:464 | 73 | what | {what}: material line is Material. | nothing |
| {what}: has no unit cost; a line carries one (marked Unknown until it is entered) unless it is made of the element's material | Check: no unit cost | crates/world/src/check.rs:468 | 127 | what | {what}: no unit cost. Mark Unknown until entered. | nothing |
| {what} unit cost: is more than $1,000,000,000 a unit, which is not a price | Check: price absurd | crates/world/src/check.rs:476 | 76 | what | {what} unit cost: over $1,000,000,000. | nothing |
| {what}: is {}, which is in-house work, and is not in hours; give it a production rate as its order factor (\"40 SF/{HOURS}\" or \"0.025 {HOURS}/SF\") and dollars an hour as its unit cost | Check: in-house work without rate | crates/world/src/check.rs:483 | 196 | what, type | {what}: {type} is in-house; give a rate and an hourly cost. | nothing |
| {what}: is Subcontract and carries a production rate; a subcontractor's work is a quantity and a price, and in-house work is Labor, Fabrication or Supervision | Check: subcontract with rate | crates/world/src/check.rs:484 | 160 | what | {what}: Subcontract takes a quantity and price, no rate. | nothing |
| {what}: is {} and is in hours; a line in hours is Labor, Fabrication or Supervision | Check: hours with wrong type | crates/world/src/check.rs:485 | 91 | what, type | {what}: {type} isn't hourly. Hours are Labor, Fabrication, Supervision. | nothing |
| {what}: is switched off, and only a Labor line can be | Check: switched off, not labor | crates/world/src/check.rs:490 | 55 | what | {what}: only Labor can be switched off. | nothing |
| {path}: {kind:#} is not made of a material | Check: not a material | crates/world/src/check.rs:499 | 44 | path, kind | {path}: {kind} isn't made of a material. | nothing |
| {path}: {kind:#} cannot carry a material's supply; only a Material element or an item can | Check: material supply on wrong kind | crates/world/src/check.rs:509 | 91 | path, kind | {path}: {kind} carries no material supply. | nothing |
| {path}: its order unit {:?} is not a usable name for what is bought (sheet, lb, box) | Check: order unit | crates/world/src/check.rs:514 | 90 | path, unit | {path}: order unit {x} not usable. | nothing |
| {path}: a material is not bought by the hour | Check: material by the hour | crates/world/src/check.rs:517 | 46 | path | {path}: a material isn't bought by the hour. | nothing |
| {path}: its order factor is in {:?}; a material is not ordered by the hour | Check: order factor by the hour | crates/world/src/check.rs:521 | 80 | path, unit | {path}: order factor {x}: a material isn't ordered by the hour. | nothing |
| {path}: its order factor is in {:?}; for a material bought by the {} it is so many {} to the unit it is measured in (\"{}/SF\") or the other way up (\"SF/{}\") | Check: order factor form | crates/world/src/check.rs:524 | 189 | path, unit; examples | {path}: order factor is {unit}/SF or SF/{unit}. | nothing |
| {path}: its order conversion has to be more than zero (and no more than a billion) | Check: order conversion range | crates/world/src/check.rs:528 | 84 | path | {path}: order conversion must be above 0. | nothing |
| {what}: its unit is {:?}; a price is dollars for a unit, like \"$/lb\" or \"$/SF\" | Check: price unit | crates/world/src/check.rs:535 | 88 | what, unit | {what}: {unit}: price is $ per unit, like $/lb. | nothing |
| {what}: a material is not bought by the hour | Check: material by hour | crates/world/src/check.rs:538 | 46 | what | {what}: a material isn't bought by the hour. | nothing |
| {what}: is more than $1,000,000,000 a unit, which is not a price | Check: price absurd | crates/world/src/check.rs:546 | 66 | what | {what}: over $1,000,000,000 a unit. | nothing |
| {path}: a quote is from {supplier:?}, which is not a usable name for a supplier | Check: supplier name | crates/world/src/check.rs:553 | 77 | path, supplier | {path}: {supplier} isn't a usable supplier name. | nothing |
| {path}: has quotes from {other:?} and {supplier:?}; a supplier is known by its name, so two are different in more than capitals and spacing | Check: two suppliers one name | crates/world/src/check.rs:558 | 136 | path, a, b | {path}: suppliers {a} and {b} differ only in case or spacing. | nothing |
| {path}: overhead and profit are the job's; {kind:#} cannot carry them | Check: overhead on wrong kind | crates/world/src/check.rs:623 | 71 | path, kind | {path}: overhead and profit are the job's. | nothing |
| {what} has to be a percentage from 0 to 1000 | Check: percentage range | crates/world/src/check.rs:629 | 46 | what | {what}: percent from 0 to 1000. | nothing |
| {path}: {kind:#} cannot carry an assembly's lines as an assembly; only an assembly can | Check: assembly on non-assembly | crates/world/src/check.rs:639 | 88 | path, kind | {path}: {kind} can't carry assembly lines. | nothing |
| {path}: the assembly does not say what it goes on | Check: assembly applies to nothing | crates/world/src/check.rs:642 | 51 | path | {path}: assembly says nothing of what it goes on. | nothing |
| {path}: an assembly goes on what is built (a wall, a floor, a room, a door, a window, a roof plane or line, a duct, a pipe, a fixture, a furnishing) or on the job, not on a {} | Check: assembly on wrong kind | crates/world/src/check.rs:649 | 183 | path, kind; list | {path}: assembly can't go on {kind}. | nothing |
| {path}: names {k} twice in what it applies to | Check: assembly names a kind twice | crates/world/src/check.rs:652 | 52 | path, kind | {path}: {x} named twice. | nothing |
| {path} recipe line {:?}: carries a stretch-out. A stretch-out belongs to the detail it is bent for, not to a recipe; leave it Unknown here and enter it on the element | Check: recipe line with stretch-out | crates/world/src/check.rs:660 | 172 | path, line | {path} line {x}: stretch-out goes on the element, not the assembly. | nothing |
| {path}: the assembly has no lines; applying it would do nothing | Check: assembly has no lines | crates/world/src/check.rs:663 | 65 | path | {path}: assembly has no lines. | nothing |
| {path}: the job's length unit is blank; derived lengths are worked out in {U_LENGTH:?} | Check: job length unit blank | crates/world/src/check.rs:671 | 84 | path | {path}: job length unit blank. | nothing |
| {path}: the job's length unit {}; derived lengths are worked out in {U_LENGTH:?} only (LF, SF, SQ), and each entered value carries its own unit\"ft\" | Check: job length unit | crates/world/src/check.rs:673 | 153 | path | {path}: job length unit isn't {x}. | nothing |

## crates/world/src/job.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| there is already something called \"{name}\" {at}: two things in one place cannot go by one name | Name taken at a place | crates/world/src/job.rs:194 | 102 | name, where | {name} already there {at}. One name per place. | nothing |
| a job has one job element, and it is already there | Second job element | crates/world/src/job.rs:209 | 50 | rule | Job already has its job element. | nothing |
| the job element carries no job information | Job element carries no job info | crates/world/src/job.rs:222 | 42 | rule | Job element has no job information. | nothing |
| {field} belongs to the element, not to one of its cost lines; leave --line off | Field belongs to element | crates/world/src/job.rs:283 | 79 | field | {field} is the element's, not a line's. | nothing |
| {path} is solved from {}'s footprint, and a roof with no {} cannot be solved: give it the value it has | Roof value on solved plane | crates/world/src/job.rs:300 | 116 | path, roof | {path} is solved from {roof}'s footprint. Give the value it has. | nothing |
| pitch{path} is an eave, a hip or a ridge of {}, and has no pitch of its own | Pitch on eave/hip/ridge | crates/world/src/job.rs:303 | 83 | path | {path} has no pitch of its own. | nothing |
| {path} has to have a type: give the type's path | Type needed | crates/world/src/job.rs:359 | 49 | path | {path} needs a type. | nothing |
| {path} is {kind:#}, not a wall: bearing and what is in the wall are said of a wall | Bearing on a non-wall | crates/world/src/job.rs:377 | 84 | path, kind | {path} is {kind}, not a wall. | nothing |
| {path} is {kind:#}, not a material; a price is set on a material, and a cost line's is its unit_cost | Price on a non-material | crates/world/src/job.rs:402 | 102 | path, kind | {path} is {kind}, not a material. Price a line by unit_cost. | nothing |
| {path} has no order factor to mark unknown | No order factor | crates/world/src/job.rs:414 | 44 | path | {path}: no order factor to mark Unknown. | nothing |
| write it as a number and what per what, like 1.25 {bought}/SF or 30 SF/{bought} | Order factor format | crates/world/src/job.rs:418 | 79 | examples | Write a number and unit, like 1.25 box/SF or 30 SF/box. | nothing |
| {text:?} does not say how many {bought} it takes: this material is priced by the {bought}; {how} | Order factor needs a count | crates/world/src/job.rs:428 | 99 | text, bought | {text}: how many {bought}? Priced by the {bought}. | nothing |
| {path}: {kind:#} cannot carry an allowance; it has no area or length a rate could be on | Allowance on wrong kind | crates/world/src/job.rs:441 | 89 | path, kind | {path}: {kind} has no area or length for an allowance. | nothing |
| the job already has a material called {:?} | Material already in job | crates/world/src/job.rs:464 | 46 | name | Material {name} already exists. | nothing |
| {path} cost line {description:?}: its quantity {quantity:?} {why} | Cost line quantity bad | crates/world/src/job.rs:496 | 59 | path, line, quantity, why | {path} line {x}: quantity {x} {why}. | nothing |
| {path} cost line {description:?}: is made of the element's material, so its cost type is Material | Material line cost type | crates/world/src/job.rs:499 | 92 | path, line | {path} line {x}: material line is Material. | nothing |
| {path} has no cost lines to take one off | No cost lines | crates/world/src/job.rs:514 | 42 | path | {path}: no cost lines to remove. | nothing |
| {path} has no cost lines to take one off{path} has no cost line {description:?}; it has {} | No such cost line | crates/world/src/job.rs:517 | 93 | path, line, list | {path}: no line {x}. Has: {list}. | nothing |
| {measure:?} is a figure that was typed, so it is Known or Assumed; to leave a quantity not known, give the line a figure to take it from | Typed quantity can't be unknown | crates/world/src/job.rs:533 | 133 | measure | {measure}: typed, so Known or Assumed. Give the line a figure to take from. | nothing |
| {measure:?} says where it came from: a measure typed on a line gives its source | Measure needs a source | crates/world/src/job.rs:536 | 76 | measure | {measure}: needs a source. | nothing |
| {rate:?} is not a production rate; write how fast the work goes, like 40 SF/hr or 0.025 hr/SF | Production rate bad | crates/world/src/job.rs:553 | 93 | rate; example | {rate}: not a rate. Use 40 SF/hr or 0.025 hr/SF. | nothing |
| {path} has no cost line to set a {what} on | No cost line to set | crates/world/src/job.rs:591 | 46 | path, what | {path}: no cost line for {what}. | nothing |
| {path} has no cost line described as {description:?} (it has: {}) | No such cost line | crates/world/src/job.rs:603 | 66 | path, desc, list | {path}: no line {desc}. Has: {list}. | nothing |
| {path} has no cost line to set a {what} on | No cost line to set | crates/world/src/job.rs:605 | 46 | path, what | {path}: no cost line for {what}. | nothing |
| {path} has {} cost lines; say which one with --line (it has: {}) | Several cost lines | crates/world/src/job.rs:606 | 78 | path, count, list | {path}: {n} lines. Say which: {list}. | nothing |
| {path} has no cost line to set a {field} on | No cost line to set | crates/world/src/job.rs:627 | 46 | path, field | {path}: no cost line for {field}. | nothing |
| {field:?} is not a field that can be set on {path}; an element takes pitch, height, eave_height, assembly, wbs or allowance, a wall also takes bearing (bearing or not bearing) and in the wall (what runs in it), a roof drawn from its footprint takes edge:<n> (a pitch, or gable) and move:<n>, and a cost line takes stretch_out, quantity, waste, order, unit_cost or a value its formula names | Field not settable | crates/world/src/job.rs:629 | 390 | field, path; list of fields | {field}: not settable on {path}. | full list of settable fields: command help |
| {what}: {name} is a plain number on this line, and {text:?} is not one | Value not a number | crates/world/src/job.rs:647 | 74 | what, name, text | {what}: {name} is a number; {text} isn't. | nothing |
| {what}: {} is below nothing ({}): a {} a line enters is nothing or moreheightlength | Value below zero | crates/world/src/job.rs:675 | 103 | what, name, value | {what}: {name} {x} is below zero. | nothing |
| {what}: a quantity is a formula, not a value; it cannot be marked unknown. Mark what it uses unknown instead | Quantity formula can't be Unknown | crates/world/src/job.rs:687 | 110 | what | {what}: quantity is a formula. Mark its inputs Unknown. | nothing |
| {what}: a value is given for {unused:?}, which the formula {:?} does not use | Value unused by formula | crates/world/src/job.rs:705 | 80 | what, name, formula | {what}: {name} not used by {formula}. | nothing |
| {what} has no order conversion to mark unknown | No order conversion | crates/world/src/job.rs:727 | 48 | what | {what}: no order conversion to mark Unknown. | nothing |
| is not a production ratewrite how fast the work goes, like 40 {unit}/hr or 0.025 hr/{unit}is not an order conversionwrite it as a number and what per what, like 30 {unit}/sheet or 1.25 lb/{unit} | Rate format | crates/world/src/job.rs:736 | 202 | unit; examples | Write a rate like 40 {unit}/hr or 0.025 hr/{unit}. | nothing |
| is not a production ratewrite how fast the work goes, like 40 {unit}/hr or 0.025 hr/{unit}is not an order conversionwrite it as a number and what per what, like 30 {unit}/sheet or 1.25 lb/{unit} | Order format | crates/world/src/job.rs:736 | 202 | unit; examples | Write like 30 {unit}/sheet or 1.25 lb/{unit}. | nothing |
| {text:?} {is_not}; {how}{}, with whole or exact after it if it needs saying | Whole or exact | crates/world/src/job.rs:746 | 84 | rule | Add "whole" or "exact" if needed. | nothing |
| {text:?} does not convert this line, which comes out in {unit}; {how} | Order conversion doesn't fit | crates/world/src/job.rs:767 | 74 | text, unit | {text} doesn't convert {unit}. | nothing |
| {what} is priced in {}; this change would make it a line in {priced}, and a price does not carry from one to the other. Mark its unit cost unknown first (set unit_cost unknown), make the change, then enter the price for the new unit | Unit change would drop price | crates/world/src/job.rs:796 | 240 | what, units; what to do | {what} is priced in {x}; a price doesn't carry to {x}. Mark its unit cost Unknown first. | nothing: states what is left out |
| an assembly is applied as Known or Assumed; to say nobody knows it, mark the element's assembly unknown | Assembly Known or Assumed | crates/world/src/job.rs:817 | 103 | rule | Assembly is Known or Assumed. To say nobody knows, mark it Unknown. | nothing |
| {condition:?} names {} assemblies ({}); use the path | Assembly name ambiguous | crates/world/src/job.rs:831 | 59 | name, count | {x}: {n} assemblies. Use the path. | nothing |
| {name:?} applies to {}, and {path} is {kind:#}{k:#} or  | Assembly applies to other kinds | crates/world/src/job.rs:834 | 66 | name, applies, path, kind | {name} applies to {x}, not {kind}. | nothing |
| {path} is already {have:?}; applying {name:?} would put its lines under another assembly's name. To change it to this one, say so (at the command line, --change; in the window, pick it from the list) | Assembly would replace another | crates/world/src/job.rs:840 | 201 | path, have, name; how | {path} is {have}. Change it to {name}? | "to change it, say so (--change; pick from the list)" |
| {path} is already {name:?} and has every line of it | Assembly already applied | crates/world/src/job.rs:851 | 53 | path, name | {path} already has all of {name}. | nothing |
| {path} already carries a cost code of its own, and {name:?} brings another; an element has one cost code | Cost code clash | crates/world/src/job.rs:857 | 106 | path, name | {path} has its own cost code; {name} brings another. | nothing |

## crates/world/src/building/faults.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {me}: {kind:#} is an opening in a wall and has to be under one | Job fault | crates/world/src/building/faults.rs:26 | 66 | rule | {me}: opening must be in a wall. | nothing |
| {me}: a room is a space on a level and has to be directly under one | Job fault | crates/world/src/building/faults.rs:29 | 71 | rule | {me}: room must be on a level. | nothing |
| {me}: a room line parts the rooms of a level and has to be directly under one | Job fault | crates/world/src/building/faults.rs:32 | 81 | rule | {me}: room line must be on a level. | nothing |
| {me}: {kind:#} stands on a level and has to be under one | Job fault | crates/world/src/building/faults.rs:35 | 60 | kind | {me}: {kind} must be on a level. | nothing |
| {me}: a drawing is a plan of a level and has to be directly under one | Job fault | crates/world/src/building/faults.rs:38 | 73 | rule | {me}: drawing must be on a level. | nothing |
| {me}: a prior estimate is set against the whole job and has to be directly under it | Job fault | crates/world/src/building/faults.rs:41 | 87 | rule | {me}: prior estimate must be under the job. | nothing |
| {me}: a level is a floor of the building and has to be directly under the job, not under {}nothing | Job fault | crates/world/src/building/faults.rs:44 | 108 | rule; where | {me}: level must be under the job, not {x}. | nothing |
| {me}: a type belongs to the whole job and has to be directly under it, not under {}nothing | Job fault | crates/world/src/building/faults.rs:48 | 100 | rule; where | {me}: type must be under the job, not {x}. | nothing |
| {me}: a type is one sort of type (of a wall, a floor, a door or a window, or a run) or an item to place; this one carries {sorts} | Job fault | crates/world/src/building/faults.rs:52 | 134 | sorts | {me}: type is one sort only; this has {sorts}. | nothing |
| {me}: says it belongs to {named:?}, which is not a system in this job | Job fault | crates/world/src/building/faults.rs:57 | 72 | system | {me}: system {x} not in this job. | nothing |
| {me}: a {} is on {named}, which is a {class} system; a {} goes on: {} | Job fault | crates/world/src/building/faults.rs:62 | 93 | kind, system, class, list | {me}: {kind} not on a {class} system. Goes on: {list}. | nothing |
| {me}: its type is {p:?}, which is not a {} type in this jobfootingwall | Job fault | crates/world/src/building/faults.rs:87 | 83 | type | {me}: type {x} isn't a {kind} type here. | nothing |
| {me}: its top level is {p:?}, which is not a level in this job | Job fault | crates/world/src/building/faults.rs:92 | 69 | level | {me}: top level {x} not in this job. | nothing |
| {me}: its type is {p:?}, which is not a door or window type in this job | Job fault | crates/world/src/building/faults.rs:98 | 78 | type | {me}: type {x} isn't a door or window type. | nothing |
| {me}: is {kind:#}, but its type, {p}, is {:#}'s | Job fault | crates/world/src/building/faults.rs:99 | 60 | kind, type | {me}: {kind}, but type {x} is {x}. | nothing |
| {me}: its type is {p:?}, which is not a floor type in this job | Job fault | crates/world/src/building/faults.rs:105 | 69 | type | {me}: type {x} isn't a floor type. | nothing |
| {me}: its type is {p:?}, which is not a run type in this job | Job fault | crates/world/src/building/faults.rs:110 | 67 | type | {me}: type {x} isn't a run type. | nothing |
| {me}: is {kind:#}, but its type, {p}, is {:#}'s | Job fault | crates/world/src/building/faults.rs:111 | 60 | kind, type | {me}: {kind}, but type {x} is {x}. | nothing |
| {me}: its type is {p:?}, which is not a {} type in this job | Job fault | crates/world/src/building/faults.rs:117 | 72 | type | {me}: type {x} isn't a {kind} type. | nothing |
| {me}: is {kind:#}, but its type, {p}, is {:#}'s | Job fault | crates/world/src/building/faults.rs:118 | 60 | kind, type | {me}: {kind}, but type {x} is {x}. | nothing |
| {me}: {kind:#} is set at a height above a level and has to be under one | Job fault | crates/world/src/building/faults.rs:124 | 75 | kind | {me}: {kind} must be under a level. | nothing |
| {b}: lies along {a} for {}: one {what} drawn over another would be counted twice | Double count | crates/world/src/building/faults.rs:152 | 98 | a, b, how far | {b} lies along {a} for {x}: counted twice. | nothing |
| {} over the top{} goes up {} from the floor and its wall is only {} high: an opening lies within the height of its wall | Opening too tall | crates/world/src/building/faults.rs:198 | 143 | opening, height, wall height | {x} goes up {x}; wall is {x} high. | nothing |
| {} off the start{} starts {} before the start of its wall: an opening lies within its wall | Opening before wall start | crates/world/src/building/faults.rs:202 | 108 | opening, how far | {x} starts {x} before its wall. | nothing |
| {} off the end{} ends {} along a wall {} long: an opening lies within its wall | Opening past wall end | crates/world/src/building/faults.rs:204 | 102 | opening, how far, wall | {x} ends {x} along a wall {x} long. | nothing |
| {} over {other}{} and {other} lie over each other: an opening is clear of every other opening in its wall | Openings overlap | crates/world/src/building/faults.rs:208 | 119 | a, b | {a} and {b} overlap. | nothing |
| {b} over {a}{b} and {a} cover the same ground on one level: two floors in one place would be counted twice | Floors overlap | crates/world/src/building/faults.rs:219 | 126 | a, b | {b} and {a} cover the same ground: counted twice. | nothing |
| {b} over {a}{b} shares a line with {a} for {}: two beams in one place would be counted twice | Beams overlap | crates/world/src/building/faults.rs:265 | 118 | a, b, how far | {b} shares a line with {a} for {x}: counted twice. | nothing |
| {b} over {a}{b} lies where {a} is: two {} in one place would be counted twicepostspad footings | Two in one place | crates/world/src/building/faults.rs:286 | 120 | a, b, kind | {b} lies where {a} is: two {kind} counted twice. | nothing |
| {} past its floor{} reaches {} past {nearest}: the floor is drawn smaller than the room (a wall was moved, or the floor was drawn short) | Floor smaller than room | crates/world/src/building/faults.rs:342 | 153 | floor, how far, nearest wall; cause | {x} is {x} short of {wall}. Floor drawn smaller than the room. | nothing |
| {name} reaches {} past {wall}: more than {} ft, the most a {} is drawn out from a wall that goes with itroof's eavefloor's edge | Footing past wall | crates/world/src/building/faults.rs:366 | 149 | name, how far, wall, limit | {name} reaches {x} past {wall}; most is {x}. | nothing |
| {wall} stands {} outside {name}: {name} no longer reaches it | Wall outside footing | crates/world/src/building/faults.rs:368 | 72 | wall, how far, name | {wall} stands {x} outside {name}. | nothing |
| {} off {}{} stands {} off {}, which has no wall on it: the footing was left where it was | Footing off wall | crates/world/src/building/faults.rs:414 | 118 | footing, how far, wall | {x} stands {x} off {wall}, which has no wall on it. | nothing |

## crates/world/src/building/figures.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| is in a unit this program does not convert | Figure: unit not converted | crates/world/src/building/figures.rs:5 | 42 | rule | Unit not converted. | nothing |
| its top level, {p}, is not a level with a level in this job | Figure: top level | crates/world/src/building/figures.rs:102 | 64 | path | {p}: not a level here. | nothing |
| the elevation of {}, its top level, is not known | Figure: elevation unknown | crates/world/src/building/figures.rs:103 | 54 | level | Elevation of {x} unknown. | nothing |
| its top is {} above its base; a wall's top is above its base | Figure: wall top below base | crates/world/src/building/figures.rs:128 | 66 | rule; heights | Top is {x} above base; must be above. | nothing |
| a layer of its type has no thickness, so its core line cannot be placed | Figure: layer no thickness | crates/world/src/building/figures.rs:144 | 71 | rule | Type layer has no thickness; core line can't be placed. | nothing |
| the openings in this wall (it has none)the opening_area of the one opening in this wallthe opening_area of each of the {} openings in this wall, added up | Formula text | crates/world/src/building/figures.rs:277 | 159 | what the quantity is | opening area of the one opening | nothing |
| the openings in this wall (it has none)the opening_area of the one opening in this wallthe opening_area of each of the {} openings in this wall, added up | Formula text | crates/world/src/building/figures.rs:277 | 159 | what the quantity is | opening area of each of {n} openings, added | nothing |
| where {} is in the wall is not known, so whether it fits cannot be checked | Opening place unknown | crates/world/src/building/figures.rs:296 | 80 | name | {x}: place in the wall unknown; fit unchecked. | nothing |
| {} starts {} before the start of its wall | Opening before wall start | crates/world/src/building/figures.rs:303 | 53 | name, how far | {x} starts {x} before its wall. | nothing |
| plan_length − the widths of the doors and of the windows whose sill is at the floor | Formula text | crates/world/src/building/figures.rs:330 | 83 | what the quantity is | plan length less door widths and sill-at-floor windows | nothing |
| {} has no size, so how much of the wall it takes is not known | Opening size unknown | crates/world/src/building/figures.rs:336 | 67 | name | {x}: no size; what it takes from the wall unknown. | nothing |
| the face up to that height less the parts of its openings below it | Formula text | crates/world/src/building/figures.rs:361 | 66 | what the quantity is | face to that height, less opening parts below | nothing |
| two lines of this wall give {:?} two heights | Two heights | crates/world/src/building/figures.rs:362 | 48 | name | Two lines of this wall give {name} two heights. | nothing |
| the face up to that height less the parts of its openings below it | Formula text | crates/world/src/building/figures.rs:367 | 66 | what the quantity is | face to that height, less opening parts below | nothing |
| {:?} is not a height entered on the line | Height missing | crates/world/src/building/figures.rs:369 | 44 | name | {name}: no height on the line. | nothing |
| {} has no size, so how much of the wall it takes is not known | Opening size unknown | crates/world/src/building/figures.rs:376 | 67 | name | {x}: no size; what it takes from the wall unknown. | nothing |
| for each outside corner, the corner board's length less the height the line enters, never less than nothing, added up | Formula text | crates/world/src/building/figures.rs:398 | 117 | what the quantity is | per outside corner, board length less line height, added | nothing |
| two lines of this wall give {:?} two heights | Two heights | crates/world/src/building/figures.rs:405 | 48 | name | Two lines of this wall give {name} two heights. | nothing |
| {:?} is not a height entered on the line | Height missing | crates/world/src/building/figures.rs:410 | 44 | name | {name}: no height on the line. | nothing |
| the wall's outside corners are not worked | Corners not worked | crates/world/src/building/figures.rs:412 | 41 | rule | Outside corners not worked. | nothing |
| the wall's outside corners are not worked | Corners not worked | crates/world/src/building/figures.rs:415 | 41 | rule | Outside corners not worked. | nothing |
| studsevery stud, king, jack and cripple of its frame, one stud each; a corner's and an intersection's extra studs not countedplate_lengthits bottom plate and two top platesheader_lengtha header over each opening, jack to jacksill_lengtha rough sill under each window | Formula text | crates/world/src/building/figures.rs:488 | 266 | what the quantity is | every stud, king, jack, cripple; corner and intersection extras not counted | nothing: states what is left out |
| studsevery stud, king, jack and cripple of its frame, one stud each; a corner's and an intersection's extra studs not countedplate_lengthits bottom plate and two top platesheader_lengtha header over each opening, jack to jacksill_lengtha rough sill under each window | Formula text | crates/world/src/building/figures.rs:488 | 266 | what the quantity is | a header over each opening, jack to jack | nothing |
| the head of {} is in the top plates: there is no room for its header | Header no room | crates/world/src/building/figures.rs:504 | 74 | opening | {x}: head in top plates; no room for header. | nothing |
| length of the footing's line on the plan | Formula text | crates/world/src/building/figures.rs:555 | 40 | what the quantity is | footing length on plan | nothing |
| plan_length × width × depth ÷ 27(plan_length × width × depth − {} CF that lies in {} and is counted there) ÷ 27 and  | Formula text | crates/world/src/building/figures.rs:587 | 128 | what the quantity is | (length x width x depth less {x} CF counted elsewhere) / 27 | nothing: states what is left out |
| the distance round the boundary on the plan{} ÷ 12 (entered in inches) | Formula text | crates/world/src/building/figures.rs:616 | 76 | what the quantity is | perimeter on plan | nothing |
| √(length on the plan{inches}² + ({} − {})²)end_offsetoffset | Formula text | crates/world/src/building/figures.rs:673 | 71 | what the quantity is | sqrt(plan length squared + rise squared) | nothing |
| true_length × the distance round the duct | Formula text | crates/world/src/building/figures.rs:679 | 41 | what the quantity is | true length x duct perimeter | nothing |
| true_length × the distance round the duct | Formula text | crates/world/src/building/figures.rs:685 | 41 | what the quantity is | true length x duct perimeter | nothing |
| its type gives no weight per foot: type what a foot of it weighs, from its shape's name or its maker's sheet | Beam weight missing | crates/world/src/building/figures.rs:724 | 108 | rule; what to type | No weight per foot. Type it from the shape name or maker's sheet. | nothing |
| its width, along its own x before it is turnedits depth, from its front to its backits height, from its undersidewidth × depth | Formula text | crates/world/src/building/figures.rs:819 | 126 | what the quantity is | width along its own x, before turning | nothing |
| blocking, hangers and doubled members are not in this count | Count note | crates/world/src/building/figures.rs:871 | 59 | what is not counted | Blocking, hangers, doubled members not counted. | nothing: states what is left out |
| joistsone joist at each multiple of the spacing from the first side, and one inside each edge that runs with them, each cut to the boundary | Formula text | crates/world/src/building/figures.rs:892 | 139 | what the quantity is | one joist at each spacing step plus one inside each edge, cut to boundary | nothing |
| joist_longestthe longest of its joists: the stock they are bought in is that length or the next up | Formula text | crates/world/src/building/figures.rs:894 | 98 | what the quantity is | longest joist; bought at that length or next up | nothing |
| rim_lengththe boundary's edges measured square to the joists: the band their ends meet | Formula text | crates/world/src/building/figures.rs:895 | 86 | what the quantity is | boundary edges square to joists: the band | nothing |
| the boundary is in a unit this program does not convertno boundary entered | Figure: unit | crates/world/src/building/figures.rs:900 | 74 | rule | Boundary unit not converted. | nothing |
| joists usually span the short way: say which way these run | Joists direction not said | crates/world/src/building/figures.rs:906 | 58 | what to say | Joist direction not said; usually the short way. | nothing |

## crates/world/src/building/model.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {:?} is not a way for joists to run: they span \"the short way\" or \"the long way\" | Joist way wrong | crates/world/src/building/model.rs:303 | 88 | value; list | {x}: joists span the short way or the long way. | nothing |
| {path}: {kind:#} is not a floor; the way joists span is said of a floor | Joist way on non-floor | crates/world/src/building/model.rs:310 | 73 | path, kind | {path}: {kind} isn't a floor. | nothing |
| {path} joists span: joists span \"the short way\" or \"the long way\" | Joist way wrong | crates/world/src/building/model.rs:314 | 71 | path | {path}: short way or long way. | nothing |
| {what}: is blank; mark it Unknown if nobody has it | Check: blank value | crates/world/src/building/model.rs:649 | 52 | what | {what}: blank. Mark Unknown if nobody has it. | nothing |
| {what}: is not a usable number (limit {:e} ft either way) | Check: not a usable number | crates/world/src/building/model.rs:658 | 63 | what, limit | {what}: not a usable number (limit {x} ft). | nothing |
| {path}: {kind:#} cannot carry a level; only a level can | Check: level on wrong kind | crates/world/src/building/model.rs:665 | 57 | path, kind | {path}: {kind} can't carry a level. | nothing |
| {path}: {kind:#} cannot carry a room's point; only a room can | Check: room point on wrong kind | crates/world/src/building/model.rs:676 | 63 | path, kind | {path}: {kind} can't carry a room point. | nothing |
| {path}: {kind:#} cannot carry a room line; only a room line can | Check: room line on wrong kind | crates/world/src/building/model.rs:693 | 65 | path, kind | {path}: {kind} can't carry a room line. | nothing |
| {path} room line: the two ends are the same point | Check: room line ends same | crates/world/src/building/model.rs:699 | 51 | path | {path}: room line ends at one point. | nothing |
| {path} room line: is {} ft long; a room line is longer than the {} ft two points are told apart by | Check: room line too short | crates/world/src/building/model.rs:703 | 112 | path, length, limit | {path}: room line {x} ft; must be over {x} ft. | nothing |
| {path}: has {} layers; a type takes up to {MAX_LAYERS} | Check: too many layers | crates/world/src/building/model.rs:716 | 58 | path, count, limit | {path}: {n} layers; most is {n}. | nothing |
| {path}: its layers add up to {} ft, not its thickness, {} ft | Check: layers don't add up | crates/world/src/building/model.rs:731 | 74 | path, sum, thickness | {path}: layers add to {x} ft, not {x} ft. | nothing |
| {path}: {kind:#} cannot carry a wall type; only a type can | Check: wall type on wrong kind | crates/world/src/building/model.rs:739 | 60 | path, kind | {path}: {kind} can't carry a wall type. | nothing |
| {path}: {kind:#} cannot carry a floor type; only a type can | Check: floor type on wrong kind | crates/world/src/building/model.rs:746 | 61 | path, kind | {path}: {kind} can't carry a floor type. | nothing |
| {path}: {kind:#} cannot carry an item; only a type can | Check: item on wrong kind | crates/world/src/building/model.rs:804 | 56 | path, kind | {path}: {kind} can't carry an item. | nothing |
| {path} item: is {:#}; an item is a piece of equipment, a fixture or a furnishing | Check: item kind | crates/world/src/building/model.rs:807 | 86 | path, kind | {path}: {kind} isn't equipment, fixture or furnishing. | nothing |
| {what}: drawn as: has to name a shape, or be left out | Check: drawn as | crates/world/src/building/model.rs:813 | 55 | what | {what}: Drawn as needs a shape name, or leave out. | nothing |
| {what}: priced as: has to name an assembly, or be left out | Check: priced as | crates/world/src/building/model.rs:816 | 60 | what | {what}: Priced as needs an assembly name, or leave out. | nothing |
| {what} weight: has to be nothing or more | Check: weight | crates/world/src/building/model.rs:826 | 42 | what | {what}: weight can't be below zero. | nothing |
| {path}: {kind:#} cannot carry an opening type; only a type can | Check: opening type wrong kind | crates/world/src/building/model.rs:834 | 64 | path, kind | {path}: {kind} can't carry an opening type. | nothing |
| {path} opening type: is for a {:?}; an opening type is for a Door or a Window | Check: opening type for | crates/world/src/building/model.rs:837 | 83 | path, kind | {path}: opening type is for door or window. | nothing |
| {path}: {kind:#} cannot carry a wall's line; only a wall or a footing can | Check: wall line wrong kind | crates/world/src/building/model.rs:846 | 75 | path, kind | {path}: {kind} can't carry a wall line. | nothing |
| {path} {it} line: the two ends are the same point | Check: line ends same | crates/world/src/building/model.rs:855 | 55 | path | {path}: both ends are one point. | nothing |
| {path} {it} line: is {} ft long; {kind:#} is longer than the {} ft two points are told apart by | Check: line too short | crates/world/src/building/model.rs:861 | 113 | path, length, limit | {path}: line is {x} ft; must be over {x} ft. | nothing |
| {path}: has a top level and a height; its top is held to a level or it is a height tall, one or the other | Check: top level and height | crates/world/src/building/model.rs:866 | 107 | path | {path}: top is held to a level or a height; not both. | nothing |
| {path}: has no top level and no height; enter one, or a height marked Unknown | Check: no top | crates/world/src/building/model.rs:867 | 79 | path | {path}: no top level or height. Enter one, or mark height Unknown. | nothing |
| {path} footing depth: is more than 20 ft, which is not a strip footing's depth; check the figure and its unit | Check: footing too deep | crates/world/src/building/model.rs:875 | 111 | path | {path}: footing deeper than 20 ft. Check figure and unit. | nothing |
| {path}: has a top offset but no top level; a wall a height tall has none | Check: top offset without level | crates/world/src/building/model.rs:884 | 74 | path | {path}: top offset needs a top level. | nothing |
| {path}: {kind:#} cannot carry an opening; only a door or a window can | Check: opening on wrong kind | crates/world/src/building/model.rs:893 | 71 | path, kind | {path}: {kind} can't carry an opening. | nothing |
| {path}: {kind:#} cannot carry a floor's boundary; only a floor can | Check: floor boundary wrong kind | crates/world/src/building/model.rs:903 | 68 | path, kind | {path}: {kind} can't carry a boundary. | nothing |
| {path}: {kind:#} cannot carry a run's type; only a type can | Check: run type wrong kind | crates/world/src/building/model.rs:925 | 61 | path, kind | {path}: {kind} can't carry a run type. | nothing |
| {path} run type: is for a {:?}; a run type is for a Duct, a Pipe, a Conduit, a Cable, a Beam, a Post or a PadFooting | Check: run type for | crates/world/src/building/model.rs:928 | 122 | path, kind, list | {path}: run type is for duct, pipe, conduit, cable, beam, post or pad footing. | nothing |
| {path} pad footing type: is round; a pad footing is square or rectangular, by a width and a depth | Check: pad footing round | crates/world/src/building/model.rs:933 | 99 | path | {path}: pad footing is square or rectangular. | nothing |
| {path} run type: a weight per foot is a beam's; a {} has none | Check: weight on non-beam | crates/world/src/building/model.rs:937 | 69 | path, kind | {path}: weight per foot is for beams. | nothing |
| {path} weight per foot: has to be more than nothing | Check: weight zero | crates/world/src/building/model.rs:941 | 53 | path | {path}: weight per foot must be above zero. | nothing |
| {path} run type: is round and has a depth; a round section has its diameter, as its width, and nothing else | Check: round with depth | crates/world/src/building/model.rs:946 | 109 | path | {path}: round section has diameter only. | nothing |
| {path} run type: is not round and has no depth; a section is round, by a diameter, or rectangular, by a width and a depth | Check: section | crates/world/src/building/model.rs:947 | 123 | path | {path}: section is round (diameter) or rectangular (width, depth). | nothing |
| {path} {name}: is over {MAX_SECTION_FT} ft across; that is not a duct or a pipe | Check: section too big | crates/world/src/building/model.rs:954 | 75 | path, name, limit | {path} {name}: over {x} ft across. | nothing |
| {path}: {kind:#} cannot carry a run's line; only a duct, a pipe, a conduit, a cable or a beam can | Check: run line wrong kind | crates/world/src/building/model.rs:962 | 99 | path, kind | {path}: {kind} can't carry a run line. | nothing |
| {path} line: its ends are one over the other; a beam runs along, and what stands is a post | Check: beam vertical | crates/world/src/building/model.rs:978 | 92 | path | {path}: ends one over the other. Beams run along; a post stands. | nothing |
| {path} line: is {} ft long; a run goes from one point to another | Check: run length | crates/world/src/building/model.rs:982 | 72 | path, length | {path}: run is {x} ft long; needs two points. | nothing |
| {path} line: its ends are one over the other; a beam runs along, and what stands is a post | Check: beam vertical | crates/world/src/building/model.rs:989 | 92 | path | {path}: ends one over the other. Use a post. | nothing |
| {path} line: it slopes {tilt:.1} degrees, more than the {MAX_BEAM_SLOPE_DEG} degrees a beam may; what stands is a post | Check: beam slope | crates/world/src/building/model.rs:993 | 107 | path, tilt, limit | {path}: slopes {x} degrees; over {x}. Use a post. | nothing |
| {path}: {kind:#} cannot carry a column's place; only a post or a pad footing can | Check: column place wrong kind | crates/world/src/building/model.rs:1033 | 82 | path, kind | {path}: {kind} can't carry a column place. | nothing |
| {path} {what}{why}; a pad footing has a thickness, and nobody gave one{why}; a post's top is above its base | Pad footing thickness missing | crates/world/src/building/model.rs:1044 | 117 | why | {why}; pad thickness not given. | nothing |
| {path}: {kind:#} cannot carry a placement; only equipment, a fixture or a fitting can | Check: placement wrong kind | crates/world/src/building/model.rs:1050 | 87 | path, kind | {path}: {kind} can't carry a placement. | nothing |
| {path} what it is: is blank; mark it Unknown if nobody has it | Check: blank what it is | crates/world/src/building/model.rs:1054 | 63 | path | {path}: blank. Mark Unknown if nobody has it. | nothing |
| {path} angle: is not an angle between −360 and 360 degrees | Check: angle | crates/world/src/building/model.rs:1064 | 60 | path | {path}: angle must be between -360 and 360. | nothing |
| {path} size: each of its three dimensions must be more than zero | Check: size | crates/world/src/building/model.rs:1071 | 66 | path | {path}: each dimension must be above zero. | nothing |
| {path}: {kind:#} cannot carry a fitting's kind; only a fitting can | Check: fitting kind wrong kind | crates/world/src/building/model.rs:1079 | 68 | path, kind | {path}: {kind} can't carry a fitting kind. | nothing |
| {path}: {kind:#} cannot carry connections; only equipment, a fixture or a fitting can | Check: connections wrong kind | crates/world/src/building/model.rs:1086 | 87 | path, kind | {path}: {kind} can't carry connections. | nothing |
| {path}: has {} connections; a thing takes up to {MAX_CONNECTORS} | Check: too many connections | crates/world/src/building/model.rs:1089 | 64 | path, count, limit | {path}: {n} connections; most is {n}. | nothing |
| {who}: is a {:?} connection and says what it carries; only a pipe connection does | Check: connection carries | crates/world/src/building/model.rs:1095 | 88 | who | {who}: only a pipe connection says what it carries. | nothing |
| {who} size: is over {MAX_SECTION_FT} ft across | Check: connection size | crates/world/src/building/model.rs:1104 | 41 | who, limit | {who} size: over {x} ft across. | nothing |

## crates/world/src/building/cabinet.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| its code is {code:?}: a code is one to four capital letters, like B or SB | Cabinet code bad | crates/world/src/building/cabinet.rs:195 | 73 | code; rule | {code}: use 1 to 4 capitals, like B or SB. | nothing |
| its {what} has no length, and the number after the letters does not give it: the number reads {} | Cabinet length missing | crates/world/src/building/cabinet.rs:205 | 104 | what; number read | {what}: no length; number reads {x}. | nothing |
| its {what} is {text:?}, and the number after the letters gives it (it reads {}): write {FROM_NUMBER:?} | Cabinet length differs from number | crates/world/src/building/cabinet.rs:209 | 103 | what, text, read | {what} is {text}; number says {x}. Write {x}. | nothing |
| it is {} and hangs: only a wall box hangs | Wall box on floor | crates/world/src/building/cabinet.rs:216 | 47 | rule | Only a wall box hangs. Say how far up. | nothing |
| it is a wall box and stands on the floor: a wall box hangs, say how far up | Box hangs but is not a wall box | crates/world/src/building/cabinet.rs:216 | 74 | rule | Only a wall box hangs. | nothing |
| what it is drawn as has to name a shape, or box | Cabinet drawn as | crates/world/src/building/cabinet.rs:219 | 47 | rule | Drawn as: name a shape or box. | nothing |
| how sure it is reads something other than Assumed: a cabinet rule is the trade's habit and the maker's catalog decides, so it is Assumed | Cabinet rule status | crates/world/src/building/cabinet.rs:228 | 136 | rule: trade habit; Assumed | Cabinet rule is Assumed; maker's catalog governs. | nothing: carries flag |
| {l} reads the width in inches: {l}42 is 42 in wide | Cabinet code reading | crates/world/src/building/cabinet.rs:241 | 60 | letter; example | {l}42 is 42 in wide. | nothing |
| {l} reads four digits, the width then the height: {l}3342 is 33 in wide and 42 in high | Cabinet code reading | crates/world/src/building/cabinet.rs:242 | 96 | letter; example | {l}3342 is 33 wide, 42 high. | nothing |
| {code} reads {width} in wide: no box is made wider than {WIDEST} in, a sheet's length | Cabinet too wide | crates/world/src/building/cabinet.rs:250 | 88 | code, width, limit | {code} {x} in wide; most is {x} in. | nothing |
| {code} cannot be read: a width or a height of nothing. {} | Cabinet code unreadable | crates/world/src/building/cabinet.rs:270 | 65 | code | {code}: width or height is zero. | nothing |
| {code} is not a code: letters, then figures | Not a code | crates/world/src/building/cabinet.rs:281 | 45 | code | {code}: not a code. Letters, then figures. | nothing |
| ; {h} in is not a stocked height (stocked: {}) | Height not stocked | crates/world/src/building/cabinet.rs:297 | 57 | height; stocked | ; {h} in not stocked ({list}) | nothing |
| ; {width} in is not a stocked width ({stock}) | Width not stocked | crates/world/src/building/cabinet.rs:300 | 47 | width; stocked | ; {x} in not stocked ({list}) | nothing |
| {rule}: the first two digits of {digits} are the width in inches; {}{unstocked} | Cabinet width rule | crates/world/src/building/cabinet.rs:301 | 84 | rule; digits | {rule}: first two digits {x} are width in inches. | nothing |
| {rule}: the number {digits} is the width in inches; {}{unstocked} | Cabinet width rule | crates/world/src/building/cabinet.rs:301 | 70 | rule; digits | {rule}: number {x} is width in inches. | nothing |
| {h} in{rule}: the last two digits of {digits} are the height in inches; {}{unstocked_height} | Cabinet height rule | crates/world/src/building/cabinet.rs:305 | 95 | rule; digits | {rule}: last two digits {x} are height in inches. | nothing |
| {name} was made by the rule for {}: {} wide, {} deep and {} high; Assumed{} | Box made by rule | crates/world/src/building/cabinet.rs:310 | 107 | name, rule, sizes; Assumed | {name}: by {rule}, {x} wide, {x} deep, {x} high. Assumed. | nothing: carries flag |
| ; {width} in is not a stocked width of {code}; {h} in is not a stocked height of {code}, so it is a made-to-order box | Made-to-order | crates/world/src/building/cabinet.rs:316 | 127 | code, width, height | {x} in and {x} in not stocked for {code}: made to order. | nothing |
| ; {width} in is not a stocked width of {}, so it is a made-to-order box | Made-to-order width | crates/world/src/building/cabinet.rs:317 | 78 | width, code | {x} in not stocked for {code}: made to order. | nothing |
| ; {h} in is not a stocked height of {}, so it is a made-to-order box | Made-to-order height | crates/world/src/building/cabinet.rs:318 | 79 | height, code | {x} in not stocked for {code}: made to order. | nothing |
| what it is reads {is:?}: a base, a wall box, a tall box or a filler | Cabinet kind bad | crates/world/src/building/cabinet.rs:368 | 69 | value | {x}: not base, wall box, tall box or filler. | nothing |
| its number reads {reads:?}: the width, or the width then the height | Cabinet number bad | crates/world/src/building/cabinet.rs:369 | 66 | value | {x}: number is width, or width then height. | nothing |
| its {what} has nothing in it: a length, or {FROM_NUMBER:?} | Cabinet length empty | crates/world/src/building/cabinet.rs:376 | 53 | what | {what}: nothing; give a length. | nothing |
| where it stands reads {t:?}: \"on the floor\", or \"hung 54 in up\" | Cabinet stand bad | crates/world/src/building/cabinet.rs:389 | 70 | value | {x}: use "on the floor" or "hung 54 in up". | nothing |
| the stocked {what} read {p:?}: whole inches, like 12, 15, 18 in | Stocked sizes bad | crates/world/src/building/cabinet.rs:399 | 68 | what, value | Stocked {what}: {x}. Whole inches, like 12, 15, 18. | nothing |
| the stocked widths read {p:?}: whole inches, like 12, 15, 18 in | Stocked widths bad | crates/world/src/building/cabinet.rs:409 | 66 | value | Stocked widths: {x}. Whole inches. | nothing |
| how sure it is reads {other:?}, which is not Known, Assumed or Unknown | Cabinet sureness bad | crates/world/src/building/cabinet.rs:416 | 69 | value | {x}: not Known, Assumed or Unknown. | nothing |
| {typed} has no number after its letters: {} | Cabinet code no number | crates/world/src/building/cabinet.rs:468 | 50 | typed | {typed}: no number after the letters. | nothing |
| {typed} is not in the tool chest, and no cabinet rule reads {letters}. The letters the rules read are {}.{how} | Cabinet code not found | crates/world/src/building/cabinet.rs:479 | 119 | typed, letters, list | {typed}: not in items; no rule for {letters}. Rules read: {list}. | nothing |

## crates/world/src/building/room_figures.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {} does not fit its wall, so what it takes off this room's walls is not known | Opening doesn't fit wall | crates/world/src/building/room_figures.rs:130 | 83 | name | {x} doesn't fit its wall. Takeoff from walls unknown. | nothing: states what is left out |
| the side of the room from ({}, {}) to ({}, {}) lies along no wall's face | Room side along no wall | crates/world/src/building/room_figures.rs:158 | 96 | coordinates | Side ({x},{x}) to ({x},{x}) lies on no wall. | nothing |
| where {} is in its wall is not known, so what it takes off this room's walls is not | Opening place unknown | crates/world/src/building/room_figures.rs:167 | 89 | name | {x}: place unknown. Wall takeoff unknown. | nothing: states what is left out |
| where {} is in its wall is not known, so where it cuts this room's floor line is not | Opening place unknown | crates/world/src/building/room_figures.rs:219 | 90 | name | {x}: place unknown. Floor line cut unknown. | nothing: states what is left out |
| the leg that turns the corner over {name}, {} by {} ({:.2} SF), is not in this area: add it where the top is priced by area. | Counter leg not counted | crates/world/src/building/room_figures.rs:322 | 141 | name, size, area | Leg over {name}, {x} by {x} ({x} SF): not counted here. Price the top by area. | nothing: states what is left out |
| its line is in a unit this program does not convert | Unit not converted | crates/world/src/building/room_figures.rs:421 | 51 | rule | Line unit not converted. | nothing |
| the floor inside the faces of the walls round its point | Formula text | crates/world/src/building/room_figures.rs:437 | 55 | what it is | floor inside wall faces | nothing |
| the area to the center lines of the walls round its point | Formula text | crates/world/src/building/room_figures.rs:438 | 57 | what it is | area to wall center lines | nothing |
| the distance round the room at the faces of its walls | Formula text | crates/world/src/building/room_figures.rs:439 | 53 | what it is | perimeter at wall faces | nothing |
| round the room at its walls' faces, its floor line cut at each door into runs of wall; each run of 2 ft or more, one receptacle outlet for every 12 ft or part (no point more than 6 ft from one: NEC 2023 210.52(A)(1) and (A)(2), as Mike Holt's Understanding the 2023 NEC gives them); a room with no door is one run all the way round | Formula text | crates/world/src/building/room_figures.rs:440 | 331 | what the count is | receptacles: one per 12 ft of wall run, none more than 6 ft from one (NEC 210.52(A)); no door is one run | NEC cite: manual |
| for the rooms NEC 210.52(A) covers (kitchen, family room, dining room, living room, sunroom, parlor, library, den, bedroom, recreation room and the like): fireplaces, stationary appliances and fixed cabinets also break wall space and are not drawn; a bathroom, a hallway, a foyer and a kitchen's counters have rules of their own (210.52(D), (H), (I), (C)), not worked here | Receptacle rule scope | crates/world/src/building/room_figures.rs:441 | 372 | which rooms; what is not drawn | NEC 210.52(A) rooms. Bath, hall, foyer, kitchen counters have their own rules; not worked. | nothing: states what is left out |
| the room's floor line along its walls: each side of the room at its walls' faces that lies along a wall, less the doorways in it (a door to demolish is filled in and is no doorway), nothing for a side along a room line; what stands inside the room is taken with it | Formula text | crates/world/src/building/room_figures.rs:442 | 264 | what it is | floor line along walls, less doorways; room lines count none | nothing |
| the room's wall run, less the length of its walls' faces that things set in place cover at the floor (what is hung on a wall covers nothing, nor does what is to demolish; two things over the same length count it once) | Formula text | crates/world/src/building/room_figures.rs:443 | 217 | what it is | wall run less what things cover at the floor | nothing |
| each side of the room at its walls' faces × the height of the wall it is against, less the part of each door and window in that wall along the side | Formula text | crates/world/src/building/room_figures.rs:444 | 147 | what it is | each side at wall faces x wall height, less doors and windows | nothing |
| the height its level's rooms find their walls at is not known | Level wall height unknown | crates/world/src/building/room_figures.rs:500 | 61 | rule | Wall height at this level unknown. | nothing |
| {path}#{K_ROOM}{}#{K_ROOM_LINE}{} cannot be placed ({}), so what bounds the rooms of this level is not known | Wall unplaced | crates/world/src/building/room_figures.rs:506 | 123 | name, why | {x} can't be placed ({why}); room bounds unknown. | nothing |
| {path}#{K_ROOM}{wall}#{K_WALL}{} cannot be placed ({why}), so what bounds the rooms of this level is not known | Wall unplaced | crates/world/src/building/room_figures.rs:521 | 123 | name, why | {x} can't be placed ({why}); room bounds unknown. | nothing |
| its point is in a unit this program does not convertits point is not known | Unit not converted | crates/world/src/building/room_figures.rs:593 | 74 | rule | Room point unit not converted. | nothing |
| {} has no area yet: its point is in the space {} has. Part the two with a wall or a room line, and each gets its own. | Room shares space | crates/world/src/building/room_figures.rs:602 | 129 | name; what to do | {x}: no area; shares its space. Part with a wall or room line. | nothing |
| its outline counts on {one}, whose height is {how} | Outline counts on one wall height | crates/world/src/building/room_figures.rs:631 | 56 | one; how | Outline counts on {x}, height {how}. | nothing |
| its outline counts on {} and {last}, whose heights are {how} | Outline counts on several | crates/world/src/building/room_figures.rs:632 | 71 | list; how | Outline counts on {x} and {x}, heights {how}. | nothing |
| {} ({}) is cut to {} ({}), whose line or thickness is {}{:?} | Wall cut to another | crates/world/src/building/room_figures.rs:654 | 94 | a, b, why | {a} cut to {b}: {why}. | nothing |
| assumes {} does not bound this room: it cannot be placed ({why}) | Assumes wall doesn't bound room | crates/world/src/building/room_figures.rs:664 | 73 | name, why | Assumes {x} doesn't bound this room ({why}). | nothing |
| less {} ft behind {} set against the walls1 thing{things} things | Less items against walls | crates/world/src/building/room_figures.rs:722 | 76 | length, name | less {x} ft behind {name} | nothing |
| the walls round this room close at their faces and not on their lines: two of them stop short of each other by less than a wall's thickness, and the area to their centers runs out through the gap. Draw them to meet | Walls don't close at faces | crates/world/src/building/room_figures.rs:777 | 214 | what; fix | Walls stop short at their faces; area to centers runs through the gap. Draw them to meet. | nothing |

## crates/world/src/building/shape.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {text:?} has no comparison: it takes two figures with one of > >= < <= between them (width >= 30 in) | Shape condition missing comparison | crates/world/src/building/shape.rs:112 | 100 | text; rule | {text}: needs one comparison, like width >= 30 in. | nothing |
| {text:?} has more than one comparison: it takes two figures with one of > >= < <= between them | Shape condition too many | crates/world/src/building/shape.rs:125 | 94 | text | {text}: one comparison only. | nothing |
| {name:?} is not something a shape can be worked from: it has its width, depth and height | Shape figure source | crates/world/src/building/shape.rs:136 | 88 | name | {name}: shapes work from width, depth, height. | nothing |
| shape {shape:?}, block {}, There when: {why} | Shape: There when | crates/world/src/building/shape.rs:153 | 52 | shape, block, why | Shape {x}, block {n}, There when: {why} | nothing |
| {} is {} and {} is {}: both sides are lengths or both are plain numbers | Shape comparison mix | crates/world/src/building/shape.rs:158 | 95 | a, b | {a} and {b}: both lengths or both numbers. | nothing |
| {} is {}: both sides are lengths or both are plain numbers | Shape comparison mix | crates/world/src/building/shape.rs:161 | 70 | a | {a}: both sides lengths or both numbers. | nothing |
| a shape has to be called something, with no space at either end of its name | Shape name rule | crates/world/src/building/shape.rs:177 | 75 | rule | Shape needs a name, no spaces at the ends. | nothing |
| {BOX:?} is the plain box and is not a shape to write over | Shape name is the box | crates/world/src/building/shape.rs:180 | 58 | name | {name} is the plain box. | nothing |
| shape {:?} has {} blocks; a shape has at most {MOST_BLOCKS} | Too many blocks | crates/world/src/building/shape.rs:186 | 64 | shape, count, limit | Shape {x} has {n} blocks; most is {n}. | nothing |
| shape {:?}, block {}, {what}: {text:?} {why} | Block fault | crates/world/src/building/shape.rs:196 | 59 | shape, block, what, text, why | Shape {x}, block {n}, {what}: {text} {why} | nothing |
| it holds on {on}, but on an item {w} wide, {d} deep and {h} high it would stand {} {past}; a shape has to hold on a smaller item too, so write the figure from the item's sizes | Shape sticks out on a smaller item | crates/world/src/building/shape.rs:215 | 202 | where, on what | Holds here; on an item {x} x {x} x {x} it would stand {x} {past}. Write from the item's sizes. | nothing |
| on an item {w} wide, {d} deep and {h} high it would stand {} {past}; a shape is held inside its item at every size, so write the figure from the item's sizes | Shape sticks out | crates/world/src/building/shape.rs:216 | 180 | item sizes, how far | On an item {x} x {x} x {x} it would stand {x} {past}. Write from item sizes. | nothing |
| shape {:?}, block {}: on {item} ({sizes}) its {axis} runs from {} to {}, which {}; {axis} to has to be more than {axis} fromhas no thicknessis backwards | Shape axis range | crates/world/src/building/shape.rs:243 | 189 | shape, block, item, axis, range | Shape {x}, block {n}: {axis} runs {x} to {x}; to must exceed from. | nothing |
| shape {:?}, block {}: its {axis} runs from {} to {} (on an item {sizes}, and the same way at every size a shape is tried at), which {}; {axis} to has to be more than {axis} fromhas no thicknessis backwards | Shape axis range | crates/world/src/building/shape.rs:262 | 240 | shape, block, axis, range | Shape {x}, block {n}: {axis} runs {x} to {x}; to must exceed from. | nothing |
| shape {:?}, block {}: on {item} ({w} wide, {d} deep and {h} high) it would stand {} {}; a shape is held inside its item | Shape outside item | crates/world/src/building/shape.rs:286 | 158 | shape, block, item, sizes, how far | Shape {x}, block {n}: on {item} would stand {x} {x}. | nothing |
| shape {shape:?}, block {}, {what}: {why} | Shape block fault | crates/world/src/building/shape.rs:405 | 50 | shape, block, what, why | Shape {x}, block {n}, {what}: {why} | nothing |
| shape {shape:?}, block {}, {what}: {:?} comes out as {}; a figure of a shape is a length (write a fixed size with its unit: 4 in, 100 mm; only 0 stands without one) | Shape figure not a length | crates/world/src/building/shape.rs:409 | 181 | shape, block, what, text | Shape {x}, block {n}, {what}: {text} isn't a length. Write unit: 4 in. | nothing |
| shape {shape:?}, block {}, {what}: comes to no figure | Shape figure no result | crates/world/src/building/shape.rs:413 | 60 | shape, block, what | Shape {x}, block {n}, {what}: no figure. | nothing |
| {said:?} is not something a thing can be drawn as. There are: {} | Drawn as unknown | crates/world/src/building/shape.rs:493 | 70 | said; list | {x}: no such shape. {list}. | nothing |

## crates/world/src/building/to_draw.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| drawn aswhat one of it is drawn as, inside the box of its sizes | Formula text | crates/world/src/building/to_draw.rs:56 | 63 | what it is | what one is drawn as, inside its sizes | nothing |
| height is to its{:?}the bottom, the center or the top of its section: where its heights are taken to | Formula text | crates/world/src/building/to_draw.rs:156 | 104 | where heights are taken to | bottom, center or top of its section | nothing |
| it has no opening entered, so it is not cut in its wall | Not cut in wall | crates/world/src/building/to_draw.rs:365 | 55 | reason | No opening entered; not cut in its wall. | nothing |
| where it is or how big it is is not known, so it is not cut in its wall | Not cut in wall | crates/world/src/building/to_draw.rs:372 | 71 | reason | Place or size unknown; not cut in its wall. | nothing |
| it runs past the end of {}, so it is not cut in it | Not cut in wall | crates/world/src/building/to_draw.rs:373 | 56 | reason | Runs past the end of {x}; not cut. | nothing |
| it stands taller than {}, so it is not cut in it | Not cut in wall | crates/world/src/building/to_draw.rs:374 | 54 | reason | Taller than {x}; not cut. | nothing |
| its size is not known and its height is to its top or its bottom, so its center line cannot be placed | Center line unplaced | crates/world/src/building/to_draw.rs:409 | 101 | reason | Size unknown, height to top or bottom; center can't be placed. | nothing |
| its base's height above its level is not knownits height is not known | Base height unknown | crates/world/src/building/to_draw.rs:424 | 69 | reason | Base height above level unknown. | nothing |
| its type's width and depth are not known | Type size unknown | crates/world/src/building/to_draw.rs:432 | 40 | reason | Type width and depth unknown. | nothing |

## crates/world/src/building/clash.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| walls and floors are not tested against each other, nor wall against wall, nor floor against floor; a footing is tested against neither, nor against another footing | Clash test scope | crates/world/src/building/clash.rs:93 | 164 | what is not tested | Not tested: wall to floor, wall to wall, floor to floor, footings. | nothing: states what is left out |
| a joint is not a clash: each run is left out a little way either side of where it is joined | Clash test scope | crates/world/src/building/clash.rs:94 | 91 | joints | Joints aren't clashes; runs stop short of them. | nothing: states what is left out |
| a door or a window is a hole in its wall: nothing is tested against what fills it | Clash test scope | crates/world/src/building/clash.rs:95 | 81 | openings | Openings are holes; what fills them isn't tested. | nothing: states what is left out |
| joined to {name}'s {connection} connection and goes on {} inside it | Clash: joined run | crates/world/src/building/clash.rs:214 | 71 | name, connection, how far | Joined to {name}'s {conn}; goes {x} inside it. | nothing |
| in each other; by how much could not be worked out | Clash: overlap not worked | crates/world/src/building/clash.rs:252 | 50 | why | In each other; amount not worked out. | nothing |
| its outline could not be cut into triangles | Clash: outline not cut | crates/world/src/building/clash.rs:365 | 43 | reason | Outline can't be cut into triangles. | nothing |
| its size is not known, so it has no shape to test | Clash: no shape | crates/world/src/building/clash.rs:399 | 49 | reason | No size; no shape to test. | nothing |
| a beam, a post and a pad footing are not tested against walls, floors, footings or each other: framing bears on framing (a post under a beam, a beam in a wall's line, a pad under a post); each is tested against every run and every thing set in place | Clash test scope | crates/world/src/building/clash.rs:428 | 249 | what is not tested; what is | Beams, posts, pads aren't tested against walls, floors, footings. Framing bears on framing. | nothing: states what is left out |
| a clearance is a length of more than nothing | Clearance zero | crates/world/src/building/clash.rs:883 | 44 | rule | Clearance must be above zero. | nothing |
| a clearance of more than {MAX_CLEARANCE_FT} ft is every two things in a room: ask for less | Clearance too big | crates/world/src/building/clash.rs:886 | 80 | limit | Clearance over {x} ft hits everything. Ask for less. | nothing |
| it is to demolish, and in nothing's way once the work is done | Demolish note | crates/world/src/building/clash.rs:912 | 61 | why left out | To demolish: out of the way once done. | nothing |

## crates/world/src/building/takeoffs.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| what is joined to what was not worked out: {why} | What joins what not worked | crates/world/src/building/takeoffs.rs:232 | 51 | why | Joints not worked: {why}. | nothing |
| {} cannot be drawn: its size is not known. | Can't be drawn | crates/world/src/building/takeoffs.rs:401 | 48 | name | {name} can't be drawn: no size. | nothing |

## crates/world/src/building/network.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| its size is not known and its height is to its top or its bottom, so its center line cannot be placed | Center line unplaced | crates/world/src/building/network.rs:215 | 101 | reason | Size unknown, height to top or bottom; center can't be placed. | nothing |
| where its connection {} is, is not known | Connection place unknown | crates/world/src/building/network.rs:249 | 46 | name | Connection {name}: place unknown. | nothing |
| the job has more than {MAX_POINTS} run ends and connections to join: ask for one level or one system | Too many ends | crates/world/src/building/network.rs:261 | 96 | limit | Over {n} run ends. Ask for one level or system. | nothing |
| systems_meetruns of the systems {} are joined in one network | Network note | crates/world/src/building/network.rs:370 | 66 | systems | Runs of {x} joined in one network. | nothing |
| domains_meetconnections of {} are joined in one network | Network note | crates/world/src/building/network.rs:374 | 61 | systems | Connections of {x} joined in one network. | nothing |
| over_connectiona run passes over a thing's connection, with no fitting there | Run passes connection, no fitting | crates/world/src/building/network.rs:388 | 76 | rule | Run passes a connection; no fitting there. | nothing |
| joined_mid_runa run or a connection meets another run along its length, with no fitting there | Run meets run, no fitting | crates/world/src/building/network.rs:390 | 93 | rule | Run meets another along its length; no fitting. | nothing |
| smaller_downstreama drain narrows downstream: {} in leaving where {} in comes in | Drain narrows | crates/world/src/building/network.rs:431 | 92 | sizes | Drain narrows downstream: {x} in out, {x} in in. | nothing |

## crates/world/src/building/connections.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {name:?} is not something a connection's place can be worked from: it has the item's width, depth and height | Connection place source | crates/world/src/building/connections.rs:147 | 108 | name | {name}: places work from the item's width, depth, height. | nothing |
| {item:?}: the {name} connection's {which} figure | Connection figure | crates/world/src/building/connections.rs:164 | 51 | item, name, which | {item}: {name} connection {which} figure | nothing |
| {who}, {:?}, comes out as {}; a figure of a place is a length (write a fixed length with its unit: 4 in, 100 mm; only 0 stands without one) | Connection figure not a length | crates/world/src/building/connections.rs:170 | 152 | who, text | {who} {text}: not a length. Write unit: 4 in. | nothing |
| {item:?}: the {} connection's {word} figure, {}, puts it {} {way} the item ({}); a connection is on the item or inside it | Connection outside item | crates/world/src/building/connections.rs:215 | 150 | item, name, word, value | {item}: {name} connection {word} {x} is outside the item; keep it on or in. | nothing |
| {}: {what}; across {}, back {}, up {}; {faces}{sized}; {}: {} | Connection summary | crates/world/src/building/connections.rs:251 | 101 | name, what; place; faces; size | {name}: {what}; across {x}, back {x}, up {x}; {faces} | nothing |
| {item:?} has {} connections; an item takes up to {MAX_CONNECTORS} | Too many connections | crates/world/src/building/connections.rs:296 | 63 | item, count, limit | {item}: {n} connections; most is {n}. | nothing |
| {item:?}: a connection has to be called something, with no space at either end of its name (connection {}) | Connection name rule | crates/world/src/building/connections.rs:300 | 112 | item, which | {item}: connection {n} needs a name, no spaces at the ends. | nothing |
| {item:?} has a connection called {:?} already: each connection of an item has a name of its own | Connection name taken | crates/world/src/building/connections.rs:303 | 99 | item, name | {item} already has connection {name}. | nothing |
| {item:?}: the {} connection takes a {} and says it carries {}; only a pipe connection says what it carries (cold, hot, waste, vent, storm or gas) | Connection carries | crates/world/src/building/connections.rs:307 | 163 | item, name, kind, carries | {item}: {name} takes a {kind} and carries {x}; only a pipe says what it carries. | nothing |
| {item:?}: the {} connection's place is said to be Known; a place is Known only where somebody measures it on the thing | Connection place Known | crates/world/src/building/connections.rs:311 | 124 | item, name | {item}: {name} place is Known only if measured on the item. | nothing |
| {item:?}: the {} connection's place is said to be Unknown; a place nobody has is no row: give it, or take the connection away | Connection place Unknown | crates/world/src/building/connections.rs:312 | 131 | item, name | {item}: {name} place Unknown; give it or remove the connection. | nothing |
| {item:?}: the {} connection does not say where its place is from; every place does | Connection place source | crates/world/src/building/connections.rs:316 | 88 | item, name | {item}: {name} place needs a source. | nothing |
| {item:?}: the {} connection's size is Unknown; leave the size out where nobody has it | Connection size Unknown | crates/world/src/building/connections.rs:321 | 91 | item, name | {item}: {name} size Unknown; leave it out. | nothing |
| {item:?}: the {} connection's size is said to be Known; a size is Known only where somebody measures it on the thing | Connection size Known | crates/world/src/building/connections.rs:324 | 122 | item, name | {item}: {name} size Known only if measured on the item. | nothing |
| {item:?}: the {} connection's size has to be more than nothing | Connection size zero | crates/world/src/building/connections.rs:327 | 68 | item, name | {item}: {name} size must be above zero. | nothing |
| {item:?}: the {} connection's size is over {MAX_SECTION_FT} ft across | Connection size too big | crates/world/src/building/connections.rs:330 | 67 | item, name, limit | {item}: {name} size over {x} ft. | nothing |

## crates/world/src/view.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {} has no pitch or no surface, and might be what tips it | Note on a roof with no pitch | crates/world/src/view.rs:628 | 62 | name; what it might be | {name}: no pitch or surface; may be what tips it. | nothing |
| That is more than what it is a percentage of. If {} % was meant, enter it again. | Percent over its basis | crates/world/src/view.rs:759 | 86 | value | More than its basis. Enter {x}% again if meant. | nothing |
| That is a large markup. If {} % was meant, enter it again. | Large markup | crates/world/src/view.rs:762 | 64 | value | Large markup. Enter {x}% again if meant. | nothing |
| {name}'s allowance of {} is no longer carried in the price: it is priced by its cost lines now. | Allowance replaced by cost lines | crates/world/src/view.rs:793 | 103 | name, amount | {name}: allowance of {$} now priced by cost lines. | nothing |
| {name}'s allowance is no longer carried in the price: it is priced by its cost lines now. | Allowance replaced by cost lines | crates/world/src/view.rs:794 | 91 | name | {name}: allowance now priced by cost lines. | nothing |
| The planes that stay changed with it: the job cost was ${} and is ${}. | Planes changed price | crates/world/src/view.rs:813 | 82 | job cost before and after | Planes changed: job cost {$} to {$}. | nothing |
| What is priced on the roof changed with it: the job cost was {} and is {}. | Roof lines changed price | crates/world/src/view.rs:821 | 86 | before and after | Roof lines changed: job cost {$} to {$}. | nothing |
| {went}; none of them had come to a figure, so the price is as it was | Lines changed, none had a figure | crates/world/src/view.rs:840 | 70 | what; price unchanged | {went}. None had a figure; price unchanged. | nothing |
| counted twice: {roof} is priced whole, and {named} priced on {} own as well: what both carry (its sheathing, its shingles) is in the price twice; take one of the two off{more}itstheir | Counted twice: roof and its parts | crates/world/src/view.rs:872 | 194 | roof, named; what is double | Counted twice: {roof} priced whole and {named} on its own. Remove one. | "what both carry (its sheathing, its shingles)": the lines |
| nothing is priced on {n} thing{} that could be ({}): {} in no line and no total aboveit isthey are | Things not priced | crates/world/src/view.rs:881 | 121 | count, which; where it stands | Not priced: {n} {kind} ({list}). In no line or total. | nothing: states what is left out |
| {n} thing{} priced by an allowance and no cost line ({money}): {} carried in the job cost and the price as {}, and noted as such, until {} given cost lines iss areit isthey arean allowanceallowancesit isthey are | Things priced by allowance only | crates/world/src/view.rs:922 | 241 | count, money, how carried | {n} {kind} on allowance only ({$}): in job cost and price as allowance, until given cost lines. | nothing: states what is left out |
| the totalit comes to more than can be held to the cent | Amount too big | crates/world/src/view.rs:945 | 54 | rule | Amount too large to hold. | nothing |
| {room}'s line {line:?} ({} EA, {} {}) is in the price beside {lines} set in {room} in that division: if it stands for {them}, take the line off.them | Possible double count | crates/world/src/view.rs:1031 | 173 | room, line, qty; what else is priced | {room}: {line} ({x} EA) beside {lines} in the same division. Remove if it stands for them. | nothing |
| counted twice: {room}'s walls are priced by its wall area, and {named} board of {} own: the board on those walls is in the price twice; take one of the two off{more}itstheir | Counted twice: room board | crates/world/src/view.rs:1158 | 184 | room, named | Counted twice: {room} walls priced by area and {named} board on its own. Remove one. | nothing |
| the line has no cost type, so it is in no row of the recap | Line with no cost type | crates/world/src/view.rs:1473 | 58 | why | No cost type: in no recap row. | nothing |
| {what} has not been entered; enter a percentage, 0 if there is none | Percent not entered | crates/world/src/view.rs:1503 | 69 | what | {what} not entered. Enter percent, or 0. | nothing |
| there is no job cost: no line with a cost type and no allowance comes to a figure | No job cost | crates/world/src/view.rs:1509 | 81 | why | No job cost: no line or allowance has a figure. | nothing |
| profit is taken on the job cost and the overhead together, and the overhead has no figure: {} | Profit without overhead | crates/world/src/view.rs:1513 | 99 | why | Profit needs overhead, which has no figure: {x}. | nothing |
| it leaves out {n} line{}, named below: it is the price of the lines in the job cost, not of the job | Price leaves lines out | crates/world/src/view.rs:1526 | 110 | count | Leaves out {n} lines, named below. Price of lines in job cost, not the job. | nothing: states what is left out |

## crates/world/src/vif.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| One passes through the other: a hole to cut. Where is still to verify. | Clash note: passes through | crates/world/src/vif.rs:511 | 70 | what; where unverified | Passes through: hole to cut. Where: verify. | nothing |
| Set against the other, not in its way. Where it stands is still to verify. | Clash note: set against | crates/world/src/vif.rs:512 | 74 | what | Set against, not in the way. Where: verify. | nothing |
| In the same space{by}. Measure either one. | Clash note: same space | crates/world/src/vif.rs:515 | 46 | by how much | In the same space{by}. Measure either. | nothing |

## crates/world/src/fieldsheet.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {text:?} is not a reference this program wrote (a thing, then the value: wall-0001 level height) | Field sheet reference not read | crates/world/src/fieldsheet.rs:127 | 96 | text; example | {text}: not a reference. Like wall-0001 level height. | nothing |
| a run through a wall or a floor is a hole to cut, and where it is is looked at: there is no length to type for it | Penetration has no length | crates/world/src/fieldsheet.rs:217 | 113 | reason | Hole to cut: looked at, no length to type. | nothing |
| a thing set against another is looked at: there is no length to type for it | Set against: no length | crates/world/src/fieldsheet.rs:219 | 75 | reason | Set against: looked at, no length. | nothing |
| two things in the same space are settled by measuring either one: each has a row of its own where it has a value to measure | Same space: measure either | crates/world/src/fieldsheet.rs:221 | 123 | reason | Same space: measure either; each has its own row. | nothing |
| what to do about a thing in the way of a wall that comes down (cap it, reroute it or take it out) is decided, not measured | Demolish decision | crates/world/src/fieldsheet.rs:227 | 122 | reason | In the way of demolition: cap, reroute or remove; decided, not measured. | nothing |
| Measure the quantity of the line \"{line}\" ({}), with its unit, like 72 SF. | Quantity to measure | crates/world/src/fieldsheet.rs:252 | 84 | line, unit; example | Measure quantity of "{line}" ({unit}), like 72 SF. | nothing |
|  Put bottom, center or top before the reading to say where it was shot to. | Height basis hint | crates/world/src/fieldsheet.rs:256 | 74 | how | Put bottom, center or top before the reading. | nothing |
| nothing on it is a value to measure; priced lines rest on it and it is looked at | Nothing to measure | crates/world/src/fieldsheet.rs:266 | 80 | reason | Nothing to measure; looked at. | nothing |
| {} looked at, not measured: no reading is typed for it | Looked at | crates/world/src/fieldsheet.rs:266 | 60 | name | {x} looked at, not measured. | nothing |
| {} looked at, not measured: no reading is typed for it | Looked at | crates/world/src/fieldsheet.rs:269 | 60 | name | {x} looked at, not measured. | nothing |
| the price is {} (it had no figure before) | Price now known | crates/world/src/fieldsheet.rs:310 | 47 | value | Price {x} (no figure before). | nothing |
| no question is left to verify in the field | No questions | crates/world/src/fieldsheet.rs:344 | 42 | state | Nothing left to verify. | nothing |
| 1 question is left to verify in the field | One question left | crates/world/src/fieldsheet.rs:345 | 41 | count | 1 left to verify. | nothing |
| {n} questions are left to verify in the field | Questions left | crates/world/src/fieldsheet.rs:346 | 50 | count | {n} left to verify. | nothing |
| , with {} still riding on {them}{} (it rests on something not yet measured) | Rests on unmeasured | crates/world/src/fieldsheet.rs:350 | 89 | reason | rests on unmeasured values | nothing: carries flag |
| the workbook turned what was written into a date. Write it as a length with its unit (8 ft 6 in), and format the cell as text | Workbook turned text into a date | crates/world/src/fieldsheet.rs:397 | 125 | fix | Cell became a date. Write 8 ft 6 in; format as text. | nothing |
| it says where a height was shot to and gives no length | Height without a length | crates/world/src/fieldsheet.rs:420 | 54 | reason | Says what height was shot to; no length. | nothing |
| clash cleared: {} and {} are no longer in each other's way | Clash cleared | crates/world/src/fieldsheet.rs:478 | 70 | a, b | Clash cleared: {a} and {b}. | nothing |
| clash confirmed, now a finding: {} and {}{}; everything it rests on is Known | Clash confirmed | crates/world/src/fieldsheet.rs:479 | 94 | a, b | Clash confirmed, now a finding: {a} and {b}. | "everything it rests on is Known": the flag |
| a new clash to verify in the field: {} and {}{} | New clash | crates/world/src/fieldsheet.rs:484 | 65 | a, b | New clash to verify: {a} and {b}. | nothing |
| this is not a field sheet: no row of it has the headings Reference and As found | Not a field sheet | crates/world/src/fieldsheet.rs:494 | 79 | rule | Not a field sheet. Needs Reference and As found. | nothing |
| row {number}: has something as found ({found}) and no reference: it cannot be told which value it measures | Row has reading, no reference | crates/world/src/fieldsheet.rs:514 | 107 | row, found | Row {n}: {found} with no reference. | nothing |
| row {number}: measures the same value as row {first} ({key}); one row for each value | Row repeats a value | crates/world/src/fieldsheet.rs:526 | 88 | row, first, key | Row {n} repeats row {n} ({key}). | nothing |
| the sheet had {had} and the job has {}, {status} ({}) | Sheet vs job | crates/world/src/fieldsheet.rs:568 | 68 | had, has, status, source | Sheet had {x}; job has {x}, {status} ({source}). | nothing |
| no figure of its own (it has no The job has and How sure columns) | No figure of its own | crates/world/src/fieldsheet.rs:572 | 65 | rule | No figure of its own. | nothing |
|  It has been measured since the sheet went out. | Measured since sheet went out | crates/world/src/fieldsheet.rs:574 | 47 | reason | Measured since the sheet went out. | nothing |
| row {} ({who}): {}, and it says {}.{since} It is not put over what the job has without --anyway | Row differs; not applied | crates/world/src/fieldsheet.rs:575 | 117 | row, who, values | Row {n} ({who}): {x}, says {x}. Not applied without --anyway. | nothing |
| row {} ({who}): the job has {}, Known ({}); this row says {}. A second measurement that differs is not put over it without --anyway | Second measurement differs | crates/world/src/fieldsheet.rs:579 | 158 | row, who, values | Row {n} ({who}): job has {x} Known ({src}); row says {x}. Not applied without --anyway. | nothing |
| measured in the field (the row names no one)measured in the field by {} | Source default | crates/world/src/fieldsheet.rs:582 | 77 | reason | Measured in the field (no name). | nothing |
| the job could not be tried before it was changed: {why} | Job not tried first | crates/world/src/fieldsheet.rs:599 | 58 | why | Job couldn't be tried first: {why}. | nothing |

## crates/world/src/export.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| Each amount is a formula: change a quantity or a price here and the amounts, the recap and the price follow.Each line of the estimate, as figures. | Estimate sheet note | crates/world/src/export.rs:169 | 146 | that amounts are formulas | Amounts are formulas: change a quantity or price and the recap follows. | nothing |
| this amount is the job's figure, not a formula: it is not this quantity times this price | Amount not a formula | crates/world/src/export.rs:201 | 88 | why | Job figure, not quantity x price. | nothing |
| as written: leaves out {n} with no figure | Recap note | crates/world/src/export.rs:246 | 46 | what is left out | Leaves out {n} with no figure. | nothing: states what is left out |
| as written: {}, {} of it rests on something assumed${:.2} | Recap note | crates/world/src/export.rs:248 | 72 | figures; Assumed share | {x}, {$} of it Assumed. | nothing: carries flag |
| as written: {n} thing{} priced by an allowance and no cost line, carried in the price as allowances: {} | Recap note | crates/world/src/export.rs:264 | 120 | count, allowance | {n} on allowance only, carried as allowances: {list}. | nothing: states what is left out |
| Left out of the job cost, and of everything taken on it: {}1 line{} lines | Left out note | crates/world/src/export.rs:307 | 85 | list | Left out of job cost: {list}. | nothing: states what is left out |
| as written: {}as written: leaves out {out_of_them}, named above | Recap note | crates/world/src/export.rs:338 | 64 | left out | Leaves out {x}, named above. | nothing: states what is left out |
| in the job cost, and in none of the sixteen: each such line has no division on the Estimate sheet | Recap note | crates/world/src/export.rs:356 | 97 | reason | In job cost, in no division: no division on the line. | nothing |
| {note}; as written: leaves out {} with no figure ({}) | Recap note | crates/world/src/export.rs:361 | 67 | note; count | {note}; leaves out {n} with no figure ({list}). | nothing: states what is left out |
| Allowancescarried in the job cost as allowances, as the recap has them; the sixteen, what is in no division and these come to the job cost | Recap note | crates/world/src/export.rs:370 | 138 | what the totals come to | Allowances carried as in the recap; divisions, none, and these make job cost. | nothing |
| {title}: suppliers, side by side (the lines made of a material) | Suppliers sheet title | crates/world/src/export.rs:381 | 64 | title | {title}: suppliers side by side. | nothing |
| only the subcontractor's list is cut to one division | Sub list note | crates/world/src/export.rs:442 | 52 | cut to one division | Sub list cut to one division. | nothing |
| no system called {name:?}: this job has no systems | No such system | crates/world/src/export.rs:454 | 50 | name | No system {name}; job has none. | nothing |
| no system called {name:?}: this job has {}{n:?} | No such system | crates/world/src/export.rs:455 | 56 | name, list | No system {name}. Has: {list}. | nothing |
| only the subcontractor's list is cut to one system | Sub list note | crates/world/src/export.rs:458 | 50 | cut to one system | Sub list cut to one system. | nothing |
| Not in this list: {} with no cost type, so the estimate does not say whose it is1 line{} lines | Left off the list | crates/world/src/export.rs:483 | 106 | count; why | Not in list: {n} with no cost type. | nothing: states what is left out |
| Quantities only, by what is bought and the unit it is bought by. None of our prices are in this list. | Lens description | crates/world/src/export.rs:493 | 101 | what it is | Quantities by what is bought. No prices. | nothing |
| {without} of its lines {} no quantity: {}hashave{} ({}) | Lines with no quantity | crates/world/src/export.rs:512 | 78 | count, which | {n} of its lines have no quantity: {list}. | nothing: states what is left out |
| Scope and quantities only: the lines of the estimate whose cost type is Subcontract. None of our prices are in this list. | Lens description | crates/world/src/export.rs:528 | 121 | what it is | Subcontract scope and quantities. No prices. | nothing |
| {left} other {}, {whose}, {} not in this listlinelinesare | Lens left out | crates/world/src/export.rs:566 | 72 | count, which | {n} other {kind} ({whose}) not in list. | nothing: states what is left out |
| Every line of the estimate with its hours, what is ordered, its cost type, its division and its code. No overhead, no profit and no price are in this list. | Lens description | crates/world/src/export.rs:574 | 155 | what it is | Every line: hours, order, cost type, division, code. No overhead, profit or price. | nothing |
| The job cost leaves out {}: those with no figure or no cost type, each said on its line1 line{left} lines | Job cost leaves out | crates/world/src/export.rs:609 | 113 | which | Job cost leaves out {list}: no figure or cost type. | nothing: states what is left out |
| {} and {}one passes through the other: a hole to cut, and where is still to verify | Clash note | crates/world/src/export.rs:637 | 94 | what | Passes through: hole to cut. Where: verify. | nothing |
| {} and {}set against the other, not in its way: where it stands is still to verify | Clash note | crates/world/src/export.rs:638 | 94 | what | Set against, not in the way. Where: verify. | nothing |
| Nothing: every value that can be measured is Known, and no clash is a question. | Nothing to verify | crates/world/src/export.rs:656 | 79 | state | Nothing to verify. | nothing |

## crates/world/src/lines.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {name:?} cannot be used in a formula; a name entered on a line is plain words: small letters and digits, starting with a letter | Formula name bad | crates/world/src/lines.rs:31 | 127 | name | {name}: not usable in a formula. Small letters and digits. | nothing |
| {name:?} already means something on a line; give the input another name | Formula name taken | crates/world/src/lines.rs:34 | 71 | name | {name} already means something. Use another. | nothing |
| uses stretch_out, but the line has no stretch-out. Give the two together: the quantity, and with it the stretch-out it uses (at the command line, --with \"stretch_out=19 1/2 in\") | Stretch-out missing | crates/world/src/lines.rs:42 | 179 | rule; command | Needs stretch_out; give it with the quantity. | command text |
| uses {:?}, which takes a height the line enters as {:?}, and the line has none | Formula height missing | crates/world/src/lines.rs:72 | 86 | name, height | {name} needs a height ({x}) the line doesn't have. | nothing |
| uses {name}, which is {}; a formula works in lengths, areas and counts, and comes out in CY when its lengths make a volume. Price the line by {name} alone, with its waste on the linea thickness, in inchesin {other} | Formula unit | crates/world/src/lines.rs:92 | 225 | name, unit; rule | {name} is {unit}. Price the line by {name} alone, waste on the line. | nothing |
| a {} has no figure of its own to take a quantity froma {} has {} | No figure for a quantity | crates/world/src/lines.rs:105 | 82 | kind | {kind} has no figure to take a quantity from. | nothing |
| uses {:?}, which is not a figure of this thing ({has}) and is not a value entered on the line. A count is typed as a plain number | Formula name unknown | crates/world/src/lines.rs:106 | 136 | name, has | {name}: not a figure of this thing ({list}) or a value on the line. | "A count is typed as a plain number" |
| is {name:?}, which is a factor, not a quantity | Formula is a factor | crates/world/src/lines.rs:127 | 46 | name | {name} is a factor, not a quantity. | nothing |
| divides by 27, and a volume is already given in CY with the ÷ 27 worked in for you: take the ÷ 27 out | Formula divides by 27 | crates/world/src/lines.rs:145 | 101 | rule | Volume is already in CY. Remove / 27. | nothing |
| is made of a factor and plain numbers, which is a factor, not a quantity | Formula is a factor | crates/world/src/lines.rs:153 | 72 | rule | Factor and plain numbers; not a quantity. | nothing |
| orders in {}, which is what the line already comes out in | Order unit same | crates/world/src/lines.rs:168 | 63 | unit | Orders in {unit}: same as the line. | nothing |
| has an order factor in {:?}; for a line in {quantity_unit} ordered by the {} it is {times:?} (so many {} to the {quantity_unit}) or {over:?} (so many {quantity_unit} to the {}) | Order factor form | crates/world/src/lines.rs:175 | 176 | unit, forms | Order factor: {x} or {x}. | nothing |
| the formula comes out too small to tell from zero | Formula too small | crates/world/src/lines.rs:195 | 49 | rule | Comes to less than zero can tell. | nothing |
| it comes to less than half a cent and would be written as $0.00 | Under half a cent | crates/world/src/lines.rs:222 | 63 | rule | Under half a cent; reads $0.00. | nothing |
| it comes to more than can be held to the cent | Over the cent limit | crates/world/src/lines.rs:223 | 45 | rule | Too large to hold to the cent. | nothing |
| its price is $0.00 as entered: nothing is charged for it | Price is $0.00 | crates/world/src/lines.rs:230 | 56 | rule | Price $0.00: nothing charged. | nothing |
| the line's quantity is 0, so it comes to nothing | Quantity 0 | crates/world/src/lines.rs:233 | 48 | rule | Quantity is 0: comes to nothing. | nothing |
| the line has no quantity to price: a figure it is worked out from is not known | No quantity to price | crates/world/src/lines.rs:281 | 78 | why | No quantity: an input is Unknown. | nothing |
| the element's assembly is not known ({}), so what its lines come to is not | Assembly unknown | crates/world/src/lines.rs:333 | 80 | name | Assembly unknown ({x}); line totals unknown. | nothing |
| the line is made of the element's material, and the element does not say what it is made of | Material not said | crates/world/src/lines.rs:352 | 91 | rule | Made of the element's material; none said. | nothing |
| $/{priced}{whose} is priced in {}, and this line comes out in {priced} | Unit mismatch | crates/world/src/lines.rs:369 | 77 | whose, unit, priced | {whose} priced in {unit}; line is in {unit}. | nothing |
| quantity × (1 + waste ÷ 100), rounded up to a whole numberquantity × (1 + waste ÷ 100) | Waste rule | crates/world/src/lines.rs:447 | 86 | how rounded | quantity x (1 + waste / 100), rounded up | nothing |
| a {kind:?} has no figure an allowance is a rate on | Allowance on wrong kind | crates/world/src/lines.rs:499 | 50 | kind | {kind} has no figure for an allowance rate. | nothing |
| the detail is not whole: {how_many} cannot be extended. {description:?}: {why}{more} | Detail not whole | crates/world/src/lines.rs:523 | 80 | count, description, why | Detail not whole: {n} can't be extended. {desc}: {why} | nothing: states what is left out |
| {} of its {} lines come{} to nothing because the quantity is 0: {} | Lines at zero | crates/world/src/lines.rs:532 | 90 | count, which | {n} of {n} lines come to nothing: quantity 0: {list}. | nothing: states what is left out |
| its {name} is nothing, and a price cannot be spread over nothing | Can't spread | crates/world/src/lines.rs:545 | 66 | name | {name} is zero; a price can't spread over it. | nothing |
| difference ÷ allowance × 100the allowance is $0.00, and a difference is not a share of nothingdifference ÷ allowance × 100 | Allowance zero | crates/world/src/lines.rs:559 | 122 | rule | Allowance $0.00; no difference to share. | nothing |

## crates/world/src/derive.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| is in a unit this program does not convert | Unit not converted | crates/world/src/derive.rs:34 | 42 | rule | Unit not converted. | nothing |
| no outline in a unit this program converts | No outline | crates/world/src/derive.rs:95 | 42 | rule | No outline in a unit this converts. | nothing |
| no eave line in a unit this program converts | No eave line | crates/world/src/derive.rs:102 | 44 | rule | No eave line in a unit this converts. | nothing |
| no eave height in a unit this program converts | No eave height | crates/world/src/derive.rs:106 | 46 | rule | No eave height in a unit this converts. | nothing |
| plane {plane} has its eave entered on the wrong edge, by the evidence of {witness}; no length on that plane is given until its eave is settled | Eave on wrong edge | crates/world/src/derive.rs:161 | 142 | plane, witness | Plane {n}: eave entered on the wrong edge, by {x}. No length given until settled. | nothing |
| it is priced from the price list under {name:?}, and the price list has no price for that item yet | No price for an item | crates/world/src/derive.rs:333 | 98 | name | No price for {name} in the price list. | nothing |
| it is priced from the price list as {name:?}, and the job has {} materials of that name ({}); use the path | Name matches several materials | crates/world/src/derive.rs:334 | 118 | name, count | {name}: {n} materials. Use the path. | nothing |
| what the element is made of is not known ({}) | Material unknown | crates/world/src/derive.rs:339 | 51 | why | Material unknown ({x}). | nothing |
| the element is made of {name:?}, and the job has no material of that name | Material not in job | crates/world/src/derive.rs:347 | 73 | name | Material {name} not in job. | nothing |
| the element is made of {name:?}, and the job has {} materials of that name ({}); use the path | Name matches several materials | crates/world/src/derive.rs:348 | 105 | name, count | {name}: {n} materials. Use the path. | nothing |
| the surface of its {} on the slope, added upone plane{} planes | Formula text | crates/world/src/derive.rs:444 | 74 | what | slope surface, added | nothing |
| the true length of its {said} lines, added upthe roof has no planes | Formula text | crates/world/src/derive.rs:465 | 69 | what | true length of {x} lines, added | nothing |
| the true length of its {said} lines, added up{p} has no length{}: {} | Formula text | crates/world/src/derive.rs:470 | 87 | what | true length of {x} lines, added | nothing |
| the true length of its one {said} linethe true length of its {} {said} lines, added up | Formula text | crates/world/src/derive.rs:472 | 96 | what | true length of {n} {x} lines, added | nothing |
| no pitch entered: the rafters' length is along the slope | Rafter note | crates/world/src/derive.rs:486 | 56 | no pitch | No pitch: rafter length is along the slope. | nothing |
| it has no eave: the rafters run up the plane from its eave | Rafter note | crates/world/src/derive.rs:487 | 58 | no eave | No eave: rafters run up from the eave. | nothing |
| raftersone rafter at each multiple of the spacing along the eave from its first end, and one inside each rake, each cut to the outline | Formula text | crates/world/src/derive.rs:502 | 134 | what | one rafter per spacing along the eave, one inside each rake, cut to outline | nothing |
| rafter_lengththe lengths of its rafters on the slope, added: each one's length on the plan × slope_factor | Formula text | crates/world/src/derive.rs:503 | 105 | what | rafter lengths on slope: plan length x slope factor | nothing |
| rafter_longestthe longest of its rafters on the slope: the stock they are bought in is that length or the next up | Formula text | crates/world/src/derive.rs:504 | 113 | what | longest rafter on slope; bought at that length or next up | nothing |
| the roof has no planesa plane of the roof has no rafters counted | Count note | crates/world/src/derive.rs:546 | 64 | what is left out | Plane has no rafters counted. | nothing: states what is left out |
| √(plan_length² + rise²); rise = the difference in height between the two ends, each height = eave height + pitch ÷ 12 × distance from the plane's eave line | Formula text | crates/world/src/derive.rs:618 | 155 | what | sqrt(plan length squared + rise squared); rise from end heights | nothing |
| {base}; lengths not entered in feet are converted to feet first (inches ÷ 12) | Formula note | crates/world/src/derive.rs:625 | 79 | rule | {base}; inches converted to feet. | nothing |
| {kind:#} lies on {want}; this one names {n} | Line lies on planes | crates/world/src/derive.rs:643 | 50 | kind, want, n | {kind} lies on {want}; this names {n}. | nothing |
| names plane {p}, which is not in the job | Plane not in job | crates/world/src/derive.rs:656 | 45 | plane | Plane {p} not in job. | nothing |
| the line does not run along the outline of plane {p}: {whereabouts} {off:.4} ft off it | Line off plane outline | crates/world/src/derive.rs:672 | 86 | plane, where, off | Line is {x} ft off plane {p}'s outline. | nothing |
| {name} is level, but plane {p} puts this line's ends at {} and {}; check which edge of the plane is entered as its eave | Eave conflict, level line | crates/world/src/derive.rs:703 | 138 | name, plane, heights | {name} is level; plane {p} puts ends at {x} and {x}. Check its eave edge. | nothing |
| {name} climbs the slope, but plane {p} puts both ends of this line at {}; check which edge of the plane is entered as its eave | Eave conflict, climbing line | crates/world/src/derive.rs:704 | 139 | name, plane, height | {name} climbs; plane {p} puts both ends at {x}. Check its eave edge. | nothing |
| the planes disagree about the height of the line's {label}: {}. The line as drawn does not fit these pitches and eave heights | Planes disagree on height | crates/world/src/derive.rs:720 | 132 | label, values | Planes disagree on {label}: {x}. Line doesn't fit these pitches and eaves. | nothing |

## crates/world/src/plan_set.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| the plan of {} does not fit {} at {} with its dimensions and a 1/2 in margin; at {} it does | Plan sheet doesn't fit | crates/world/src/plan_set.rs:396 | 115 | name, paper, scale, scale that fits | Plan {x} doesn't fit {paper} at {scale}; fits at {scale}. | nothing |
| the plan of {} does not fit {} at any scale this program draws at (the finest is {}); give a larger paper | Plan sheet doesn't fit | crates/world/src/plan_set.rs:397 | 123 | name, paper, finest | Plan {x} doesn't fit {paper} at any scale (finest {scale}). Use larger paper. | nothing |
| the plan of {} does not fit {} at {} with its dimensions and a 1/2 in margin; at {} it does | Plan sheet doesn't fit | crates/world/src/plan_set.rs:411 | 115 | name, paper, scale | Plan {x} doesn't fit {paper} at {scale}; fits at {scale}. | nothing |
| the plan of {} fits no paper this program writes ({} is the largest) at any scale it draws at | Plan fits no paper | crates/world/src/plan_set.rs:412 | 105 | name, largest | Plan {x} fits no paper (largest {paper}). | nothing |
| --date is the day to letter on the title box, as 2026-11-22 or 11/22/2026: {t:?} is not a day of the calendar | Date bad | crates/world/src/plan_set.rs:466 | 112 | typed; examples | {t}: not a date. Use 2026-11-22 or 11/22/2026. | nothing |
| PLAN NORTH IS UP THE PAGE; TRUE NORTH IS NOT SET.DOOR SWINGS ARE NOT SET.DIMENSIONS ARE TO THE WALLS' LINES AS DRAWN. OPENINGS ARE TO THEIR CENTERS. | Sheet note | crates/world/src/plan_set.rs:666 | 148 | what the plan is | PLAN NORTH IS UP; TRUE NORTH NOT SET. | nothing |
| PLAN NORTH IS UP THE PAGE; TRUE NORTH IS NOT SET.DOOR SWINGS ARE NOT SET.DIMENSIONS ARE TO THE WALLS' LINES AS DRAWN. OPENINGS ARE TO THEIR CENTERS. | Sheet note | crates/world/src/plan_set.rs:666 | 148 | what dimensions are to | DIMENSIONS TO WALL LINES; OPENINGS TO CENTERS. | nothing |
| NO OVERALL ON THE {} SIDE{}: {} SO THE STRINGS DO NOT ADD TO IT. | Sheet note | crates/world/src/plan_set.rs:670 | 82 | side; why | NO OVERALL ON {side}: STRINGS DON'T ADD TO IT. | nothing: states what is left out |
| A WALL OFF SQUARE MAKES THE PLAN RUN PAST THE WALLS THERE, | Sheet note | crates/world/src/plan_set.rs:670 | 58 | why | WALL OFF SQUARE: PLAN RUNS PAST WALLS THERE. | nothing |
| THE WALLS THERE DO NOT REACH ACROSS THE WHOLE PLAN, | Sheet note | crates/world/src/plan_set.rs:670 | 51 | why | WALLS DON'T REACH ACROSS THE PLAN. | nothing |
| A WALL OFF SQUARE IS DIMENSIONED ALONG ITSELF; THE ANGLE BETWEEN WALLS IS LETTERED AT THE CORNER. | Sheet note | crates/world/src/plan_set.rs:673 | 97 | off-square walls | OFF-SQUARE WALL DIMENSIONED ALONG ITSELF; ANGLE AT CORNER. | nothing |
| A STRING ALONG A WALL INSIDE THE PLAN GIVES, FROM THE WALL'S FIRST END, THE START OF A RUN OF CABINETS OR FIXTURES, ITS LENGTH, AND WHAT IS LEFT. | Sheet note | crates/world/src/plan_set.rs:676 | 145 | inside strings | STRING ALONG A WALL: START, LENGTH, REMAINDER OF A RUN. | nothing |
| A ROOM LINE (LONG DASHES) PARTS ROOMS WHERE NO WALL STANDS; IT IS NO WALL. | Sheet note | crates/world/src/plan_set.rs:679 | 74 | room line | ROOM LINE (LONG DASH) PARTS ROOMS; NOT A WALL. | nothing |
| THIS SHEET DOES NOT SHOW PIPES, DUCTS, WIRING OR THE FRAME. | Sheet note | crates/world/src/plan_set.rs:681 | 59 | what isn't shown | NO PIPES, DUCTS, WIRING OR FRAME ON THIS SHEET. | nothing: states what is left out |
| {} ON THIS SHEET RUN OVER EACH OTHER OR OVER A LINE AND CANNOT BE READ: THE WRITER OF THE SET HAS THEIR LIST.FIGURE OR NAMEFIGURES OR NAMES | Sheet note | crates/world/src/plan_set.rs:683 | 145 | count; where list is | {n} OVERLAP AND CAN'T BE READ. | writer's list: the plan set command |
| {} SET IN PLACE ARE DRAWN AS THEIR OUTLINES{}.CABINET OR FIXTURECABINETS AND FIXTURES; {hung} DASHED HANG ABOVE THE CUT | Sheet note | crates/world/src/plan_set.rs:689 | 133 | how drawn | {n} DRAWN AS OUTLINES. | nothing |
| {} NO FIGURE IN THE JOB: THEIR STRINGS ARE FROM THE LINES AS DRAWN AND CARRY VIF.WALL HASWALLS HAVE | Sheet note | crates/world/src/plan_set.rs:708 | 105 | count; flag | {n} HAVE NO FIGURE: STRINGS ARE AS DRAWN; VIF. | nothing: carries flag |
| NOT LETTERED, NOTHING THAT STANDS CLOSES ROUND THEIR POINTS: {}. | Sheet note | crates/world/src/plan_set.rs:718 | 70 | what is unlettered | NOT LETTERED: NOTHING CLOSES ROUND THEM: {list}. | nothing: states what is left out |
| {} DRAWN WITH NO NAME IN IT: TOO SMALL, OR HUNG OVER THE FLOOR.THING ISTHINGS ARE | Sheet note | crates/world/src/plan_set.rs:775 | 87 | count; why | {n} NO NAME SHOWN: TOO SMALL, OR OFF THE FLOOR. | nothing: states what is left out |
| the lettering {:?} is {:.2} pt high, under 3/32 in | Lettering too small | crates/world/src/plan_set.rs:1727 | 57 | text, size | Lettering {x} is {x} pt, under 3/32 in. | nothing |
| the lettering {:?} runs outside the sheet's frame | Lettering outside frame | crates/world/src/plan_set.rs:1730 | 53 | text | Lettering {x} runs outside the frame. | nothing |
| the lettering {:?} runs across the edge of a box | Lettering over a box | crates/world/src/plan_set.rs:1735 | 52 | text | Lettering {x} crosses a box edge. | nothing |
| the lettering {:?} has a line drawn through it | Lettering struck | crates/world/src/plan_set.rs:1756 | 50 | text | Lettering {x} has a line through it. | nothing |
| unlettered: {n} letters could not be lettered as written ({}) | Unlettered | crates/world/src/plan_set.rs:1828 | 72 | count, list | Unlettered: {n} ({list}). | nothing |
|   north arrow: plan north, up the page (true north is not set) | Sheet report | crates/world/src/plan_set.rs:1845 | 62 | what | north arrow: plan north (true north not set) | nothing |
|   lettering: {} pieces, smallest {:.2} pt (3/32 in is 6.75 pt) | Sheet report | crates/world/src/plan_set.rs:1892 | 71 | pieces, smallest | lettering: {n} pieces, smallest {x} pt (limit 6.75). | nothing |

## crates/world/src/plans.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {said} is not a scale drawings are made at (the nearest are {}): a dimension read wrong gives this, and so does a sheet printed smaller than it was drawn, which is still true to its dimension. Check the dimension the scale was set from before the walls are trusted and  | Odd drawing scale | crates/world/src/plans.rs:176 | 277 | scale, nearest | {said}: not a drawing scale (nearest {list}). Check the dimension, then trust the walls. | "a sheet printed smaller than it was drawn": manual |
| these were not moved when the sheet's scale or place was changed: check each against the sheet | Traces not moved with scale change | crates/world/src/plans.rs:239 | 94 | what to do | Not moved with the scale change: check each against the sheet. | nothing: carries flag |
| {path}: a {kind:?} cannot carry a drawing's page and scale; only a Drawing can | Drawing fields on wrong kind | crates/world/src/plans.rs:252 | 80 | path, kind | {path}: {kind} can't carry a page and scale. | nothing |
| {path}: its file's fingerprint is not sixteen hexadecimal digits | File fingerprint bad | crates/world/src/plans.rs:265 | 66 | path | {path}: file fingerprint not valid. | nothing |
| {path} place on the plan: is not a usable point | Place unusable | crates/world/src/plans.rs:270 | 49 | path | {path}: place on the plan unusable. | nothing |
| {path} scale: its two points are not usable numbers | Scale points bad | crates/world/src/plans.rs:275 | 53 | path | {path}: scale points not numbers. | nothing |
| {path} scale: its two points are one point; a scale is the distance between two places on the drawing | Scale points same | crates/world/src/plans.rs:280 | 103 | path | {path}: scale points are one point. | nothing |
| {path} scale: its two points are not both on the page, which is {} by {} | Scale points off page | crates/world/src/plans.rs:284 | 86 | path, page | {path}: scale points off the page ({x} by {x}). | nothing |
| {path}: a layer is switched off by a name that is not usable | Layer name bad | crates/world/src/plans.rs:292 | 62 | path | {path}: layer name not usable. | nothing |
| {path}: what it was lined up by is not two usable points | Line-up points bad | crates/world/src/plans.rs:299 | 58 | path | {path}: line-up points unusable. | nothing |
| {path}: an earlier scale of it is not a scale | Earlier scale bad | crates/world/src/plans.rs:304 | 47 | path | {path}: earlier scale isn't a scale. | nothing |
| the plan file's path is not text this program can keep | Plan path not text | crates/world/src/plans.rs:335 | 54 | rule | Plan path can't be kept. | nothing |
| the sheet could not be written beside the job ({}): {e} | Sheet write failed | crates/world/src/plans.rs:354 | 66 | where, error | Sheet not written beside the job ({x}): {e} | nothing |
| scan {called}.{ext}, cut {} above its floor ({taken}) | Scan label | crates/world/src/plans.rs:356 | 63 | name, cut height, taken | scan {name}.{ext}, cut {x} above floor ({taken}) | nothing |
| {storey} is a {other:?}, not a level: a drawing is laid under the level it is a plan of | Drawing on non-level | crates/world/src/plans.rs:371 | 86 | storey, kind | {storey} is {kind}, not a level. | nothing |
| its lower-left corner put at the plan's corner; not yet lined up with anything | Scan corner | crates/world/src/plans.rs:381 | 78 | state | Placed at the plan's corner; not lined up. | nothing |
| {drawing}: that scale does not work out to a distance | Scale gives no distance | crates/world/src/plans.rs:496 | 52 | drawing | {drawing}: scale gives no distance. | nothing |
| {drawing} has no scale yet: give it one before lining it up | Line up needs scale | crates/world/src/plans.rs:534 | 58 | drawing | {drawing}: set scale before lining up. | nothing |
| {drawing} has no scale: calibrate it from one dimension before tracing over it | Trace needs scale | crates/world/src/plans.rs:590 | 77 | drawing | {drawing}: set scale before tracing. | nothing |
| {type_path} is not a wall type with a thickness | Wall type without thickness | crates/world/src/plans.rs:638 | 44 | type | {type} is not a wall type with a thickness. | nothing |
| found on sheet ; if what is to be laid is another drawing of the sheet, lay it on a level of its own (plumbline level), or take these walls away first (plumbline remove <file> <wall>, one wall at a time) to lay this one in their place | Walls already laid | crates/world/src/plans.rs:663 | 234 | why; what to do | Lay on another level, or remove these walls first. | command text |
| {level} already has {already} wall{} {source}: laying it again would make two of each. Take those away first if it is to be laid again{other} | Walls already on level | crates/world/src/plans.rs:664 | 148 | level, count, source | {level} already has {n} walls {source}: laying again doubles them. Remove them first. | nothing |
| a wall seen from one side needs the wall type it is to be laid as | Wall type needed | crates/world/src/plans.rs:677 | 65 | rule | Wall seen from one side needs a wall type. | nothing |
| {why}; and the job could not be put back as it was ({worse}) | Could not restore | crates/world/src/plans.rs:711 | 64 | why, worse | {why}; job couldn't be restored ({worse}). | nothing |

## crates/world/src/carries.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| worked from what is drawn above and below this line; it is not an engineer's finding | Carry note | crates/world/src/carries.rs:42 | 84 | what it is | From drawn work above and below. Not an engineer's finding. | nothing |
| {what}, {} levels up, lies over this line with nothing drawn between them, for {}, which comes down: not counted | Load above not counted | crates/world/src/carries.rs:169 | 126 | what, levels, for | {what}, {n} levels up, over this line, for {x}, which comes down: not counted. | nothing: states what is left out |
| {what}, {} levels up, lies over this line with nothing drawn between them, for {} | Load above | crates/world/src/carries.rs:169 | 95 | what, levels, for | {what}, {n} levels up, over this line, for {x}. | nothing |
| which way the joists of the floor above run is not said | Joist way not said | crates/world/src/carries.rs:176 | 55 | rule | Floor above: joist direction not said. | nothing |
| a roof is over this wall: whether it bears here is not worked (only eaves are) | Roof over wall | crates/world/src/carries.rs:180 | 78 | rule | Roof over this wall: bearing not worked (eaves only). | nothing: states what is left out |
| {what}, {} levels down, is under this line with nothing drawn between them, for {}, which comes down: not counted | Load below not counted | crates/world/src/carries.rs:196 | 127 | what, levels, for | {what}, {n} levels down, under this line, for {x}, which comes down: not counted. | nothing: states what is left out |
| {what}, {} levels down, is under this line with nothing drawn between them, for {} | Load below | crates/world/src/carries.rs:196 | 96 | what, levels, for | {what}, {n} levels down, under this line, for {x}. | nothing |
| nothing found under it for {} (no footing)nothing found under it for {}: it stands on the floor alone there, which is ordinary for a partition | Nothing under it | crates/world/src/carries.rs:202 | 154 | for | Nothing found under it for {x}; stands on the floor, as a partition does. | nothing |
| nothing is drawn under it, and it has no length | Nothing under it | crates/world/src/carries.rs:205 | 47 | rule | Nothing under it; no length. | nothing |
| Known: every position it was worked from is Known | All Known | crates/world/src/carries.rs:213 | 49 | flag | Known: all positions Known. | nothing: carries flag |
| {}: it rests on positions that are not Known: {} | Rests on not Known | crates/world/src/carries.rs:215 | 60 | what | {x} rests on positions not Known: {list}. | nothing: carries flag |
| {wall} is {} {}, not a wall: only a wall carries or stands on anything | Not a wall | crates/world/src/carries.rs:826 | 84 | wall, kind | {wall} is {kind}, not a wall. | nothing |
| {wall} cannot be placed (its line, its type or its level is not known), so what stands on it and what it stands on are not worked out | Wall can't be placed | crates/world/src/carries.rs:828 | 135 | wall | {wall}: can't be placed; loads not worked. | nothing: states what is left out |
| {what}, {} levels up, lies over this line with nothing drawn between them,{what} stands on it | Load above | crates/world/src/carries.rs:845 | 103 | what, levels | {what}, {n} levels up, over this line with nothing between, | nothing |
| {lead} for {}: once it is down, nothing is found under {} for {}the roof therethat wall | Load, once down | crates/world/src/carries.rs:847 | 107 | lead, for | {lead} for {x}. Once down, nothing under for {x}. | nothing |
| {lead} for {} and the work cuts it for {}: the header over each opening carries what stands on it and  | Header carries | crates/world/src/carries.rs:849 | 116 | lead, for | {lead} for {x}; the header over each opening carries it. | nothing |
| the joists of the floor above cross it: once it is down, nothing is found under them for {} | Joists cross it | crates/world/src/carries.rs:854 | 97 | for | Floor joists cross it. Once down, nothing under for {x}. | nothing |
| the joists of the floor above cross it and the work cuts it for {}: the header over each opening carries them and  | Joists cross; header | crates/world/src/carries.rs:856 | 120 | for | Floor joists cross; header over each opening carries them. | nothing |
| a roof is over it: whether it bears here is not worked (only eaves are), so what it carries is not said | Roof over it | crates/world/src/carries.rs:860 | 103 | rule | Roof over it: bearing not worked, so load not said. | nothing: states what is left out |
| said bearing, and nothing is found under it for {}{} (no footing) | Said bearing, nothing under | crates/world/src/carries.rs:890 | 77 | for | Said bearing; nothing found under for {x}. | nothing |
| {} is said not bearing, and {what} stands on it for {} ({SAID}). | Said not bearing | crates/world/src/carries.rs:917 | 80 | wall, what, for | {wall} said not bearing, yet {what} stands on it for {x}. | nothing |
| What size is the header over {name}? It is drawn {drawn} deep ({}). | Header size question | crates/world/src/carries.rs:985 | 76 | name, drawn depth | Header over {name}: drawn {x} deep. Size? | nothing |
| {wall} cannot be placed (its line, its type or its level is not known) | Wall can't be placed | crates/world/src/carries.rs:1123 | 72 | wall | {wall}: can't be placed. | nothing |
| {wall} cannot be placed (its line, its type or its level is not known) | Wall can't be placed | crates/world/src/carries.rs:1124 | 72 | wall | {wall}: can't be placed. | nothing |

## crates/world/src/finish.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| ; also priced on it and not drawn: {what} ({by}) | Priced not drawn | crates/world/src/finish.rs:911 | 54 | what, by | also priced, not drawn: {what} ({by}) | nothing: states what is left out |
| on both faces: it stands outside what its level's walls enclose | Both faces outside | crates/world/src/finish.rs:921 | 63 | rule | Both faces: outside the level's walls. | nothing |
| on both faces: part of it bounds what its level's walls enclose and part runs on outside; split it where it leaves the house and each part is dressed as it is | Both faces mixed | crates/world/src/finish.rs:922 | 158 | rule; fix | Both faces: part inside, part outside. Split where it leaves the house. | nothing |
| on both faces: which is outside is not known (its level's walls enclose nothing) | Both faces unknown | crates/world/src/finish.rs:923 | 80 | rule | Both faces: outside unknown (no walls enclose). | nothing |
| {face}, so no cladding is drawn on it; priced on it and not drawn: {} | No cladding drawn | crates/world/src/finish.rs:937 | 77 | face, what is priced | {face}: no cladding drawn; priced, not drawn: {list}. | nothing: states what is left out |
| written to {}, taller than this {} wall, so it covers the wallto {}, the whole of this wall | Wainscot covers wall | crates/world/src/finish.rs:942 | 109 | height, wall | Wainscot {x}, taller than this wall: covers it. | nothing |
| {}{} is priced on it ({}) and not drawn: the wainscot covers the wall{} | Wainscot priced, not drawn | crates/world/src/finish.rs:945 | 95 | what, by, covers wall | {what} ({by}) priced, not drawn: wainscot covers the wall. | nothing: states what is left out |
| bare above its wainscot, {face}: nothing priced on it names a cladding | Bare above wainscot | crates/world/src/finish.rs:951 | 72 | face | Bare above wainscot, {face}: no cladding priced. | nothing |
| bare, {face}: nothing priced on it names a cladding | Bare wall | crates/world/src/finish.rs:955 | 53 | face | Bare, {face}: no cladding priced. | nothing |
| to {}drawn to {}, since its line gives no height to draw it to (one is written like 36 in or 3 ft) | Wainscot height not given | crates/world/src/finish.rs:958 | 110 | height | Drawn to {x}; line gives no height. Write 36 in or 3 ft. | nothing |
| ; also priced on it and not drawn: {what} wainscot ({by}) | Priced not drawn | crates/world/src/finish.rs:966 | 63 | what, by | also priced, not drawn: {what} wainscot ({by}) | nothing: states what is left out |
| a frame, one sash and one light{divided}{tone}: nothing priced on it says how it operates | Window drawn as default | crates/world/src/finish.rs:974 | 90 | state | Frame, one sash, one light{divided}: no operation priced. | nothing |
| a frame and a plain leaf{tone}: nothing priced on it says how it is built | Door drawn as default | crates/world/src/finish.rs:982 | 75 | state | Frame and plain leaf: no construction priced. | nothing |
| {} lines on it name a framing: the first is the one drawn | Several framings named | crates/world/src/finish.rs:1001 | 63 | count | {n} lines name a framing; first is drawn. | nothing |
| {} on it {} framing and {} no lumber size and spacing (like 2x6 at 16 in): not drawn as a framelinenamesnamegivesgive | Framing without lumber | crates/world/src/finish.rs:1005 | 135 | count; what is missing | {n} lines {name} framing, no lumber size or spacing (2x6 at 16 in): not drawn. | nothing |
| {name}: base at the foot of its walls, {} LF of it, with none across a door | Base drawn | crates/world/src/finish.rs:1037 | 83 | name, LF; what is left out | {name}: base {x} LF, none across a door. | nothing |
| {name}: bare: nothing priced on it names a roofing | Roof bare | crates/world/src/finish.rs:1042 | 52 | name | {name}: bare; no roofing priced. | nothing |

## crates/world/src/file.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| it holds {}, which is not a figure that can stand there | Job file: value can't stand there | crates/world/src/file.rs:238 | 61 | value | {x}: not a figure that fits there. | nothing |
| it says \"{}\", which is not something it can say there | Job file: text can't stand there | crates/world/src/file.rs:244 | 61 | text | {x}: not allowed there. | nothing |
| the file stops short, as if part of it was cut off | Job file cut short | crates/world/src/file.rs:253 | 50 | reason | File cut short. | nothing |
| it is not written the way this program writes a job | Job file not ours | crates/world/src/file.rs:255 | 51 | reason | Not a job file. | nothing |
| {} lists child {name:?} at {child}, which is not in the file | Job file: missing child | crates/world/src/file.rs:292 | 67 | parent, child, where | {x} lists {child} at {x}, not in the file. | nothing |
| {child} is listed as a child of both {other} and {} | Job file: child twice | crates/world/src/file.rs:295 | 59 | child, parents | {child} listed under {x} and {x}. | nothing |
| the first element, {top}, has to be the job and cannot be anyone's child | Job file: first not job | crates/world/src/file.rs:303 | 75 | top | First element {top} must be the job. | nothing |
| {} is in a loop of children that never reaches the job | Job file: loop | crates/world/src/file.rs:316 | 60 | path | {x} is in a loop that never reaches the job. | nothing |
| the file carries {} shapes; a job carries at most {} | Job file: too many shapes | crates/world/src/file.rs:322 | 64 | count, limit | {n} shapes; most is {n}. | nothing |
| shape {:?} appears twice; a job has one shape of a name | Job file: shape twice | crates/world/src/file.rs:328 | 59 | name | Shape {name} appears twice. | nothing |
| the file carries {} cabinet rules; a job carries at most {} | Job file: too many cabinet rules | crates/world/src/file.rs:332 | 71 | count, limit | {n} cabinet rules; most is {n}. | nothing |
| cabinet rule {:?} appears twice; a job has one rule for a code | Job file: cabinet rule twice | crates/world/src/file.rs:339 | 66 | code | Cabinet rule {code} appears twice. | nothing |
| {path} has no {K_CLASS}; every element says what it is | Job file: no kind | crates/world/src/file.rs:363 | 55 | path | {path}: no kind. | nothing |
| the first element, {path}, has to be the job; it is {kind:#} | Job file: first not job | crates/world/src/file.rs:366 | 62 | path, kind | First element {path} must be the job; it is {kind}. | nothing |
| {path} is a second job element; a file holds one job | Job file: second job | crates/world/src/file.rs:366 | 54 | path | {path}: second job element. | nothing |
| {path}: {kind:#} cannot carry where an item connects; only an item can | Job file: connections wrong kind | crates/world/src/file.rs:522 | 72 | path, kind | {path}: {kind} can't carry connections. | nothing |
| {path} carries {k:?}, which is not one of this program's components but is spelled like one (did you mean {near:?}?); a value under a key the program does not read would sit in the file unused | Job file: unread key | crates/world/src/file.rs:600 | 197 | path, key, near | {path}: key {x} isn't read. Did you mean {near}? | nothing |
| {path} is an assembly with no {K_RECIPE}; an assembly is its lines | Job file: assembly no lines | crates/world/src/file.rs:612 | 66 | path | {path}: assembly has no lines. | nothing |
| the job's next_id is {next_id}, but {path} already uses {n}; next_id has to be higher than every path number in use | Job file: next_id low | crates/world/src/file.rs:636 | 121 | id, path, n | Next id {n} is below {path}'s {n}. | nothing |
| the key {key:?} appears twice in one object; one of them would be lost | Job file: key twice | crates/world/src/file.rs:777 | 71 | key | Key {key} appears twice. | nothing |

## crates/world/src/solve.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {roof_path}: the footprint's points are unknown; there is nothing to solve | Roof: no footprint points | crates/world/src/solve.rs:113 | 71 | path | {path}: footprint points unknown; nothing to solve. | nothing |
| {roof_path}: edge {} has no pitch entered; a roof is solved when every edge has a pitch or is a gable | Roof: edge no pitch | crates/world/src/solve.rs:119 | 104 | path, edge | {path}: edge {n} has no pitch. Give each a pitch or gable. | nothing |
| {roof_path}: the eave height is unknown; the roof cannot be placed | Roof: eave height unknown | crates/world/src/solve.rs:123 | 63 | path | {path}: eave height unknown; roof can't be placed. | nothing |
| {roof_path}: the slope from edge {} closes round a hole; roofs with courtyards are not solved yet | Roof: hole | crates/world/src/solve.rs:128 | 100 | path, edge | {path}: edge {n} closes round a hole; courtyards not solved. | nothing |
| {path} is on edge {edge} now (it was on edge {}); it kept its place, its assembly and its cost lines | Roof element moved to another edge | crates/world/src/solve.rs:195 | 110 | path, edge, old | {path} now on edge {n} (was {n}); place, assembly, lines kept. | nothing |
| {why}. The solver did not make that element; rename it or take it out so the solved plane can take the name | Name taken by hand-made element | crates/world/src/solve.rs:201 | 110 | why | {why}. Rename it or remove it. | nothing |
| {roof_path}: the slope from edge {edge} comes back to touch itself, so its plane would be two pieces joined at a point; that is not solved yet. It comes of gables that pinch a slope: let one of them slope | Roof slope pinches | crates/world/src/solve.rs:217 | 203 | path, edge; cause | {path}: slope from edge {n} touches itself. Let one gable slope. | nothing |
| {roof_path}: the roof these pitches make has a plane the checks refuse ({why}) | Roof plane refused | crates/world/src/solve.rs:219 | 78 | path, why | {path}: a plane fails checks ({why}). | nothing |
| {why}. The solver did not make that element; rename it or take it out so the solved line can take the name | Name taken by hand-made line | crates/world/src/solve.rs:269 | 109 | why | {why}. Rename it or remove it. | nothing |
| {path} was entered by hand under a roof that is solved from its footprint; it is no part of the solve and may lie over the solved planes | Hand-made element under solved roof | crates/world/src/solve.rs:291 | 138 | path | {path} entered by hand under a solved roof; not part of it. | nothing |
| {roof_path} has no footprint; only a roof solved from a footprint can be changed this way | Roof has no footprint | crates/world/src/solve.rs:392 | 86 | path | {path} has no footprint; can't be changed this way. | nothing |
| {roof_path} has edges 1 to {n}; there is no edge {edge} | No such edge | crates/world/src/solve.rs:395 | 59 | path, n, edge | {path} has edges 1 to {n}; no edge {x}. | nothing |
| {roof_path}: edge {edge} runs in line with the edge beside it, so moving it square to itself leaves its corner nowhere to go | Edge in line with its neighbor | crates/world/src/solve.rs:425 | 123 | path, edge | {path}: edge {n} is in line with its neighbor; can't move square. | nothing |
| {roof_path}: moving edge {edge} by that much takes it past the other side of the footprint, or closes up the edge beside it; the roof would be turned inside out | Edge moved past the footprint | crates/world/src/solve.rs:435 | 159 | path, edge | {path}: edge {n} moved that far turns the roof inside out. | nothing |

## crates/world/src/formula.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {other} is not something a formula can hold; it takes names, numbers, + - * / brackets, min and max; a length is written with its unit, like 4 in, 1/2 in, 3 ft 6 in or 100 mm | Formula: character | crates/world/src/formula.rs:142 | 175 | other; allowed | {x}: not allowed. Use names, numbers, + - * /, brackets, min, max; lengths with units (4 in, 3 ft 6 in). | nothing |
| {}( takes two figures or more, with a comma between them, like {}(4 in, height); there is nothing in it | Formula: min/max too few | crates/world/src/formula.rs:282 | 115 | name; example | {name}( needs two or more figures with commas, like {name}(4 in, height). | nothing |
| {}( takes two figures or more, with a comma between them, like {}(4 in, height); there is nothing after the last comma | Formula: min/max trailing comma | crates/world/src/formula.rs:288 | 130 | name | {name}( has nothing after the last comma. | nothing |
| {}( takes two figures or more, with a comma between them | Formula: min/max too few | crates/world/src/formula.rs:297 | 62 | name | {name}( needs two or more figures with commas. | nothing |
| is {} names, numbers and signs long; a line's formula holds at most {MAX_TOKENS} | Formula too long | crates/world/src/formula.rs:367 | 82 | count, limit | Formula has {n} parts; most is {n}. | nothing |
| has two things side by side with nothing between them: put +, -, x or / between them | Formula missing operator | crates/world/src/formula.rs:375 | 84 | rule | Two things side by side. Put +, -, x or / between. | nothing |
| takes the {} of what cannot be compared: {} is {} and {} is {}lessergreater | Formula compare unlike | crates/world/src/formula.rs:514 | 105 | what, a, b | Can't compare {a} ({x}) with {b} ({x}). | nothing |
| divides by {}, which is nothing: a quantity cannot be divided by zero | Formula divide by zero | crates/world/src/formula.rs:547 | 75 | what | Divides by {x}, which is zero. | nothing |
| comes out as one over a length; a line is a count, a length, an area or a volume | Formula result | crates/world/src/formula.rs:580 | 80 | rule | Comes out as 1 over a length. A line is a count, length, area or volume. | nothing |
| comes out as more than a volume; a line is a count, a length, an area or a volume | Formula result | crates/world/src/formula.rs:581 | 81 | rule | Comes out above a volume. A line is a count, length, area or volume. | nothing |

## crates/world/src/roof.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {path}: its outline, eave line, eave height or pitch is unknown | Roof lines: missing | crates/world/src/roof.rs:143 | 65 | path | {path}: outline, eave, eave height or pitch unknown. | nothing |
| more than two planes meet along one line near ({:.2}, {:.2}), {} and {} among them; a line has two sides | Roof lines: too many planes | crates/world/src/roof.rs:229 | 122 | place, names | More than two planes meet at ({x}, {x}); a line has two sides. | nothing |
| {} is flat (no pitch): its edges are not eaves, rakes or ridges, so none are listed for it | Roof lines: flat plane | crates/world/src/roof.rs:251 | 96 | name | {name} is flat. No eaves, rakes or ridges listed. | nothing |
| {} and {} both lie on the same side of an edge they share {span}: one overlaps the other, and no line is read there | Roof lines: planes overlap | crates/world/src/roof.rs:287 | 129 | a, b, span | {a} and {b} overlap {span}. No line read. | nothing |
| {} and {} meet on plan {span} at different heights ({} and {}): a step with a wall between them, or pitches that do not fit. Each plane's own edge is listed | Roof lines: planes meet at different heights | crates/world/src/roof.rs:297 | 182 | a, b, span, heights | {a} and {b} meet {span} at {x} and {x}: a step or poor fit. Each edge listed. | nothing |
| {} and {} share an edge {span} but disagree about its height: {} puts its ends at {} and {}, {} at {} and {}. A wall stands between them there, or they do not fit. Each plane's own edge is listed | Roof lines: heights disagree | crates/world/src/roof.rs:303 | 245 | a, b, span, ends | {a} and {b} share an edge {span}; {a} puts ends at {x},{x}, {b} at {x},{x}. Each edge listed. | nothing |
| {} and {} are one plane traced in two pieces, joined {span}; there is no line there | Roof lines: one plane in two | crates/world/src/roof.rs:321 | 97 | a, b, span | {a} and {b} are one plane in two pieces {span}. No line. | nothing |
| {} and {} are both flat and meet {span}; there is no line there | Roof lines: both flat | crates/world/src/roof.rs:323 | 77 | a, b, span | {a} and {b} both flat, meet {span}. No line. | nothing |
| {} and {} meet {span} where one of them is flat or runs straight up the slope beside the line; that is not a ridge, a hip or a valley | Roof lines: not ridge hip valley | crates/world/src/roof.rs:325 | 147 | a, b, span | {a} and {b} meet {span}: not a ridge, hip or valley. | nothing |
| {} and {} meet {span} at one pitch, one falling toward the line and the other away, but not in the same direction; that is not a ridge, a hip, a valley or a change of pitch | Roof lines: odd meeting | crates/world/src/roof.rs:327 | 186 | a, b, span | {a} and {b} meet {span} falling opposite ways: not a ridge, hip, valley or change of pitch. | nothing |
| {} ({:?}) names {out_of_it}, which could not be placed (see the planes left out), so nothing is said about this line | Roof line not placed | crates/world/src/roof.rs:442 | 123 | name, list | {name} names {x}, which couldn't be placed. Nothing said about it. | nothing |
| {} ({:?}) runs along an edge its planes do not agree about; see what is said about those planes | Roof line on disputed edge | crates/world/src/roof.rs:458 | 105 | name | {name} runs along an edge its planes disagree on. | nothing |
| {} is entered as a {:?} on {on}; the planes make that line a {:?} on {} and  | Roof line kind differs | crates/world/src/roof.rs:467 | 100 | name, entered, planes, on | {name} entered as {x} on {on}; planes make it {x}. | nothing |
| {} ({:?}) covers only part of the {:?} the planes make from ({}, {}) to ({}, {}) | Roof line covers part | crates/world/src/roof.rs:472 | 118 | name, kind, from, to | {name} covers part of the {x} from ({x},{x}) to ({x},{x}). | nothing |
| {} ({:?}) from ({}, {}) to ({}, {}): no edge of any plane runs there | Roof line has no edge | crates/world/src/roof.rs:474 | 102 | name, from, to | {name} from ({x},{x}) to ({x},{x}): no edge there. | nothing |

## crates/world/src/taper.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| nothing caps the build-up yet: it rises at the slope to the far edge, and the flashing height along a parapet or curb, which caps it on the roof, is not joined to it | Taper note | crates/world/src/taper.rs:20 | 165 | what is not joined | Build-up not capped: rises to the far edge; flashing height at parapet or curb not joined. | nothing: states what is left out |
| the thickness at the drain + the pitch (in per ft) × the longest run to a drain, square along the boards (NRCA four-way layout); nothing caps the build-up yet | Formula text | crates/world/src/taper.rs:26 | 158 | what | drain thickness + pitch x longest run to a drain (NRCA four-way); not capped | nothing |
| each face of the layout: its area × its thickness at its middle, added up, to a hundredth of a board foot (NRCA four-way layout to the drains, at the area's pitch) | Formula text | crates/world/src/taper.rs:28 | 163 | what | each face: area x middle thickness, added, to 0.01 board foot | nothing |
| where its drains are is not known ({})its drains are not in a unit this program converts | Unit not converted | crates/world/src/taper.rs:50 | 94 | rule | Drains unit not converted. | nothing |
| its pitch is 0: the taper's slope is the area's pitch, and a taper at no slope does not drain | Taper pitch zero | crates/world/src/taper.rs:66 | 93 | rule | Pitch is 0. A taper at no slope doesn't drain. | nothing |
| no pitch entered: the taper's slope is the area's pitch | Taper pitch missing | crates/world/src/taper.rs:70 | 55 | rule | No pitch: taper slope is the area's pitch. | nothing |
| how thick the insulation is at the drain is not known ({}) | Drain thickness unknown | crates/world/src/taper.rs:75 | 64 | how | Insulation thickness at the drain unknown ({x}). | nothing |
| the drain at {},{} is on the area's edge: {ON_EDGE} | Drain on edge | crates/world/src/taper.rs:85 | 62 | where | Drain at {x},{x} is on the area's edge: {x}. | nothing |
| the taper's layout lost ground: the drain at {},{} has {} SF and its faces come to {} SF | Taper layout lost ground | crates/world/src/taper.rs:107 | 112 | drain, SF, face SF | Layout lost ground: drain at {x},{x} has {x} SF; faces come to {x} SF. | nothing |
| the taper's layout lost ground: the area is {} SF and its drains' regions come to {} SF | Taper layout lost ground | crates/world/src/taper.rs:113 | 99 | area, regions | Layout lost ground: area {x} SF; drain regions {x} SF. | nothing |
| a roof drain stands inside the area; one in the edge is a scupper, which is not drawn yet | Drain note | crates/world/src/taper.rs:143 | 89 | scupper | A drain is inside the area. One in the edge is a scupper; not drawn yet. | nothing |
| uses {}, and no drains are placed on this low-slope area: its tapered insulation is laid out to its drains (place them with `plumbline drains`) | No drains on area | crates/world/src/taper.rs:254 | 149 | name; command | Uses {x}; no drains on this area. Taper laid to drains. | command text |

## crates/world/src/trim/lay.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| its width is the overhang, {}, which its line prices; its thickness is {}, from the line's own words \"{token}\" (the softwood standard's actual size) | Trim size from line words | crates/world/src/trim/lay.rs:218 | 163 | overhang, thickness, words | Width is the overhang ({x}); thickness {x} from "{token}" (actual size). | nothing |
| from the line's own words \"{token}\": {} by {} (the softwood standard's actual size) | Trim size from line words | crates/world/src/trim/lay.rs:220 | 98 | words, sizes | From "{token}": {x} by {x} (actual size). | nothing |
| its width is the overhang, {}, which its line prices; its thickness is drawn at {}: the line names no size, and a drawing size is in no quantity or price | Trim size not named | crates/world/src/trim/lay.rs:226 | 165 | overhang, thickness | Width is the overhang ({x}); thickness drawn at {x}: line names no size. | nothing |
| drawn at {} by {}: the line names no size, and a drawing size is in no quantity or price | Trim size not named | crates/world/src/trim/lay.rs:228 | 100 | sizes | Drawn at {x} by {x}: line names no size. | nothing |
| {called}: \"{desc}\" prices {} {} by \"{quantity}\", which is not {figure}: no piece of its {} is drawn from it, and {} {} of what it prices is not drawn | Trim line not a figure | crates/world/src/trim/lay.rs:316 | 183 | called, desc, qty, kind | {called}: "{desc}" priced by "{qty}", not {figure}. Not drawn, not set against a total. | nothing: states what is left out |
| {called}: \"{desc}\" prices {} {} by \"{quantity}\", which is not {figure} and not a figure in {}: no piece of its {} is drawn from it and it is set against no totalof something | Trim line not a figure | crates/world/src/trim/lay.rs:318 | 201 | called, desc, qty | {called}: "{desc}" priced by "{qty}", not {figure}. Not drawn. | nothing: states what is left out |
| {called}: \"{desc}\" has no figure (\"{quantity}\", which is not {figure}), so its {} is not drawn | Trim line no figure | crates/world/src/trim/lay.rs:321 | 104 | called, desc | {called}: "{desc}" has no figure. Not drawn. | nothing: states what is left out |
| {called}: {} lines price its {} ({}); it is drawn once, from \"{desc}\"\"{}\" | Trim lines several | crates/world/src/trim/lay.rs:371 | 103 | called, count, what | {called}: {n} lines price {what}; drawn once from "{desc}". | nothing |
| {called}: \"{desc}\" has no figure, so its {} is not drawn ({why}) | Trim line no figure | crates/world/src/trim/lay.rs:379 | 77 | called, desc, why | {called}: "{desc}" no figure; not drawn ({why}). | nothing: states what is left out |
| {called}: \"{desc}\" prices {} {} and its {} lies {} {}: its quantity is not the length alone, so it is not drawn | Trim length differs from quantity | crates/world/src/trim/lay.rs:435 | 145 | called, desc, qty, length | {called}: "{desc}" prices {x}; lies {x}. Not drawn. | nothing: states what is left out |
| {called}: {} lines price its corner boards; they are drawn once, from \"{desc}\" | Corner boards lines several | crates/world/src/trim/lay.rs:447 | 88 | called, count, desc | {called}: {n} lines price corner boards; drawn once from "{desc}". | nothing |
| {called}: \"{desc}\" has no figure, so its corner boards are not drawn ({})a value it is worked out from is not known | Corner boards no figure | crates/world/src/trim/lay.rs:453 | 125 | called, desc, why | {called}: "{desc}" no figure; corner boards not drawn ({why}). | nothing: states what is left out |
| {called}: \"{desc}\": its corner boards are not drawn ({})the wall cannot be placed | Corner boards not drawn | crates/world/src/trim/lay.rs:457 | 91 | called, desc, why | {called}: "{desc}" corner boards not drawn ({why}). | nothing: states what is left out |
| {called}: \"{desc}\": its corner boards are not drawn ({why}) | Corner boards not drawn | crates/world/src/trim/lay.rs:462 | 66 | called, desc, why | {called}: "{desc}" corner boards not drawn ({why}). | nothing: states what is left out |
| {called}: \"{desc}\": a corner board is not drawn ({why}) | Corner board not drawn | crates/world/src/trim/lay.rs:491 | 62 | called, desc, why | {called}: "{desc}" corner board not drawn ({why}). | nothing: states what is left out |
| {called}: \"{desc}\": a corner board is not drawn ({why}) | Corner board not drawn | crates/world/src/trim/lay.rs:519 | 62 | called, desc, why | {called}: "{desc}" corner board not drawn ({why}). | nothing: states what is left out |
| {called}: \"{desc}\" prices {} LF and its corner boards lie {} LF: its quantity is not the length alone, so they are not drawn | Corner boards differ | crates/world/src/trim/lay.rs:526 | 140 | called, desc, qty, length | {called}: "{desc}" prices {x} LF; boards lie {x} LF. Not drawn. | nothing: states what is left out |
| {called}: {} lines price its casing; it is drawn once, from \"{desc}\" | Casing lines several | crates/world/src/trim/lay.rs:537 | 78 | called, count, desc | {called}: {n} lines price casing; drawn once from "{desc}". | nothing |
| {called}: \"{desc}\" has no figure, so its casing is not drawn ({})a value it is worked out from is not known | Casing no figure | crates/world/src/trim/lay.rs:543 | 117 | called, desc, why | {called}: "{desc}" no figure; casing not drawn ({why}). | nothing: states what is left out |
| {called}: \"{desc}\": its casing is not drawn (it has no opening or no size) | Casing not drawn | crates/world/src/trim/lay.rs:548 | 78 | called, desc | {called}: "{desc}" casing not drawn: no opening or size. | nothing: states what is left out |
| {called}: \"{desc}\": its casing is not drawn (the wall it is in cannot be placed) | Casing not drawn | crates/world/src/trim/lay.rs:553 | 84 | called, desc | {called}: "{desc}" casing not drawn: wall can't be placed. | nothing: states what is left out |
| {called}: \"{desc}\": its casing is not drawn (it has no size) | Casing not drawn | crates/world/src/trim/lay.rs:557 | 64 | called, desc | {called}: "{desc}" casing not drawn: no size. | nothing: states what is left out |
| {called}: \"{desc}\": its casing is not drawn (its size or its place on the wall is not known) | Casing not drawn | crates/world/src/trim/lay.rs:561 | 96 | called, desc | {called}: "{desc}" casing not drawn: size or place unknown. | nothing: states what is left out |
| {called}: \"{desc}\": its casing is not drawn (its wall has no height) | Casing not drawn | crates/world/src/trim/lay.rs:565 | 72 | called, desc | {called}: "{desc}" casing not drawn: wall has no height. | nothing: states what is left out |
| {called}: \"{desc}\": its casing is not drawn ({why}) | Casing not drawn | crates/world/src/trim/lay.rs:572 | 58 | called, desc, why | {called}: "{desc}" casing not drawn ({why}). | nothing: states what is left out |
| {called}: \"{desc}\": its exterior casing is not drawn (both faces of its wall are indoors) | Exterior casing not drawn | crates/world/src/trim/lay.rs:585 | 93 | called, desc | {called}: "{desc}" exterior casing not drawn: both faces indoors. | nothing: states what is left out |
| {called}: \"{desc}\": its exterior casing is not drawn (both faces of its wall are outdoors, so which is its outside is not told) | Exterior casing not drawn | crates/world/src/trim/lay.rs:589 | 131 | called, desc | {called}: "{desc}" exterior casing not drawn: both faces outdoors. | nothing: states what is left out |
| {called}: \"{desc}\" prices {} LF and its casing lies {} LF: its quantity is not the length alone, so it is not drawn | Casing length differs | crates/world/src/trim/lay.rs:621 | 131 | called, desc, qty, length | {called}: "{desc}" prices {x} LF; casing lies {x} LF. Not drawn. | nothing: states what is left out |
| its roof plane has no outline, eave height or pitch to place it by | Trim: roof plane unplaced | crates/world/src/trim/lay.rs:650 | 66 | rule | Roof plane has no outline, eave height or pitch. | nothing |

## crates/world/src/trim.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| how far the roof's edge lies outside the outside face of the wall under it, on the plan: its distance from the wall's line, less the distance from that line to the wall's face on its side | Formula text | crates/world/src/trim.rs:190 | 187 | what | roof edge outside the wall face on plan | nothing |
| its roof has no footprint on the plan to find the wall under it by | Trim: no footprint | crates/world/src/trim.rs:201 | 66 | rule | Roof has no footprint to find the wall under it. | nothing |
| no wall is found under this edge: none lies along it within 4 ft with no other wall between | Trim: no wall under edge | crates/world/src/trim.rs:216 | 91 | rule | No wall under this edge within 4 ft. | nothing |
| this edge lies {} ft inside the wall's outside face ({}): a roof edge is outside the wall it sits over | Trim: edge inside wall face | crates/world/src/trim.rs:230 | 114 | how far | Edge {x} ft inside the wall face. A roof edge sits outside. | nothing |
| its ring of walls is not closed: it comes back to the wall it began at by its far end | Trim: ring not closed | crates/world/src/trim.rs:444 | 85 | rule | Wall ring not closed. | nothing |
| its ring of walls is not closed: {} is met twice going round | Trim: wall met twice | crates/world/src/trim.rs:447 | 66 | name | Wall ring: {x} met twice. | nothing |
| {} walls end at one point where {} ends, so which of its corners point out is not worked | Trim: corners not worked | crates/world/src/trim.rs:454 | 100 | count, name | {n} walls end where {x} ends; outside corners not worked. | nothing: states what is left out |
| {} walls end at one point where {} ends, so which of its corners point out is not worked | Trim: corners not worked | crates/world/src/trim.rs:499 | 100 | count, name | {n} walls end where {x} ends; outside corners not worked. | nothing: states what is left out |
| the ends of this wall that are outside corners of the ring of walls it is in, a corner that points out of the house: counted on both its walls | Formula text | crates/world/src/trim.rs:534 | 142 | what | outside corners of its wall ring, counted on both walls | nothing |
| outside_corners × height: a board up each outside corner, one on each wall's face | Formula text | crates/world/src/trim.rs:537 | 81 | what | outside corners x height | nothing |
| for each outside corner, how tall the wall is there (the height of its top at that end, where a rake or the high edge of a shed roof carries the wall up to the roof): a board up each outside corner, one on each wall's face | Formula text | crates/world/src/trim.rs:538 | 222 | what | per outside corner, wall height there; a board each wall face | nothing |
| 2 × (width + height): the head, the two legs and the sill's apronwidth + 2 × height: the head and the two legs | Formula text | crates/world/src/trim.rs:629 | 110 | what | 2 x (width + height) | nothing |

## crates/world/src/pricelist.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| that price is $0.00: it is taken, as a thing can be free; nothing is charged for {}{}, and the estimate marks each line made of it at {s}'s price | Price $0.00 taken | crates/world/src/pricelist.rs:149 | 162 | what; flag | $0.00 taken. Nothing charged; lines marked. | nothing: carries flag |
| {} prices nothing on the job yet: no line is made of it | Price list line unused | crates/world/src/pricelist.rs:153 | 61 | name | {name}: no line is made of it. | nothing |
| no line is made of {}, and {} of that name {} priced by it: {}lineare | Price list item unused | crates/world/src/pricelist.rs:156 | 93 | name, count | No line made of {name}; {n} priced by it: {list}. | nothing |
| {typed:?} is neither a material nor an item of this job{} | Name not material or item | crates/world/src/pricelist.rs:301 | 62 | typed | {typed}: not a material or an item. | nothing |
| {typed:?} is {} things of this job ({}); give the path of the one{} {}the itemthe material | Name ambiguous | crates/world/src/pricelist.rs:305 | 113 | typed, count, list | {typed}: {n} things ({list}). Use the path. | nothing |
| {:?} is {job_has:?} written another way: a supplier has one name in a job, and the job's is taken | Supplier name differs | crates/world/src/pricelist.rs:365 | 98 | typed, job | {x} is {job} spelled another way. Job's name used. | nothing |
| {s} has not quoted {}, so there is no price of theirs to clear | Supplier did not quote | crates/world/src/pricelist.rs:375 | 73 | name | {name} has not quoted it; no price to clear. | nothing |

## crates/world/src/spec.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| the sheet does not say which size is which: read as width by depth by height, in the order written | Sheet sizes order | crates/world/src/spec.rs:373 | 98 | rule | Sheet doesn't say which size is which; read as width, depth, height in order. | nothing |
| the sheet's length, taken as the width along the wall | Sheet length as width | crates/world/src/spec.rs:385 | 53 | rule | Sheet length taken as width along the wall. | nothing |
| the sheet's width, taken as the depth out from the wall | Sheet width as depth | crates/world/src/spec.rs:386 | 55 | rule | Sheet width taken as depth out from the wall. | nothing |
| the sheet's length, taken as the width along the wall | Sheet length as width | crates/world/src/spec.rs:389 | 53 | rule | Sheet length taken as width along the wall. | nothing |

## crates/world/src/tables/prices.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| \"{}\" has a comma that does not part thousands; if it is the decimal mark, write a point (9.05) | Price list comma | crates/world/src/tables/prices.rs:17 | 102 | cell | "{x}": comma isn't a thousands mark. Use a point (9.05). | nothing |
| commaits price: {why}its price, \"{}\", is not a figure; write a price as dollars, like $4.25/SF or $180/EA | Price not a figure | crates/world/src/tables/prices.rs:58 | 116 | cell; example | "{x}": not a price. Write $4.25/SF or $180/EA. | nothing |
| this is not a price list this program can read: within its first rows it has no row of headings with a column for what is priced (Material, Item or Description) and one for the price (Price, Unit price or Cost) | Price list not read | crates/world/src/tables/prices.rs:92 | 210 | rule | Not a price list: no row with Material/Item/Description and Price/Unit price/Cost. | nothing |
| the price list has no column for what each thing is bought by (Unit, UOM or Bought by): a price is for a unit, and this cannot tell a pound from a sheet | Price list no unit column | crates/world/src/tables/prices.rs:95 | 152 | rule | No Unit column. Can't tell a pound from a sheet. | nothing |
| say how sure these prices are and where they came from (--status, --source): the list has no columns for it | Price list no status columns | crates/world/src/tables/prices.rs:102 | 107 | what to say | No columns for how sure or source. Say --status, --source. | nothing |
| the list's own columns for how sure each price is and where it came from were not read: every price is {}, {}, as you said | Price list columns ignored | crates/world/src/tables/prices.rs:137 | 134 | status, source | List's status and source columns not read: every price {status}, {source}, as said. | nothing: carries flag |
| {name}: how sure it is reads {:?}, which is not Known, Assumed or Unknownstatus | Status bad | crates/world/src/tables/prices.rs:155 | 85 | name, value | {name}: {x} isn't Known, Assumed or Unknown. | nothing |
| {name}: it has a price and says the price is Unknown | Price with Unknown status | crates/world/src/tables/prices.rs:184 | 54 | name | {name}: has a price but says Unknown. | nothing |
| {name}: it is bought by the {u} and priced by the {other} | Unit mismatch | crates/world/src/tables/prices.rs:196 | 65 | name, units | {name}: bought by {u}, priced by {u}. | nothing |
| {name}: priced by the {unit}; the job buys {known} by the {by} | Unit mismatch | crates/world/src/tables/prices.rs:236 | 71 | name, units | {name}: priced by {unit}; job buys by {x}. | nothing |
| {name}: row {first} of this list already prices it, at {}; this row says {}, and was not used | Duplicate price row | crates/world/src/tables/prices.rs:242 | 108 | name, row, prices | {name}: row {n} already prices it at {x}; this row {x} not used. | nothing |
| {name}{}: priced at $0.00, as the list says: nothing is charged for it, and the estimate marks each line made of it from {s} | Price $0.00 | crates/world/src/tables/prices.rs:251 | 137 | name | {name}: $0.00 as listed. Nothing charged; lines marked. | nothing: carries flag |
| row {number}: {name}: how it is ordered ({order}) was not read: that is the job's to say of the material, not one supplier's row's | Order column ignored | crates/world/src/tables/prices.rs:295 | 133 | row, name, order | Row {n}, {name}: order {x} not read; the job sets it. | nothing |
| {name}: it is ordered at {order:?}, which is not a figure and what per what (1.1 lb/SF) | Order bad | crates/world/src/tables/prices.rs:301 | 88 | name, order; example | {name}: order {x} not a figure and unit (1.1 lb/SF). | nothing |
| {name}: how it is ordered does not say how sure it is and where it came from | Order has no status | crates/world/src/tables/prices.rs:309 | 78 | name | {name}: order has no status or source. | nothing |
| {said}: priced at {}, the job's price (this list says {}){said}: priced at {}, the list's | Job price kept | crates/world/src/tables/prices.rs:391 | 111 | name, price, list price | {name}: job price {x} kept (list says {x}). | nothing |
| {} named as an item on the list had a price and {}: {}. To take the list's, type it on the linecost linekeeps itkeep it | Item price kept | crates/world/src/tables/prices.rs:434 | 137 | count, what; how | {n} list items had a price; kept. Type the list's price on the line. | nothing |
| {} of this list's items {} nothing on the job yet (no cost line is named as {}, and nothing is made of {}): {} | List items unused | crates/world/src/tables/prices.rs:438 | 140 | count, what | {n} list items price nothing: no line or material uses them. | nothing |
| {} named as an item on the list {} priced by another unit and {} not touched: {}cost linearewaswere | Items priced by another unit | crates/world/src/tables/prices.rs:447 | 123 | count, what | {n} list items priced by another unit; not touched. | nothing |

## crates/world/src/tables/assemblies.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {cell:?} does not say what it is for: a price in a library is dollars for a unit, like $4.25/SF or $4.25/EA ($?/SF where the price is not known yet) | Assembly price no unit | crates/world/src/tables/assemblies.rs:98 | 148 | cell; example | {cell}: no unit. Write $4.25/SF, or $?/SF if unknown. | nothing |
| {cell:?} has no figure: write the dollars, like $4.25/{u}, or $?/{u} where the price is not known yet | Assembly price no figure | crates/world/src/tables/assemblies.rs:100 | 111 | cell, unit | {cell}: no figure. Write $4.25/{u}, or $?/{u} if unknown. | nothing |
| {cell:?} does not say what it is for: write the unit after the slash, like $4.25/SF | Assembly price no unit | crates/world/src/tables/assemblies.rs:103 | 83 | cell | {cell}: no unit after the slash. Write $4.25/SF. | nothing |
| its {what} does not say how sure it is (Known, Assumed or Unknown) | Assembly value no status | crates/world/src/tables/assemblies.rs:155 | 68 | what | {what}: Known, Assumed or Unknown not said. | nothing |
| {:?} is not a figure by name, like spacing = 12 in | Assembly input bad | crates/world/src/tables/assemblies.rs:200 | 54 | cell | {cell}: write a name and figure, like spacing = 12 in. | nothing |
| this is not an assembly library this program wrote: its headings have to be, in order: {} | Assembly library not read | crates/world/src/tables/assemblies.rs:252 | 95 | headings | Not an assembly library. Headings must be: {list}. | nothing |
| its rows do not agree on what it goes on or on its cost code (row {} and row {n}): two assemblies cannot have one name | Assembly rows disagree | crates/world/src/tables/assemblies.rs:280 | 129 | rows | Rows {n} and {n} disagree on goes-on or cost code. | nothing |
| {name}: nothing wrong with this row; it is left out with the rest of its assembly, which is refused whole because of row {bad} | Assembly row refused | crates/world/src/tables/assemblies.rs:301 | 131 | name, row | {name}: row fine; left out with the rest of the assembly (row {n} bad). | nothing |
| the job already has an assembly called {name:?} ({path}) and it is not the same: it was left as it is | Assembly exists | crates/world/src/tables/assemblies.rs:314 | 103 | name, path | {name} already in job ({path}) and differs. Left as is. | nothing |

## crates/world/src/tables/connections.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| it takes {takes:?}, which is none of pipe, duct, conduit or power | Connections table value | crates/world/src/tables/connections.rs:40 | 64 | value | {x}: not pipe, duct, conduit or power. | nothing |
| it carries {said:?}, which is none of cold, hot, waste, vent, storm or gas | Connections table value | crates/world/src/tables/connections.rs:43 | 74 | value | {x}: not cold, hot, waste, vent, storm or gas. | nothing |
| it goes {said:?}, which is none of in, out or both | Connections table value | crates/world/src/tables/connections.rs:47 | 50 | value | {x}: not in, out or both. | nothing |
| it faces {said:?}, which is none of back, front, left, right, up or down | Connections table value | crates/world/src/tables/connections.rs:59 | 72 | value | {x}: not back, front, left, right, up or down. | nothing |
| how sure it is reads {status:?}, which is not Known, Assumed or Unknown | Connections status | crates/world/src/tables/connections.rs:64 | 69 | value | {x}: not Known, Assumed or Unknown. | nothing |
| this is not a connections table this program can read: within its first rows it has no row of headings with Item, Connection, Takes, Across, Back, Up and Faces | Connections table not read | crates/world/src/tables/connections.rs:122 | 159 | rule | Not a connections table. Needs Item, Connection, Takes, Across, Back, Up, Faces. | nothing |
| {item}: {}{item}: its connections are left out: its rows cannot be used together (row {first} says why) | Connections left out | crates/world/src/tables/connections.rs:157 | 114 | item, row | {item}: connections left out; rows conflict (row {n}). | nothing: states what is left out |
| {item}: the job has no item called that: bring the item in first | Connections: no such item | crates/world/src/tables/connections.rs:162 | 66 | item | {item}: no such item. Import it first. | nothing |
| {item}: its connections are left out, as {} of its rows cannot be used ({rows_said}) | Connections left out | crates/world/src/tables/connections.rs:190 | 89 | item, count, rows | {item}: connections left out; {n} rows unusable ({rows}). | nothing: states what is left out |
| this is not a connections table this program can read | Connections table not read | crates/world/src/tables/connections.rs:227 | 53 | rule | Not a connections table. | nothing |
| {}: the job has connections for this item already, and keeps themitem | Connections kept | crates/world/src/tables/connections.rs:267 | 75 | item | {item}: connections already in job; kept. | nothing |

## crates/world/src/tables/prior.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {path}: a {kind:?} cannot carry a prior estimate's lines; only a Prior element can | Prior estimate wrong kind | crates/world/src/tables/prior.rs:52 | 84 | path, kind | {path}: {kind} can't carry a prior estimate. | nothing |
| {path}: holds {} lines; a prior estimate is no more than {MOST_PRIOR_LINES} | Prior estimate too long | crates/world/src/tables/prior.rs:57 | 73 | path, count, limit | {path}: {n} lines; most is {n}. | nothing |
| {path}: the {what} of its line {:?} is not a figure this program can hold | Prior line figure bad | crates/world/src/tables/prior.rs:65 | 81 | path, what, line | {path}: {what} of line {x} isn't a figure. | nothing |
| this is not an estimate this program can read: within its first rows it has no row of headings with a column for what each line is (Description or Item) | Estimate not read | crates/world/src/tables/prior.rs:106 | 152 | rule | Not an estimate: no heading row with Description or Item. | nothing |
| the estimate has no column for what each line comes to (Amount or Total), nor both a quantity and a unit cost | Estimate no amount | crates/world/src/tables/prior.rs:108 | 109 | rule | No Amount or Total column, nor Quantity and Unit cost. | nothing |
| {description}: it has no figure at all (a heading or a note) | Estimate row no figure | crates/world/src/tables/prior.rs:128 | 55 | description | {description}: no figure (heading or note). | nothing |
| {description}: it is a total of rows above it, not a line{} (it says ${}) | Estimate row is a total | crates/world/src/tables/prior.rs:133 | 80 | description | {description}: a total, not a line. | nothing |
| row {number}: {description}: its amount, ${}, is not its quantity times its unit cost ({} × ${} = ${}); the amount was kept as written | Estimate amount differs from qty x cost | crates/world/src/tables/prior.rs:142 | 153 | row, description, amount, qty, cost | Row {n}, {description}: amount ${x} isn't {x} x ${x} = ${x}. Amount kept. | nothing |
| row {number}: {what} says ${}, and the {} lines read add to ${}: ${} apart. Neither was changed; the lines are what is set against this job | Estimate totals differ | crates/world/src/tables/prior.rs:163 | 165 | row, what, amounts | Row {n}: {what} says ${x}; lines add to ${x}: ${x} apart. Nothing changed. | nothing: carries flag |
| {}: a prior estimate of {count} line{}, kept to be set against this job; it is no part of this job's price | Prior estimate kept | crates/world/src/tables/prior.rs:172 | 119 | description, count | {description}: prior estimate of {n} lines, kept to compare. Not in this price. | nothing |

## crates/world/src/sample.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| which cost code scheme this job is to follow is not settled | Cost code scheme unsettled | crates/world/src/sample.rs:35 | 59 | why Unknown | Cost code scheme not settled. | nothing: carries flag |
| in/12not dimensioned on the sample plan; 3:12 assumed until measured | Pitch assumed | crates/world/src/sample.rs:85 | 68 | why Assumed | Not dimensioned on the sample plan; 3:12 assumed. | nothing: carries flag |
| sized by rule of thumb; no load calculation has been done | Sizing note | crates/world/src/sample.rs:232 | 57 | why Assumed | Sized by rule of thumb; no load calculation. | nothing: carries flag |
| drawn at its run's size; the fitting is not specified | Fitting not specified | crates/world/src/sample.rs:412 | 53 | why | Drawn at run size; fitting not specified. | nothing |
| the jacket of a 12-2 cable, roughly; the cable is not specified | Cable size note | crates/world/src/sample.rs:501 | 63 | why | Roughly a 12-2 cable jacket; cable not specified. | nothing |

## crates/world/src/tables/cabinet_rules.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| this is not a table of cabinet rules this program can read: within its first rows it has no row of headings with Code, Number reads and Depth | Cabinet rules not read | crates/world/src/tables/cabinet_rules.rs:26 | 141 | rule | Not a cabinet rules table. Needs Code, Number reads, Depth. | nothing |
| it has no code: the letters of the cabinets it reads | Cabinet rule no code | crates/world/src/tables/cabinet_rules.rs:39 | 52 | rule | No code: the letters it reads. | nothing |
| row {} of this table is the same code, and was used | Cabinet rule twice | crates/world/src/tables/cabinet_rules.rs:60 | 57 | row | Row {n} repeats a code; used. | nothing |
| this is not a table of cabinet rules this program can read | Cabinet rules not read | crates/world/src/tables/cabinet_rules.rs:126 | 58 | rule | Not a cabinet rules table. | nothing |
| no cabinet rule reads {letters}. The letters the rules read are {} | No cabinet rule | crates/world/src/tables/cabinet_rules.rs:150 | 71 | letters, list | No rule reads {letters}. Rules read: {list}. | nothing |
| {letters} is the program's own rule and the job carries nothing of it: nothing was changed | Cabinet rule unchanged | crates/world/src/tables/cabinet_rules.rs:153 | 89 | letters | {letters} is the program's rule; job has none. Unchanged. | nothing |
| The boxes it made stay in the tool chest, each still saying the rule for {letters} made it: {}. | Boxes stay | crates/world/src/tables/cabinet_rules.rs:165 | 100 | letters, list | Boxes made stay in Items, still by {letters}'s rule: {list}. | nothing |
| {letters} goes back to the program's own: the job's rule for {letters} was taken away. {stay} | Cabinet rule reset | crates/world/src/tables/cabinet_rules.rs:172 | 93 | letters, stay | {letters} back to the program's rule; job's removed. {stay} | nothing |
| the rule for {letters} was taken away: no rule reads {letters} now. {stay} | Cabinet rule removed | crates/world/src/tables/cabinet_rules.rs:174 | 74 | letters, stay | Rule {letters} removed; none reads it now. {stay} | nothing |

## crates/world/src/marks.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {path}: a mark is a length, a run of lengths, an area, a count or a note, not {:?} | Mark kind bad | crates/world/src/marks.rs:53 | 88 | path, kind | {path}: mark is a length, run of lengths, area, count or note; not {x}. | nothing |
| {path}: a mark has a label with no control characters in it | Mark label bad | crates/world/src/marks.rs:56 | 61 | path | {path}: mark label has control characters. | nothing |
| {path}: mark {:?} has a point that is not a usable place on the page | Mark point bad | crates/world/src/marks.rs:60 | 74 | path, label | {path}: mark {label} has a point off the page. | nothing |
| {path} mark {:?}: it says its figure in {}, which is not LF, SF or EA | Mark unit bad | crates/world/src/marks.rs:65 | 81 | path, label, unit | {path} mark {label}: unit {x} isn't LF, SF or EA. | nothing |
| {path} mark {:?}: a mark is never Known: it is Known when somebody has measured what it marks | Mark never Known | crates/world/src/marks.rs:68 | 99 | path, label | {path} mark {label}: Known only when measured on site. | nothing: carries flag |
| {n} symbol{} labelled {} counted on page {page} of {file} | Symbols counted | crates/world/src/marks.rs:150 | 78 | count, label, page, file | {n} {label} counted on page {n} of {file}. | nothing |
| {description}: the mark now says its figure in {}, and the line is in {}; the line was left as it is | Mark unit differs from line | crates/world/src/marks.rs:215 | 107 | description, units | {description}: mark in {x}, line in {x}; line left. | nothing |
| {description}: the line's {} {} was measured in the field (Known), and the file now says {} {}; the line was left as it is | Mark vs measured line | crates/world/src/marks.rs:219 | 141 | description, what, value | {description}: line measured in field (Known); file says {x}. Line left. | nothing: carries flag |
| {description}: the job has a line of that name that was measured in the field (Known), {} {}; the mark says {} {}; nothing was added or changed | Mark vs measured line | crates/world/src/marks.rs:237 | 162 | description, values | {description}: job has a Known measured line ({x}); mark says {x}. Nothing changed. | nothing: carries flag |

## crates/world/src/solids.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| the job has no level: there is no building to write a model of | No level | crates/world/src/solids.rs:255 | 62 | rule | No level; no model to write. | nothing |
| levelits floor's elevation is not known, so nothing on it can be placed | Floor elevation unknown | crates/world/src/solids.rs:281 | 71 | rule | Floor elevation unknown; nothing placed. | nothing |
| no level of the job has an elevation: nothing can be placed | No level elevation | crates/world/src/solids.rs:284 | 59 | rule | No level has an elevation; nothing placed. | nothing |
| {} {}its size is not known, so it has no shape to write | No size | crates/world/src/solids.rs:353 | 67 | rule | No size; no shape to write. | nothing |
| roomno walls close round its point, so it has no outline | No walls close round point | crates/world/src/solids.rs:388 | 56 | rule | No walls close round its point; no outline. | nothing |
| roomits level has no floor-to-floor height, so it has no body | Level height unknown | crates/world/src/solids.rs:391 | 61 | rule | Level has no floor-to-floor; no body. | nothing |
| roof planeit cannot be placed in space: a value its shape needs is not known | Can't be placed | crates/world/src/solids.rs:426 | 76 | rule | Can't be placed: a needed value unknown. | nothing |

## crates/world/src/building.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {what}: is not a length a job can have: it is not a figure, or it is more than 1,000,000 ft | Check: not a length | crates/world/src/building.rs:259 | 93 | what | {what}: not a length, or over 1,000,000 ft. | nothing |
| {what}: a coordinate is not a place a job can have: it is not a figure, or it is more than 1,000,000 ft either way | Check: coordinate | crates/world/src/building.rs:272 | 116 | what | {what}: coordinate not a figure, or over 1,000,000 ft. | nothing |
| {path}: {kind:#} cannot carry a system's description; only a system can | Check: system on wrong kind | crates/world/src/building.rs:279 | 73 | path, kind | {path}: {kind} can't carry a system. | nothing |
| {path} system: {:?} is not a classification this program knows; it takes {} | Check: system class | crates/world/src/building.rs:282 | 87 | path, value, list | {path}: {x} isn't a system class. {list}. | nothing |
| {path} system: {} is {d:?} work, but the system says {:?} | Check: system class mismatch | crates/world/src/building.rs:283 | 72 | path, class, said | {path}: {class} work, but system says {x}. | nothing |
| {path}: {kind:#} cannot belong to a system; a duct, a pipe, a conduit, a cable, equipment, a fixture or a fitting can | Check: system on wrong kind | crates/world/src/building.rs:290 | 119 | path, kind | {path}: {kind} can't belong to a system. | nothing |
| {path} system: is blank; mark it Unknown if nobody has it | Check: system blank | crates/world/src/building.rs:294 | 59 | path | {path}: blank. Mark Unknown if nobody has it. | nothing |

## crates/world/src/gable.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| the area between the wall's top and the roof's surface over its line, over the stretch of the wall a rake or the high edge of a shed roof lies over: at each point the roof's eave height plus its rise at its pitch over the distance from its eave line, less the wall's top | Formula text | crates/world/src/gable.rs:50 | 270 | what | area between wall top and roof surface over the wall | nothing |
| ; {unplaced_lines} roof line{} whose ends are not known could not be looked for over it | Gable roof lines unplaced | crates/world/src/gable.rs:215 | 85 | count | {n} roof lines with unknown ends not looked for. | nothing: states what is left out |
| a rake or a high edge lies over separate stretches of this wall, and a gable over each is not worked | Gable on separate stretches | crates/world/src/gable.rs:240 | 100 | rule | Rake over separate stretches; gable over each not worked. | nothing: states what is left out |
| no plane of the roof that can be placed lies over the wall's line from {} ft to {} ft along it{} ({}) | No plane over wall | crates/world/src/gable.rs:283 | 125 | from, to | No plane over the wall from {x} to {x} ft. | nothing |
| a rake or high edge lies over {} ft of this wall's {} ft, from {} ft along it: the gable is worked over that part | Gable part | crates/world/src/gable.rs:333 | 131 | ft, ft, from | Rake over {x} of {x} ft from {x} ft: gable worked over that part. | nothing |
| this wall has a gable above its top: the frame of the gable (its studs cut to the rake) is not counted in this figure | Gable frame not counted | crates/world/src/gable.rs:380 | 117 | rule | Gable above wall top: its frame not counted here. | nothing: states what is left out |

## crates/world/src/building/planset.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {typed:?} names more than one level; give its path ({}) | Level name ambiguous | crates/world/src/building/planset.rs:143 | 60 | typed, list | {typed}: more than one level ({list}). Use its path. | nothing |
| {storey} is not a level with a floor height and an elevation | Level no floor height | crates/world/src/building/planset.rs:162 | 60 | storey | {x} has no floor height or elevation. | nothing |
| it does not stand at {} above the floor, where the walls are cut | Opening below cut | crates/world/src/building/planset.rs:190 | 70 | where | Not at {x} above the floor, where walls are cut. | nothing |
| its size or where it is along its wall is not known | Opening place unknown | crates/world/src/building/planset.rs:221 | 51 | rule | Size or place along wall unknown. | nothing |
| it does not reach {} above the floor, where the walls are cut | Opening above cut | crates/world/src/building/planset.rs:228 | 67 | where | Doesn't reach {x} above the floor. | nothing |
| {name} has no area as the walls stand: its point is in the space {other} has. Part the two with a wall or a room line, and each gets its own. | Room no area | crates/world/src/building/planset.rs:297 | 144 | name, other | {name}: no area; shares its space with {other}. Part with a wall or room line. | nothing |

## crates/world/src/value.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {what}: no source given; every value says where it came from | Value no source | crates/world/src/value.rs:63 | 62 | what | {what}: no source. | nothing |
| {what}: no source given; every value says where it came from | Value no source | crates/world/src/value.rs:83 | 62 | what | {what}: no source. | nothing |
| {what}: its unit is {:?} but it has to be {unit:?} | Value unit wrong | crates/world/src/value.rs:89 | 56 | what, unit, want | {what}: unit {x}, needs {x}. | nothing |
| {what}: no source given; every value says where it came from | Value no source | crates/world/src/value.rs:107 | 62 | what | {what}: no source. | nothing |
| the figure is smaller than 0.0001 and would be written as zero | Figure too small | crates/world/src/value.rs:168 | 62 | rule | Under 0.0001; would be zero. | nothing |

## crates/world/src/tables/shapes.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| this is not a shape table this program can read: within its first rows it has no row of headings with Shape, Made of, Across from, Across to, Back from, Back to, Up from and Up to | Shape table not read | crates/world/src/tables/shapes.rs:37 | 179 | rule | Not a shape table. Needs Shape, Made of, Across, Back, Up columns. | nothing |
| its form reads {other:?}: a block is a box or a round | Shape form bad | crates/world/src/tables/shapes.rs:60 | 52 | value | {x}: a block is a box or a round. | nothing |
| {name}: its rows do not stand together (rows {} are its, and other rows stand between them): put one shape's rows next to one another | Shape rows apart | crates/world/src/tables/shapes.rs:87 | 141 | name | {name}: its rows are apart. Put them together. | nothing |
| {name}: {name:?} is a starter shape's name: a job's own shape may not take it; call the shape something else (a starter shape is not changed: keep it as a new shape under a name of its own) | Shape name taken | crates/world/src/tables/shapes.rs:97 | 191 | name | {name} is a starter name. Use another. | nothing |
| {name}: the shape is left out, as row {first} of it cannot be used | Shape left out | crates/world/src/tables/shapes.rs:121 | 69 | name, row | {name}: left out; row {n} unusable. | nothing: states what is left out |

## crates/world/src/tables/items.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| how sure its unit cost is reads {status:?}, which is not Known, Assumed or Unknown | Status bad | crates/world/src/tables/items.rs:66 | 80 | value | Unit cost sureness {x} isn't Known, Assumed or Unknown. | nothing |
| this is not an item library this program can read: within its first rows it has no row of headings with Item, Kind, Width, Depth and Height | Item library not read | crates/world/src/tables/items.rs:131 | 139 | rule | Not an item library. Needs Item, Kind, Width, Depth, Height. | nothing |
| how sure its {what} is reads {status:?}, which is not Known, Assumed or Unknown | Status bad | crates/world/src/tables/items.rs:163 | 79 | what, value | {what} sureness {x} isn't Known, Assumed or Unknown. | nothing |
| its kind reads {other:?}: an item is equipment, a fixture or a furnishing | Item kind bad | crates/world/src/tables/items.rs:193 | 72 | value | {x}: not equipment, fixture or furnishing. | nothing |
| {name}: row {first} of this library is the same item, and was used | Item twice | crates/world/src/tables/items.rs:261 | 69 | name, row | {name}: row {n} repeats it; used. | nothing |

## crates/world/src/hidden.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| not seen until it is looked at: which way the joists above run and what bears on it | Hidden: joists | crates/world/src/hidden.rs:18 | 83 | what is not seen | Not seen until opened: joist direction, what bears. | nothing: states what is left out |
| pipes, ducts and wiring in an old wall are not seen until it is opened | Hidden: old wall | crates/world/src/hidden.rs:20 | 70 | what is not seen | Pipes, ducts, wiring in an old wall unseen until opened. | nothing: states what is left out |
| {} is bearing and comes down: what it carries needs a beam, its posts and their footings, sized by an engineer, and shoring while it is out. None of that is in this price unless a line of this job says so. | Hidden: bearing wall comes down | crates/world/src/hidden.rs:96 | 211 | wall; what is not in price | {wall} is bearing, comes down: beam, posts, footings by an engineer, shoring. None in this price unless a line says so. | nothing: states what is left out |
| {} is bearing and is cut for {}: the opening needs a header sized by an engineer, and shoring while it is cut. None of that is in this price unless a line of this job says so. | Hidden: bearing wall cut | crates/world/src/hidden.rs:97 | 187 | wall, opening; what is not in price | {wall} is bearing, cut for {x}: header by an engineer, shoring. None in this price unless a line says so. | nothing: states what is left out |
| {} is in {}, which comes down: cap it, reroute it or take it out. | Hidden: item in demolished wall | crates/world/src/hidden.rs:120 | 77 | name, wall | {name} is in {wall}, which comes down: cap, reroute or remove. | nothing |

## crates/world/src/components.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {:?} is not a word for it: a wall is \"bearing\" or \"not bearing\" | Bearing word | crates/world/src/components.rs:438 | 71 | value | {x}: bearing or not bearing. | nothing |
| {t:?} is not a division: there are sixteen, 1 to 16 | Division bad | crates/world/src/components.rs:658 | 54 | value | {x}: not a division; 1 to 16. | nothing |
| {t:?} is not a division: give its number, 1 to 16, or its title ({}){} {} | Division bad | crates/world/src/components.rs:664 | 94 | value, list | {x}: give 1 to 16, or a title ({list}). | nothing |
| {text:?} is not a cost type; a line is material, labor, fabrication, supervision, subcontract or general | Cost type bad | crates/world/src/components.rs:736 | 104 | value | {x}: not a cost type. Material, labor, fabrication, supervision, subcontract or general. | nothing |
| an edge rises at a pitch (a number of inches in 12) or is \"gable\"; {other} is neither | Edge pitch bad | crates/world/src/components.rs:862 | 88 | other | {x}: an edge is a pitch or "gable". | nothing |

## crates/world/src/building/wall_faces.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| no walls close round {room_called}'s point, so it has no faces to stand things against | No walls round room | crates/world/src/building/wall_faces.rs:65 | 81 | room | No walls round {room}; no faces. | nothing |
| {wall_called} ({wall}) is not one of the walls round {room_called}: it has no face on that room's side | Wall not round room | crates/world/src/building/wall_faces.rs:89 | 94 | wall, room | {wall} isn't a wall of {room}. | nothing |
| {} has no wall line entered, so what the walls of this level enclose is not known | No wall line | crates/world/src/building/wall_faces.rs:258 | 87 | name | {name}: no wall line; what walls enclose unknown. | nothing |
| {} cannot be placed ({why}), so what the walls of this level enclose is not known | Wall can't be placed | crates/world/src/building/wall_faces.rs:259 | 90 | name, why | {name} can't be placed ({why}); what walls enclose unknown. | nothing |

## crates/world/src/skeleton.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| it needs a counter-clockwise outline of three points or more | Outline direction | crates/world/src/skeleton.rs:414 | 60 | rule | Outline needs 3 or more points, counter-clockwise. | nothing |
| a hole in it goes clockwise round three points or more | Hole direction | crates/world/src/skeleton.rs:417 | 54 | rule | Hole needs 3 or more points, clockwise. | nothing |
| its upright edges fence in part of it that no slope reaches; let one of them slope | Roof upright edges fence off a part | crates/world/src/skeleton.rs:465 | 82 | rule | Upright edges fence off part of the roof. Let one slope. | nothing |

## crates/world/src/database.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| the tab \"{}\" is in it twice, and there is no telling which is meant: nothing was brought in | Database tab twice | crates/world/src/database.rs:85 | 99 | name | Tab "{name}" appears twice. Nothing imported. | nothing |
| this is not a database this program can read: it has none of the tabs of one ({}); {has}. Nothing was brought in | Database not read | crates/world/src/database.rs:92 | 121 | tabs, has | Not a database workbook (tabs: {list}; has {list}). Nothing imported. | nothing: states what is left out |
| nothing was brought in: a database comes in whole or not at all, and {} cannot be used\n{}\nthe job is as it was | Database refused whole | crates/world/src/database.rs:147 | 124 | why | Nothing imported: {why}. Job unchanged. | nothing: states what is left out |

## crates/files/src/bring.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| --status {other:?}: what is brought in is Known or Assumed | Import: status not allowed | crates/files/src/bring.rs:55 | 57 | value | --status {x}: Known or Assumed only. | nothing |
| --source says where it came from; it is empty | Import: source empty | crates/files/src/bring.rs:58 | 45 | rule | --source is empty. | nothing |
| --status and --source go together: how sure it is, and where it came from | Import: status and source go together | crates/files/src/bring.rs:62 | 73 | rule | Give --status and --source together. | nothing |
|   items that have connections already, and keep them: {} | Import: connections already in job | crates/files/src/bring.rs:151 | 62 | names | Connections already in job; kept: {list}. | nothing |
|   the program's own rules are in force already, and are left as the job has them: {} | Import: rules already in force | crates/files/src/bring.rs:167 | 90 | names | Program's rules in force; job's kept: {list}. | nothing |
|   in the job already, and left as the job has them: {} | Import: already in job | crates/files/src/bring.rs:192 | 60 | names | Already in job; kept: {list}. | nothing |
| say how sure the model is and where it came from: --status, --source | Import: model needs status | crates/files/src/bring.rs:198 | 68 | rule | Say how sure and from where: --status, --source. | nothing |
| --only {other:?}: the choice is runs (the model's ducts, pipes, conduit and cable, their fittings, and the fixtures and equipment they serve; its walls, floors and the rest are not asked for) | Import: --only choice | crates/files/src/bring.rs:203 | 190 | value; what runs are | --only {x}: runs only (ducts, pipes, conduit, cable, fittings, and the fixtures and equipment they serve). | nothing |
| choose only its runs and the equipment they servechoose only its runs and the equipment they serve (--only runs)can be brought in alone, without its walls and floorscan be brought in alone, without its walls and floors (--only runs) | Hint | crates/files/src/bring.rs:208 | 232 | how | Choose only runs: --only runs. | nothing |
| choose only its runs and the equipment they servechoose only its runs and the equipment they serve (--only runs)can be brought in alone, without its walls and floorscan be brought in alone, without its walls and floors (--only runs) | Hint | crates/files/src/bring.rs:208 | 232 | how | Runs can come in alone, without walls and floors. | nothing |
|     {}they are in the clash list, with the job's ownthey are listed with the job's own by `plumbline clashes {path}` | Import: clash list | crates/files/src/bring.rs:230 | 124 | where | They are in the clash list: plumbline clashes {path}. | nothing |
| --levelsay which level the scan is of: --level <level> | Import: scan needs level | crates/files/src/bring.rs:239 | 54 | rule | Say which level: --level <level>. | nothing |
| {made}: scan {called:?}: {} points, {taken} (--units ft or --up y says otherwise)\n | Scan imported | crates/files/src/bring.rs:280 | 90 | made, name, points, units | {made}: scan {name}, {n} points, {units}. | "--units ft or --up y says otherwise" |
|   the file puts the scan {} east and {} north of its zero (a map grid's), farther than a job can lie: that is taken off, and the sheet lies with the scan's southwest corner at the job's zero | Scan far from zero | crates/files/src/bring.rs:290 | 202 | east, north; what is done | Scan {x} east, {x} north of zero (map grid): taken off; sheet at scan's southwest corner. | nothing |
|   on plan, where it is cut, it is about {} by {} | Scan size | crates/files/src/bring.rs:292 | 60 | width, depth | Cut about {x} by {x}. | nothing |
|   it leaned {} in 10 ft and was levelled by its own floor (level it where it was cleaned for a truer sheet) | Scan leaned | crates/files/src/bring.rs:294 | 113 | tilt | Leaned {x} in 10 ft; levelled to its floor. | "level it where it was cleaned": manual |
|   floor to ceiling reads about {} on the scan (it is not given to the level: measure the level's height with it if you take it) | Scan ceiling | crates/files/src/bring.rs:298 | 133 | height | Ceiling about {x}. Not applied to the level. | nothing |
|   its floor shows and no ceiling does: no height read | Scan: floor only | crates/files/src/bring.rs:301 | 53 | rule | Floor found, no ceiling. No height. | nothing |
|   no floor shows in it: it is cut {} above its lowest point | Scan: no floor | crates/files/src/bring.rs:304 | 65 | cut | No floor found; cut {x} above lowest point. | nothing |
|   cut {} above the floor: {} points drawn on {kept}, {} by {} dots at {} to the foot | Scan sheet | crates/files/src/bring.rs:307 | 116 | cut, points, size | Cut {x} above floor: {n} points on {kept}, {x} by {x}. | nothing |
|   left off the sheet: {} stray points at that height, each alone in its square foot of plan | Scan strays | crates/files/src/bring.rs:309 | 97 | count | {n} stray points left off. | nothing |
|   it is a drawing under {level}, to scale and in the scan's own place, Assumed: trace over it as over any sheet | Scan is an underlay | crates/files/src/bring.rs:311 | 112 | level | Underlay on {level}, to scale, Assumed. | nothing: carries flag |
| --as {other:?}: a thing of no stated kind is equipment, a fixture or a furnishing | Import: kind | crates/files/src/bring.rs:324 | 80 | value | --as {x}: equipment, fixture or furnishing. | nothing |
| {other}, page {page}: there are no words on it to read. A scanned sheet is a picture of words: enter the item's sizes by hand | Maker's sheet no words | crates/files/src/bring.rs:349 | 128 | other, page | {other}, page {n}: no text (scanned). Enter sizes by hand. | nothing |
| --as {other:?}: an item is equipment, a fixture or a furnishing | Import: kind | crates/files/src/bring.rs:358 | 62 | value | --as {x}: equipment, fixture or furnishing. | nothing |
| its name says \u{201c}{word}\u{201d}; --as says otherwise | Import: kind conflict | crates/files/src/bring.rs:360 | 63 | word | Name says {word}; --as says otherwise. | nothing |
| {other}: \u{201c}{name}\u{201d} does not say what kind of thing it is. Say which with --as equipment, --as fixture or --as furnishing | Maker's sheet kind unknown | crates/files/src/bring.rs:361 | 140 | other, name; options | {other}: "{name}" kind unknown. Use --as equipment, fixture or furnishing. | nothing |
| {path_made}: {name}, {} ({why}), from {called}, page {page} | Item made | crates/files/src/bring.rs:366 | 69 | path, name, kind, why, file, page | {path}: {name}, {kind} ({why}), from {file}, page {n} | nothing |
|   read off the sheet, each Assumed until it is checked against the thing: | Sizes read, Assumed | crates/files/src/bring.rs:368 | 73 | rule | Read off the sheet, Assumed until checked: | nothing: carries flag |
|   not on the sheet, and Unknown until entered: | Sizes not on sheet, Unknown | crates/files/src/bring.rs:374 | 46 | rule | Not on sheet, Unknown until entered: | nothing: carries flag |
|   Without all three sizes it has no shape: placed, it is not drawn solid and not tested for clashes. Enter one with: plumbline measure {path} {path_made} <width/depth/height> \"34 in\" --source \"<where from>\" | Item without sizes | crates/files/src/bring.rs:379 | 209 | consequence; command | Without all three sizes: not drawn solid, not tested for clashes. Enter with plumbline measure. | command text |
| say how sure the prior estimate is and where it came from: --status, --source | Import: prior estimate needs status | crates/files/src/bring.rs:393 | 77 | rule | Say how sure and from where: --status, --source. | nothing |
| {given}: a CAD drawing has one page; page {page} was asked for | CAD one page | crates/files/src/bring.rs:429 | 65 | file, page | {x}: one page; page {n} asked. | nothing |
| {made}: drawing {name:?}: page {page} of {} of {kept} ({}), {} by {} {}, {}; no scale yet | Drawing imported | crates/files/src/bring.rs:435 | 131 | made, name, page, size; no scale | {made}: drawing {name}, page {n} of {n}, {x} by {x}; no scale yet. | nothing |
| \n  not read: its marks could not be read: {why} | Marks not read | crates/files/src/bring.rs:447 | 51 | why | Marks not read: {why}. | nothing |
| {other} is one table: my database is a workbook with a tab for each table, or a folder of tables. For one table, import items, shapes, connections, assemblies or prices | Table kind | crates/files/src/bring.rs:486 | 169 | other; what to use | {other} is one table. For one table, import items, shapes, connections, assemblies or prices. | nothing |
|   in the job already, and left as the job has them: {} | Import: already in job | crates/files/src/bring.rs:507 | 60 | names | Already in job; kept: {list}. | nothing |
| not read: the tab \"{name}\": this program has no table of that name | Database tab not ours | crates/files/src/bring.rs:516 | 70 | name | Tab "{name}" not read: no such table. | nothing |
| no tab for {name}: what the job has is left as it is | Database tab missing | crates/files/src/bring.rs:519 | 54 | name | No tab for {name}; job's kept. | nothing |

## crates/files/src/write.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {other} is the job itself: what is written out of a job is not written over it. Give the table a name of its own | Export over the job | crates/files/src/write.rs:76 | 113 | other | {other} is the job. Name the table differently. | nothing |
| {other} is a job: what is written out is not written over a job. Give the table a name that is not in use | Export over a job | crates/files/src/write.rs:79 | 106 | other | {other} is a job. Use a name not in use. | nothing |
| wrote {other}: the assemblies of {path}, {} under its headingsrowrows | Assemblies written | crates/files/src/write.rs:103 | 78 | other, path, count | {other} exported: assemblies of {path}, {n} rows. | nothing |
| wrote {other}: what is to verify in the field in {path}, {} under its headings, the most dollars firstrowrows | VIF written | crates/files/src/write.rs:117 | 118 | other, path, count | {other} exported: {n} to verify, by dollars. | nothing |
| wrote {other}: a sheet to fill on site from {path}: {} to measure, the most dollars first, each with its reference; fill As found, Measured by and Onrowrows | Field sheet written | crates/files/src/write.rs:147 | 165 | other, path, count | {other} exported: field sheet, {n} to measure, by dollars. Fill As found, Measured by, On. | nothing |
| \n{} of the {} on the list to verify {} not rows, and the sheet says why under its rows:questionquestionsare | Field sheet: rows not measured | crates/files/src/write.rs:150 | 126 | count, total | {n} of {n} to verify aren't rows; the sheet says why. | nothing |
| wrote {other}: the items of {path}, {} under its headingsrowrows | Items written | crates/files/src/write.rs:162 | 73 | other, path, count | {other} exported: {n} items. | nothing |
| wrote {other}: where the items of {path} connect, {} under its headingsrowrows | Connections written | crates/files/src/write.rs:170 | 87 | other, path, count | {other} exported: item connections, {n} rows. | nothing |
| wrote {other}: how the codes of cabinets are read in {path}, {} under its headingsrulerules | Cabinet rules written | crates/files/src/write.rs:178 | 100 | other, path, count | {other} exported: cabinet code rules, {n} rows. | nothing |
| wrote {other}: the shapes the items of {path} are drawn as and the job's own, {} under its headings{tail}rowrows | Shapes written | crates/files/src/write.rs:187 | 123 | other, path, count | {other} exported: shapes, {n} rows. | nothing |
| wrote {other}: the price list of {path}, {} under its headingsrowrows | Price list written | crates/files/src/write.rs:194 | 78 | other, path, count | {other} exported: price list, {n} rows. | nothing |
| {other}: a model is written as an .ifc file; name the file with that | Export name | crates/files/src/write.rs:201 | 69 | other | {other}: name a model file .ifc. | nothing |
| wrote {other}: the building of {path} as an IFC4 model, lengths in feet | IFC written | crates/files/src/write.rs:206 | 74 | other, path | {other} exported: building as IFC4, feet. | nothing |
|   every value entered on each goes with it, with how sure it is and where it came from | IFC carries values | crates/files/src/write.rs:210 | 86 | what | Every entered value goes with its status and source. | nothing: carries flag |
|   not written (a building model has no place for it, or it has no shape): | IFC not written | crates/files/src/write.rs:212 | 73 | what | Not written (no place in the model, or no shape): | nothing: states what is left out |
|     {line} (plumbline export estimate <job> <out.xlsx>) | IFC not written line | crates/files/src/write.rs:217 | 57 | line | {line} (export estimate <job> <out.xlsx>) | nothing |
| {other}: the house is written as a .glb file; name the file with that | Export name | crates/files/src/write.rs:229 | 70 | other | {other}: name a 3D file .glb. | nothing |
| wrote {other}: the house of {path} as {} parts in one glTF file, in metres, up as the format has it | glTF written | crates/files/src/write.rs:234 | 108 | other, path, count | {other} exported: {n} parts, glTF, metres. | nothing |
|   each part is named as the clash list names it, and coloured by what the estimate finishes it in | glTF parts named | crates/files/src/write.rs:236 | 97 | rule | Parts named as in the clash list; colored by finish. | nothing |
| {other}: an issue list is written as a .bcfzip file; name the file with that | Export name | crates/files/src/write.rs:248 | 77 | other | {other}: name an issue file .bcfzip. | nothing |
| wrote {other}: the clashes of {path} as an issue list (BCF 2.1): there was no clash in the same space to hand over, so the file has no issue | BCF written, none | crates/files/src/write.rs:255 | 143 | other, path | {other} exported: no clashes; no issues. | nothing |
| wrote {other}: {} from the clashes of {path}, as an issue list (BCF 2.1) | BCF written | crates/files/src/write.rs:259 | 81 | other, count, path | {other} exported: {n} issues (BCF 2.1). | nothing |
|   in the same space: {clashes} ({} finding{}, {} to verify in the field){}; and {what} | BCF clashes | crates/files/src/write.rs:260 | 111 | counts | Clashes: {n} ({n} findings, {n} to verify). | nothing |
|   each names its two things by the identifiers the IFC file written from the same job gives them, and has a view: where to stand and what to look at | BCF content | crates/files/src/write.rs:261 | 148 | rule | Each names its two things by their IFC ids, with a view. | nothing |
|   not handed over: {} to cut (a run through a wall or a floor is work to do, not a clash; --holes adds them)hole | BCF left out | crates/files/src/write.rs:264 | 118 | count | Not handed over: {n} to cut (use --holes). | nothing: states what is left out |
|   not handed over: {} set against a wall (not a clash) | BCF left out | crates/files/src/write.rs:267 | 60 | count | Not handed over: {n} set against a wall. | nothing: states what is left out |
|   not carried: a picture of the place; what each rests on beyond what the issue says; prices other than the dollars riding on a question | BCF left out | crates/files/src/write.rs:270 | 136 | what | Not carried: picture; what each rests on; prices but dollars riding. | nothing: states what is left out |
| {other}: what is written is a workbook (.xlsx) or rows of values (.csv); name the file with one of those | Export name | crates/files/src/write.rs:282 | 105 | other | {other}: name a workbook .xlsx or rows .csv. | nothing |
| the materials to quote, with none of our prices | Lens description | crates/files/src/write.rs:286 | 47 | what | materials to quote, no prices | nothing |
| --division--systemthe subcontract scope, with none of our prices | Lens description | crates/files/src/write.rs:287 | 64 | what | subcontract scope, no prices | nothing |
| the lines, the budget by cost type and by division, and what is to verify, with no overhead, profit or price | Lens description | crates/files/src/write.rs:288 | 108 | what | lines, budget by cost type and division, items to verify; no overhead, profit or price | nothing: states what is left out |
| wrote {other}: {said} of {path}, {} under its headingsrowrows | Table written | crates/files/src/write.rs:303 | 72 | other, said, path, count | {other} exported: {said}, {n} rows. | nothing |
| wrote {other}: my database from {path}, a tab for each table: {} | Database written | crates/files/src/write.rs:325 | 73 | other, path, tabs | {other} exported: database, one tab per table: {list}. | nothing |
| {other} is a file: my database is written to a workbook (name it with .xlsx) or to a folder | Database name | crates/files/src/write.rs:328 | 92 | other | {other} is a file. Name a workbook .xlsx or a folder. | nothing |
| wrote {other}: my database from {path}, a file for each table: {} | Database written | crates/files/src/write.rs:335 | 74 | other, path, files | {other} exported: database, one file per table: {list}. | nothing |
| {t:?} is not a scale this program draws a plan set at: 1/8, 3/16, 1/4, 3/8 or 1/2 inch to the foot | Plan set scale | crates/files/src/write.rs:346 | 101 | value; list | {x}: not a scale. Use 1/8, 3/16, 1/4, 3/8 or 1/2. | nothing |
| {t:?} is not a paper this program writes a plan set on: ARCH A, ARCH B, ARCH C or ARCH D | Plan set paper | crates/files/src/write.rs:350 | 91 | value; list | {x}: not a paper. Use ARCH A, B, C or D. | nothing |
| {out} does not end in .pdf: a plan set is written as a PDF. Name it {out}.pdf, or any name that ends .pdf | Plan set name | crates/files/src/write.rs:364 | 111 | out | {out} must end in .pdf. | nothing |
| {out} is the job itself: a plan set is not written over it. Give it a name of its own | Plan set over the job | crates/files/src/write.rs:369 | 88 | out | {out} is the job. Use another name. | nothing |
| {out} is a job: a plan set is not written over a job. Give it a name that is not in use | Plan set over a job | crates/files/src/write.rs:373 | 90 | out | {out} is a job. Use a name not in use. | nothing |
| {out} is there and is not a PDF: it is not written over. Give the plan set a name that is not in use | Plan set over another file | crates/files/src/write.rs:378 | 103 | out | {out} exists and isn't a PDF. Use a new name. | nothing |

## crates/files/src/marks.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| it says {} {}; by {}{at} it works out to {} {}: {} {} apart. What the mark says is what comes in | Mark disagrees with its points | crates/files/src/marks.rs:56 | 142 | says, works out, difference | Mark says {x}; points work out to {x}: {x} apart. Mark's figure used. | nothing |
|   each figure is what the mark itself says; ! marks where its points, at the scale it carries, work out to another figure; ? marks one that cannot be read | Marks legend | crates/files/src/marks.rs:97 | 154 | how to read | Figure is the mark's own; ! points disagree; ? unreadable. | nothing |
| ? {kind:<14} {:<22} not read: {why}{said}   at {place} | Mark not read | crates/files/src/marks.rs:103 | 60 | kind, label, why, place | ? {kind} {label} not read: {why} at {place} | nothing |
|   {kind:<14} {:<22} {:>8} {}   ({}: this program's count of the symbols labelled so, not a figure the file states; the first at {place})symbolsymbols | Symbol count | crates/files/src/marks.rs:111 | 165 | kind, label, count, unit, place | {kind} {label} {n} {unit} (our count of symbols, not in the file) | nothing: carries flag |
| {flag} {kind:<14} {:<22} {:>8} {}{by}   at {place} | Mark row | crates/files/src/marks.rs:120 | 66 | flag, kind, label, figure, place | {flag} {kind} {label} {x} at {place} | nothing |
|   {} to check against the sheet: the mark's own figure is the one taken, and the other is said beside itmarkmarks | Marks to check | crates/files/src/marks.rs:132 | 119 | count | {n} to check against the sheet; mark's figure taken. | nothing |
| \n  marks: {} on the page kept with the drawing ({} measuredmarkmarks | Marks on page | crates/files/src/marks.rs:177 | 81 | count, measured | marks: {n} on the page ({n} measured) | nothing |
| ); `plumbline marks` lists them and `plumbline import marks` brings the measured ones into the estimate | Marks hint | crates/files/src/marks.rs:181 | 103 | commands | `plumbline marks` lists them; `import marks` brings the measured ones in. | nothing |
| no marks on page {page} of {file}: nothing was brought in | No marks | crates/files/src/marks.rs:196 | 61 | page, file | No marks on page {n} of {file}. Nothing imported. | nothing |
| its {} work out to {} {} at the scale it carries; what it says is what was takenendspointscorners | Marks scale check | crates/files/src/marks.rs:222 | 115 | what, figure | Its {x} work out to {x} at its scale; what it says is taken. | nothing |
| {file}, page {page}: {} measured: each is a line of the estimate under the file's name, Assumed, naming its mark, the page and the file, not priced, its division not setmarkmarks | Marks imported | crates/files/src/marks.rs:230 | 188 | file, page, count | {file}, page {n}: {n} measured. Lines are Assumed, unpriced, no division. | nothing: carries flag |
|   {} not priced (a price goes on each line) and with no division (set with `plumbline division`); the job's price is what it wasline islines are | Marks lines unpriced | crates/files/src/marks.rs:236 | 150 | count | {n} unpriced, no division. Job price unchanged. | nothing: states what is left out |
|   {d}: was {} {u}, now {} {u}; its line was moved | Mark changed | crates/files/src/marks.rs:242 | 76 | description, was, now | {d}: was {x}, now {x}; line moved. | nothing |
|   {g}: gone from the file; its line is still in the job, and nothing is taken away because a file lacks it | Mark gone from file | crates/files/src/marks.rs:248 | 111 | name | {g}: gone from the file; line kept in job. | nothing |
|   counts left: {}, {} ({}): the file states no count, this program counts the page's symbols; `--counts` brings them in as lineslabellabelssymbolsymbols | Counts left | crates/files/src/marks.rs:258 | 170 | count, kind | Counts left: {x}. File states no count; import with --counts. | nothing: states what is left out |

## crates/files/src/cad.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {made}: drawing {name:?}: {kept} (CAD drawing (DXF)), {unit_said}, {} by {} {}, {} | CAD drawing imported | crates/files/src/cad.rs:40 | 107 | made, name, kept, unit, size | {made}: drawing {name}, DXF, {unit}, {x} by {x}. | nothing |
| the file's own unit: {} (its $INSUNITS is {}) in {kept} | CAD unit | crates/files/src/cad.rs:51 | 69 | unit, code, kept | File unit {unit} ($INSUNITS {n}) in {kept}. | nothing |
| \n  at true size, nothing to calibrate: it covers {} by {}; its scale is Assumed, from the file's own unit ({}, {} to the foot) | CAD at true size | crates/files/src/cad.rs:55 | 151 | size; scale Assumed | True size; covers {x} by {x}. Scale Assumed from file unit. | nothing: carries flag |
| \n  no scale yet: {}. Give one dimension: plumbline calibrate <job> {made} --from \"x,y\" --to \"x,y\" --distance \"20 ft\" | CAD no scale | crates/files/src/cad.rs:57 | 131 | what to do; command | No scale. Give one dimension: calibrate --from --to --distance. | command text |
| room names and floor areas (A-AREA-IDEN, \"use for floor area calculations\") | CAD layer note | crates/files/src/cad.rs:97 | 77 | what | room names and floor areas (A-AREA-IDEN) | nothing |
| furnishings and casework as outlines (A-FURN) | CAD layer note | crates/files/src/cad.rs:98 | 45 | what | furnishings and casework as outlines (A-FURN) | nothing |
| ducts, by their centerlines (M-HVAC, \"HVAC system, ductwork, equipment\") | CAD layer note | crates/files/src/cad.rs:100 | 74 | what | ducts by centerline (M-HVAC) | nothing |
| conduit and cable, by their centerlines (E-POWR, the nearest published name for them) | CAD layer note | crates/files/src/cad.rs:101 | 85 | what | conduit and cable by centerline (E-POWR) | nothing |
| equipment as outlines (a plain name: no published name was found for it) | CAD layer note | crates/files/src/cad.rs:102 | 72 | what | equipment as outlines | nothing |
| pipes, by their centerlines (a plain name: no published name was found for it) | CAD layer note | crates/files/src/cad.rs:103 | 78 | what | pipes by centerline | nothing |
| {out}: a CAD drawing is written as a .dxf file; name the file with that | Export name | crates/files/src/cad.rs:156 | 74 | out | {out}: name a CAD file .dxf. | nothing |
| {out} is the job itself: what is written out of a job is not written over it. Give the drawing a name of its own | Export over the job | crates/files/src/cad.rs:160 | 115 | out | {out} is the job. Use another name. | nothing |
| {out} is a job: what is written out is not written over a job. Give the drawing a name that is not in use | Export over a job | crates/files/src/cad.rs:164 | 108 | out | {out} is a job. Use a name not in use. | nothing |
| wrote {out}: the plan of {} as a CAD drawing (DXF), in inches at true size | DXF written | crates/files/src/cad.rs:290 | 83 | out, level | {out} exported: plan of {x}, DXF, inches, true size. | nothing |
|   not written: {} marked to demolish (the plan written is what is built and what is new)wallwalls | DXF left out | crates/files/src/cad.rs:299 | 103 | count | Not written: {n} to demolish. | nothing: states what is left out |
|   not written: {} (a rise, with no length on the plan)riserrisers | DXF left out | crates/files/src/cad.rs:302 | 71 | count | Not written: {n} (rise, no plan length). | nothing: states what is left out |
|   not in this drawing: floors, roofs, footings, beams, posts and the cost of any of it; the job file and the IFC model carry them | DXF left out | crates/files/src/cad.rs:310 | 129 | what | Not in this drawing: floors, roofs, footings, beams, posts, costs. Job file and IFC carry them. | nothing: states what is left out |

## crates/files/src/kind.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| the file is not what its ending says: it is a {} | File is other than its ending | crates/files/src/kind.rs:145 | 54 | what | File is not what its ending says: it is {x}. | nothing |
| a plan, with no measured marks ({u} not read) | Plan with no marks | crates/files/src/kind.rs:159 | 50 | unread count | Plan, no measured marks ({n} not read). | nothing |
| a plan, with {m} measured {} ({u} more not read) | Plan with marks | crates/files/src/kind.rs:160 | 64 | count, kind, unread | Plan, {n} measured {kind} ({n} not read). | nothing |
| the file is not what its ending says: it is {} {} file | File is other than its ending | crates/files/src/kind.rs:186 | 66 | what | File is not what its ending says: {x}. | nothing |
| it is not a scan file of a kind this program reads (PLY, LAS, LAZ or E57) | Not a scan file | crates/files/src/kind.rs:187 | 73 | rule | Not a scan file (PLY, LAS, LAZ, E57). | nothing |
| the file is not what its ending says: it is {} | File is other than its ending | crates/files/src/kind.rs:210 | 52 | what | File is not what its ending says: {x}. | nothing |

## crates/files/src/said.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| the plan file's path is not text this program can keep | Plan path not text | crates/files/src/said.rs:94 | 54 | rule | Plan path can't be kept. | nothing |

## crates/ifc/src/bringing.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| the model has no building level: there is nothing to stand its walls and floors on | Import IFC: no level | crates/ifc/src/bringing.rs:117 | 82 | rule | Model has no level. Nothing to stand walls on. | nothing |
| the job has no level with a height to put the model's runs on: bringing in only its runs adds no level. Add the building's levels first, or bring the whole model into a job of its own | Import IFC: no level for runs | crates/ifc/src/bringing.rs:132 | 183 | rule; what to do | Job has no level with a height for the runs. Add levels first, or import the whole model into a new job. | nothing |
| {} of the model's levels {} placed {} from where {} its floor is (the building, or the site, is placed at a height): each floor's height is what the level says, and what stands on a level is measured from where the level is placed | Import IFC: levels placed off | crates/ifc/src/bringing.rs:139 | 254 | count, how far | {n} levels placed {x} from where their floor is. Each floor's height is the level's. | nothing |
| ; the model gives it as {} high and the job has it {} high, and the job's stays | Import IFC: height differs | crates/ifc/src/bringing.rs:172 | 91 | model, job | Model height {x}, job {x}. Job's kept. | nothing |
| the model's level \"{called}\" has its floor at {}, the height of the job's \"{jname}\": it is that level, and what the model has on it was put on the job's own{differ} | Import IFC: level matches | crates/ifc/src/bringing.rs:175 | 175 | called, floor, job's | Model level "{called}" at {x} is the job's "{x}". Used. | nothing |
| the job already has a level called \"{called}\" with its floor at {}, and the model's level of that name has its floor at {}: they cannot both be right. Give one of them another name, or set the job's level to the model's height, and bring the model in again | Import IFC: level conflict | crates/ifc/src/bringing.rs:196 | 270 | called, two heights; what to do | Level "{called}": job floor {x}, model {x}. Rename one, or set the job's to the model's, and import again. | nothing |
| the model has more than one level called \"{called}\": the one with its floor at {} was brought in as \"{renamed}\" | Import IFC: level name twice | crates/ifc/src/bringing.rs:207 | 120 | called, floor, renamed | Model has two levels "{called}". The one at {x} came in as "{renamed}". | nothing |
| the model does not give the height of \"{called}\": it was taken as the distance to the floor of the level above, {}, which is the height and the floor's depth | Import IFC: level height not given | crates/ifc/src/bringing.rs:219 | 165 | called, taken | Height of "{called}" not given; taken as {x} to the floor above. | nothing: carries flag |
| the model has no level above this one to say how tall it is | Import IFC: no level above | crates/ifc/src/bringing.rs:227 | 59 | rule | No level above to give its height. | nothing |
| the model's level \"{called}\" has its floor at {}, which is not the height of any level the job has: it was added as a new level | Import IFC: new level | crates/ifc/src/bringing.rs:233 | 135 | called, floor | Model level "{called}" at {x} matches no job level. Added. | nothing |
| the job already has {}: what the model has on {} was put on the job's own, and no second level was made\"{n}\"them | Import IFC: no second level | crates/ifc/src/bringing.rs:241 | 131 | what | Job already has {x}; model's contents put on it. No second level. | nothing |
| the model names a wall type the job already has at another thickness: {} came in with a number after the name, so that no wall was left out for its type's name | Import IFC: wall type thickness | crates/ifc/src/bringing.rs:357 | 165 | count | Wall type exists at another thickness: {n} came in with a number after the name. | nothing |
| a hole with no door or window in it: this program cuts a wall only for one of those, and a floor for nothing yet | Import IFC: hole | crates/ifc/src/bringing.rs:417 | 112 | rule | Hole with no door or window. Not cut. | nothing: states what is left out |
| an edge's rise is not written as a pitch or as a gable | Import IFC: edge rise | crates/ifc/src/bringing.rs:513 | 54 | rule | Edge rise not a pitch or gable. | nothing |
| a roof with this very outline and these edges is already in the job: a second would be counted twice | Import IFC: roof already in | crates/ifc/src/bringing.rs:547 | 100 | rule | Roof already in job; second would count twice. | nothing |
| the roof's planes made here are {} and come to {} SF, and the roof slabs in the file are {} and come to {} SF: they differ, so the roof here is not the roof in the file (made from the roof's outline, its pitches and its eave height, which the file gives) | Import IFC: roof differs | crates/ifc/src/bringing.rs:583 | 278 | planes, SF, slabs, SF | Roof planes here {x} SF; file's slabs {x} SF. They differ. | "made from the roof's outline, its pitches and eave height": the roof source |
| its body is made of more than one piece: only a body of one piece is read | Import IFC: body pieces | crates/ifc/src/bringing.rs:628 | 73 | rule | Body of more than one piece. Only one piece read. | nothing: states what is left out |
| its outline has a hole in it: this program has no floor with a hole yet, and would count the hole as floor | Import IFC: floor has a hole | crates/ifc/src/bringing.rs:632 | 106 | rule | Floor outline has a hole; would count the hole as floor. | nothing |
| its body could not be read as an outline pushed straight: it may slope, be a mesh, or name a part that is not in the file | Import IFC: body not read | crates/ifc/src/bringing.rs:636 | 121 | rule | Body not an outline pushed straight (sloped, mesh, or part missing). | nothing |
| a floor with this very outline is already on this level: a second would be counted twice | Import IFC: floor already there | crates/ifc/src/bringing.rs:695 | 88 | rule | Floor already on this level; second counts twice. | nothing |
| {source}; the model cuts an opening in this floor that is not cut here, so this outline is more than the floor | Import IFC: floor opening not cut | crates/ifc/src/bringing.rs:704 | 110 | source | {source}; opening in the model not cut here; outline is more than the floor. | nothing: states what is left out |
| {floors_cut} floor{} an opening cut in {} in the model (a stair, a shaft): the opening is not cut here, so {} area is more than the floor. Each is flagged Assumed and says so hass havethemitseach one's | Import IFC: floor openings | crates/ifc/src/bringing.rs:720 | 215 | count, where | {n} floors have an opening in the model (stair, shaft), not cut here. Each flagged Assumed. | nothing: carries flag |
| its shape is not an outline pushed straight, so no point inside it could be found | Import IFC: shape not read | crates/ifc/src/bringing.rs:729 | 81 | rule | Shape not an outline pushed straight. | nothing |
| the model does not say whether it is a duct, a pipe, a tray or a cable | Import IFC: run kind unknown | crates/ifc/src/bringing.rs:843 | 70 | rule | Model doesn't say duct, pipe, tray or cable. | nothing |
| its body is made of more than one piece: only a body of one piece is read | Import IFC: body pieces | crates/ifc/src/bringing.rs:847 | 73 | rule | Body of more than one piece. Only one piece read. | nothing: states what is left out |
| its body is not a circle or a rectangle pushed along its run | Import IFC: run body | crates/ifc/src/bringing.rs:856 | 60 | rule | Body not a circle or rectangle pushed along its run. | nothing |
| its body is not a circle or a rectangle pushed along its run | Import IFC: run body | crates/ifc/src/bringing.rs:869 | 60 | rule | Body not a circle or rectangle pushed along its run. | nothing |
| {} in this very place is already on this level: a second would be counted twice | Import IFC: already there | crates/ifc/src/bringing.rs:907 | 85 | what | {x} already on this level; second counts twice. | nothing |
| the model gives this run no size: it is drawn as its line alone | Import IFC: run no size | crates/ifc/src/bringing.rs:914 | 63 | rule | Run has no size. Drawn as a line. | nothing |
| its top is not at its level's floor: a footing here has its top at the floor of its level | Import IFC: footing top | crates/ifc/src/bringing.rs:976 | 89 | rule | Footing top not at the level's floor. | nothing |
| it is already on this level: a footing along this very line would be counted twice | Import IFC: footing already there | crates/ifc/src/bringing.rs:1007 | 82 | rule | Footing already on this level. | nothing |
| it is turned on the plan: a pad footing here stands square to it | Import IFC: pad turned | crates/ifc/src/bringing.rs:1015 | 64 | rule | Pad turned on the plan; stands square. | nothing |
| NOTDEFINEDthe model does not say whether it is a strip footing or a pad footing | Import IFC: footing kind unknown | crates/ifc/src/bringing.rs:1045 | 79 | rule | Model doesn't say strip or pad footing. | nothing |
| its sort is a {}, which is neither a strip footing nor a pad footing: only those two are brought in | Import IFC: footing sort | crates/ifc/src/bringing.rs:1046 | 105 | sort | Sort {x}: only strip and pad footings come in. | nothing |
| it is already on this level: a beam along this very line would be counted twice | Import IFC: beam already there | crates/ifc/src/bringing.rs:1119 | 79 | rule | Beam already on this level. | nothing |
| its body is not a straight box, standing upright, as far as this can read it | Import IFC: post body | crates/ifc/src/bringing.rs:1126 | 76 | rule | Body not an upright straight box. | nothing |
| it is turned on the plan: a post here stands square to it | Import IFC: post turned | crates/ifc/src/bringing.rs:1128 | 57 | rule | Post turned on the plan; stands square. | nothing |
| it is already on this level: a post at this very place would be counted twice | Import IFC: post already there | crates/ifc/src/bringing.rs:1157 | 77 | rule | Post already on this level. | nothing |
| {} in this very place is already on this level: a second would be counted twice | Import IFC: already there | crates/ifc/src/bringing.rs:1227 | 85 | what | {x} already on this level; second counts twice. | nothing |
| the model's body for it is not a shape this reads, so how big it is is not known | Import IFC: size not read | crates/ifc/src/bringing.rs:1234 | 80 | rule | Body not a shape read; size unknown. | nothing |
| its body is not a box this reads, so where the runs it joins meet cannot be told | Import IFC: box not read | crates/ifc/src/bringing.rs:1287 | 80 | rule | Body not a box read; where runs meet unknown. | nothing |
| the fitting at ({}, {}, {}) is not what the file calls it: the file calls it a {word}, the runs there make a {made_kind}, and it is brought in as a {made_kind} | Import IFC: fitting kind | crates/ifc/src/bringing.rs:1320 | 173 | at, file's word, made | Fitting at ({x},{x},{x}): file says {word}, runs make {made}. Brought in as {made}. | nothing |
| a connection of {} is tied to the end of {}, which is {} ft from it | Import IFC: connection tied far | crates/ifc/src/bringing.rs:1396 | 85 | name, run, distance | {name} tied to the end of {run}, {x} ft away. | nothing |
| {connections} connection{} on fixtures and equipment {} brought in from the file's connection points, each Assumed; {joined} {} tied to the end of a run and {} joined to it, and no other end was joined for being near | Import IFC: connections | crates/ifc/src/bringing.rs:1431 | 235 | count, joined, tied | {n} connections brought in, Assumed; {n} tied to a run end, {n} joined. | nothing: carries flag |
| {} of the {connections} connection{} {} not tied to the end of a run in the file, and {} left loose: {}{} | Import IFC: connections loose | crates/ifc/src/bringing.rs:1441 | 136 | count, loose, list | {n} connections not tied to a run end; {n} left loose: {list}. | nothing |
| {} connection point{} tied in the file to the end of a run that is not at it, and not joined: {} iss are | Import IFC: connections not at run end | crates/ifc/src/bringing.rs:1451 | 122 | count, list | {n} tied in the file to a run end not at it; not joined: {list}. | nothing |
| {no_sort} connection point{} on a fixture or a piece of equipment {} no sort (duct, pipe, cable) and no run to take it from: not brought insayssay | Import IFC: connections no sort | crates/ifc/src/bringing.rs:1454 | 157 | count | {n} connection points have no sort or run. Not imported. | nothing: states what is left out |
| {joined} run{} ending at a fixture or a piece of equipment {} joined to it, where it stoodwaswere | Import IFC: runs joined | crates/ifc/src/bringing.rs:1482 | 109 | count | {n} runs joined to the fixture or equipment where they ended. | nothing |
| {} run{} end{} at a fixture or a piece of equipment and could not be joined to it: {} | Import IFC: runs not joined | crates/ifc/src/bringing.rs:1485 | 109 | count, list | {n} runs end at a fixture or equipment but couldn't be joined: {list}. | nothing |
| {runs_unsized} run{} {} no size: {} drawn as a line alone and comes in with its size Unknownhashaveit iseach is | Import IFC: runs unsized | crates/ifc/src/bringing.rs:1489 | 123 | count | {n} runs have no size: drawn as lines, size Unknown. | nothing: carries flag |
| {} run end{} stand{} within a foot of a fixture or a piece of equipment that the file gives no connection there, and read{} open: {} | Import IFC: open ends | crates/ifc/src/bringing.rs:1519 | 162 | count, list | {n} run ends near a fixture or equipment with no connection there; read open: {list}. | nothing |
| the model gives it no place, and there is nothing here to bring it in as | Import IFC: no place | crates/ifc/src/bringing.rs:1557 | 72 | rule | No place in the model; can't be imported. | nothing |
| {guessed} thing{} the model puts on no level: each was put on the highest level whose floor is not above it is ones are ones | Import IFC: no level for things | crates/ifc/src/bringing.rs:1562 | 129 | count | {n} things on no level; put on the highest level whose floor is below. | nothing |
| {systems_not_known} system{} in the model {} of a sort this program has no name for: what is on {} was brought in on no systemarethem | Import IFC: unknown systems | crates/ifc/src/bringing.rs:1565 | 140 | count | {n} systems of a sort unknown; contents imported on no system. | nothing |
| {total} run end{} read open here: {} stood on {} that {} not brought in ({}) | Import IFC: open run ends | crates/ifc/src/bringing.rs:1582 | 107 | count, standing | {n} run ends open: stood on {n} not imported ({list}). | nothing |
| the model's level \"{called}\" has its floor at {}, which is not the height of any level the job has: it holds {}, and each was put on the level it stands within {where_to}; no level was added1 thing{} things | Import IFC: level mismatch | crates/ifc/src/bringing.rs:1624 | 224 | called, floor, holds, where | Model level "{called}" at {x} matches no job level: holds {x}; put on the level each stands in. None added. | nothing |
| {} above the top of the job's highest level, \"{name}\" ({}): {}; check the model's heights against the job's1 thing stands{} things standabove | Import IFC: above job's top | crates/ifc/src/bringing.rs:1635 | 169 | how far, name | {x} above the job's top level "{name}": check heights. | nothing |
| {} below the job's lowest level, \"{name}\" (its floor at {}): {}; check the model's heights against the job's1 thing stands{} things standbelow | Import IFC: below job's bottom | crates/ifc/src/bringing.rs:1638 | 170 | how far, name | {x} below the job's lowest level "{name}": check heights. | nothing |
| the model is in {}: every length was turned into feet and kept to a ten-thousandth of a foot | Import IFC: units | crates/ifc/src/bringing.rs:1641 | 98 | unit | Model in {unit}; lengths turned to feet, to 0.0001 ft. | nothing |
| this model has no runs and no equipment: nothing was brought in{asked} | Import IFC: nothing | crates/ifc/src/bringing.rs:1649 | 71 | asked | Model has no runs or equipment. Nothing imported. | nothing |
| none of the model's runs and equipment could be brought in: {}{asked}{n} {c} ({why}) | Import IFC: nothing could be imported | crates/ifc/src/bringing.rs:1654 | 104 | why | None of the runs and equipment came in: {why}. | nothing |
| nothing in the model but its levels could be brought in: {}{n} {c} ({why}) | Import IFC: levels only | crates/ifc/src/bringing.rs:1662 | 93 | why | Only levels could come in: {why}. | nothing |
| {} of the model lie over what the job has and were left out, so as not to be counted twice; to bring a model like this in without being asked for them, choose only its runs and the equipment they serve | Import IFC: left out as duplicates | crates/ifc/src/bringing.rs:1677 | 207 | count | {n} lie over what the job has; left out (not counted twice). Import only runs to avoid. | nothing: states what is left out |

## crates/ifc/src/maker.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {file}: a maker's model ({}, lengths in {}): {} madeitemitems | Maker's model imported | crates/ifc/src/maker.rs:98 | 81 | file, units, count | {file}: maker's model ({unit}): {n} made. | nothing |
|   read off the model, each Assumed until it is checked against the thing: | Sizes read, Assumed | crates/ifc/src/maker.rs:103 | 73 | rule | Read off the model, Assumed until checked: | nothing: carries flag |
|   not in the model, or not read, and Unknown until entered: | Sizes not read, Unknown | crates/ifc/src/maker.rs:109 | 59 | rule | Not in the model, Unknown until entered: | nothing: carries flag |
|   Without all three sizes it has no shape: set down, it is not drawn solid and not tested for clashes. Enter one with: plumbline measure {job} {} <width/depth/height> \"34 in\" --source \"<where from>\" | Item without sizes | crates/ifc/src/maker.rs:115 | 211 | consequence; command | Without all three sizes: not drawn solid, not tested for clashes. Enter with plumbline measure. | command text |
|   where it connects, {} (each Assumed, from the file):connectionconnections | Connections read | crates/ifc/src/maker.rs:118 | 81 | count | Connections: {n}, each Assumed. | nothing: carries flag |
| the file calls it an electric appliance, which is read as equipment | Maker's model read as equipment | crates/ifc/src/maker.rs:198 | 67 | rule | Electric appliance read as equipment. | nothing |
| its shape is placed by a {}, which this does not read | Shape not read | crates/ifc/src/maker.rs:242 | 59 | kind | Shape placed by {x}; not read. | nothing |
| its outline is drawn as a {}, which this does not read; only a polyline is | Outline not read | crates/ifc/src/maker.rs:301 | 80 | kind | Outline is a {x}; only polylines read. | nothing |
| its body is pushed from a {}, which this does not read | Body not read | crates/ifc/src/maker.rs:312 | 60 | kind | Body pushed from {x}; not read. | nothing |
| its body names a part (#{id}) that is not in the file | Body part missing | crates/ifc/src/maker.rs:334 | 57 | id | Body names part #{id}, not in the file. | nothing |
| its body is pushed from a profile that is not in the file | Body profile missing | crates/ifc/src/maker.rs:345 | 57 | rule | Body profile not in the file. | nothing |
| a face of its body is bounded by a {}, which this does not read | Face not read | crates/ifc/src/maker.rs:376 | 69 | kind | Face bounded by {x}; not read. | nothing |
| a face of its body names a point that is not in its list | Face point missing | crates/ifc/src/maker.rs:410 | 56 | rule | Face names a point not in its list. | nothing |
| its shape is a map to a shape that is not in the file | Shape map missing | crates/ifc/src/maker.rs:418 | 53 | rule | Shape maps to a shape not in the file. | nothing |
| its shape's own origin is not the origin of the shape, which this does not read | Shape origin | crates/ifc/src/maker.rs:422 | 79 | rule | Shape origin differs from shape's; not read. | nothing |
| its shape is a map to a shape that is not in the file | Shape map missing | crates/ifc/src/maker.rs:428 | 53 | rule | Shape maps to a shape not in the file. | nothing |
| IFCREVOLVEDAREASOLIDIFCREVOLVEDAREASOLIDTAPEREDits body is a solid turned about an axis, which this does not read | Body turned | crates/ifc/src/maker.rs:466 | 113 | rule | Body turned about an axis; not read. | nothing |
| IFCSWEPTDISKSOLIDIFCSWEPTDISKSOLIDPOLYGONALIFCFIXEDREFERENCESWEPTAREASOLIDIFCSURFACECURVESWEPTAREASOLIDIFCEXTRUDEDAREASOLIDTAPEREDits body is swept along a curve or tapered, which this does not read | Body swept | crates/ifc/src/maker.rs:467 | 198 | rule | Body swept or tapered; not read. | nothing |
| IFCADVANCEDBREPIFCADVANCEDBREPWITHVOIDSIFCADVANCEDFACEits body is an advanced B-rep, with curved surfaces, which this does not read | Body curved B-rep | crates/ifc/src/maker.rs:468 | 131 | rule | Body is an advanced B-rep with curves; not read. | nothing |
| its body is made of a {}, which this does not read | Body kind | crates/ifc/src/maker.rs:469 | 56 | kind | Body is a {x}; not read. | nothing |
| it has no body in the file, only a line or a drawing | No body | crates/ifc/src/maker.rs:504 | 52 | rule | No body in the file; line or drawing only. | nothing |
| its shape's own origin is not the origin of the shape, which this does not read | Shape origin | crates/ifc/src/maker.rs:507 | 79 | rule | Shape origin differs from shape's; not read. | nothing |
| it is a file written the way a model is, but of another kind (\"{}\"): not an IFC model | Not IFC | crates/ifc/src/maker.rs:651 | 93 | kind | Not an IFC model: file is of another kind ({x}). | nothing |
| a maker's model makes items of fixtures, equipment and furnishings only | Maker's model kinds | crates/ifc/src/maker.rs:735 | 71 | rule | Maker's model makes fixtures, equipment, furnishings only. | nothing |
| IFCBUILDINGELEMENTPROXYit says nothing of what it is: say what such things are with --as fixture, --as equipment or --as furnishing, and every one in the file is that | Maker's model no kind | crates/ifc/src/maker.rs:755 | 166 | rule; what to do | Doesn't say what it is. Use --as fixture, equipment or furnishing. | nothing |
| the file has a building in it ({}): it is not brought in, and nothing is set down; bring it in as a designer's model | Maker's model has a building | crates/ifc/src/maker.rs:766 | 122 | rule | File has a building ({x}). Not imported; import as a designer's model. | nothing |
| the tool chest has an item of that name already; it is left as it is | Item exists | crates/ifc/src/maker.rs:780 | 68 | rule | Item of that name exists; kept. | nothing |
| its body is flat in one direction (its {w} comes to nothing) | Body flat | crates/ifc/src/maker.rs:813 | 65 | which | Body is flat in one direction ({w} is zero). | nothing |
| {name}, #{id}: Pset_ManufacturerTypeInformation, {property} (on the type) | Maker property source | crates/ifc/src/maker.rs:830 | 77 | name, id, property | {name}, #{id}: Pset_ManufacturerTypeInformation, {property} (type) | nothing |
| {name}, #{id}: Pset_ManufacturerTypeInformation, {property} (on the thing) | Maker property source | crates/ifc/src/maker.rs:830 | 78 | name, id, property | {name}, #{id}: Pset_ManufacturerTypeInformation, {property} (thing) | nothing |
| the things of that type do not all come to the same sizes: the first one's are used | Sizes differ across things | crates/ifc/src/maker.rs:854 | 83 | rule | Things of this type differ in size; first one's used. | nothing |
| {pname}: the file says no sort for it (a pipe, a duct, a conduit or a cable), so it is not written | Connection no sort | crates/ifc/src/maker.rs:904 | 99 | name | {name}: no sort (pipe, duct, conduit, cable). Not written. | nothing |
| {pname}: it stands outside the body, {} {how} it, so it is not written (a connection is on the body or inside it) | Connection outside body | crates/ifc/src/maker.rs:924 | 123 | name, how far | {name}: {x} outside the body. Not written. | nothing |
| {name}, #{pid}: connection point \"{pname}\" on {word} \"{}\", where it is in the thing's own axes and the way its own axis points | Connection point read | crates/ifc/src/maker.rs:944 | 144 | name, id, point, word | {name}, #{id}: connection point "{x}" on {word}, in the thing's axes. | nothing |
| their axis lies along none of the six ways a connection faces (back, front, left, right, up, down) | Connection axis odd | crates/ifc/src/maker.rs:955 | 98 | rule | Axis along none of back, front, left, right, up, down. | nothing |
| {no_way} give no axis and {odd_way} have one along none of the six ways a connection faces | Connection axes | crates/ifc/src/maker.rs:956 | 89 | counts | {n} give no axis; {n} have one along none of the six ways. | nothing |
| {n} connection point{} say{} nothing of which way {} face{} ({why}): written with where {} {}, and no facing; say one with plumbline connection <job> <item> set <connection> faces <back/front/left/right/up/down>theytheyare | Connection facing missing | crates/ifc/src/maker.rs:958 | 266 | count; command | {n} connection points say nothing of facing. Written with place, no facing. Set with plumbline connection. | command text |
| its {} in the file {} not written: with no sizes there is no body to say where on it they areconnection point{} connection pointsare | Connection without sizes | crates/ifc/src/maker.rs:964 | 150 | rule | Connections not written: no sizes to place them on. | nothing: states what is left out |
| {} of that type are in the file, and one item is made of them | One item from many | crates/ifc/src/maker.rs:967 | 67 | count | {n} of that type in the file; one item made. | nothing |
| each item with sizes is drawn as a box of its sizes, and the body's own shape was not kept: a maker's body is thousands of faces at one size, and a shape here is blocks written from the item's sizes | Shape not kept | crates/ifc/src/maker.rs:978 | 198 | rule | Item drawn as a box of its sizes; maker's body not kept. | nothing: states what is left out |
| its weight, its material, its price and what it is classified as are not read | Not read | crates/ifc/src/maker.rs:981 | 77 | what | Weight, material, price, classification not read. | nothing: states what is left out |
| the way a connection faces is read from the connection point's own axis; the standard's own text on that could not be read on the machine this was built on, so check one against the maker's sheet | Facing from axis | crates/ifc/src/maker.rs:982 | 195 | rule | Facing read from the axis; standard's text couldn't be read. Check one against the sheet. | nothing |

## crates/ifc/src/write.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| the job has no level: there is no building to write a model of | No level | crates/ifc/src/write.rs:350 | 62 | rule | No level; no model to write. | nothing |
| levelits floor's elevation is not known, so nothing on it can be placed | Floor elevation unknown | crates/ifc/src/write.rs:419 | 71 | rule | Floor elevation unknown; nothing placed. | nothing |
| no level of the job has an elevation: nothing can be placed | No level elevation | crates/ifc/src/write.rs:422 | 59 | rule | No level has an elevation; nothing placed. | nothing |
| {} {}its size is not known, so it has no shape to write | No size | crates/ifc/src/write.rs:524 | 67 | rule | No size; no shape to write. | nothing |
| roomno walls close round its point, so it has no outline | No outline | crates/ifc/src/write.rs:770 | 56 | rule | No walls close round its point; no outline. | nothing |
| roomits level has no floor-to-floor height, so it has no body to write | No body | crates/ifc/src/write.rs:773 | 70 | rule | Level has no floor-to-floor; no body. | nothing |
| IFCPROPERTYLISTVALUE('Outline','the corners round the eaves, each as east then north, in feet, in order',({corners}),$) | IFC property text | crates/ifc/src/write.rs:807 | 118 | what | Outline: corners round the eaves, east then north, feet | nothing |
| IFCPROPERTYLISTVALUE('EdgeRise','what each edge does, the edge from the first corner to the second first: its rise in 12, or a gable',({}),$) | IFC property text | crates/ifc/src/write.rs:812 | 147 | what | Edge rise: pitch in 12, or gable, per edge | nothing |
| IFCPROPERTYSINGLEVALUE('EaveHeight','how high the eaves are above the datum, in feet',IFCLENGTHMEASURE({}),$) | IFC property text | crates/ifc/src/write.rs:813 | 115 | what | Eave height above datum, feet | nothing |
| outline ({:?}; {}); edges ({edges}); eave height ({:?}; {}) | IFC property text | crates/ifc/src/write.rs:815 | 80 | what | outline; edges; eave height | nothing |
| IFCPROPERTYSINGLEVALUE('Basis','how sure each is, and where it came from',IFCTEXT({}),$) | IFC property text | crates/ifc/src/write.rs:816 | 94 | what | Basis: how sure each is and where from | nothing |
| roof planeit cannot be placed in space: a value its shape needs is not known | Can't be placed | crates/ifc/src/write.rs:824 | 76 | rule | Can't be placed: a needed value unknown. | nothing |
| cost linethe estimate is not part of a building model: it is written out as a workbook | Not in model | crates/ifc/src/write.rs:985 | 86 | what | Estimate isn't part of a building model; written as a workbook. | nothing |
| materialits price and how it is ordered are the estimate's | Not in model | crates/ifc/src/write.rs:988 | 58 | what | Price and order are the estimate's. | nothing |
| room lineit only parts one room from another where no wall stands; each room is written with the figures it came to, and no line is a part of the building | Not in model | crates/ifc/src/write.rs:990 | 154 | what | Room line only parts rooms; rooms carry their figures; no line is part of the building. | nothing |
| drawinga plan laid under a level is kept as where its file is, which another program cannot follow | Not in model | crates/ifc/src/write.rs:991 | 98 | what | Plan under a level kept as a file path; other programs can't follow. | nothing |
| estimate made beforeit is kept beside the job, and is no part of the building | Not in model | crates/ifc/src/write.rs:992 | 77 | what | Kept beside the job; not part of the building. | nothing |
| wall, door, window or run typeeach wall, door, window and run is written with its own size, and the name of its type stays among its values | In model | crates/ifc/src/write.rs:993 | 139 | what | Each wall, door, window, run has its own size; type name stays among its values. | nothing |

## crates/ifc/src/entry.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| meters (the file does not say; an IFC file with no length unit is in meters) | IFC unit default | crates/ifc/src/entry.rs:155 | 76 | rule | Meters (file doesn't say; IFC with no unit is meters). | nothing |
| . Its runs and the equipment they serve ({a}) can be brought in alone, without its walls and floors | Import IFC hint | crates/ifc/src/entry.rs:201 | 104 | what | Its runs and equipment ({x}) can come in alone, without walls and floors. | nothing |
| {why}. To bring them in again, take what they brought in out of this job first. Bringing in only what the job lacks is not there yet | Import IFC refused: already in | crates/ifc/src/entry.rs:204 | 135 | why; what to do | {why}. Remove what it brought in first. | "Bringing in only what the job lacks is not there yet" |
| {why}. To bring it in again, bring it into a job of its own, or take what it brought in out of this job first. A model comes in whole: bringing in only what the job lacks is not there yet{alone} | Import IFC refused: already in | crates/ifc/src/entry.rs:206 | 198 | why; what to do | {why}. Import into a new job, or remove what it brought in. A model comes in whole. | nothing |
| {said}. To bring this model in, take out of the job what is already there on that ground (here, the floor), or bring the model into a job of its own. A model comes in whole: bringing in only what the job lacks is not there yet{alone} | Import IFC refused: overlap | crates/ifc/src/entry.rs:210 | 236 | why; what to do | {said}. Remove what's there on that ground (the floor), or import into a new job. | nothing |
| it is a file written the way a model is, but of another kind (\"{}\"): not an IFC model | Not IFC | crates/ifc/src/entry.rs:295 | 93 | kind | Not an IFC model: file is of another kind ({x}). | nothing |
| {} of the job {} other figures now, because walls brought in from the model stand in {}: {} | Import IFC: figures changed | crates/ifc/src/entry.rs:328 | 115 | count, what, why | {n} figures changed: walls from the model stand in {x}: {list}. | nothing |
| everything from this model was brought in Assumed, not Known as was said of it: a model is what its maker drew, not what was measured here. Measure it and mark it Known | Import IFC: Assumed | crates/ifc/src/entry.rs:337 | 168 | what | Everything from this model came in Assumed, not Known as said. Measure it to make it Known. | nothing: carries flag |
| this model was written by BuildOS and marks {assumed} of its values Assumed and {unknown} Unknown: which value each mark was on is not read back, so {} | Import IFC: our own file | crates/ifc/src/entry.rs:341 | 155 | assumed, unknown | Written by BuildOS; {n} values Assumed, {n} Unknown. Which value each mark was on isn't read back. | nothing: carries flag |
| everything from it was brought in Assumed, not Known as was said of it | Import IFC: Assumed | crates/ifc/src/entry.rs:342 | 70 | what | Everything came in Assumed, not Known as said. | nothing: carries flag |
| nothing from it is surer than was said of it as a whole | Import IFC: Assumed | crates/ifc/src/entry.rs:342 | 55 | what | Nothing is surer than said of it as a whole. | nothing: carries flag |
| the notes the model carries on its things ({property_sets} of them) | Import IFC: notes | crates/ifc/src/entry.rs:349 | 60 | count | Model notes on its things ({n}). | nothing |
| not read: {both}. A thing brought in has its shape, its place and its name, and, where the model gives them, its work mark (new, existing, to demolish or temporary) and its bearing mark, each Assumed; what the model says it is made of, and anything else it says about each thing, is not brought in | Import IFC: not read | crates/ifc/src/entry.rs:353 | 299 | which | Not read: {list}. A thing keeps shape, place, name, work mark, bearing mark, Assumed. What it's made of and other notes don't come in. | nothing: states what is left out |
| {twice} number{} in the file {} used by more than one thing: the later of each was read and the earlier was not, so something may be missing or changedare | Import IFC: numbers reused | crates/ifc/src/entry.rs:357 | 167 | count | {n} numbers in the file are used by more than one thing; later read, earlier not. Something may be missing. | nothing: states what is left out |
| the clashes of the job could not be counted before and after: {why} | Import IFC: clashes not counted | crates/ifc/src/entry.rs:373 | 70 | why | Clashes couldn't be counted before and after: {why}. | nothing |

## crates/ifc/src/bcf.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| ${} rides on it ({}){sure}. Of what else rides on it, {} {} no price yet. | Issue: dollars riding | crates/ifc/src/bcf.rs:147 | 99 | dollars, sure, unpriced count | ${x} rides on it ({sure}). {n} more with no price yet. | nothing: states what is left out |
| Where: {}, {} east, {} north and {} above the datum. | Issue: where | crates/ifc/src/bcf.rs:160 | 76 | room, east, north, above | Where: {room}, {x} east, {x} north, {x} above datum. | nothing |
| are in the same space; by how much could not be worked out | Issue: same space | crates/ifc/src/bcf.rs:241 | 58 | what | In the same space; amount not worked out. | nothing |
| A question for the field: something it rests on is Assumed. Measure it in the field: a measurement turns it into a finding or clears it. | Issue: question for the field | crates/ifc/src/bcf.rs:250 | 136 | why | Field question: something under it is Assumed. Measure to make it a finding or clear it. | nothing |
| A hole to cut: {names} goes through {through}{size}. | Issue: hole to cut | crates/ifc/src/bcf.rs:291 | 54 | names, through, size | Hole to cut: {names} through {through}{size}. | nothing |
| Where it comes is Known.Where it comes rests on something Assumed: verify it in the field before it is cut. | Issue: hole rests on Assumed | crates/ifc/src/bcf.rs:292 | 107 | rule | Position Assumed: verify before cutting. | nothing: carries flag |

## crates/ifc/src/lib.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| the things brought in clash with nothing the job has | Import IFC: no clashes | crates/ifc/src/lib.rs:123 | 52 | rule | Imported things clash with nothing. | nothing |
| the things brought in make {} with what the job has | Import IFC: clashes | crates/ifc/src/lib.rs:129 | 57 | count | Imported things make {n} clashes with the job. | nothing |
| the job's own count of {what} moved by {} and the things brought in account for {mine} | Import IFC: counts moved | crates/ifc/src/lib.rs:142 | 96 | what, counts | Job's count of {what} moved by {n}; imported things account for {n}. | nothing |
| a roof with no outline of this program's in the file is not brought in: draw it from its footprint and its pitch | Import IFC: roof no outline | crates/ifc/src/lib.rs:176 | 112 | rule | Roof with no outline here not imported. Draw it from footprint and pitch. | nothing: states what is left out |
| this model is already in the job: nothing was brought in. {twice} of its {total} thing{} {} in the job already, in the same place, so a second would be counted twice | Import IFC: already in | crates/ifc/src/lib.rs:223 | 179 | count, total | Model already in job. {n} of {n} things already there; second would count twice. | nothing |
| ; {openings} door{} and window{} go with walls that were not brought in again | Import IFC: openings | crates/ifc/src/lib.rs:239 | 87 | count | {n} doors and windows go with walls not imported again. | nothing |
| its body is made of more than one piece: only a body of one piece is read | Body pieces | crates/ifc/src/lib.rs:514 | 73 | rule | Body of more than one piece. Only one read. | nothing |
| its body is not a plain shape pushed straight, as far as this can read it: it may be curved, cut to a roof, a mesh, or name a part that is not in the file | Body not read | crates/ifc/src/lib.rs:517 | 154 | rule | Body not a plain shape pushed straight (curved, cut to a roof, mesh, or part missing). | nothing |
| its body is made of more than one piece: only a body of one piece is read | Body pieces | crates/ifc/src/lib.rs:631 | 73 | rule | Body of more than one piece. Only one read. | nothing |
| its body is not a plain shape pushed straight, as far as this can read it: it may be curved, cut to a roof, a mesh, or name a part that is not in the file | Body not read | crates/ifc/src/lib.rs:634 | 154 | rule | Body not a plain shape pushed straight. | nothing |
| its section is round, not a rectangle: only a rectangular section is read | Section round | crates/ifc/src/lib.rs:638 | 73 | rule | Section is round; only rectangular read. | nothing |
| its section is not a rectangle: only a rectangular section is read | Section not rectangle | crates/ifc/src/lib.rs:639 | 66 | rule | Section not a rectangle; only rectangular read. | nothing |
| its section is turned about its length: a beam here has one side level and one plumb | Section turned | crates/ifc/src/lib.rs:657 | 84 | rule | Section turned about its length; beam has one side level. | nothing |

## crates/sheets/src/lib.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| it is text saved as UTF-16 (\"Unicode text\"), which this does not read: save it as CSV, or as CSV UTF-8 | CSV is UTF-16 | crates/sheets/src/lib.rs:99 | 104 | rule; what to do | Text saved as UTF-16. Save as CSV or CSV UTF-8. | nothing |
| the file is not UTF-8 text: it was read as Western European (Latin-1), and an accented letter or a symbol may be wrong | CSV not UTF-8 | crates/sheets/src/lib.rs:121 | 118 | rule | Not UTF-8; read as Latin-1. Accents or symbols may be wrong. | nothing |
| its cells are parted by semicolons, not commas: read that way. A list written like this often has a comma for its decimal mark (9,05): a figure with a comma is read only where the comma can part thousands, so check any figure in it that has one | CSV semicolons | crates/sheets/src/lib.rs:130 | 244 | rule; decimal comma | Cells split by semicolons; read so. Check any figure with a comma. | "A comma is read only where it can part thousands": manual |
| its cells are parted by tabs, not commas: read that way | CSV tabs | crates/sheets/src/lib.rs:133 | 55 | rule | Cells split by tabs; read so. | nothing |
| the CSV could not be read: a row of it is not laid out as CSV is (a quote that is never closed, most often) | CSV unreadable | crates/sheets/src/lib.rs:142 | 107 | rule | CSV not readable: a row is malformed (unclosed quote). | nothing |
| {over} rows after the first {MOST_ROWS} were not read | CSV rows cut | crates/sheets/src/lib.rs:166 | 52 | count, limit | {n} rows after the first {n} not read. | nothing: states what is left out |
| it is not a workbook (an .xlsx file): a CSV file is one table and has no tabs | Not a workbook | crates/sheets/src/lib.rs:195 | 77 | rule | Not a workbook. A CSV is one table, no tabs. | nothing |
| the workbook could not be read: it is damaged, locked with a password, or not a workbook (an .xlsx file) at all | Workbook unreadable | crates/sheets/src/lib.rs:197 | 111 | rule | Workbook unreadable: damaged, password-locked, or not .xlsx. | nothing |
| the workbook could not be read: it is damaged, locked with a password, or not a workbook (an .xlsx file) at all | Workbook unreadable | crates/sheets/src/lib.rs:216 | 111 | rule | Workbook unreadable: damaged, password-locked, or not .xlsx. | nothing |
| the sheet \"{name}\" is hidden in the workbook: it was read because {}it was asked forthe workbook shows no sheet | Sheet hidden | crates/sheets/src/lib.rs:227 | 121 | name, why | Sheet "{name}" is hidden; read because {x}. | nothing |
| the sheet \"{name}\" could not be read: the workbook is damaged, or is not laid out as a workbook is | Sheet unreadable | crates/sheets/src/lib.rs:243 | 102 | name | Sheet "{name}" unreadable: workbook damaged. | nothing |
| {over} rows after the first {MOST_ROWS} were not read | Workbook rows cut | crates/sheets/src/lib.rs:295 | 52 | count, limit | {n} rows after the first {n} not read. | nothing: states what is left out |
| {} a formula: what it last worked out to was read, not the formula1 cell holds{n} cells hold | Formula cells | crates/sheets/src/lib.rs:300 | 103 | count | {n} formulas: last result read, not the formula. | nothing: states what is left out |
| {} a date or a time, which is read as those words and not as a figure1 cell holds{dates} cells hold | Date cells | crates/sheets/src/lib.rs:307 | 106 | count | {n} dates or times: read as words, not figures. | nothing |
| {} shown as a percentage and {} read as shown (9.05%), not as the fraction the workbook keeps1 cell is{percents} cells areare | Percent cells | crates/sheets/src/lib.rs:310 | 135 | count | {n} percentages read as shown (9.05%), not the fraction. | nothing |
| how its cells are shown (dollar signs, decimals, color, bold) was not read: a cell is the figure in it | Formatting not read | crates/sheets/src/lib.rs:317 | 102 | rule | Formatting (dollar signs, decimals, color, bold) not read. A cell is its figure. | nothing: states what is left out |

## crates/plans/src/lib.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| it is a {} scan, a cloud of points, not a drawing: bring it in with `plumbline import scan` | Plan file is a scan | crates/plans/src/lib.rs:131 | 97 | kind | It is a {x} scan, not a drawing. Use import scan. | nothing |
| it is not a PDF, a PNG, a JPEG, a TIFF or a CAD drawing (DXF) | Plan file kind | crates/plans/src/lib.rs:132 | 61 | rule | Not a PDF, PNG, JPEG, TIFF or DXF. | nothing |
| the picture could not be read: it is damaged, cut short, or not the kind of picture its name says. Save it again as a PNG or a JPEG | Picture unreadable | crates/plans/src/lib.rs:397 | 131 | rule | Picture unreadable: damaged, cut short, or not its type. Save as PNG or JPEG. | nothing |
| the picture could not be read: it is damaged, cut short, or not the kind of picture its name says. Save it again as a PNG or a JPEG | Picture unreadable | crates/plans/src/lib.rs:398 | 131 | rule | Picture unreadable: damaged, cut short, or not its type. Save as PNG or JPEG. | nothing |
| the picture is {width} by {height} dots, more than this program opens ({} million): save it smaller | Picture too big | crates/plans/src/lib.rs:401 | 106 | size, limit | Picture {x} by {x} dots; limit {n} million. Save smaller. | nothing |
| a CAD drawing has one page; page {page} was asked for | CAD one page | crates/plans/src/lib.rs:424 | 55 | page | CAD drawing has one page; page {n} asked. | nothing |
| it is a picture: it has no lines of its own to snap to, and is traced over by eye | Picture no lines | crates/plans/src/lib.rs:445 | 81 | rule | Picture: no lines to snap to; trace by eye. | nothing |
| the picture's own note says which way up it is seen, and it is shown that way; its size is as shown | Picture orientation | crates/plans/src/lib.rs:447 | 99 | rule | Shown the way its note says; size as shown. | nothing |
| the picture is {width} by {height} dots and is shown at {w} by {h}: close in, fine detail is blurred | Picture shown reduced | crates/plans/src/lib.rs:454 | 111 | size | Picture {x} by {x} dots shown at {x} by {x}; fine detail blurs close in. | nothing |
| a CAD drawing has one page; page {page} was asked for | CAD one page | crates/plans/src/lib.rs:482 | 55 | page | CAD drawing has one page; page {n} asked. | nothing |
| the PDF could not be read: it is damaged, cut short, locked with a password, or not a PDF at all. Print it to a new PDF, or send it again | PDF unreadable | crates/plans/src/lib.rs:487 | 137 | rule | PDF unreadable: damaged, cut short, password-locked, or not a PDF. Print it to a new PDF. | nothing |
| the picture is {} by {} dots, more than this program opens ({} million): save it smaller | Picture too big | crates/plans/src/lib.rs:499 | 106 | size, limit | Picture {x} by {x} dots; limit {n} million. Save smaller. | nothing |
| the picture could not be read: it is damaged, cut short, or not the kind of picture its name says. Save it again as a PNG or a JPEG | Picture unreadable | crates/plans/src/lib.rs:510 | 131 | rule | Picture unreadable. Save as PNG or JPEG. | nothing |
| the picture could not be read: it is damaged, cut short, or not the kind of picture its name says. Save it again as a PNG or a JPEG | Picture unreadable | crates/plans/src/lib.rs:511 | 131 | rule | Picture unreadable. Save as PNG or JPEG. | nothing |
| the picture is {width} by {height} dots, more than this program opens ({} million): save it smaller | Picture too big | crates/plans/src/lib.rs:517 | 106 | size, limit | Picture {x} by {x} dots; limit {n} million. Save smaller. | nothing |
| the file has no pages: it may be cut short or damaged | No pages | crates/plans/src/lib.rs:532 | 53 | rule | File has no pages; cut short or damaged. | nothing |
| the file has {count} page{}; page {page} was asked for | Page not there | crates/plans/src/lib.rs:535 | 63 | count, page | File has {n} pages; page {n} asked. | nothing |
| page {page} gives no size of its own (its box is {} by {} points) | Page no size | crates/plans/src/lib.rs:542 | 79 | box | Page {n} gives no size ({x} by {x} points). | nothing |
| the PDF could not be read: it is damaged, cut short, locked with a password, or not a PDF at all. Print it to a new PDF, or send it again | PDF unreadable | crates/plans/src/lib.rs:552 | 137 | rule | PDF unreadable: damaged, cut short, password-locked, or not a PDF. Print it to a new PDF. | nothing |
| it is a scan ({} picture{} and no drawn lines): there is nothing on it to snap to, and it is traced over by eye | PDF is a scan | crates/plans/src/lib.rs:570 | 123 | count | Scan: {n} pictures, no drawn lines. Nothing to snap to; trace by eye. | nothing |
| {} picture{} on the page {} shown and {} no lines to snap toarehashave | PDF pictures | crates/plans/src/lib.rs:572 | 94 | count | {n} pictures on the page shown; no lines to snap to. | nothing |
| {} curved piece{} of line {} known by {} ends onlyareitstheir | PDF curved pieces | crates/plans/src/lib.rs:575 | 85 | count | {n} curved pieces known by their ends only. | nothing |
| the words and figures on the page are drawn and not read: a dimension is typed by whoever reads it | PDF words not read | crates/plans/src/lib.rs:578 | 98 | rule | Words and figures are drawn, not read. Type each dimension. | nothing: states what is left out |
| the file does not end as a PDF does: it may be cut short, and what is on the page may not be all there was | PDF doesn't end right | crates/plans/src/lib.rs:584 | 106 | rule | File doesn't end as a PDF does; may be cut short. | nothing |
| {} not kept to snap to (hatching, arrowheads, ticks)line under a point long islines under a point long are | PDF lines dropped | crates/plans/src/lib.rs:588 | 112 | count | {n} not kept to snap to (hatching, arrowheads, ticks). | nothing: states what is left out |
| {} kept whole: the gaps in it are places to snap to as welldashed line isdashed lines are | PDF lines kept whole | crates/plans/src/lib.rs:594 | 95 | count | {n} kept whole; gaps are snap places too. | nothing |
| part of the page is covered over: {} cut to what shows, {} left outline islines arehidden line ishidden lines are | PDF covered | crates/plans/src/lib.rs:597 | 125 | counts | Part of the page is covered: {n} cut to what shows, {n} left out. | nothing: states what is left out |
| {} not a square: lines under {} are kept whole, hidden parts and allcover on the page iscovers on the page arethem | PDF not a square | crates/plans/src/lib.rs:600 | 126 | count | {n} not a square: lines under kept whole. | nothing |
| {} under a white box drawn over {} (part of the sheet blanked out) and {} not kept to snap toline islines arethemare | PDF white box | crates/plans/src/lib.rs:603 | 134 | counts | {n} under a white box (sheet blanked); {n} not kept to snap to. | nothing: states what is left out |
| {} drawn over lines and {} not a square: what {} is kept to snap to all the samewhite shape iswhite shapes areareit coversthey cover | PDF drawn over | crates/plans/src/lib.rs:606 | 150 | counts | {n} drawn over lines and not a square; kept to snap to. | nothing |
| {} drawn off the page and not kept; {} cut at its edgeline islines areline that runs off it islines that run off it are | PDF off page | crates/plans/src/lib.rs:609 | 131 | counts | {n} off the page, not kept; {n} cut at the edge. | nothing: states what is left out |
| {} lines beyond the first {MOST_LINES} are not kept | PDF line limit | crates/plans/src/lib.rs:612 | 53 | count, limit | {n} lines beyond the first {n} not kept. | nothing: states what is left out |
| only a PDF has words that can be read; a picture of a sheet is read by eye | Words only in PDF | crates/plans/src/lib.rs:688 | 74 | rule | Only a PDF has readable words; read a picture by eye. | nothing |
| the PDF could not be read: it is damaged, cut short, locked with a password, or not a PDF at all. Print it to a new PDF, or send it again | PDF unreadable | crates/plans/src/lib.rs:690 | 137 | rule | PDF unreadable: damaged, cut short, password-locked, or not a PDF. Print it to a new PDF. | nothing |
| a CAD drawing has one page; page {page} was asked for | CAD one page | crates/plans/src/lib.rs:762 | 55 | page | CAD drawing has one page; page {n} asked. | nothing |
| only a PDF has words that can be read; a picture of a sheet is read by eye | Words only in PDF | crates/plans/src/lib.rs:769 | 74 | rule | Only a PDF has readable words. | nothing |
| the PDF could not be read: it is damaged, cut short, locked with a password, or not a PDF at all. Print it to a new PDF, or send it again | PDF unreadable | crates/plans/src/lib.rs:771 | 137 | rule | PDF unreadable. Print it to a new PDF. | nothing |

## crates/plans/src/scan.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| it is not a PLY file (a PLY file begins with the word ply) | Not PLY | crates/plans/src/scan.rs:66 | 58 | rule | Not a PLY file. | nothing |
| end_header\nend_header\r\nits heading has no end (no line saying end_header) | PLY heading | crates/plans/src/scan.rs:68 | 76 | rule | PLY heading has no end. | nothing |
| its points carry a {kind:?}, which is not a kind of number a PLY file has | PLY point type | crates/plans/src/scan.rs:96 | 73 | kind | Point type {x} not a PLY type. | nothing |
| its heading does not say whether it is text or bytes | PLY heading format | crates/plans/src/scan.rs:102 | 52 | rule | PLY doesn't say text or binary. | nothing |
| something comes before its points, which this does not read: save it again with the points first | PLY before points | crates/plans/src/scan.rs:105 | 96 | rule | Something before the points. Save with points first. | nothing |
| it has {count} points, more than the {MOST_POINTS} this reads: thin it in the program it was cleaned in | PLY too many points | crates/plans/src/scan.rs:108 | 99 | count, limit | {n} points; limit {n}. Thin it first. | nothing |
| it is written as {other:?}, which is not text or bytes as a PLY file has them | PLY format | crates/plans/src/scan.rs:156 | 76 | other | Written as {x}; not a PLY format. | nothing |
| it is cut short: it says {count} points and holds {} | PLY cut short | crates/plans/src/scan.rs:159 | 59 | count, have | Cut short: says {n} points, holds {n}. | nothing |
| each point's {named} (only where a point is is kept) | PLY extras not kept | crates/plans/src/scan.rs:167 | 53 | named | Each point's {named}: only the place is kept. | nothing: states what is left out |
| its {faces} faces (the surface drawn over the points: only where the points are is kept) | PLY faces not kept | crates/plans/src/scan.rs:170 | 89 | faces | {n} faces (the surface): only the points are kept. | nothing: states what is left out |
| it is not a PLY file (a PLY file begins with the word ply), nor a LAS, LAZ or E57 file | Not a scan file | crates/plans/src/scan.rs:221 | 86 | rule | Not a PLY, LAS, LAZ or E57 file. | nothing |
| {why}: say which it is with --units m or --units ft | Scan unit unclear | crates/plans/src/scan.rs:260 | 54 | why | {why}. Say --units m or ft. | nothing |
| its points are in degrees of latitude and longitude, which are not lengths: save it again in a projected system in feet or meters | Scan in degrees | crates/plans/src/scan.rs:261 | 129 | rule | Points are in latitude and longitude. Save in feet or meters. | nothing |
| the file says its unit is {name} and you said {}: taken as {}, as you said | Scan unit differs | crates/plans/src/scan.rs:277 | 88 | file's, said, taken | File says {x}; you said {x}. Taken as {x}. | nothing |
| the file's unit is not clear ({why}): taken as {}, as you said | Scan unit unclear | crates/plans/src/scan.rs:278 | 71 | why, taken | File's unit unclear ({why}). Taken as {x}, as you said. | nothing |
| a LAS file keeps height in z, and you said y: taken as y, as you said | Scan up axis | crates/plans/src/scan.rs:283 | 69 | rule | LAS keeps height in z; you said y. Taken as y. | nothing |
| it is {} ft by {} ft on plan, too large to draw as one sheet: cut it to the building in the program it was cleaned in | Scan too large | crates/plans/src/scan.rs:406 | 129 | size | {x} by {x} ft on plan: too large for one sheet. Cut it to the building first. | nothing |
| ; its southwest corner taken to zero: it lay {} east and {} north in the file's own grid | Scan corner moved | crates/plans/src/scan.rs:551 | 100 | east, north | Southwest corner taken to zero; lay {x} east, {x} north in the file's grid. | nothing |

## crates/plans/src/dxf.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {name} is an AutoCAD drawing (DWG{version}). DWG is a closed format this program cannot read. Open it in the CAD program and save it as a DXF (Save As, DXF), then bring that in | DWG not read | crates/plans/src/dxf.rs:86 | 177 | name, version; what to do | {name} is a DWG{x}: closed format. Save it as DXF, then import. | nothing |
| {name} is a Revit model. Revit's own file is closed and this program cannot read it. Export it from Revit as an IFC model and bring that in as a model, or export the plan as a DXF to trace over | Revit not read | crates/plans/src/dxf.rs:90 | 195 | name; what to do | {name} is a Revit model: closed format. Export as IFC, or the plan as DXF. | nothing |
| {name} is a SketchUp model. SketchUp's own file is closed and this program cannot read it. Export it from SketchUp as a DXF, or as a model (IFC), and bring that in | SketchUp not read | crates/plans/src/dxf.rs:93 | 165 | name; what to do | {name} is a SketchUp model: closed format. Export as DXF or IFC. | nothing |
| the drawing could not be read: it is damaged or cut short {at}. Save it again from the CAD program as a DXF | DXF unreadable | crates/plans/src/dxf.rs:174 | 111 | where; what to do | Drawing unreadable: damaged or cut short {at}. Save again as DXF. | nothing |
| this binary DXF is of a kind older than AutoCAD R14, which this program does not read. Save it again as a DXF in a newer version, or as the text form | DXF binary too old | crates/plans/src/dxf.rs:211 | 149 | rule | Binary DXF older than R14. Save in a newer DXF, or text. | nothing |
| the drawing says it is drawn in a unit (code {c}) that no building is drawn in | DXF unit odd | crates/plans/src/dxf.rs:1047 | 83 | code | Drawing unit (code {c}) no building uses. | nothing |
| the drawing does not say what it is drawn in (it says only that its measure is English, feet and inches, which does not say which) | DXF unit unclear | crates/plans/src/dxf.rs:1052 | 130 | rule | Unit not said (English; feet or inches?). | nothing |
| the drawing does not say what it is drawn in (it says only that its measure is metric, which does not say which) | DXF unit unclear | crates/plans/src/dxf.rs:1053 | 112 | rule | Unit not said (metric; which?). | nothing |
| the drawing holds nothing that is drawn as lines or words, so there is nothing to trace over | DXF empty | crates/plans/src/dxf.rs:1088 | 92 | rule | Nothing drawn as lines or words. Nothing to trace. | nothing |
| its {} drawn as {} of at most {PIECE_DEGREES} degrees (none leaves its curve by more than 0.4 per cent of its radius)curve iscurves arestraight piecestraight pieces | DXF curves | crates/plans/src/dxf.rs:1121 | 169 | count, limit | {n} curves drawn as pieces of at most {n} degrees (within 0.4% of radius). | nothing |
| {} not level (drawn at different heights): kept as seen from above, as a planline islines are | DXF not level | crates/plans/src/dxf.rs:1124 | 99 | count | {n} not level; kept as seen from above. | nothing |
| {} in the drawing: the figure of each is brought in as words where it is lettered; its lines and arrows are notdimension isdimensions are | DXF dimensions | crates/plans/src/dxf.rs:1130 | 143 | count | {n} dimensions: figure brought in as words; lines and arrows not. | nothing: states what is left out |
| {} drawn on a sheet layout (paper space) and not brought in: the drawing itself is what is on the modelthing isthings are | DXF paper space | crates/plans/src/dxf.rs:1136 | 127 | count | {n} on a sheet layout, not imported; the model drawing is. | nothing: states what is left out |
| {} drawn on a tilted plane, not a plan: not brought inthing isthings are | DXF tilted | crates/plans/src/dxf.rs:1139 | 78 | count | {n} on a tilted plane. Not imported. | nothing: states what is left out |
| {} of the block {name:?}, which the drawing does not hold: not brought ininsertinserts | DXF block missing | crates/plans/src/dxf.rs:1145 | 92 | count, name | {n} of block {name}, not in the drawing. Not imported. | nothing: states what is left out |
| {} not drawn: the blocks hold blocks too deep, or too many, to followthing wasthings were | DXF blocks too deep | crates/plans/src/dxf.rs:1151 | 95 | count | {n} not drawn: blocks too deep or too many. | nothing: states what is left out |

## crates/plans/src/scan_las.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| it is not a LAS file (a LAS file begins with the letters LASF) | Not LAS | crates/plans/src/scan_las.rs:60 | 62 | rule | Not a LAS file. | nothing |
| it is cut short: its heading is {} bytes and a LAS heading is at least {HEADER_LEAST} | LAS cut short | crates/plans/src/scan_las.rs:63 | 85 | bytes | Cut short: heading {n} bytes; LAS needs at least {n}. | nothing |
| it is LAS {major}.{minor}, which this does not read (it reads LAS 1.1 to 1.4): {advice} | LAS version | crates/plans/src/scan_las.rs:68 | 89 | major, minor, advice | LAS {x}.{x} not read (reads 1.1 to 1.4). {advice} | nothing |
| it is cut short: its heading says it is {header} bytes and a LAS 1.{minor} heading is at least {want}, in a file of {} bytes | LAS cut short | crates/plans/src/scan_las.rs:73 | 133 | header, want, bytes | Cut short: heading says {n}, LAS 1.{x} needs {n}; file is {n} bytes. | nothing |
| its points are of point record format {format}, which LAS does not define (it defines 0 to 10) | LAS point format | crates/plans/src/scan_las.rs:78 | 94 | format | Point format {n} undefined (0 to 10). | nothing |
| its point records are {len} bytes long and format {format} needs {least} | LAS record size | crates/plans/src/scan_las.rs:82 | 76 | len, format, least | Records {n} bytes; format {n} needs {n}. | nothing |
| its scale along {axis} is {}: a point's place is its whole number times the scale, and a scale of nothing places every point at the offset | LAS scale zero | crates/plans/src/scan_las.rs:93 | 146 | axis, scale | Scale along {axis} is {x}; every point would sit at the offset. | nothing |
| its points are in degrees of latitude and longitude, which are not lengths: save it again in a projected system in feet or meters | Scan in degrees | crates/plans/src/scan_las.rs:164 | 129 | rule | Points are in latitude and longitude. Save in feet or meters. | nothing |
| it has {} points, more than the {} this reads: thin it in the program it was cleaned in | LAS too many points | crates/plans/src/scan_las.rs:167 | 99 | count, limit | {n} points; limit {n}. Thin it first. | nothing |
| it is cut short: its points begin at byte {} and the file is {} bytes | LAS cut short | crates/plans/src/scan_las.rs:174 | 81 | start, bytes | Cut short: points begin at byte {n}; file is {n} bytes. | nothing |
| it is cut short: it says {count} points and holds {have} | LAS cut short | crates/plans/src/scan_las.rs:194 | 59 | count, have | Cut short: says {n} points, holds {n}. | nothing |
| {} the file marks withheld (its word for deleted), left out1 point{withheld} points | LAS withheld | crates/plans/src/scan_las.rs:202 | 87 | count | {n} marked withheld; left out. | nothing: states what is left out |
| it says its points are packed (LAZ) but holds no record of how: save it again as LAS, or as LAZ from the program that made it | LAZ no record | crates/plans/src/scan_las.rs:211 | 125 | rule | Packed (LAZ) with no record of how. Save as LAS. | nothing |
| its record of how its points are packed (LAZ) does not read: save it again as LAS | LAZ record bad | crates/plans/src/scan_las.rs:213 | 81 | rule | LAZ packing record unreadable. Save as LAS. | nothing |
| it is cut short or damaged: its packed points (LAZ) cannot be opened | LAZ damaged | crates/plans/src/scan_las.rs:216 | 68 | rule | Packed points can't be opened; cut short or damaged. | nothing |
| it is cut short or damaged: it says {count} points and its packed points (LAZ) stop after {done} | LAZ cut short | crates/plans/src/scan_las.rs:223 | 99 | count, done | Cut short: {n} points; packed points stop after {n}. | nothing |
| its coordinate system names a unit this does not know ({name}) | LAS unit unknown | crates/plans/src/scan_las.rs:274 | 64 | name | Coordinate system names unit {x}, unknown. | nothing |
| its coordinate system names a unit this does not know (code {other}) | LAS unit unknown | crates/plans/src/scan_las.rs:281 | 69 | code | Coordinate system names unit code {n}, unknown. | nothing |

## crates/plans/src/found_183.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| its face lies {} from wall {} along {} of it, where it already has its faces: the same face seen again, or something against it | Scan wall: same face seen twice | crates/plans/src/found_183.rs:87 | 145 | how far, wall, along | Face {x} from wall {n}, where it already has its faces: seen again, or something against it. | nothing |
| in doubt: beyond {by} with no way to it: what the scan saw from the floor it was walked on does not lead here (a mirror, a window, a neighbour's wall, or a room not walked into) | Scan: in doubt | crates/plans/src/found_183.rs:312 | 181 | by; reason | In doubt: beyond {x}, no way to it. Mirror, window, neighbor's wall, or room not walked into. | nothing |
| something {}' {}\" high, at {}' {}\" east, {}' {}\" north, is beyond {by} with no way to it: it is not counted among what stood short | Scan: thing beyond | crates/plans/src/found_183.rs:406 | 173 | height, place, by | Something {x} high at {x} east, {x} north is beyond {x} with no way to it. Not counted. | nothing: states what is left out |
| which side of the wall the house is on is not in the scan (the floor seen is as much on one side as the other): it is taken as the side the scan begins on | Scan: wall side unknown | crates/plans/src/found_183.rs:412 | 154 | rule | House side of the wall not in the scan; taken as the side the scan begins on. | nothing: carries flag |

## crates/plans/src/found_188.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| this is not likely the house: check the measure and which way is up (the two largest flat level things in a room, its floor and its ceiling, lie {} across, facing {way}, and cover {} sq ft; across the direction taken as up the two largest cover {} sq ft: say --up z or --up y, whichever was not taken) | Scan: probably not the house | crates/plans/src/found_188.rs:460 | 322 | across, way, sq ft; what to do | Probably not the house. Check measure and which way is up (floor and ceiling {x} across cover {x} SF; try --up z or --up y). | nothing |

## crates/plans/src/found_189.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| no floor shows in the scan, so what stands on it cannot be told | Scan: no floor | crates/plans/src/found_189.rs:513 | 63 | rule | No floor in the scan. What stands on it can't be told. | nothing |
| the scan is too thin to tell a wall from furniture: about {} to the square foot, and it takes {} or more | Scan too thin | crates/plans/src/found_189.rs:521 | 116 | density, needed | Scan too thin to tell wall from furniture: {x} per SF; needs {x}. | nothing |
| this scan is thinner than the measures here were made for ({} to the square foot, against {} and more): a wall is told to a few inches, an opening only to about {} in, and one may be missed or split: check each | Scan thin | crates/plans/src/found_189.rs:528 | 228 | density; accuracy | Scan thinner than measures were made for ({x} per SF, needs {x}). Walls to a few inches, openings to {x} in; check each. | nothing |
| no ceiling shows in the scan: without one, a wall cannot be told from a tall cabinet standing in the room, so no wall is taken | Scan: no ceiling | crates/plans/src/found_189.rs:536 | 126 | rule | No ceiling in the scan. A wall can't be told from tall furniture; no wall taken. | nothing |
| the points near the ceiling are taken from the top {} in 100 of the height (not the top tenth), for the scan is thin | Scan ceiling points | crates/plans/src/found_189.rs:552 | 122 | share | Ceiling points from the top {n} in 100 of height; scan is thin. | nothing |
| too few points near the ceiling to find a wall by: no wall is taken | Scan too few ceiling points | crates/plans/src/found_189.rs:595 | 67 | rule | Too few points near the ceiling. No wall taken. | nothing |
| the points near the ceiling are laid on the plan; taking their outlines | Scan ceiling outlines | crates/plans/src/found_189.rs:630 | 71 | rule | Ceiling points laid on the plan; taking outlines. | nothing |
| under {} ft long (a wall is at least {} ft long) | Scan short stretch | crates/plans/src/found_189.rs:879 | 60 | min | Under {x} ft; a wall is at least {x} ft. | nothing |
| no outline near the ceiling is a wall: nothing straight of 2 ft or more is there | Scan: no outline | crates/plans/src/found_189.rs:883 | 80 | rule | No straight outline of 2 ft or more near the ceiling. | nothing |
| a stretch of upright points {} long, from {} east, {} north to {} east, {} north, not taken as walls: {} | Scan upright stretch not wall | crates/plans/src/found_189.rs:885 | 140 | length, from, to, why | Upright stretch {x} long, ({x},{x}) to ({x},{x}), not taken as walls: {why}. | nothing |
| {} walls found by their tops; reading each wall's face | Scan walls found | crates/plans/src/found_189.rs:891 | 60 | count | {n} walls found by their tops; reading faces. | nothing |
| likely a wall: a face {} long that reaches the ceiling, its foot not seen over {} of its length (something low stood before it, or it hangs from the ceiling) | Scan likely wall | crates/plans/src/found_189.rs:1107 | 169 | length, share; why | Likely a wall: face {x} long reaches the ceiling; foot unseen over {x} (something low in front, or hung from the ceiling). | nothing |
| a face {} long at {} east, {} north reaches the ceiling and not the floor, and nothing stands before it: it is not taken as a wall (something hung from the ceiling, or a wall seen only above) | Scan face not wall | crates/plans/src/found_189.rs:1110 | 209 | length, place | Face {x} at {x} east, {x} north reaches ceiling not floor, nothing before it. Not a wall (hung from ceiling, or seen only above). | nothing |
| a gap {} wide in a wall, {} from its {} end, runs from the floor to the ceiling: it is not taken as an opening, and the wall is laid across it | Scan gap not opening | crates/plans/src/found_189.rs:1167 | 160 | width, from, end | Gap {x} wide, {x} from its {end}, floor to ceiling. Not an opening; wall laid across. | nothing |
| a wall or something tall standing at the wall: it reaches the ceiling, but neither end meets a wall and a wall face stands {} behind it | Scan tall face | crates/plans/src/found_189.rs:1230 | 141 | distance | Wall or tall thing: reaches ceiling; neither end meets a wall; a wall face {x} behind. | nothing |
| a face that reaches the ceiling and meets no wall at either end: a wall seen from one side that stops in the room, or the front of something tall standing in it | Scan tall face | crates/plans/src/found_189.rs:1231 | 160 | rule | Face reaches ceiling, meets no wall: a wall seen from one side, or the front of something tall. | nothing |
| a stretch of upright points {} long, from {} east, {} north to {} east, {} north, not taken as walls: {} | Scan upright stretch not wall | crates/plans/src/found_189.rs:1258 | 140 | length, from, to, why | Upright stretch {x} long, ({x},{x}) to ({x},{x}), not taken as walls: {why}. | nothing |

## crates/plans/src/found/search.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| no floor shows in the scan, so what stands on it cannot be told | Scan: no floor | crates/plans/src/found/search.rs:10 | 63 | rule | No floor in the scan. What stands on it can't be told. | nothing |
| the scan is too thin to tell a wall from furniture: about {} to the square foot, and it takes {} or more | Scan too thin | crates/plans/src/found/search.rs:18 | 116 | density, needed | Scan too thin to tell wall from furniture: {x} per SF; needs {x}. | nothing |
| this scan is thinner than the measures here were made for ({} to the square foot, against {} and more): a wall is told to a few inches, an opening only to about {} in, and one may be missed or split: check each | Scan thin | crates/plans/src/found/search.rs:25 | 228 | density; accuracy | Scan thinner than measures were made for ({x} per SF, needs {x}). Walls to a few inches, openings to {x} in; check each. | nothing |
| no ceiling shows in the scan: without one, a wall cannot be told from a tall cabinet standing in the room, so no wall is taken | Scan: no ceiling | crates/plans/src/found/search.rs:33 | 126 | rule | No ceiling in the scan. A wall can't be told from tall furniture; no wall taken. | nothing |
| looking for walls: line {} of at most {MOST_LINES}, {} faces so far | Scan search progress | crates/plans/src/found/search.rs:135 | 75 | line, limit, faces | Looking for walls: line {n} of {n}, {n} faces. | nothing |
| under {MIN_FACE} ft long (a wall is at least {MIN_FACE} ft long) | Scan short | crates/plans/src/found/search.rs:156 | 60 | min | Under {x} ft; a wall is at least {x} ft. | nothing |
| not straight along the whole length (furniture, or two walls close together) | Scan not straight | crates/plans/src/found/search.rs:216 | 76 | rule | Not straight along its length (furniture, or two walls close). | nothing |
| under {MIN_FACE} ft long (a wall is at least {MIN_FACE} ft long) | Scan short | crates/plans/src/found/search.rs:245 | 60 | min | Under {x} ft; a wall is at least {x} ft. | nothing |
| a stretch of upright points {} long, from {} east, {} north to {} east, {} north, not taken as walls: {} | Scan upright stretch not wall | crates/plans/src/found/search.rs:300 | 140 | length, from, to, why | Upright stretch {x} long, ({x},{x}) to ({x},{x}), not taken as walls: {why}. | nothing |
| {} of upright points, each under {SHORT_FACE} ft long, not taken as walls (too short to place)stretchstretches | Scan upright short | crates/plans/src/found/search.rs:303 | 112 | count | {n} upright stretches under {x} ft; too short to place. | nothing |
| a curved face of radius {}, about {} long, from {} east, {} north to {} east, {} north: curved walls are not found, so it is not laid | Scan curved face | crates/plans/src/found/search.rs:506 | 169 | radius, length, from, to | Curved face, radius {x}, about {x} long, ({x},{x}) to ({x},{x}). Curved walls not found; not laid. | nothing: states what is left out |
| part of a curved face of radius {}: curved walls are not found, so a chord of one is not laid | Scan curved face | crates/plans/src/found/search.rs:517 | 99 | radius | Part of a curved face, radius {x}. Curved walls not found; chord not laid. | nothing: states what is left out |
| likely a wall: a face {} long whose top reaches the ceiling over {} in 100 of its length and not over the rest (a wall whose top was not seen there, or was lowered, or something tall) | Scan likely wall | crates/plans/src/found/search.rs:616 | 195 | length, share | Likely a wall: face {x} long, top reaches the ceiling over {n} in 100; not seen or lowered elsewhere. | nothing |
| likely a wall: a face {} long that reaches the ceiling, its foot not seen over {} of its length (something low stood before it, or it hangs from the ceiling) | Scan likely wall | crates/plans/src/found/search.rs:622 | 169 | length, share | Likely a wall: face {x} long reaches the ceiling; foot unseen over {x}. | nothing |
| a face {} long at {} east, {} north reaches the ceiling and not the floor, and nothing stands before it: it is not taken as a wall (something hung from the ceiling, or a wall seen only above) | Scan face not wall | crates/plans/src/found/search.rs:624 | 209 | length, place | Face {x} at {x} east, {x} north reaches ceiling not floor. Not a wall. | nothing |
| stands short of the ceiling over some of its length (a cabinet, furniture, or a wall whose top was not seen) | Scan short of ceiling | crates/plans/src/found/search.rs:631 | 108 | rule | Short of the ceiling over some of its length (cabinet, furniture, or top unseen). | nothing |
| a gap {} wide in a wall, {} from its {} end, runs from the floor to the ceiling: it is not taken as an opening, and the wall is laid across it | Scan gap not opening | crates/plans/src/found/search.rs:902 | 160 | width, from, end | Gap {x} wide, {x} from its {end}, floor to ceiling. Not an opening; wall laid across. | nothing |

## crates/plans/src/found/ceiling.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| the ceiling is not one height: {}; each wall is judged against the ceiling over it (a wall between two rooms, against the lower), and a wall that runs under both is laid at the height of the ceiling over its middle (the step in its top is not drawn) and  | Scan ceiling varies | crates/plans/src/found/ceiling.rs:127 | 260 | heights; rule | Ceiling is not one height: {list}. Each wall judged against the ceiling over it; step in top not drawn. | nothing |
| the ceiling's heights vary more than one height, two, or a slope can say: the scan's own floor to ceiling is used for every wall | Scan ceiling varies much | crates/plans/src/found/ceiling.rs:149 | 128 | rule | Ceiling heights vary too much; scan's floor to ceiling used for every wall. | nothing |
| the ceiling slopes, from {} to {}; a wall under it is judged against the ceiling over it and laid at the height of the ceiling over its middle (its sloped top is not drawn) | Scan ceiling slopes | crates/plans/src/found/ceiling.rs:151 | 184 | from, to | Ceiling slopes {x} to {x}; walls laid at the ceiling over their middle; sloped top not drawn. | nothing |

## crates/plans/src/found/pieces.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| a wall or something tall standing at the wall: it reaches the ceiling, but neither end meets a wall and a wall face stands {} behind it | Scan tall face | crates/plans/src/found/pieces.rs:268 | 141 | distance | Wall or tall thing: reaches ceiling; neither end meets a wall; a wall face {x} behind. | nothing |
| a face that reaches the ceiling and meets no wall at either end: a wall seen from one side that stops in the room, or the front of something tall standing in it | Scan tall face | crates/plans/src/found/pieces.rs:296 | 160 | rule | Face reaches ceiling, meets no wall: a wall seen from one side, or the front of something tall. | nothing |
| a face with nothing between its part from the floor and its part under the ceiling ({} to {} up) along most of its length, and a wall standing behind that: the front of something at the wall with something over it, such as base cabinets and a soffit, and not a wall | Scan base cabinets and soffit | crates/plans/src/found/pieces.rs:479 | 277 | range | Gap between floor part and under-ceiling part ({x} to {x} up), wall behind: base cabinets and soffit, not a wall. | nothing |
| this is not likely the house: check the measure and which way is up | Scan probably not the house | crates/plans/src/found/pieces.rs:636 | 67 | rule | Probably not the house. Check measure and which way is up. | nothing |
| {check} (floor to ceiling reads {}, under {}) | Scan check | crates/plans/src/found/pieces.rs:639 | 58 | check, height, limit | {check} (floor to ceiling {x}, under {x}). | nothing |
| {check} (the whole scan is only {} high, and {} by {} across; a room is at least {} high) | Scan check | crates/plans/src/found/pieces.rs:648 | 114 | check, height, size | {check} (scan only {x} high, {x} by {x}; a room is at least {x} high). | nothing |
| {check} (the scan is {} across, and a house is not over {}) | Scan check | crates/plans/src/found/pieces.rs:653 | 72 | check, size, limit | {check} (scan {x} across; a house isn't over {x}). | nothing |

## crates/plans/src/found/scan_levels.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| , and the level asked for is {} above the lowest floor: the nearest is found | Scan level asked | crates/plans/src/found/scan_levels.rs:140 | 82 | how far | Level asked is {x} above the lowest floor; nearest found. | nothing |
| the scan holds {} levels: floors at {list}; the level found is the one whose floor is at {}, alone (find another by naming its level){asked} | Scan levels | crates/plans/src/found/scan_levels.rs:145 | 155 | count, list, floor | Scan holds {n} levels: floors at {list}. Found: floor at {x}, alone (name another level to find it). | nothing |
| the scan is not as thick everywhere: about {} to the square foot {}, and about {} to the square foot {}; each part is read by its own thickness and what each finds is joined | Scan thickness varies | crates/plans/src/found/scan_levels.rs:174 | 197 | densities | Scan thickness varies: {x} per SF and {x} per SF. Each part read by its own; results joined. | nothing |
| ; the thinner part {} is too thin to tell a wall: nothing is found there ({why}) | Scan thin part | crates/plans/src/found/scan_levels.rs:176 | 89 | part, why | Thinner part {x} too thin for a wall: nothing found ({why}). | nothing: states what is left out |

## crates/plans/src/scan_e57.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| it is cut short or damaged: an E57 file ends with its own list of what it holds, and this one's does not read | E57 cut short | crates/plans/src/scan_e57.rs:17 | 109 | rule | E57 cut short or damaged: its list of contents doesn't read. | nothing |
| it has {total} points, more than the {MOST_POINTS} this reads: thin it in the program it was cleaned in | E57 too many points | crates/plans/src/scan_e57.rs:25 | 99 | count, limit | {n} points; limit {n}. Thin it first. | nothing |
| it is cut short or damaged: its points stop before the end of its list | E57 cut short | crates/plans/src/scan_e57.rs:39 | 70 | rule | Cut short or damaged: points stop early. | nothing |
| which of its {} scans each point came from (each scan is placed by its own position and turn in the file, and the points are one cloud) | E57 scans | crates/plans/src/scan_e57.rs:48 | 141 | count | Points from {n} scans, one cloud, each placed by its own position and turn. | nothing |
| each point's {} (only where a point is is kept) and  | E57 extras | crates/plans/src/scan_e57.rs:52 | 58 | named | Each point's {x}: only the place is kept. | nothing: states what is left out |
| {none} points the scanner marks as having no place (no return), left out | E57 no return | crates/plans/src/scan_e57.rs:55 | 74 | count | {n} points with no return left out. | nothing: states what is left out |
| its {pictures} pictures (the photographs taken with the scan) | E57 pictures | crates/plans/src/scan_e57.rs:59 | 59 | count | {n} pictures (scan photographs) not kept. | nothing: states what is left out |

## crates/plans/src/tiffs.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| the TIFF could not be read: it is damaged, cut short, or not the kind of picture its name says. Save it again as a TIFF, a PNG or a JPEG | TIFF unreadable | crates/plans/src/tiffs.rs:22 | 136 | rule | TIFF unreadable. Save again as TIFF, PNG or JPEG. | nothing |
| save it again as an uncompressed, LZW, deflate, PackBits or CCITT group 4 TIFF (or as a PNG) | TIFF packing | crates/plans/src/tiffs.rs:23 | 92 | rule | Save as uncompressed, LZW, deflate, PackBits or CCITT G4 TIFF, or PNG. | nothing |
| one this program has no name for (packing number {}) | TIFF packing unknown | crates/plans/src/tiffs.rs:33 | 58 | number | Packing number {n} unknown. | nothing |
| this TIFF is packed as {}, which is not read: {WHAT_TO_DO} | TIFF packing | crates/plans/src/tiffs.rs:39 | 60 | how, what to do | TIFF packed as {x}: not read. {todo} | nothing |
| this TIFF holds its colours as {}, which is not read: {WHAT_TO_DO} | TIFF colors | crates/plans/src/tiffs.rs:40 | 68 | how, what to do | TIFF colors as {x}: not read. {todo} | nothing |
| this TIFF is made in a way that is not read: {WHAT_TO_DO} | TIFF made oddly | crates/plans/src/tiffs.rs:41 | 53 | what to do | TIFF made in a way not read. {todo} | nothing |
| this TIFF is larger than this program opens: save it smaller | TIFF too big | crates/plans/src/tiffs.rs:42 | 60 | rule | TIFF too large. Save smaller. | nothing |
| the file has {pages} page{}; page {page} was asked for | TIFF page | crates/plans/src/tiffs.rs:80 | 63 | count, page | File has {n} pages; page {n} asked. | nothing |
| the picture is {w} by {h} dots, more than this program opens ({} million): save it smaller | Picture too big | crates/plans/src/tiffs.rs:118 | 106 | size, limit | Picture {x} by {x} dots; limit {n} million. Save smaller. | nothing |
| this TIFF keeps each colour in a plane of its own, which is not read: {WHAT_TO_DO} | TIFF planes | crates/plans/src/tiffs.rs:123 | 78 | what to do | TIFF keeps colors in planes: not read. {todo} | nothing |
| this TIFF holds its colours as {}, which is not read: {WHAT_TO_DO} | TIFF colors | crates/plans/src/tiffs.rs:138 | 68 | how | TIFF colors as {x}: not read. | nothing |

## crates/plans/src/marks.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| its scale is of a kind this program does not read | Mark scale not read | crates/plans/src/marks.rs:396 | 49 | rule | Scale kind not read. | nothing |
| its scale gives no conversion along the sheet | Mark scale no conversion | crates/plans/src/marks.rs:398 | 45 | rule | Scale gives no conversion. | nothing |
| its scale is in {u:?}, a unit of area this program does not hold | Mark scale area unit | crates/plans/src/marks.rs:405 | 67 | unit | Scale in {u}, an area unit not held. | nothing |
| its scale is in {u:?}, a unit of length this program does not hold | Mark scale length unit | crates/plans/src/marks.rs:409 | 69 | unit | Scale in {u}, a length unit not held. | nothing |
| only a PDF has marks that can be read; a picture of a sheet has none | Marks only in PDF | crates/plans/src/marks.rs:416 | 68 | rule | Only a PDF has marks to read. | nothing |
| the PDF could not be read: it is damaged, cut short, locked with a password, or not a PDF at all. Print it to a new PDF, or send it again | PDF unreadable | crates/plans/src/marks.rs:423 | 137 | rule | PDF unreadable: damaged, cut short, password-locked, or not a PDF. Print it to a new PDF. | nothing |
| its edge is a curve, and a curve is not read as a measure | Mark edge curve | crates/plans/src/marks.rs:495 | 57 | rule | Edge is a curve; not read as a measure. | nothing |
| its scale is set for a part of the sheet, which is not readit has no scale | Mark scale partial | crates/plans/src/marks.rs:525 | 74 | rule | Scale set for part of the sheet; not read. | nothing |
| it says {text:?}, a figure in {unit}, a unit this program does not hold | Mark unit not held | crates/plans/src/marks.rs:529 | 73 | text, unit | {text}: unit {x} not held. | nothing |

## crates/cli/src/main.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| plumbline: the argument {:?} is not readable text | Command line: argument unreadable | crates/cli/src/main.rs:63 | 53 | arg | Argument {x} isn't text. | nothing |
| options sets two or three layouts side by side, each a job file; {} {} givennonewaswere | Layouts option count | crates/cli/src/main.rs:124 | 99 | count | Options takes two or three layouts; {n} given. | nothing |
| rename takes the item and what it is to be called: plumbline rename <file> \"<item>\" \"<new name>\" | Rename usage | crates/cli/src/main.rs:140 | 100 | usage | Rename: <file> "<item>" "<new name>". | nothing |
| ; the 1 set down from it is called that too, and its line made of the item | Rename: placed follow | crates/cli/src/main.rs:152 | 74 | count | 1 placed renamed too, with its line. | nothing |
| ; the {n} set down from it are called that too, and their lines made of the item | Rename: placed follow | crates/cli/src/main.rs:153 | 85 | count | {n} placed renamed too, with their lines. | nothing |
| ; {} of the {n} set down from it are called that too, and their lines made of the item | Rename: some follow | crates/cli/src/main.rs:154 | 97 | counts | {n} of {n} placed renamed too, with their lines. | nothing |
| remove-cabinet-rule takes the letters of the rule: plumbline remove-cabinet-rule <file> X | Remove cabinet rule usage | crates/cli/src/main.rs:166 | 89 | usage | Remove-cabinet-rule: <file> X. | nothing |
| {cmd} takes one file and nothing else; {:?} would be ignored\n{} | Extra argument | crates/cli/src/main.rs:188 | 77 | cmd, arg | {cmd} takes one file; {x} ignored. | nothing |
| {out} is already there; a made-up job is not written over a file. Give it a name that is not in use | Made-up job file exists | crates/cli/src/main.rs:196 | 102 | out | {out} exists. Use another name. | nothing |
| figures in the file do not agree with what is drawn for: {} | Figures disagree with drawing | crates/cli/src/main.rs:226 | 65 | list | Figures disagree with the drawing: {list}. | nothing |
| {path} reads, but it is not what saving this job writes. They part at line {}: the file has {}; saving writes {}. Opened and saved, it is written the program's way | Job file not as we write it | crates/cli/src/main.rs:234 | 183 | path, line, differ | {path} reads, but not as saved. Differs at line {n}: has {x}; saving writes {x}. | nothing |
| {path}: reads, its figures agree with what is drawn, and saving it back writes the same file | Job file clean | crates/cli/src/main.rs:236 | 94 | path | {path}: reads, figures agree, saves the same. | nothing |
| NOTE: {} traced over {name} before its scale or its place was changed, and not moved: {}. The figures above count {} as {} lie{}; check {} against the sheet (plumbline drawings).thing wasthings werethemtheyeach | Traces not moved | crates/cli/src/main.rs:290 | 248 | count, name, list | NOTE: {n} traced over {name} not moved when scale or place changed: {list}. Check against the sheet. | nothing: carries flag |
| structure takes one file and nothing else; {:?} would be ignored | Extra argument | crates/cli/src/main.rs:320 | 68 | cmd, arg | Structure takes one file; {x} ignored. | nothing |
| trim takes one file and nothing else; {:?} would be ignored | Extra argument | crates/cli/src/main.rs:331 | 63 | cmd, arg | Trim takes one file; {x} ignored. | nothing |
| gable takes one file and nothing else; {:?} would be ignored | Extra argument | crates/cli/src/main.rs:342 | 64 | cmd, arg | Gable takes one file; {x} ignored. | nothing |
| connection add needs the connection's name\n{} | Usage | crates/cli/src/main.rs:385 | 52 | usage | Connection add needs a name. | nothing |
| {takes:?} is not something a connection takes: pipe, duct, conduit or power | Connection value | crates/cli/src/main.rs:400 | 74 | value | {x}: not pipe, duct, conduit or power. | nothing |
| {said:?} is not something a pipe carries: cold, hot, waste, vent, storm or gas | Connection value | crates/cli/src/main.rs:403 | 78 | value | {x}: not cold, hot, waste, vent, storm or gas. | nothing |
| {said:?} is not a way a connection goes: in, out or both | Connection value | crates/cli/src/main.rs:407 | 56 | value | {x}: not in, out or both. | nothing |
| {said:?} is not a way a connection faces: back, front, left, right, up or down, or none | Connection value | crates/cli/src/main.rs:413 | 87 | value | {x}: not back, front, left, right, up, down or none. | nothing |
| {other:?} is not a status a connection can be written with; use Assumed (a place is Known only where somebody measures it on the thing) | Connection status | crates/cli/src/main.rs:418 | 134 | value | {x}: use Assumed. Known only where measured on the item. | nothing |
| --source\"a typical rough-in; the product is not chosen\" | Connection note | crates/cli/src/main.rs:420 | 57 | text | a typical rough-in; product not chosen | nothing |
| connection set takes the item, the connection, what to set and its value\n{} | Usage | crates/cli/src/main.rs:426 | 82 | usage | Connection set: item, connection, field, value. | nothing |
| --status and --source go with a connection's size: the other things set are words and places, which stay Assumed | Connection size status | crates/cli/src/main.rs:440 | 112 | rule | Size takes --status and --source; other fields stay Assumed. | nothing |
| a size says how sure it is and where from: give both --status and --source, or neither | Connection size status | crates/cli/src/main.rs:445 | 86 | rule | Size needs both --status and --source, or neither. | nothing |
| connection take takes the item and the connection\n{} | Usage | crates/cli/src/main.rs:451 | 59 | usage | Connection take: item, connection. | nothing |
| {text:?} is not a block number: blocks are numbered from 1 | Block number | crates/cli/src/main.rs:469 | 58 | text | {x}: blocks are numbered from 1. | nothing |
| a block's form is box or round, not {other:?} | Block form | crates/cli/src/main.rs:507 | 44 | value | {x}: box or round. | nothing |
| {other:?} is not something a block has: {}, made of, form, there when | Block field | crates/cli/src/main.rs:510 | 74 | value; list | {x}: not a block field. {list}. | nothing |
| FINISHES: what each thing is dressed in, and what priced on it says so\n | Finishes heading | crates/cli/src/main.rs:534 | 72 | what | FINISHES: what each is dressed in; what's priced on it. | nothing |
| {other:?} is not a way to read the price: `plumbline price <file>` is the job's price, `plumbline price <file> list` is the price list, a row for each material and item | Price view | crates/cli/src/main.rs:552 | 167 | value | {x}: use `price <file>` or `price <file> list`. | nothing |
| {other:?} is not a way to read the estimate: `plumbline estimate <file>` is every line, `plumbline estimate <file> by-item` is each item once | Estimate view | crates/cli/src/main.rs:563 | 140 | value | {x}: use `estimate <file>` or `estimate <file> by-item`. | nothing |
| added material {name:?} as {made}, priced by the {unit}; its price is not entered yet | Material added | crates/cli/src/main.rs:575 | 89 | name, made, unit | Material {name} added ({made}), by the {unit}. No price yet. | nothing |
| {other:?} is not a status; use Known, Assumed or Unknown | Status bad | crates/cli/src/main.rs:610 | 55 | value | {x}: use Known, Assumed or Unknown. | nothing |
| {quantity:?} is a measure typed on the line, so --status is required: say whether it is Known or Assumed | Typed measure needs status | crates/cli/src/main.rs:611 | 100 | quantity | {x}: typed measure needs --status Known or Assumed. | nothing |
| {quantity:?} is a measure typed on the line, so --source is required: say where it came from | Typed measure needs source | crates/cli/src/main.rs:613 | 88 | quantity | {x}: typed measure needs --source. | nothing |
| --status and --source go with a measure typed on the line, like \"60 SF\"; {quantity:?} is a formula or a count | Status on formula | crates/cli/src/main.rs:616 | 107 | quantity | --status and --source go with a typed measure like 60 SF; {x} is a formula or count. | nothing |
| remove-line takes the thing and the line to take off it: plumbline remove-line <file> <thing> \"<line>\" | Usage | crates/cli/src/main.rs:631 | 104 | usage | Remove-line: <file> <thing> "<line>". | nothing |
| took {description:?} off {element}: {stood}{entered} | Line taken off | crates/cli/src/main.rs:657 | 44 | desc, element, stood, entered | Took {desc} off {element}: {stood}. | nothing |
| --source is required: say who says this thing is that assembly | Source needed | crates/cli/src/main.rs:709 | 62 | rule | --source needed: who says it's that assembly. | nothing |
| WARNING: before this change, the file's figures did not agree with what is drawn for: {}. They have been worked out again. | Figures reworked | crates/cli/src/main.rs:713 | 128 | list | WARNING: file's figures disagreed with the drawing ({list}); reworked. | nothing: carries flag |
| {element} is now {:?} and has gained {} cost {}:conditionlinelines | Assembly applied | crates/cli/src/main.rs:721 | 81 | element, name, count | {element} now {name}: {n} cost lines added. | nothing |
| ! {element} is {}: an assembly's lines are for building a thing new, and these are now priced on it. Take off what is not done to it | Assembly on existing | crates/cli/src/main.rs:725 | 137 | element, state | {element} is {state}: assembly lines are for new work. Take off what isn't done. | nothing |
| {} it already had {} the new assembly's quantity, and kept its price, its waste and how it is ordered:1 cost line{} cost linesnow reads asnow read as | Assembly swap kept | crates/cli/src/main.rs:733 | 167 | count | {n} kept price, waste, order unit: | nothing |
|   {}: left as entered, {} ({}); the new assembly writes {}, which comes to {} | Assembly swap line | crates/cli/src/main.rs:742 | 107 | line, old, status, new, cost | {line}: kept {x} ({x}); assembly writes {x}, {$}. | nothing |
|   {}: left as it was, {} ({}): the assembly it had is not in this job, so what it wrote cannot be compared with this line; the new assembly writes {}, which comes to {} | Assembly swap line | crates/cli/src/main.rs:743 | 198 | line, old, status, new, cost | {line}: kept {x} ({x}); old assembly not in job; new writes {x}, {$}. | nothing |
|   {}: left as it was, {} ({}): the new assembly's quantity comes out in another unit than this line is priced and ordered in, and a price does not carry from one to the other; the new assembly writes {}, which comes to {} | Assembly swap line | crates/cli/src/main.rs:744 | 251 | line, old, status, new, cost | {line}: kept {x}; unit differs; new writes {x}, {$}. | nothing |
| {} of the assembly it had came off, with whatever was priced on {}:1 cost line{} cost linesthem | Assembly came off | crates/cli/src/main.rs:749 | 113 | count, what | {n} of the old assembly came off, with what was priced on {x}: | nothing |
| --with needs name=value, like --with \"turn_up=8 in\" | Usage | crates/cli/src/main.rs:779 | 53 | usage | --with needs name=value, like turn_up=8 in. | nothing |
| what an item is priced as is the name of an assembly, not a value with a status: leave --status, --source and --line off | Priced-as value | crates/cli/src/main.rs:799 | 120 | rule | Priced-as takes an assembly name; leave --status, --source, --line off. | nothing |
| Known--source is required: say who measured it, or with what | Source needed | crates/cli/src/main.rs:822 | 60 | rule | --source needed: who measured, or with what. | nothing |
| Assumed--source is required: say where the value came from | Source needed | crates/cli/src/main.rs:823 | 58 | rule | --source needed: where the value came from. | nothing |
| {other:?} is not a status an item's size can be typed with; use Known (measured, with --source) or Assumed | Item status | crates/cli/src/main.rs:824 | 105 | value | {x}: use Known (with --source) or Assumed. | nothing |
| {other:?} is not a status; use Known, Assumed or Unknown | Status bad | crates/cli/src/main.rs:835 | 55 | value | {x}: use Known, Assumed or Unknown. | nothing |
| --status is required: say whether the value is Known, Assumed or Unknown | Status needed | crates/cli/src/main.rs:836 | 72 | rule | --status needed: Known, Assumed or Unknown. | nothing |
| --source is required: say where the value came from | Source needed | crates/cli/src/main.rs:838 | 51 | rule | --source needed: where the value came from. | nothing |
| WARNING: before this change, the file's figures did not agree with what is drawn for: {}. They have been worked out again. | Figures reworked | crates/cli/src/main.rs:842 | 128 | list | WARNING: file's figures disagreed with the drawing ({list}); reworked. | nothing: carries flag |
| a quote is a supplier's price: set <material or item> quote <price> --supplier \"<name>\" | Usage | crates/cli/src/main.rs:853 | 89 | usage | Quote: set <material or item> quote <price> --supplier "<name>". | nothing |
| mark an edge unknown in the file; a roof with an edge of no pitch cannot be solved | Edge unknown | crates/cli/src/main.rs:866 | 82 | rule | Edge marked unknown; a roof with an edge of no pitch can't be solved. | nothing |
| set {element} {said} = {typed} ({status:?}) and solved the roof again | Edge set | crates/cli/src/main.rs:884 | 69 | element, said, typed, status | {element} {said} = {typed} ({status}); roof solved again. | nothing |
| --with goes with a new quantity formula: it gives a value to a name the formula brings in | With needs formula | crates/cli/src/main.rs:900 | 89 | rule | --with goes with a new quantity formula. | nothing |
| a quote is a supplier's price for a material: set <material> quote <price> --supplier \"<name>\" | Usage | crates/cli/src/main.rs:903 | 96 | usage | Quote: set <material> quote <price> --supplier "<name>". | nothing |
| {element} is neither a material nor an item: a supplier quotes a material or an item | Quote on wrong thing | crates/cli/src/main.rs:907 | 83 | element | {element} isn't a material or item. A supplier quotes those. | nothing |
| a quantity is a formula; it cannot be marked unknown | Quantity can't be Unknown | crates/cli/src/main.rs:914 | 52 | rule | A quantity is a formula; it can't be Unknown. | nothing |
| {} does not fit how this material is bought and what is made of it is measured in: with it, {} that {} to a figure now would come to none: {}. An order factor turns what a line measures into what is bought (1.25 lb/SF, 32 SF/sheet); a material bought by what its lines already measure needs none. Nothing was changed | Order factor missing | crates/cli/src/main.rs:926 | 340 | material, count, list; what to do | {x} doesn't fit how this is bought: {n} lines would come to no figure: {list}. Set an order factor (1.25 lb/SF, 32 SF/sheet). | nothing: states what is left out |
|   {name} is no longer used by the formula and has been taken off the line | Name no longer used | crates/cli/src/main.rs:943 | 75 | name | {name} no longer used; taken off the line. | nothing |
|   ! that price is $0.00: it is taken, as a thing can be free; nothing is charged for it, and the estimate marks the line | Price $0.00 | crates/cli/src/main.rs:949 | 120 | rule | $0.00 taken. Nothing charged; line marked. | nothing: carries flag |
|   the line now comes out in {now}; it came out in {was} | Line unit changed | crates/cli/src/main.rs:959 | 61 | now, was | Line now in {x}; was {x}. | nothing |
|   it is now priced in {now_priced}; it was priced in {was_priced} | Priced unit changed | crates/cli/src/main.rs:962 | 57 | now, was | Now priced in {x}; was {x}. | nothing |
| no measure changed beyond those recomputed above | No other change | crates/cli/src/main.rs:966 | 48 | rule | No other measure changed. | nothing |
| it is held on the roof this plane is solved from, which was solved again: its planes and their eaves, hips, valleys and ridges follow | Roof held | crates/cli/src/main.rs:969 | 133 | rule | Held on the roof it solves from; planes, eaves, hips, valleys, ridges follow. | nothing |

## crates/cli/src/money.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| to build {}; existing to remain {}; to demolish {} | Work status counts | crates/cli/src/money.rs:26 | 68 | build, remain, demolish | To build {x}; existing {x}; to demolish {x} | nothing |
| flags:  ~ Assumed    ? Unknown    (no mark) Known\n | Flag legend | crates/cli/src/money.rs:28 | 51 | Known, Assumed, Unknown | ~ Assumed  ? Unknown  no mark Known | nothing: must keep |
|       of the walls, {} to demolish ({}): counted above as {} stand{}they | Demolish walls counted | crates/cli/src/money.rs:45 | 96 | count, how | Of the walls, {n} to demolish ({x}): counted above as {x}. | nothing |
|   {} rooms {:<12} {}  (the floor inside the walls) | Rooms line | crates/cli/src/money.rs:63 | 64 | count, area | {n} rooms {x} (floor inside walls) | nothing |
| ; {}place where a run passes over a thing's connection (joined to it)places where a run passes over a thing's connection (joined to it) | Clash group heading | crates/cli/src/money.rs:132 | 141 | count | {n} runs pass over a connection (joined) | nothing |
|     joined: {}; {}; {}{over}networknetworksopen endopen endsplace where a run meets another along its length with no fittingplaces where a run meets another along its length with no fitting | Clash group heading | crates/cli/src/money.rs:133 | 209 | count | {n} runs meet along their length, no fitting | nothing |
|       {} at ({}, {}, {}): joined to it, with no fitting | Clash line | crates/cli/src/money.rs:142 | 79 | where | {x} at ({x},{x},{x}): joined, no fitting | nothing |
| flags:  ~ Assumed    ? Unknown    (no mark) Known\n | Flag legend | crates/cli/src/money.rs:169 | 51 | flags | ~ Assumed  ? Unknown  no mark Known | nothing: must keep |
| \nNothing in this job has an allowance or a cost line.\n | Nothing priced | crates/cli/src/money.rs:171 | 56 | state | Nothing has an allowance or cost line. | nothing |
|     the detail is {flag}the same as the allowance | Detail vs allowance | crates/cli/src/money.rs:201 | 51 | flag | Detail {flag}matches the allowance. | nothing |
|     the detail is {flag}{} {word} the allowance{} ({}{} %) | Detail vs allowance | crates/cli/src/money.rs:204 | 86 | flag, word | Detail {flag}{x} {word} the allowance. | nothing |
|                of which {} rests on something assumed | Assumed share | crates/cli/src/money.rs:218 | 59 | dollars | of which {$} rests on Assumed | nothing: carries flag |
|              ? no allowance entered on {} element{} with cost lines: {} | Allowance missing | crates/cli/src/money.rs:233 | 89 | count, list | ? No allowance on {n} with cost lines: {list} | nothing |
|              ? no cost line on {} element{} with an allowance: {} | Lines missing | crates/cli/src/money.rs:238 | 83 | count, list | ? No cost line on {n} with an allowance: {list} | nothing |
|   like for like: no element has both an allowance and a whole detail to compare\n | Like for like none | crates/cli/src/money.rs:241 | 81 | rule | Like for like: none has both allowance and whole detail. | nothing |
|   like for like, over the {n} element{} that have both: allowances {fa}{}, detail {fd}{}: {said} | Like for like | crates/cli/src/money.rs:256 | 129 | n, allowance, detail, said | Like for like, {n} with both: allowances {$}, detail {$}: {said}. | nothing |
|   not priced at all: {n} thing{} that could be ({}) | Not priced | crates/cli/src/money.rs:262 | 68 | count, list | Not priced: {n} ({list}) | nothing: states what is left out |
| \n  a thing is given by its path, and {typed:?} is the name of {one}: give {one} | Name ambiguous | crates/cli/src/money.rs:291 | 85 | typed, one | {typed} is the name of {one}. Give {one}. | nothing |
| \n  a thing is given by its path, like wall-0004; `plumbline show <file>` lists everything in the job with its path | Usage | crates/cli/src/money.rs:292 | 115 | usage | Give a thing by its path, like wall-0004. `show <file>` lists them. | nothing |
| \n  a thing is given by its path, and {} things are called {typed:?}: {} | Name ambiguous | crates/cli/src/money.rs:293 | 83 | count, typed, list | {n} things called {typed}: {list}. | nothing |
| flags:  ~ Assumed    ? Unknown    (no mark) Known\n | Flag legend | crates/cli/src/money.rs:308 | 51 | flags | ~ Assumed  ? Unknown  no mark Known | nothing: must keep |
|   {name:<48}{class:<20}{:>6} {quantity:>16} {at:>14} {:>15} | Estimate row | crates/cli/src/money.rs:351 | 53 | row | (estimate row layout) | nothing |
| {:<108}{:>15}Job cost, as `plumbline estimate` has it (with what is carried as allowances) | Estimate heading | crates/cli/src/money.rs:353 | 93 | what | Job cost, with allowances carried. | nothing |
| flags:  ~ Assumed    ? Unknown    (no mark) Known\n | Flag legend | crates/cli/src/money.rs:365 | 51 | flags | ~ Assumed  ? Unknown  no mark Known | nothing: must keep |
|   from {file}, page {page}: {} of its marks, each Assumed, not priced, no division setlinelines | Marks imported line | crates/cli/src/money.rs:394 | 105 | file, page, count | {file}, page {n}: {n} marks, Assumed, unpriced, no division. | nothing: carries flag |
|       ? no cost type: it is in no column and no row of the recap{} (it comes to {}) | Line no cost type | crates/cli/src/money.rs:438 | 95 | rule | ? No cost type: in no recap column or row. | nothing: states what is left out |
|   {:<20}{:>14}   of it rests on something assumed | Assumed share | crates/cli/src/money.rs:455 | 53 | dollars | {$} of it rests on Assumed | nothing: carries flag |
|   {:<20}{:>14}   ? leaves out {} of this cost type with no figure yetline | Left out | crates/cli/src/money.rs:468 | 83 | count | ? Leaves out {n} of this cost type, no figure yet. | nothing: states what is left out |
|   {:<20}{:>14}   ? {said}: in neither the dollars nor the hours above | Left out | crates/cli/src/money.rs:471 | 75 | said | ? {said}: in neither dollars nor hours. | nothing: states what is left out |
|   {:<20}{:>14}   {things} priced by an allowance and no cost lineAllowances{}{} | Allowance only | crates/cli/src/money.rs:484 | 95 | things | {things} on allowance only | nothing |
|   {:<20}{:>14}   ? {things} priced by an allowance, none with a figureAllowancesno figure | Allowance only, no figure | crates/cli/src/money.rs:487 | 93 | things | ? {things} on allowance only, none with a figure | nothing: states what is left out |
|   {:<20}{:>14}   no line with a cost type comes to a figureJob costnone | No line comes to a figure | crates/cli/src/money.rs:503 | 75 | rule | No line with a cost type comes to a figure. | nothing |
|   left out of the job cost, and of everything taken on it: {} line{} | Left out | crates/cli/src/money.rs:535 | 80 | count | Left out of job cost and of all taken on it: {n} lines. | nothing: states what is left out |
|   switched off, on the sheet and out of every total: {}{}: {:?} ({}) | Lines off | crates/cli/src/money.rs:542 | 90 | list | Switched off, in no total: {list} | nothing: states what is left out |
|   in no division: {}, {said}: in the job cost, and in none of the sixteen | In no division | crates/cli/src/money.rs:574 | 81 | count, said | In no division: {x}, {said}. In job cost, in none of the 16. | nothing |
|   allowances: {}, {said}: carried in the job cost as allowances, and in none of the sixteenallowance | Allowances | crates/cli/src/money.rs:591 | 108 | count, said | Allowances: {x}, {said}. In job cost, in none of the 16. | nothing |
| \nSUPPLIERS, SIDE BY SIDE (the lines made of a material) | Suppliers heading | crates/cli/src/money.rs:597 | 56 | what | SUPPLIERS, SIDE BY SIDE | nothing |
|   no supplier has quoted a material of this job | No supplier quoted | crates/cli/src/money.rs:627 | 47 | rule | No supplier has quoted a material of this job. | nothing |

## crates/cli/src/drawing.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
|     scale: {} between ({}, {}) and ({}, {}) on its page: {}  ({}) | Drawing scale | crates/cli/src/drawing.rs:38 | 107 | distance, points, page, ratio | Scale: {x} between ({x},{x}) and ({x},{x}) on its page: {x} ({x}) | nothing |
|     scale: none. Nothing can be traced over it until it is calibrated from one dimension. | Drawing no scale | crates/cli/src/drawing.rs:41 | 89 | rule | Scale: none. Calibrate from one dimension before tracing. | nothing |
|     TRACED AT AN EARLIER SCALE ({} to the foot) and not moved: {} | Traced at earlier scale | crates/cli/src/drawing.rs:46 | 77 | scale, list | TRACED AT AN EARLIER SCALE ({x} to the foot), not moved: {list} | nothing: carries flag |
|     TRACED BEFORE THE SHEET WAS MOVED and not moved with it: {} | Traced before sheet moved | crates/cli/src/drawing.rs:48 | 69 | list | TRACED BEFORE THE SHEET MOVED, not moved with it: {list} | nothing: carries flag |
|     file: cannot be read ({e}). The drawing cannot be shown. | Drawing file unreadable | crates/cli/src/drawing.rs:53 | 65 | error | File: unreadable ({e}). Can't be shown. | nothing |
|     file: HAS CHANGED since this drawing was made from it. What was traced over it may no longer lie on it. | Drawing file changed | crates/cli/src/drawing.rs:57 | 107 | flag | File: CHANGED since the drawing was made. Traces may not lie on it. | nothing: carries flag |
|     page: IS NOT THE SIZE THIS DRAWING WAS MADE AT, {} by {}. The sheet does not fit what was traced over it; it is not shown. | Drawing page differs | crates/cli/src/drawing.rs:68 | 138 | size | Page: NOT THE SIZE THE DRAWING WAS MADE AT, {x} by {x}. Not shown. | nothing: carries flag |
| {path} is already there; a new job is not written over a file | Job exists | crates/cli/src/drawing.rs:135 | 63 | path | {path} exists. Use another name. | nothing |
| --status and --source are not something {cmd} takes; they would be ignored\n{} | Option ignored | crates/cli/src/drawing.rs:148 | 87 | cmd | --status and --source aren't taken by {cmd}. | nothing |
| {other:?} is not a status a thing can be drawn with; use Known or Assumed | Status bad | crates/cli/src/drawing.rs:154 | 72 | value | {x}: use Known or Assumed. | nothing |
| --status is required: say whether what is drawn is Known or Assumed | Status needed | crates/cli/src/drawing.rs:155 | 67 | rule | --status needed: Known or Assumed. | nothing |
| with --on, what is drawn is Assumed and its source is the drawing: --status and --source are not given | On a drawing | crates/cli/src/drawing.rs:168 | 102 | rule | With --on, drawn work is Assumed, source the drawing. Leave --status, --source off. | nothing |
| {d} is a plan of {its}, not of {onto}: what is traced over a drawing is on the level it is a plan of | Wrong level | crates/cli/src/drawing.rs:180 | 110 | drawing, level | {d} is a plan of {its}, not {onto}. | nothing |
| \n  it was lined up, and the place it was lined up by is where it was | Lined up | crates/cli/src/drawing.rs:227 | 69 | rule | Lined up at the place it was lined up by. | nothing |
| \n  NOT MOVED: {} {how_made} at the scale it had before: {}. Each is where that scale put it: check it against the sheet, or remove it and {again}thing wasthings were | Not moved | crates/cli/src/drawing.rs:234 | 177 | count, how, list | NOT MOVED: {n} {how} at the old scale: {list}. Check against the sheet, or remove and redo. | nothing: carries flag |
| {drawing}: ({}, {}) on its page is ({}, {}) on the plan | Place on plan | crates/cli/src/drawing.rs:249 | 78 | drawing, page point, plan point | {drawing}: ({x},{x}) on its page is ({x},{x}) on the plan. | nothing |
| \n  NOT MOVED: {} {how_made} where it lay before: {}. The sheet has moved and {} not; check {} against itthing wasthings wereit hasthey haveeach | Not moved | crates/cli/src/drawing.rs:253 | 166 | count, how, list | NOT MOVED: {n} {how} where it lay: {list}. Sheet moved, they didn't. Check. | nothing: carries flag |
| a run's type is --round \"6 in\", or --width \"12 in\" --depth \"8 in\" | Usage | crates/cli/src/drawing.rs:278 | 71 | usage | Run type: --round "6 in", or --width "12 in" --depth "8 in". | nothing |
| a {what}'s type is --width \"3 1/2 in\" --depth \"11 7/8 in\"{}, or --round \"6 in\" | Usage | crates/cli/src/drawing.rs:291 | 92 | usage | {what} type: --width "3 1/2 in" --depth "11 7/8 in". | nothing |
| {other:?} has no type here; a type is for a wall, floor, door, window, duct, pipe, conduit, cable, beam, post or pad | No type here | crates/cli/src/drawing.rs:294 | 115 | value | {x}: no type for it. Types are for walls, floors, doors, windows, runs, beams, posts, pads. | nothing |
| say how tall the walls are: --height \"9 ft\", or --top <the level their top is held to>; one of them | Usage | crates/cli/src/drawing.rs:309 | 101 | usage | Say wall height: --height "9 ft", or --top <level>. | nothing |
| {word:?} is not what the work does to a thing; say new, existing, demolish or temporary | Work word | crates/cli/src/drawing.rs:316 | 87 | value | {x}: say new, existing, demolish or temporary. | nothing |
| Say which:{why}: --clear takes them off, --keep leaves them priced | Marks cost lines | crates/cli/src/drawing.rs:323 | 69 | why | {why}: --clear takes them off, --keep leaves them priced. | nothing |
| demolish | Usage | crates/cli/src/drawing.rs:325 | 8 | usage | Mark: <file> <things> new | existing |
| {area}: {}{}, the insulation {} at a drain. Its taper: thickest {}, average {}, {}; valleys {} | Taper summary | crates/cli/src/drawing.rs:353 | 138 | area, depth, thickest, average | {area}: {x}, insulation {x} at a drain. Thickest {x}, average {x}; valleys {x}. | nothing |
| stands to its level's height: it stands to its level's height, {} (Assumed): say how tall it is with --height | Post height | crates/cli/src/drawing.rs:382 | 115 | rule | Stands to its level's height, {x} (Assumed). Say --height. | nothing |
| --thickness--thickness\"18 in\" (how thick the pad is: nobody's default is taken) | Pad thickness | crates/cli/src/drawing.rs:389 | 81 | rule | "18 in": pad thickness; no default taken. | nothing |
| --top--top\"-1 ft\" (its top above the level's floor; below it, a minus height) | Pad top | crates/cli/src/drawing.rs:390 | 79 | rule | "-1 ft": top above the level's floor. | nothing |
| say where along the wall its center is: --offset \"5 ft\" from the wall's first end, or --at \"5,0\" a point on the plan; one of them | Usage | crates/cli/src/drawing.rs:401 | 133 | usage | Say where along the wall: --offset "5 ft" or --at "5,0". | nothing |
| a floor is given by --walls (the outline its level's walls enclose) or by --points \"0,0 30,0 30,20 0,20\" (its corners, in feet): one of the two | Usage | crates/cli/src/drawing.rs:416 | 145 | usage | Floor: --walls, or --points "0,0 30,0 30,20 0,20". | nothing |
| --height--height\"6 ft\" above the level's floor, where the riser starts | Riser start | crates/cli/src/drawing.rs:447 | 72 | rule | "6 ft": riser start above floor. | nothing |
| no size yet, so it has no shape and is not tested for clashes: {} | No size | crates/cli/src/drawing.rs:463 | 71 | rule | No size yet: no shape, not tested for clashes: {why}. | nothing |
| --from--from\"1 ft\" (how far along the wall from its first end the run starts) | Run start | crates/cli/src/drawing.rs:474 | 79 | rule | "1 ft": run start along the wall. | nothing |
| --boxes--boxes\"B18 SB36 B24\" (the boxes' codes, in order along the wall) | Run boxes | crates/cli/src/drawing.rs:475 | 74 | rule | "B18 SB36 B24": box codes, in order. | nothing |
| set {} along {wall} in {room}: a run of {} ft, from {} ft to {} ft along the wall; {} ft left to the corner | Run set | crates/cli/src/drawing.rs:480 | 141 | wall, room, length, from, to, left | Run {x} ft on {wall}, {room}: {x} to {x} ft; {x} left. | nothing |
| \n  {path}: {code}, {} wide, middle at {}, {}{}; one line, {code}, 1 EA, Division {division}, no price, hung {} up | Box line | crates/cli/src/drawing.rs:489 | 148 | path, code, width, middle | {path}: {code}, {x} wide, middle {x}; one line, 1 EA, Division {n}, no price. | nothing |
| \n  {path}: countertop, {} long by 25 1/2 in deep, 34 1/2 in up, middle at {}, {}; {} SF, front edge {} LF | Countertop line | crates/cli/src/drawing.rs:495 | 138 | path, length, middle, SF, LF | {path}: countertop {x} long, 25 1/2 in deep, 34 1/2 up; {x} SF, edge {x} LF. | nothing |
| ; one line, Countertop, by its area, Division 12, no price | Countertop line | crates/cli/src/drawing.rs:502 | 58 | division | One line, Countertop, by area, Division 12, no price. | nothing |
| --by--by\"90\" (degrees counter-clockwise from east; 90 is a quarter turn)deg--by is a number of degrees, like 90 or -45 | Angle | crates/cli/src/drawing.rs:537 | 120 | rule | "90": degrees counter-clockwise from east. | nothing |
| --by--by\"4 ft west\", \"3 ft 6 in north and 2 ft east\", or \"3,2\" (feet east, feet north) | Move | crates/cli/src/drawing.rs:544 | 92 | rule | "4 ft west", "3 ft 6 in north and 2 ft east", or "3,2". | nothing |
| a measurement is Known; --status is not given. Say who measured, or with what, with --source | Known measurement | crates/cli/src/drawing.rs:557 | 92 | rule | A measurement is Known. Give --source. | nothing |
| --source is required: say who measured it, or with what | Source needed | crates/cli/src/drawing.rs:559 | 55 | rule | --source needed: who measured, or with what. | nothing |
| --to {other:?}: a run's height is measured to its bottom, its center or its top | Height basis | crates/cli/src/drawing.rs:565 | 78 | value | --to {x}: bottom, center or top. | nothing |
| say where: plumbline fitting <file> <level> --at \"10,2\", or --all for every joint that has none | Usage | crates/cli/src/drawing.rs:607 | 97 | usage | Fitting: --at "10,2", or --all. | nothing |
| {other:?} is not a kind of fitting; there are: bend, tee, cross, transition, coupling | Fitting kind | crates/cli/src/drawing.rs:630 | 84 | value | {x}: not a fitting. Bend, tee, cross, transition, coupling. | nothing |
| {unused} is not something {cmd} takes; it would be ignored\n{} | Option ignored | crates/cli/src/drawing.rs:643 | 71 | cmd | {unused}: not taken by {cmd}. | nothing |
| {other:?} is not a status a roof can be entered with; use Known or Assumed | Status bad | crates/cli/src/drawing.rs:671 | 73 | value | {x}: use Known or Assumed. | nothing |
| --status is required: say whether the footprint is Known or Assumed | Status needed | crates/cli/src/drawing.rs:672 | 67 | rule | --status needed: Known or Assumed. | nothing |
| --source is required: say where the footprint came from | Source needed | crates/cli/src/drawing.rs:674 | 55 | rule | --source needed: where the footprint came from. | nothing |
| --points is required: the footprint's corners in feet, like \"0,0 40,0 40,30 0,30\" | Usage | crates/cli/src/drawing.rs:676 | 83 | usage | --points needed: footprint corners in feet, like "0,0 40,0 40,30 0,30". | nothing |
| --pitch is required: the pitch every edge starts at, like 6:12 | Usage | crates/cli/src/drawing.rs:680 | 62 | usage | --pitch needed: like 6:12. | nothing |
| plan-set takes the job's file, the level and the PDF to write\n{} | Usage | crates/cli/src/drawing.rs:722 | 71 | usage | Plan-set: job file, level, PDF to write. | nothing |
| {file}, page {page} of {}: {}, {} by {} {} ({} by {} in), {} | Page report | crates/cli/src/drawing.rs:765 | 112 | file, page, size | {file}, page {n} of {n}: {kind}, {x} by {x} {unit}, {x} | nothing |
| line {:.2},{:.2} to {:.2},{:.2}: {:.2} points ({:.4} in) | Line report | crates/cli/src/drawing.rs:769 | 74 | points | line {x},{x} to {x},{x}: {x} points ({x} in) | nothing |

## crates/cli/src/look.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| Verify in field: nothing. Every value that can be measured is Known, and no clash is a question. | VIF none | crates/cli/src/look.rs:17 | 96 | state | Verify in field: nothing. All Known, no clash questions. | nothing |
| Verify in field: {n} {}. {} rides on them ({} of the estimate, each counted once).questionquestions | VIF count | crates/cli/src/look.rs:18 | 122 | n, dollars, share | Verify in field: {n}. {$} rides on them ({n}% of estimate, each once). | nothing |
|   The clashes are not on this list: they could not be worked out ({why}). | VIF without clashes | crates/cli/src/look.rs:26 | 76 | why | Clashes not worked out ({why}). | nothing: states what is left out |
| passes through it (a hole to cut: where is still to verify) | Clash kind | crates/cli/src/look.rs:45 | 59 | what | passes through: hole to cut; where to verify | nothing |
|   {} [{}] and {} [{}] {by}{on}, at ({}, {}, {}): {riding} | Clash line | crates/cli/src/look.rs:52 | 107 | a, b, by, on, where, riding | {a} [{x}] and {b} [{x}] {by}{on} at ({x},{x},{x}): {riding} | nothing |
| Set against (stands against it, or is joined to it, by no more than {}: not a clash): {}{} | Set against | crates/cli/src/look.rs:124 | 108 | rule | Set against (not a clash; within {x}): {list} | nothing |
| Laid in a floor or a wall (it runs inside it, along its length: no hole to cut): {}{} | Laid in floor or wall | crates/cli/src/look.rs:147 | 97 | rule | Laid in a floor or wall (no hole to cut): {list} | nothing |
|   {} [{}] is in {} [{}], which comes down, at ({}, {}, {}): cap it, reroute it or take it out | In a wall coming down | crates/cli/src/look.rs:157 | 135 | a, b, where | {a} is in {b}, which comes down at ({x},{x},{x}): cap, reroute or remove. | nothing |
| Closer than a clearance: not asked for (--clearance \"2 in\") | Clearance not asked | crates/cli/src/look.rs:162 | 61 | rule | Closer than a clearance: not asked (--clearance "2 in"). | nothing |
| each corner where two runs meet in both: {}, {} SF in allcorner | Soffit corners | crates/cli/src/look.rs:204 | 75 | list, SF | Corners where two runs meet in both: {x}, {x} SF. | nothing |
| each corner where two runs meet in both ({}, {} SF in two runs) and the square at each inside corner in neither ({}, {} SF), so it gives {} SF more than the roof hascornerinside corner | Soffit corners | crates/cli/src/look.rs:206 | 214 | counts, SF | Corners counted twice ({x}, {x} SF) and inside corners in neither ({x}, {x} SF): {x} SF more than the roof. | nothing: states what is left out |
| {} SF is corner counted in two runs ({}) and {} SF at the {} is counted in neither: the lines price {} SF more than the roof hascornerinside corner | Soffit double count | crates/cli/src/look.rs:214 | 177 | SF, SF | {x} SF counted in two runs; {x} SF counted in neither: lines price {x} SF more than the roof. | nothing: states what is left out |
| The outside trim, as it is worked out from what is drawn. Nothing is priced here: a cost line names the figure it is priced by. | Trim heading | crates/cli/src/look.rs:243 | 127 | what | Outside trim, worked out from the drawing. Nothing priced here. | nothing |
| (~ is assumed, ? is not known; a corner is counted on both its walls.) | Trim legend | crates/cli/src/look.rs:244 | 70 | flags | ~ Assumed, ? Unknown; corner counted on both walls. | nothing |
| its soffit and {other}'s leave the square at the inside corner at ({}, {}) uncovered: {sq} SF is in neither run when soffit is taken as length times overhang | Soffit uncovered | crates/cli/src/look.rs:269 | 174 | runs, place, SF | Soffit of {a} and {b} leaves the inside corner at ({x},{x}) uncovered: {x} SF in neither. | nothing: states what is left out |
| its soffit and {other}'s lie over one another at the corner at ({}, {}): {sq} SF is in both runs when soffit is taken as length times overhang | Soffit overlaps | crates/cli/src/look.rs:271 | 159 | runs, place, SF | Soffit of {a} and {b} overlap at ({x},{x}): {x} SF in both. | nothing |
|   Soffit is taken off as the length of the edges times the overhang, with waste on top, and that counts {} (the formula stays; this is how much of the soffit it is). | Soffit basis | crates/cli/src/look.rs:289 | 171 | count | Soffit is edge length x overhang, plus waste: counts {x}. | nothing |
| Nothing drawn has outside trim to work out: no eave, rake, wall, window or door. | No trim | crates/cli/src/look.rs:294 | 80 | rule | No outside trim: no eave, rake, wall, window or door. | nothing |
| The gable ends, as they are worked out from what is drawn. A wall under a rake, or under the high edge of a shed roof, rises to the roof; its area is priced by a line that names it (\"net_area + gable_area\"), and the frame of a gable is not counted. | Gable heading | crates/cli/src/look.rs:304 | 250 | what | Gable ends, worked out from the drawing. A wall under a rake rises to the roof; priced by net_area + gable_area; gable frame not counted. | nothing |
| (~ is assumed, ? is not known; a top is how far along the wall's line from its first end, and how high above the datum.) | Gable legend | crates/cli/src/look.rs:305 | 120 | flags | ~ Assumed, ? Unknown; top is along the wall and above datum. | nothing |
| The outside trim, piece by piece: where each lies. A piece is drawn only where a cost line prices it, and the pieces of a kind add up to what the line prices. | Trim pieces heading | crates/cli/src/look.rs:350 | 158 | what | Outside trim, piece by piece. Drawn only where a cost line prices it. | nothing |
| (~ is assumed, ? is not known. Places are in feet: east, north, up. A piece's from and to are the middle of its back, the side against what it is fixed to; width is across its face, thick is out from the wall or roof.) | Trim pieces legend | crates/cli/src/look.rs:351 | 218 | how to read | ~ Assumed, ? Unknown. Feet: east, north, up. From and to are mid-back; width across face. | nothing |
|   {name} [{}], priced by \"{}\": {}{} LF from {} to {}; {}; {} wide, {} thick ({}) | Trim piece | crates/cli/src/look.rs:361 | 144 | name, line, LF, from, to | {name}, priced by "{x}": {x} LF from {x} to {x}; {x} wide, {x} thick | nothing |
|   {}: {drawn}; the lines price no figure: {no_figure} of its lines {} no figure (see what is left out)hashave | Trim not priced | crates/cli/src/look.rs:383 | 119 | drawn; lines | {x}: drawn; lines price no figure: {n} have none. | nothing: states what is left out |
|   Of the soffit the lines price, {}: that is how soffit is taken off, the length of the edges times the overhang, and the pieces drawn lie over one another at the corners that are counted twice. | Soffit double counted | crates/cli/src/look.rs:399 | 200 | SF | Of the soffit priced, {x}: edge length x overhang; pieces overlap at corners counted twice. | nothing |
| No cost line prices any outside trim here, so no piece is drawn. | No trim priced | crates/cli/src/look.rs:403 | 64 | rule | No cost line prices outside trim; no piece drawn. | nothing |
| What carries the building. Every size here is what was typed on a type: nothing in this program sizes a beam, a post or a footing. | Members heading | crates/cli/src/look.rs:419 | 130 | what | What carries the building. Every size is as typed on a type; nothing here sizes a member. | nothing |
| Members whose size is not Known: none. All {} sizes are Known. | Members all Known | crates/cli/src/look.rs:436 | 68 | count | Members not Known: none. All {n} Known. | nothing |
| Members whose size is not Known: {} of {}: to be sized by an engineer before it is built or priced firm. | Members not Known | crates/cli/src/look.rs:438 | 116 | count | Members not Known: {n} of {n}. Engineer to size before building or firm pricing. | nothing |

## crates/cli/src/feel.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {other:?} is not a status a thing can be drawn with; use Known or Assumed | Status bad | crates/cli/src/feel.rs:105 | 72 | value | {x}: use Known or Assumed. | nothing |
| --status is required: say whether what is drawn is Known or Assumed | Status needed | crates/cli/src/feel.rs:106 | 67 | rule | --status needed: Known or Assumed. | nothing |
| --status is not something {cmd} takes: a copy is Assumed, whatever it was copied from | Option not taken | crates/cli/src/feel.rs:114 | 88 | cmd | --status not taken by {cmd}: a copy is Assumed. | nothing |
| a door or a window slides along its wall: say one way, \"5 ft east\" for a wall that runs east and west | Usage | crates/cli/src/feel.rs:127 | 103 | usage | Say one way: "5 ft east" for a wall running east-west. | nothing |
| --to says which wall; say where along it with --offset \"6 ft\" (its middle, from the wall's first end) | Usage | crates/cli/src/feel.rs:132 | 103 | usage | --to names the wall; --offset "6 ft" says where along it. | nothing |
| say how it is moved: --by \"5 ft east\" along its wall, or --offset \"6 ft\" (with --to <wall> for another wall) | Usage | crates/cli/src/feel.rs:133 | 112 | usage | Move: --by "5 ft east" along its wall, or --offset "6 ft". | nothing |
| --by moves it along its wall; --offset says where along a wall its middle is: one of the two | Usage | crates/cli/src/feel.rs:134 | 92 | usage | --by or --offset, not both. | nothing |
| say how tall the walls are: --height \"9 ft\", or --top <the level their top is held to>; one of them | Usage | crates/cli/src/feel.rs:161 | 101 | usage | Say wall height: --height "9 ft", or --top <level>. | nothing |
| say where along the wall its center is: --offset \"5 ft\" from the wall's first end, or --at \"5,0\" a point on the plan; one of them | Usage | crates/cli/src/feel.rs:171 | 133 | usage | Say where along the wall: --offset "5 ft" or --at "5,0". | nothing |
| --by\"4 ft west\", \"3 ft 6 in north and 2 ft east\", or \"3,2\" (feet east, feet north) | Move | crates/cli/src/feel.rs:210 | 88 | rule | "4 ft west", "3 ft 6 in north and 2 ft east", or "3,2". | nothing |
| --by\"90\" (degrees counter-clockwise from east; 90 is a quarter turn)deg--by is a number of degrees, like 90 or -45 | Angle | crates/cli/src/feel.rs:216 | 116 | rule | "90": degrees counter-clockwise from east. | nothing |
| {other} is not tried as it was typed: try takes wall, door, window, run, place, move, turn, copy or repeat, each as that verb takes it | Try verb | crates/cli/src/feel.rs:230 | 135 | other | {x} can't be tried. Try takes wall, door, window, run, place, move, turn, copy, repeat. | nothing |
| find takes a job and the words to find: plumbline find <job> \"lav\" | Usage | crates/cli/src/feel.rs:250 | 68 | usage | Find: <job> "lav". | nothing |
| try takes a verb and what it takes: plumbline try <job> wall <level> <type> --points ... | Usage | crates/cli/src/feel.rs:263 | 88 | usage | Try: <job> wall <level> <type> --points ... | nothing |
| tried {verb}: it would be refused: {why}\nnothing was changed | Try refused | crates/cli/src/feel.rs:289 | 66 | verb, why | Tried {verb}: refused: {why}. Nothing changed. | nothing |
| writing the whole job out: {wrote:.3} s; reading it back: {:.3} s | Timing | crates/cli/src/feel.rs:306 | 66 | write, read | Job written in {x} s; read back in {x} s. | nothing |
| tried {verb} (the reply is the verb's own; the clashes it makes are what `clashes` says once it is made): | Try result | crates/cli/src/feel.rs:357 | 107 | verb | Tried {verb}: | nothing |
| tried {verb}: it would be refused: {why}\nnothing was changed | Try refused | crates/cli/src/feel.rs:366 | 66 | verb, why | Tried {verb}: refused: {why}. Nothing changed. | nothing |

## crates/cli/src/tables_cmd.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| {cmd} takes what, the job's file and the table's file\n{} | Usage | crates/cli/src/tables_cmd.rs:36 | 66 | usage | {cmd}: what, job file, table file. | nothing |
| export {what}: what is written out is prices, assemblies, items, estimate, supplier, subcontractor, pm, ifc, gltf or bcf\n{} | Export kinds | crates/cli/src/tables_cmd.rs:54 | 132 | list | Export: prices, assemblies, items, estimate, supplier, subcontractor, pm, ifc, gltf or bcf. | nothing |
| import {what}: what is brought in is prices, assemblies, items, prior (an estimate made before) or ifc (a model)\n{} | Import kinds | crates/cli/src/tables_cmd.rs:69 | 124 | list | Import: prices, assemblies, items, prior estimate or ifc model. | nothing |
| price-item takes a file, an item's name, a price and then --status and --source: plumbline price-item <file> \"B18\" '$180' --status Assumed --source \"supplier quote\" | Usage | crates/cli/src/tables_cmd.rs:123 | 168 | usage | Price-item: <file> "B18" '$180' --status --source. | nothing |
| price-item does not take {other:?}: it takes --status and --source | Option not taken | crates/cli/src/tables_cmd.rs:132 | 65 | other | Price-item takes --status and --source only. | nothing |
| {other:?} is not a status; use Known, Assumed or Unknown | Status bad | crates/cli/src/tables_cmd.rs:139 | 55 | value | {x}: use Known, Assumed or Unknown. | nothing |
| --status is required: say whether the price is Known, Assumed or Unknown | Status needed | crates/cli/src/tables_cmd.rs:140 | 72 | rule | --status needed: Known, Assumed or Unknown. | nothing |
| none of {} is set in the job yet, so nothing was priced: a price goes on each one set, and one set later takes none | Price: none set | crates/cli/src/tables_cmd.rs:146 | 121 | names | None of {x} is set in the job; nothing priced. A later one takes none. | nothing |
|   {} of {} {} no line of that name and took nothing: {}hashave | Price: lines missing | crates/cli/src/tables_cmd.rs:152 | 86 | counts | {n} of {n} have no line of that name; took nothing: {list}. | nothing |
|   one of {} set later takes no price: run this again then | Price: set later | crates/cli/src/tables_cmd.rs:154 | 63 | rule | One set later takes no price; run again then. | nothing |
| The price list is empty: no line of this job is made of a material or an item, and none has a price.\n | Price list empty | crates/cli/src/tables_cmd.rs:165 | 102 | rule | Price list empty: no line made of a material or item, none priced. | nothing |
| \n? {} made of {}, which the job has no material or item called: priced by none of the rows abovelinesomething it does not say{name:?} | Line made of unknown | crates/cli/src/tables_cmd.rs:199 | 146 | count, names | ? {n} made of {x}, which the job doesn't have: priced by none above. | nothing: states what is left out |
| No prior estimate has been brought into this job: plumbline import prior <file> <estimate.csv> --status Assumed --source \"...\"\n | No prior estimate | crates/cli/src/tables_cmd.rs:212 | 130 | rule; command | No prior estimate. Use import prior <file> <estimate.csv> --status --source. | nothing |
|   LINE BY LINE (each prior line beside every line of this job called the same) | Prior heading | crates/cli/src/tables_cmd.rs:216 | 78 | what | LINE BY LINE (each prior line beside the same-named lines here) | nothing |
|   {}{}  ({} lines of the prior estimate go by this name; they are added together) | Prior lines summed | crates/cli/src/tables_cmd.rs:227 | 99 | count | {n} prior lines go by this name; added together. | nothing |
|       prior:     {prior_qty}{prior_rate}: {prior_amount} | Prior line | crates/cli/src/tables_cmd.rs:228 | 43 | qty, rate, amount | prior: {x} {x}: {$} | nothing |
| the prior line is in {} and this job's in {}: the quantities are not comparedno unit | Prior units differ | crates/cli/src/tables_cmd.rs:262 | 96 | units | Prior in {x}, this job in {x}: quantities not compared. | nothing |
|   this job's cost is {job_cost}; nothing of the prior estimate is in it | Prior not in job | crates/cli/src/tables_cmd.rs:289 | 69 | cost | This job's cost is {$}; nothing of the prior is in it. | nothing |
| kind takes the files to be looked at: plumbline kind <file> [<file> ...] | Usage | crates/cli/src/tables_cmd.rs:298 | 72 | usage | Kind: <file> [<file> ...]. | nothing |
| kind does not take {f}: plumbline kind <file> [<file> ...] | Usage | crates/cli/src/tables_cmd.rs:302 | 63 | usage | Kind doesn't take {f}. | nothing |

## crates/cli/src/show.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| flags:  ~ Assumed    ? Unknown    (no mark) Known        = worked out from other values | Flag legend | crates/cli/src/show.rs:7 | 87 | flags | ~ Assumed  ? Unknown  no mark Known  = worked out | nothing: must keep |
| WARNING: the file's figures did not agree with what is drawn for: {}. The figures above are worked out again from what is drawn. | Figures reworked | crates/cli/src/show.rs:44 | 134 | list | WARNING: file's figures disagreed with the drawing ({list}); worked out again. | nothing: carries flag |
| carries takes a file and, if you like, one level or one wall; {:?} would be ignored | Usage | crates/cli/src/show.rs:88 | 87 | usage | Carries: a file and, if wanted, one level or wall; {x} ignored. | nothing |
| {only} is not a wall or a level of this job that has walls | Not a wall | crates/cli/src/show.rs:99 | 60 | value | {x}: not a wall or level with walls. | nothing |
| Walls whose bearing is not said, with something standing on them: {} in the job | Bearing not said | crates/cli/src/show.rs:121 | 85 | count | Walls with bearing not said and something on them: {n}. | nothing |
| {} planes placed; where they meet and end they make {} eaves, rakes, hips, valleys and ridges (coordinates in feet): | Roof planes | crates/cli/src/show.rs:138 | 128 | count, lines | {n} planes; {n} eaves, rakes, hips, valleys, ridges (feet): | nothing |
| How the planes meet, where it is not a plain ridge, hip or valley: | Roof meets | crates/cli/src/show.rs:157 | 66 | rule | How planes meet, where not a plain ridge, hip or valley: | nothing |
| {typed:?} is not an item of the job; `plumbline items <file>` lists them | Not an item | crates/cli/src/show.rs:196 | 71 | typed | {typed}: not an item. `items <file>` lists them. | nothing |
| The job has no shape of its own: every item is drawn as a box or as one of the program's shapes. `plumbline shape <file> keep \"<item>\" \"<new name>\"` makes one.\n | No shape of its own | crates/cli/src/show.rs:217 | 165 | rule; command | No job shapes; every item is a box or a program shape. `shape keep` makes one. | nothing |
| {name:?} is not a shape the job has or the program draws; `plumbline shape <file>` lists the job's own | Not a shape | crates/cli/src/show.rs:225 | 102 | name | {name}: no such shape. `shape <file>` lists the job's. | nothing |
|   block {}, {}{}: across {} to {}; back {} to {}; up {} to {}{}\n, round; there when {w} | Block line | crates/cli/src/show.rs:232 | 153 | n, form, extents | block {n}, {x}: across {x} to {x}; back {x} to {x}; up {x} to {x} | nothing |
| {item:?} is not an item of the job; `plumbline items <file>` lists them | Not an item | crates/cli/src/show.rs:250 | 71 | item | {item}: not an item. `items <file>` lists them. | nothing |
|   its shape is {} (a drawing: nothing is priced by it, a clash tests the item's box, and a block is neither Known nor Assumed; the sizes above are):\n1 block{} blocks | Shape note | crates/cli/src/show.rs:286 | 178 | shape, what a block is | Shape {x}: a drawing. Nothing priced by it; clash tests the item's box; blocks are neither Known nor Assumed. | nothing |
|   it connects at {} (each is on the item or inside it at its sizes; Assumed unless a person measured it on the thing):\nplace | Connections note | crates/cli/src/show.rs:295 | 131 | where; status | Connects at {x} (on or in the item; Assumed unless measured): | nothing: carries flag |
|     {} [{}]: {kind}, drawn as {drawn}; {} wide, {} deep, {} high; {} placed{priced}{connects} | Item line | crates/cli/src/show.rs:334 | 130 | name, kind, drawn, size, placed, priced | {name} [{x}]: {kind}, drawn as {x}; {x} wide, {x} deep, {x} high; {n} placed | nothing |
| ITEMS: the things that can be placed, by trade ({count})\n | Items heading | crates/cli/src/show.rs:336 | 59 | count | ITEMS by trade ({n}) | nothing |
|   none. Bring in an item library (import items <file> starter), or a maker's sheet (import spec)\n | No items | crates/cli/src/show.rs:338 | 98 | how | None. Import an item library or a maker's sheet. | nothing |
| Where they connect: of the job's {}, {without} have none (`plumbline import connections <file> starter` gives each the program holds a published place for)\nstarter item | Connections missing | crates/cli/src/show.rs:364 | 174 | count, without | Of {n} items, {n} have no connections. `import connections <file> starter` adds published places. | nothing |
|   {}; {} eaves, rakes, hips, valleys and ridges round and between themplane | Roof lines | crates/cli/src/show.rs:370 | 87 | count | {n} eaves, rakes, hips, valleys, ridges. | nothing |
|   gone: {path}{}  (it carried an assembly or cost lines, which went with it) | Cost lines went with | crates/cli/src/show.rs:378 | 84 | rule | Its assembly or cost lines went with it. | nothing |

## crates/cli/src/cad.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| cannot read the sheet's file for {drawing} ({e}): it is kept beside the job | Drawing file unreadable | crates/cli/src/cad.rs:36 | 79 | drawing, error | Can't read {drawing}'s file ({e}); kept beside the job. | nothing |
| the file of {drawing} HAS CHANGED since the drawing was made from it: bring the sheet in again | Drawing file changed | crates/cli/src/cad.rs:38 | 93 | flag | {drawing}'s file CHANGED since the drawing was made. Import again. | nothing: carries flag |
| {drawing} is not a CAD drawing (DXF): only a CAD drawing has layers | Not CAD | crates/cli/src/cad.rs:41 | 66 | drawing | {drawing} isn't a DXF; only DXF has layers. | nothing |
| layerslayers takes the job's file and the drawing: plumbline layers <job> <drawing>layer takes the job's file, the drawing, the layer and on or off: plumbline layer <job> <drawing> \"WALLS\" off | Usage | crates/cli/src/cad.rs:52 | 194 | usage | Layers: <job> <drawing>. | nothing |
| layerslayers takes the job's file and the drawing: plumbline layers <job> <drawing>layer takes the job's file, the drawing, the layer and on or off: plumbline layer <job> <drawing> \"WALLS\" off | Usage | crates/cli/src/cad.rs:52 | 194 | usage | Layer: <job> <drawing> "WALLS" off. | nothing |
| layers takes the job's file and the drawing; {:?} would be ignored | Option ignored | crates/cli/src/cad.rs:57 | 70 | arg | Layers takes a job file and drawing; {x} ignored. | nothing |
|   {} to snap to with these layers (curves count as their straight pieces)straight piecestraight pieces | Snap count | crates/cli/src/cad.rs:65 | 108 | count | {n} to snap to with these layers (curves as straight pieces). | nothing |
| layer takes the job's file, the drawing, the layer and on or off: plumbline layer <job> <drawing> \"WALLS\" off | Usage | crates/cli/src/cad.rs:69 | 111 | usage | Layer: <job> <drawing> "WALLS" off. | nothing |
| {other:?} is not on or off: say whether the layer is to be on or off | On or off | crates/cli/src/cad.rs:74 | 67 | value | {x}: say on or off. | nothing |
| {drawing}: layer {layer} is {}; {} to snap to now ({} before)offstraight piecestraight pieces | Layer set | crates/cli/src/cad.rs:87 | 111 | drawing, layer, state, counts | {drawing}: layer {layer} {state}; {n} to snap to (was {n}). | nothing |
| export dxf takes the job's file and the DXF to write: plumbline export dxf <job> <out.dxf> --level <level> | Usage | crates/cli/src/cad.rs:114 | 106 | usage | Export dxf: <job> <out.dxf> --level <level>. | nothing |
| export dxf wants the level whose plan is written: --level \"First Floor\" | Usage | crates/cli/src/cad.rs:116 | 73 | usage | Export dxf needs --level "First Floor". | nothing |

## crates/cli/src/marks.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
| marks does not take {f}: plumbline marks <a marked-up PDF> [--page <n>] | Usage | crates/cli/src/marks.rs:19 | 76 | usage | Marks: <marked-up PDF> [--page <n>]; {x} not taken. | nothing |
| marks takes one PDF and nothing else: plumbline marks <a marked-up PDF> [--page <n>] | Usage | crates/cli/src/marks.rs:25 | 84 | usage | Marks takes one PDF. | nothing |

## crates/cli/src/found.rs

| message | when | file:line | letters | must carry | proposed | dropped, where found |
|---|---|---|---|---|---|---|
|   nothing is laid from it unless you say --lay --anyway | Find walls: nothing laid | crates/cli/src/found.rs:118 | 55 | rule | Nothing laid unless --lay --anyway. | nothing |
|   the scan holds about {} to the square foot of floor points | Scan density | crates/cli/src/found.rs:130 | 66 | density | Scan holds about {x} per SF of floor. | nothing |
|   the scan holds {} points, more than can be read in good time: it was thinned first, one point in {} kept ({} points), the same points each time; a wall is told as well from them, and an opening to a few inches | Scan thinned | crates/cli/src/found.rs:133 | 229 | count, kept | {n} points: thinned, one in {n} kept ({n}). Walls still told; openings to a few inches. | nothing |
|   the walls of this scan are rough to about {} (the spread of their points about a flat face) | Scan roughness | crates/cli/src/found.rs:136 | 99 | spread | Wall faces rough to about {x}. | nothing |
|   nothing found: without a ceiling a wall cannot be told from a tall cabinet | No ceiling | crates/cli/src/found.rs:155 | 76 | rule | Nothing found: no ceiling, so a wall can't be told from a tall cabinet. | nothing |
| , {doubted} of them in doubt (each is said below, and none is laid unless you say it is a wall) | Walls in doubt | crates/cli/src/found.rs:160 | 94 | count | {n} in doubt (listed below; none laid unless you say wall). | nothing |
|   no wall found: no upright face of 2 ft or more runs from the floor to the ceiling | No wall found | crates/cli/src/found.rs:162 | 83 | rule | No wall found: no upright face of 2 ft or more floor to ceiling. | nothing |
|   walls found: {}, {} of them seen from one side only{in_doubt} (everything found is Assumed: it is a guess from points, to be checked) | Walls found | crates/cli/src/found.rs:164 | 145 | count, one-sided, doubt | Walls found: {n}, {n} seen from one side{doubt}. All Assumed: guessed from points; check. | nothing: carries flag |
| seen from one side (its thickness is not in the scan) | One side only | crates/cli/src/found.rs:168 | 53 | rule | seen from one side (no thickness in scan) | nothing |
| , {} high (the ceiling over it was not read, for too few points: the middle of the house's ceiling) | Ceiling not read | crates/cli/src/found.rs:171 | 105 | height | {x} high (ceiling over it unread, too few points; house's middle ceiling) | nothing |
|     wall {}: from {} to {}, {} long, {how}{high} | Wall line | crates/cli/src/found.rs:175 | 77 | n, from, to, length | wall {n}: {x} to {x}, {x} long, {how}{high} | nothing |
|       bowed {} over {}: the scan's face is not flat; the wall is laid straight (Assumed, like the rest) | Wall bowed | crates/cli/src/found.rs:178 | 115 | amount, over | bowed {x} over {x}: face not flat; laid straight (Assumed). | nothing |
|       {} of this wall were joined into one: faces within a wall's thickness of one another, alongside and facing the same way (a wall scanned in passes)facefaces | Faces joined | crates/cli/src/found.rs:181 | 167 | count | {n} faces joined into one wall (scanned in passes). | nothing |
|       {why}: it is not laid unless you say it is a wall (--take {}) | Wall in doubt | crates/cli/src/found.rs:184 | 76 | why, n | {why}: not laid unless you say --take {n}. | nothing |
|       window: {} to {} from its {end} end, {} wide, sill {}, head {} | Window found | crates/cli/src/found.rs:188 | 101 | from, to, end, width, sill, head | window: {x} to {x} from {end} end, {x} wide, sill {x}, head {x} | nothing |
|       doorway: {} to {} from its {end} end, {} wide, head {} | Doorway found | crates/cli/src/found.rs:190 | 87 | from, to, end, width, head | doorway: {x} to {x} from {end} end, {x} wide, head {x} | nothing |
|       not seen for {} ({} to {} from its {end} end) behind what stands at it: taken as wall, to be checked | Opening hidden | crates/cli/src/found.rs:194 | 127 | length, from, to | not seen for {x} ({x} to {x} from {end} end) behind something: taken as wall; check. | nothing: carries flag |
|   the walls found close: every end meets another wall | Walls close | crates/cli/src/found.rs:205 | 53 | rule | Walls close: every end meets another. | nothing |
|   the walls found do not close: {} meet{} nothing, so the room is open there as far as the scan shows (a wall may be hidden, or missing):endends | Walls don't close | crates/cli/src/found.rs:207 | 156 | count | Walls don't close: {n} meet nothing; room open there as far as the scan shows (a wall hidden or missing): | nothing |
|       the stretch from {} to {} lies there ({}): leaving it out leaves the rooms either side open to one another; if it is a wall, it is for you to say so | Gap | crates/cli/src/found.rs:220 | 172 | from, to, where | Stretch {x} to {x} at {x}: leaving it out opens the rooms; say if it is a wall. | nothing |
|   a doorway is a clear opening from the floor: the scan cannot tell a door from an open doorway, and each is laid as a door | Doorways | crates/cli/src/found.rs:226 | 123 | rule | A doorway is a clear opening from the floor. Scan can't tell a door from a doorway; each laid as a door. | nothing |
|   squared: {} of {} wall faces were within 1 degree of the scan's two main directions ({:.1} and {:.1} degrees from east) and were taken as square to them; the house is laid as the scan lies, not turned to the page | Squared | crates/cli/src/found.rs:229 | 232 | count, total, angles | Squared: {n} of {n} wall faces within 1 degree of the scan's main directions ({x}, {x} from east); house laid as scanned. | nothing |
|   stood short of the ceiling, and not walls: {} (cabinets, furniture); the tallest is {}thingthings | Short of ceiling | crates/cli/src/found.rs:234 | 111 | count, tallest | Short of the ceiling, not walls: {n} (cabinets, furniture); tallest {x}. | nothing |
| the job has no drawing yet: bring a sheet in with plumbline drawingthe job's drawings are: {}{n:?} ({p}) | No drawing | crates/cli/src/found.rs:253 | 118 | rule | Job has no drawing. Import a sheet first. | nothing |
| {second:?} is no drawing of this job and no scan is on hand by that name; {listed} | No such drawing | crates/cli/src/found.rs:254 | 80 | name, list | {x}: no such drawing and no scan by that name; {list}. | nothing |
| find-walls takes the job's file, a scan (a PLY, LAS, LAZ or E57 point cloud) and --level <level>: plumbline find-walls <file> <scan.ply> --level <level> [--units m/ft] [--up z/y] [--by-ceiling] [--lay [--outside \"<wall type>\"] [--take <n>] [--anyway]] | Find walls usage | crates/cli/src/found.rs:258 | 253 | usage | Find-walls: <file> <scan> --level <level> [--units] [--up] [--lay]. | nothing |
| --take needs the number of a wall found after it | Usage | crates/cli/src/found.rs:265 | 48 | usage | --take needs the wall's number. | nothing |
| --anyway says to lay what is found though it is not likely a house: it goes with --lay | Option goes with | crates/cli/src/found.rs:289 | 86 | rule | --anyway goes with --lay. | nothing |
| --outside says what the walls seen from one side are laid as: it goes with --lay | Option goes with | crates/cli/src/found.rs:292 | 80 | rule | --outside goes with --lay. | nothing |
| --take says a wall found is a wall, to be laid with the rest: it goes with --lay | Option goes with | crates/cli/src/found.rs:295 | 80 | rule | --take goes with --lay. | nothing |
| --levelsay which level the scan is of: --level <level> | Usage | crates/cli/src/found.rs:297 | 54 | usage | Say the level: --level <level>. | nothing |
| read as {}{}metersfeet, with the file's other direction taken as up (--up y) | Up axis | crates/cli/src/found.rs:323 | 88 | rule | File's other direction taken as up (--up y). | nothing |
| the level {level_name} is {} high ({status}, {source}) and the scan reads {} from floor to ceiling, {} {}: the walls are laid as high as the scan reads, Assumed, from the scan, and the level's height is not changed; measure it to tell which is rightmoreless | Level height differs | crates/cli/src/found.rs:340 | 277 | level, height, status, source, scan | Level {x} is {x} high ({status}, {source}); scan reads {x}. Walls laid at the scan's height, Assumed; level unchanged. Measure to settle. | nothing: carries flag |
|   nothing is laid: say --lay to lay these walls, doors and windows on {level} | Nothing laid | crates/cli/src/found.rs:354 | 78 | level | Nothing laid. Say --lay to lay on {level}. | nothing |
|   the {} seen from one side {} laid only as a wall type you name for them (--outside \"<wall type>\"): the scan does not say how thick {} {}wallwallsaretheyare | One-sided walls | crates/cli/src/found.rs:357 | 183 | count | {n} seen from one side laid only as the wall type you name (--outside); thickness not in the scan. | nothing |
| nothing is laid: {why}. If it is the house, say --lay --anyway | Nothing laid | crates/cli/src/found.rs:366 | 65 | why | Nothing laid: {why}. If it is the house, say --lay --anyway. | nothing |
| --take {t:?}: a wall found is named by its number, as \"wall 4\" says it | Take number | crates/cli/src/found.rs:378 | 75 | value | --take {x}: name a wall by its number, like "wall 4". | nothing |
| the scan lies {east} east and {north} north of zero; it is laid where its sheet on {level_name} lies | Scan off zero | crates/cli/src/found.rs:397 | 99 | east, north, level | Scan lies {x} east, {x} north of zero; laid where its sheet on {level} lies. | nothing |
| the scan lies {east} east and {north} north of zero and has no sheet on {level_name} to lay it by: it is laid with its own southwest corner at zero | Scan off zero | crates/cli/src/found.rs:403 | 146 | east, north, level | Scan lies {x} east, {x} north of zero, no sheet on {level}; laid with its southwest corner at zero. | nothing |
|   laid on {level}: {}, {}, {}, each Assumed, source \"found in scan {called}\"; none is Knownwallwallsdoordoorswindowwindows | Walls laid | crates/cli/src/found.rs:423 | 143 | level, counts, source | Laid on {level}: {x}, {x}, {x}, Assumed, "found in scan {x}". None Known. | nothing: carries flag |
|   not laid: wall {} of what was found: {said} | Wall not laid | crates/cli/src/found.rs:433 | 53 | n, why | Not laid: wall {n}: {why}. | nothing |
|     made for them, Assumed, from the scan: the type {name:?} | Wall type made | crates/cli/src/found.rs:441 | 60 | name | Made for them, Assumed: type {name}. | nothing: carries flag |
|     not seen for {} behind what stands at it: laid as wall, not as an opening, to be checked | Opening hidden | crates/cli/src/found.rs:448 | 98 | length | Not seen for {x} behind something: laid as wall, not opening; check. | nothing |
|   not laid: wall {} of what was found, {}: say --take {} with --lay if it is a wall | Wall not laid | crates/cli/src/found.rs:456 | 101 | n, why | Not laid: wall {n}, {why}. Say --take {n} with --lay if it is a wall. | nothing |
|   not laid: {} seen from one side only, since the scan does not give how thick they are; say which wall type they are with --outside \"<wall type>\" and lay againwallwalls | One-sided not laid | crates/cli/src/found.rs:459 | 177 | count | Not laid: {n} seen from one side; thickness not in scan. Say --outside "<wall type>" and lay again. | nothing |
| find-walls on a drawing: plumbline find-walls <file> <drawing> [--plan <n>] [--within \"x,y\" \"x,y\"] [--dimensions] [--scale-by <n>] [--lay [--take <n>] [--doors \"<head>\"] [--windows \"<sill>\" \"<head>\"]] | Find walls usage (drawing) | crates/cli/src/found.rs:475 | 210 | usage | Find-walls on a drawing: <file> <drawing> [--plan] [--within] [--lay]. | nothing |
| sheet {sheet:?}: {} straight lines read, at {scale} | Sheet lines | crates/cli/src/found.rs:500 | 57 | sheet, count, scale | Sheet {x}: {n} straight lines, at {scale}. | nothing |
|   not read: {} on the page: nothing was read from {} for walls, so a wall drawn in {} is not found, and what is found here is of the drawn lines alonepicturepicturesthemthem | Not read | crates/cli/src/found.rs:506 | 191 | count; why | Not read: {n} on the page. Nothing read from {x} for walls; only drawn lines. | nothing: states what is left out |
|   looked at inside the box from {} to {} only: {} outside it {} left outlinelinesare | Box looked at | crates/cli/src/found.rs:510 | 108 | from, to, count | Looked at inside the box {x} to {x}: {n} outside left out. | nothing: states what is left out |
|   the box cuts {}: {}. A line that crosses the box's edge is left out whole, so {} not found, or {} found short: widen the box to take {} inwallwallsit isthey areit isthey arethem | Box cuts lines | crates/cli/src/found.rs:514 | 209 | count; why | Box cuts {n}: crossing lines left out whole, so walls may be missed or short. Widen the box. | nothing: states what is left out |
| : {} of the sheet's other drawings ({} of wall) {} left outwallwallsare | Other drawings left out | crates/cli/src/found.rs:518 | 89 | count, length | {n} of the sheet's other drawings ({x} of wall) left out. | nothing: states what is left out |
|   taking drawing {n} of the sheet's {all}{left} | Drawing taken | crates/cli/src/found.rs:519 | 57 | n, all | Taking drawing {n} of {n}. | nothing |
|   much of this sheet is in doubt: {} of wall lies outside its largest drawing ({}), at least half of it, and which is the plan is not told | Plan in doubt | crates/cli/src/found.rs:522 | 150 | length, largest | Much in doubt: {x} of wall outside the largest drawing ({x}), at least half; which is the plan unknown. | nothing |
|   {} drawings on this sheet: {} of wall: nothing is laid until you say which is the plan (--plan <1 to {}>), or bound the plan (--within \"x,y\" \"x,y\", two corners in feet on the plan, as the places below are said); a roof plan's lines are not walls, and this is how you say so | Several drawings | crates/cli/src/found.rs:527 | 297 | count, length | {n} drawings, {x} of wall. Nothing laid until you say the plan (--plan, or --within). A roof plan's lines aren't walls. | nothing |
|   the sheet has {} drawings: {} of wall; only the one named is looked at | Several drawings | crates/cli/src/found.rs:529 | 84 | count, length | {n} drawings, {x} of wall; only the one named is looked at. | nothing |
|     drawing {}: {}, about {} of wall{doubt}, from {} to {}wallwalls | Drawing line | crates/cli/src/found.rs:533 | 98 | n, kind, length, from, to | drawing {n}: {x}, about {x} of wall{doubt}, {x} to {x} | nothing |
|   no wall found: walls here are drawn as single lines: a thickness cannot be read from one line, so no two lines make a wall (see below) | No wall found | crates/cli/src/found.rs:540 | 136 | rule | No wall found: walls are single lines; thickness can't be read from one line. | nothing |
|   no wall found: the lines that run side by side are evenly spaced in sets of three or more (see below), and those are not taken as walls: treads, boards, siding, or a wall with a line down its middle | No wall found | crates/cli/src/found.rs:542 | 200 | rule | No wall found: lines side by side are in sets of three or more (treads, boards, siding, or a middle line). | nothing |
|   no wall found: no two lines 3 in to 14 in apart run side by side for 2 ft or more | No wall found | crates/cli/src/found.rs:544 | 83 | rule | No wall found: no two lines 3 to 14 in apart for 2 ft or more. | nothing |
|   walls found: {}{in_doubt} (everything found is Assumed: a drawn thickness is the drafter's, not the wall's, and a plan's lines are checked on site) | Walls found | crates/cli/src/found.rs:547 | 153 | count, doubt | Walls found: {n}{doubt}. All Assumed: drawn thickness is the drafter's; check on site. | nothing: carries flag |
|     wall {}: from {} to {}, {} long, {} thick{layers} | Wall line | crates/cli/src/found.rs:551 | 83 | n, from, to, length, thick | wall {n}: {x} to {x}, {x} long, {x} thick{layers} | nothing |
|       found once: {} pairs of lines lay over this one wall and were joined into it | Wall found once | crates/cli/src/found.rs:559 | 88 | count | found once: {n} pairs of lines joined into one wall. | nothing |
|       in doubt, at {}: {why}: it is not laid unless you say it is a wall (--take {}) | Wall in doubt | crates/cli/src/found.rs:562 | 99 | where, why, n | in doubt at {x}: {why}. Not laid unless --take {n}. | nothing |
|       {what}: {} to {} from its {end} end, {} wide | Opening | crates/cli/src/found.rs:566 | 73 | what, from, to, end, width | {what}: {x} to {x} from {end} end, {x} wide | nothing |
|   the walls found close: every end meets another wall{} | Walls close | crates/cli/src/found.rs:571 | 61 | rule | Walls close: every end meets another. | nothing |
|  (of the lines read: nothing was read from the picture) | Nothing read from the picture | crates/cli/src/found.rs:571 | 55 | rule | (of the lines read: nothing from the picture) | nothing |
|   the walls found do not close: {} meet{} nothing, so the room is open there as far as the sheet shows (a wall may be left off the sheet, or drawn with lines that were not told as a wall):endends | Walls don't close | crates/cli/src/found.rs:574 | 207 | count | Walls don't close: {n} meet nothing; room open there as far as the sheet shows: | nothing |
|   the walls found cannot be said to close: {} run{} to the edge of what the page shows, where the lines are cut off (a cover over part of the sheet, or the page's own edge), and a wall may go on beyond {}:endendsthem | Walls can't close | crates/cli/src/found.rs:585 | 234 | count | Can't say walls close: {n} run to the edge of what shows (a cover, or the page edge); a wall may go on. | nothing |
|   a plan gives no head or sill: {} found; a window is told by lines across it inside the wall, and a window drawn with one line reads as a dooropening wasopenings were | No head or sill | crates/cli/src/found.rs:595 | 173 | count | Plan gives no head or sill: {n} found. A window drawn with one line reads as a door. | nothing |
| {} (dimension lines, with their ticks and extension lines)linelines | Left out: dimensions | crates/cli/src/found.rs:601 | 73 | count | {n} dimension lines (ticks, extension lines) | nothing: states what is left out |
| {} inside {} (a title block, a key, a schedule or a detail, or a house or room drawn with one line for each wall, from which a thickness cannot be read: {})linelinesboxboxes | Left out: inside | crates/cli/src/found.rs:608 | 191 | count, where | {n} inside {x} (title block, key, schedule, detail, or single-line room) | nothing: states what is left out |
| {} (hidden or overhead, a property line, a wall to be demolished: a wall's lines are solid)dashed linedashed lines | Left out: hidden | crates/cli/src/found.rs:611 | 120 | count | {n} hidden, overhead, property line or demolished: a wall's lines are solid. | nothing: states what is left out |
| an outline of {pieces} single lines end to end, near {}: walls here are drawn as single lines, and a thickness cannot be read from one line (trace them by eye) | Left out: single lines | crates/cli/src/found.rs:614 | 165 | pieces, near | Outline of {n} single lines near {x}: walls are single lines; thickness can't be read. Trace by eye. | nothing: states what is left out |
| 1 set of {} evenly spaced lines, {} apart, near {} (treads, siding, boards: a wall drawn with a line down its middle reads so too) | Left out: sets | crates/cli/src/found.rs:617 | 148 | count, apart, near | 1 set of {n} evenly spaced lines, {x} apart, near {x} (treads, siding, boards, or a middle line) | nothing: states what is left out |
| {} with no line beside them (a room line, a grid line, a lone edge, the lines of a north arrow)linelines | Left out: lone lines | crates/cli/src/found.rs:620 | 110 | count | {n} with no line beside them (room line, grid line, edge, north arrow) | nothing: states what is left out |
| {} (a window's or a door's mark, or any small closed shape of straight pieces: no wall and no opening is read from it)tagtags | Left out: small shapes | crates/cli/src/found.rs:623 | 131 | count | {n} small closed shapes (window or door marks). | nothing: states what is left out |
| {} too short to be a wall's (lettering, hatching, ticks, a door's swing drawn in pieces)linelines | Left out: short | crates/cli/src/found.rs:626 | 103 | count | {n} too short for a wall (lettering, hatching, ticks, door swing) | nothing: states what is left out |
| {} of two lines side by side under 2 ft long (a pier between openings, a stub)stretchstretches | Left out: stubs | crates/cli/src/found.rs:629 | 100 | count | {n} pairs under 2 ft (pier, stub) | nothing: states what is left out |
| {} across a wall too near another to end it (hatching across a wall, or a wall's end under 2 ft from another)linelines | Left out: across a wall | crates/cli/src/found.rs:632 | 124 | count | {n} across a wall too near another (hatching, or a wall end under 2 ft from another) | nothing: states what is left out |
|   nothing else of the lines read was left out (nothing was read from the picture) | Nothing else left out | crates/cli/src/found.rs:636 | 81 | rule | Nothing else left out (nothing read from the picture). | nothing |
|   {} dashed lines {} apart and {} long, at {}: something overhead or hidden (a beam, a soffit, cabinets above), or, on a plan of a renovation, a wall to be demolished; a wall's lines are solid, so it is not taken as a wall and not laid (trace it by eye if it is one) | Dashed lines | crates/cli/src/found.rs:648 | 290 | count, apart, long, where | {n} dashed lines {x} apart, {x} long, at {x}: overhead, hidden, or demolished. Not a wall; trace by eye if it is. | nothing: states what is left out |
|   {} found once: {} of lines that lay over {} (a face drawn twice, a fixture's lines beside one another) were joined, so each is one wall and is counted oncewall waswalls werepairpairsthem | Found once | crates/cli/src/found.rs:653 | 206 | count | {n} found once: lines that lay over each other joined; one wall each. | nothing |
|   {} drawn with several lines, the lines of {} layers: {} taken as one wall, its two outermost lines its faces and its thickness the drawn thickness over all of themwall iswalls areitstheirit iseach is | Several lines | crates/cli/src/found.rs:657 | 219 | count, layers | {n} drawn with several lines ({x} layers): one wall; outer lines are its faces. | nothing |
|   a line {} long, drawn in {pieces} short straight pieces end to end, near {} (a curved wall, a bay, a door's swing): the curve is not followed and no wall is found in it | Curve | crates/cli/src/found.rs:660 | 182 | length, pieces, near | Line {x} long in {n} short pieces near {x} (curved wall, bay, door swing). Curve not followed; no wall found. | nothing: states what is left out |
|   {} in the two lines of a wall narrower than an opening were taken as the wall going on (another wall crossing it)breakbreaks | Narrow gaps | crates/cli/src/found.rs:663 | 132 | count | {n} in a wall's two lines narrower than an opening taken as the wall going on (another wall crossing). | nothing |
| cannot read the sheet's file for {name} ({e}): it is kept beside the job | Sheet file unreadable | crates/cli/src/found.rs:695 | 79 | name, error | Can't read the file of {name} ({e}); kept beside the job. | nothing |
| the file of {name} HAS CHANGED since the drawing was made from it: what is found on it may no longer be what was scaled. Bring the sheet in again | Sheet file changed | crates/cli/src/found.rs:697 | 147 | name | The file of {name} CHANGED since the drawing was made: figures may be off. Import again. | nothing: carries flag |
| the page of {name} is not the size this drawing was made at: nothing is found on it | Page size differs | crates/cli/src/found.rs:701 | 85 | name | Page of {name} isn't the size the drawing was made at: nothing found. | nothing |
| {:.0} across and {:.0} up the sheet, in points from its lower left corner | Page place | crates/cli/src/found.rs:730 | 79 | across, up | {x} across, {x} up the sheet (points from lower left) | nothing |
| no dimension string on this sheet: it holds {} as words and none is a dimension written in feet and inches with a dimension line beside it, so its dimensions may be drawn as shapes and not words: a dimension is then typed by whoever reads it (plumbline calibrate)stringstrings | No dimension string | crates/cli/src/found.rs:732 | 282 | count | No dimension string: {n} words, none a dimension with a line. Type it; use calibrate. | nothing |
| the sheet's own dimension strings, {} read from its words (the longest first; each is the figure written by a dimension line, taken between that line's ticks): | Dimension strings | crates/cli/src/found.rs:734 | 165 | count | Sheet's dimension strings: {n}, longest first. | nothing |
|   string {}: {} at {}, its line {} of paper long ({} points): {}{mark} | String | crates/cli/src/found.rs:739 | 108 | n, text, at, length | string {n}: {x} at {x}, line {x} long ({x} points): {x} | nothing |
|   {} of the {} agree: {}; say --scale-by <n> to scale the sheet by one of them (Assumed, its source the string) | Strings agree | crates/cli/src/found.rs:743 | 129 | counts, values | {n} of {n} agree: {x}. --scale-by <n> scales the sheet by one (Assumed, source the string). | nothing |
|   1 dimension string: nothing else on the sheet to check it against. It gives {}; say --scale-by 1 to scale the sheet by it (Assumed, its source the string), and check it against the sheet | One string | crates/cli/src/found.rs:746 | 194 | value | 1 string, {x}; nothing to check it. --scale-by 1 scales by it (Assumed). Check it. | nothing |
|   the strings do not agree with one another and nothing says which is right, so no scale is offered (a string is never used unasked); check each against the sheet | Strings disagree | crates/cli/src/found.rs:749 | 162 | rule | Strings disagree; no scale offered. Check each against the sheet. | nothing |
|   string {n}, {}, does not agree with the others: its line measures {} at the scale they give | String disagrees | crates/cli/src/found.rs:754 | 110 | n, text, value | string {n}, {x}, disagrees; its line measures {x} at their scale. | nothing |
|   the sheet's scale now, {}, is not the one its strings give, {} | Scale differs | crates/cli/src/found.rs:758 | 76 | now, strings | Sheet scale {x} isn't the strings' {x}. | nothing |
|   the sheet's scale now, {}, is the one its strings give | Scale same | crates/cli/src/found.rs:760 | 62 | now | Sheet scale {x} is the strings'. | nothing |
|   {text} at {} reads as a dimension and has no dimension line beside it: not used | Dimension no line | crates/cli/src/found.rs:765 | 89 | text, place | {text} at {x} reads as a dimension, no line beside it: not used. | nothing |
| --plan needs the number of a drawing after it: --plan 1 | Usage | crates/cli/src/found.rs:798 | 55 | usage | --plan needs a drawing number: --plan 1. | nothing |
| --plan {v:?}: a drawing is named by its number, as \"drawing 1\" says it | Usage | crates/cli/src/found.rs:799 | 75 | value | --plan {x}: name a drawing by number. | nothing |
| --scale-by needs the number of a dimension string after it: --scale-by 1 | Usage | crates/cli/src/found.rs:806 | 72 | usage | --scale-by needs a string number: --scale-by 1. | nothing |
| --scale-by {v:?}: a dimension string is named by its number, as \"string 1\" says it | Usage | crates/cli/src/found.rs:807 | 87 | value | --scale-by {x}: name a string by number. | nothing |
| --within needs two corners of the plan after it, in feet on the plan: --within \"0,0\" \"32,22\" | Usage | crates/cli/src/found.rs:815 | 96 | usage | --within needs two corners in feet: --within "0,0" "32,22". | nothing |
| --take needs the number of a wall found after it | Usage | crates/cli/src/found.rs:827 | 48 | usage | --take needs the wall's number. | nothing |
| --take {t:?}: a wall found is named by its number, as \"wall 4\" says it | Usage | crates/cli/src/found.rs:830 | 75 | value | --take {x}: name a wall by number, like "wall 4". | nothing |
| --doors needs the head of a door after it: --doors \"6 ft 8 in\" | Usage | crates/cli/src/found.rs:839 | 64 | usage | --doors needs a head: --doors "6 ft 8 in". | nothing |
| --windows needs the sill and then the head of a window after it: --windows \"3 ft\" \"6 ft 8 in\" | Usage | crates/cli/src/found.rs:848 | 97 | usage | --windows needs sill, then head: --windows "3 ft" "6 ft 8 in". | nothing |
| find-walls on a drawing does not take {f}\n{} | Option not taken | crates/cli/src/found.rs:852 | 56 | f | Find-walls on a drawing doesn't take {f}. | nothing |
| find-walls on a drawing does not take {other:?}\n{} | Option not taken | crates/cli/src/found.rs:853 | 56 | other | Find-walls on a drawing doesn't take {other}. | nothing |
| --anyway says a scale that is Known may be replaced by the string: it goes with --scale-by | Option goes with | crates/cli/src/found.rs:858 | 90 | rule | --anyway goes with --scale-by. | nothing |
| --take, --doors and --windows say what is laid: they go with --lay | Option goes with | crates/cli/src/found.rs:861 | 66 | rule | --take, --doors, --windows go with --lay. | nothing |
| --doors: a door's head is above the floor, and {} is not | Door head | crates/cli/src/found.rs:866 | 62 | value | --doors: head must be above the floor; {x} is not. | nothing |
| --windows: a window's sill is at the floor or above it, and {} is below it | Window sill | crates/cli/src/found.rs:871 | 80 | value | --windows: sill at or above the floor; {x} is below. | nothing |
| --windows: a window's head is above the floor, and {} is not | Window head | crates/cli/src/found.rs:874 | 66 | value | --windows: head above the floor; {x} is not. | nothing |
| --scale-by {n}: {} read on this sheet, numbered 1 to {}{}dimension string wasdimension strings were (none: a dimension is typed by whoever reads it, and the sheet is scaled with calibrate) | String chosen | crates/cli/src/found.rs:893 | 211 | n, count | --scale-by {n}: {n} strings on this sheet. | nothing |
| the scale of {name} is {words}, {status:?}, from {source}: string {n}, {}, would make it {}. A Known scale is not replaced by a string read off the sheet unless you say so: add --anyway to take the string (it is then Assumed) | Known scale kept | crates/cli/src/found.rs:902 | 243 | name, words, status, source, string | Scale of {name} is {x} ({status}, {source}); string {n}, {x}, would make it {x}. Known isn't replaced unasked; --anyway takes it (Assumed). | nothing: carries flag |
| the sheet's own dimension {} (string {n} of the {} read on it), by the line it stands by | Dimension by line | crates/cli/src/found.rs:905 | 105 | dimension, n, count | Sheet's own dimension {x} (string {n} of {n}), by its line. | nothing |
|   scaled by string {n}, {}: {scale_now}, Assumed, its source the string; the job was written with it (nothing else is changed) | Scaled by string | crates/cli/src/found.rs:911 | 134 | n, text, scale | Scaled by string {n}, {x}: {x}, Assumed, source the string. Job written; nothing else changed. | nothing: carries flag |
|   it replaces the scale the sheet had, {words} ({status:?}, from {source}): the scale now is {scale_now}, Assumed | Scale replaced | crates/cli/src/found.rs:913 | 109 | words, status, source, now | Replaces {x} ({status}, {source}); scale now {x}, Assumed. | nothing: carries flag |
|   caution: 1 dimension string: nothing else on the sheet to check it against | Caution one string | crates/cli/src/found.rs:916 | 76 | rule | Caution: 1 string; nothing to check it. | nothing |
|   caution: string {n} does not agree with the others, and they give a different scale: check it on the sheet before the walls are trusted | Caution disagree | crates/cli/src/found.rs:919 | 142 | n | Caution: string {n} disagrees with the others and they give another scale. Check on the sheet before trusting walls. | nothing |
|   NOT MOVED: {} traced over it or laid from its sheet at the scale it had before: {}. Each is where that scale put it: check it against the sheet, or remove it and trace or lay it againthing wasthings were | Not moved | crates/cli/src/found.rs:925 | 217 | count, list | NOT MOVED: {n} traced or laid at the old scale: {list}. Check against the sheet, or remove and redo. | nothing: carries flag |
| {name} has no scale yet: nothing is found on a sheet that is not scaled. Scale it from one dimension first (plumbline calibrate <file> {drawing} --from \"x,y\" --to \"x,y\" --distance \"30 ft\"), or from the sheet's own dimension strings where it holds them as words (plumbline find-walls <file> {drawing} --dimensions, then --scale-by <n>) | No scale | crates/cli/src/found.rs:936 | 340 | name; commands | {name} has no scale. Scale it first: calibrate <file> {x} --from --to --distance, or from its dimension strings. | nothing |
| sheet {name:?}: it has no drawn lines of its own, so there are none to find walls in | No lines | crates/cli/src/found.rs:946 | 84 | name | Sheet {name} has no drawn lines; none to find walls in. | nothing |
| \n  nothing found: trace it by eye, or, if it is a scan of the building itself, find-walls takes a scan (a PLY point cloud)\n | Nothing found | crates/cli/src/found.rs:950 | 125 | rule | Nothing found: trace by eye, or find-walls on a scan (PLY). | nothing |
|   not read: the words and figures on the page are drawn and not read: a dimension is typed by whoever reads it\n | Words not read | crates/cli/src/found.rs:967 | 112 | rule | Not read: words and figures on the page are drawn; type each dimension. | nothing: states what is left out |
|   the sheet's own dimensions: {} read from its words; say --dimensions to list them, and --scale-by <n> to scale the sheet by one (the other words and figures on the page are not read)\ndimension string isdimension strings are | Strings available | crates/cli/src/found.rs:971 | 232 | count | Sheet's dimensions: {n} read. --dimensions lists them; --scale-by <n> scales by one. | nothing |
| the sheet has not been lined up with the job: its lower left corner is taken as {}, {}, so these places are measured from that corner of the page and not from the job's own origin (line it up first with plumbline lineup, or they are not where the job's walls are)0' 0\"0' 0\" | Sheet not lined up | crates/cli/src/found.rs:978 | 287 | x, y | Sheet not lined up: lower left taken as {x}, {y}; places are from the page corner, not the job's origin. Use lineup first. | nothing |
|   nothing is laid, and none can be until you say which drawing is the plan (--plan <1 to {}>, or --within) | Nothing laid | crates/cli/src/found.rs:984 | 112 | rule | Nothing laid; say which drawing is the plan (--plan, or --within). | nothing |
|   nothing is laid: say --lay to lay these walls on {level_name} | Nothing laid | crates/cli/src/found.rs:986 | 59 | level | Nothing laid: say --lay to lay on {level}. | nothing |
|   a door is laid with --doors \"<head>\" and a window with --windows \"<sill>\" \"<head>\"; where they are not said, the walls are laid whole across the {}openingopenings | Doors and windows | crates/cli/src/found.rs:989 | 176 | rule | Doors with --doors "<head>", windows with --windows "<sill>" "<head>". Else walls laid whole across. | nothing |
| nothing is laid: {} drawings on this sheet, and a roof plan's lines are not walls. Say which is the plan: --plan <1 to {}> (they are listed above), or bound the plan with --within \"x,y\" \"x,y\" | Nothing laid | crates/cli/src/found.rs:998 | 207 | count | Nothing laid: {n} drawings; a roof plan's lines aren't walls. Say the plan: --plan or --within. | nothing |
| {level_name} has no height: say how high it is before laying walls on it | Level no height | crates/cli/src/found.rs:1005 | 68 | level | {level} has no height. Say how high first. | nothing |
|   laid at the places said above, because {why} | Laid at places said | crates/cli/src/found.rs:1045 | 49 | why | Laid at the places said above, because {why}. | nothing |
|   laid on {level_name}: {}, {}, {}, each Assumed, source \"{source}\"{}; none is Knownwallwallsdoordoorswindowwindows (the doors' and windows' heights: \"said when the walls were found\") | Walls laid | crates/cli/src/found.rs:1047 | 207 | level, counts, source | Laid on {level}: {x}, {x}, {x}, Assumed, source "{x}". None Known. | nothing: carries flag |
|   laid on {level_name}: {}, {}, {}, each Assumed, source \"{source}\"{}; none is Knownwallwallsdoordoorswindowwindows (the doors' and windows' heights: \"said when the walls were found\") | Door heights | crates/cli/src/found.rs:1047 | 207 | rule | (door and window heights: said when found) | nothing |
|     made for them, Assumed: the type {name:?} | Wall type made | crates/cli/src/found.rs:1052 | 45 | name | Made for them, Assumed: type {name}. | nothing: carries flag |
|   the walls stand across {} and are priced as if solid until the openings are set (say --doors \"<head>\" and --windows \"<sill>\" \"<head>\" when laying)openingopenings | Walls priced solid | crates/cli/src/found.rs:1061 | 175 | rule | Walls priced as solid until openings are set (--doors, --windows when laying). | nothing: states what is left out |
|   not laid: wall {} of what was found, in doubt: say --take {} with --lay if it is a wall | Wall not laid | crates/cli/src/found.rs:1067 | 101 | n | Not laid: wall {n}, in doubt. Say --take {n} with --lay if it is a wall. | nothing |

## The fifty longest messages

| # | letters | file:line | message (cut) | proposed |
|---|---|---|---|---|
| 1 | 414 | crates/app/src/panels.rs:1251 | Price itCost lines are on, with no price yet. On the sheet's Estimate tab click a line's unit cost and type i… | Lines have no price. Type unit costs on the Estimate tab. |
| 2 | 414 | crates/app/src/panels.rs:1251 | Price itCost lines are on, with no price yet. On the sheet's Estimate tab click a line's unit cost and type i… | Import starter assemblies, then Assembly on a wall or roof. |
| 3 | 390 | crates/world/src/job.rs:629 | {field:?} is not a field that can be set on {path}; an element takes pitch, height, eave_height, assembly, wb… | {field}: not settable on {path}. |
| 4 | 372 | crates/world/src/building/room_figures.rs:441 | for the rooms NEC 210.52(A) covers (kitchen, family room, dining room, living room, sunroom, parlor, library,… | NEC 210.52(A) rooms. Bath, hall, foyer, kitchen counters have their own rules; not worked. |
| 5 | 340 | crates/cli/src/found.rs:936 | {name} has no scale yet: nothing is found on a sheet that is not scaled. Scale it from one dimension first (p… | {name} has no scale. Scale it first: calibrate <file> {x} --from --to --distance, or from its dimension strings. |
| 6 | 340 | crates/cli/src/main.rs:926 | {} does not fit how this material is bought and what is made of it is measured in: with it, {} that {} to a f… | {x} doesn't fit how this is bought: {n} lines would come to no figure: {list}. Set an order factor (1.25 lb/SF, 32 SF/sheet). |
| 7 | 335 | crates/app/src/panels.rs:3204 | Priced by is one of its own figures (below), a formula, or a measure you type, like 60 SF, which is Assumed u… | Priced by: a figure, formula, or a typed measure (60 SF, Assumed). Cost type: material, subcontract, general, labor at 40 SF/hr, fabrication, supervision. |
| 8 | 331 | crates/world/src/building/room_figures.rs:440 | round the room at its walls' faces, its floor line cut at each door into runs of wall; each run of 2 ft or mo… | receptacles: one per 12 ft of wall run, none more than 6 ft from one (NEC 210.52(A)); no door is one run |
| 9 | 322 | crates/plans/src/found_188.rs:460 | this is not likely the house: check the measure and which way is up (the two largest flat level things in a r… | Probably not the house. Check measure and which way is up (floor and ceiling {x} across cover {x} SF; try --up z or --up y). |
| 10 | 315 | crates/world/src/check.rs:429 | {what}: carries a stretch-out that its quantity, {:?}, does not use. A stretch-out turns a length (LF) into a… | {what}: stretch-out unused by quantity {x}. Use length times stretch_out. |
| 11 | 299 | crates/ifc/src/entry.rs:353 | not read: {both}. A thing brought in has its shape, its place and its name, and, where the model gives them, … | Not read: {list}. A thing keeps shape, place, name, work mark, bearing mark, Assumed. What it's made of and other notes don't come in. |
| 12 | 297 | crates/cli/src/found.rs:527 |   {} drawings on this sheet: {} of wall: nothing is laid until you say which is the plan (--plan <1 to {}>), … | {n} drawings, {x} of wall. Nothing laid until you say the plan (--plan, or --within). A roof plan's lines aren't walls. |
| 13 | 290 | crates/cli/src/found.rs:648 |   {} dashed lines {} apart and {} long, at {}: something overhead or hidden (a beam, a soffit, cabinets above… | {n} dashed lines {x} apart, {x} long, at {x}: overhead, hidden, or demolished. Not a wall; trace by eye if it is. |
| 14 | 287 | crates/cli/src/found.rs:978 | the sheet has not been lined up with the job: its lower left corner is taken as {}, {}, so these places are m… | Sheet not lined up: lower left taken as {x}, {y}; places are from the page corner, not the job's origin. Use lineup first. |
| 15 | 284 | crates/world/src/editing/connections.rs:582 | {run} does not end at a connection of {thing_name}: its end is {} from the nearest one that is open, the {} c… | {run} doesn't reach {thing}: {x} from {conn}. Draw its end to the connection. |
| 16 | 282 | crates/cli/src/found.rs:732 | no dimension string on this sheet: it holds {} as words and none is a dimension written in feet and inches wi… | No dimension string: {n} words, none a dimension with a line. Type it; use calibrate. |
| 17 | 278 | crates/ifc/src/bringing.rs:583 | the roof's planes made here are {} and come to {} SF, and the roof slabs in the file are {} and come to {} SF… | Roof planes here {x} SF; file's slabs {x} SF. They differ. |
| 18 | 278 | crates/app/src/sheet.rs:792 | Try a job two ways and set the layouts side by side. Keep this job as another layout, change either one, and … | Layouts: save a copy of the job and compare the two side by side. |
| 19 | 277 | crates/cli/src/found.rs:340 | the level {level_name} is {} high ({status}, {source}) and the scan reads {} from floor to ceiling, {} {}: th… | Level {x} is {x} high ({status}, {source}); scan reads {x}. Walls laid at the scan's height, Assumed; level unchanged. Measure to settle. |
| 20 | 277 | crates/plans/src/found/pieces.rs:479 | a face with nothing between its part from the floor and its part under the ceiling ({} to {} up) along most o… | Gap between floor part and under-ceiling part ({x} to {x} up), wall behind: base cabinets and soffit, not a wall. |
| 21 | 277 | crates/world/src/plans.rs:176 | {said} is not a scale drawings are made at (the nearest are {}): a dimension read wrong gives this, and so do… | {said}: not a drawing scale (nearest {list}). Check the dimension, then trust the walls. |
| 22 | 270 | crates/world/src/gable.rs:50 | the area between the wall's top and the roof's surface over its line, over the stretch of the wall a rake or … | area between wall top and roof surface over the wall |
| 23 | 270 | crates/ifc/src/bringing.rs:196 | the job already has a level called \"{called}\" with its floor at {}, and the model's level of that name has … | Level "{called}": job floor {x}, model {x}. Rename one, or set the job's to the model's, and import again. |
| 24 | 266 | crates/world/src/building/figures.rs:488 | studsevery stud, king, jack and cripple of its frame, one stud each; a corner's and an intersection's extra s… | every stud, king, jack, cripple; corner and intersection extras not counted |
| 25 | 266 | crates/world/src/building/figures.rs:488 | studsevery stud, king, jack and cripple of its frame, one stud each; a corner's and an intersection's extra s… | a header over each opening, jack to jack |
| 26 | 266 | crates/ifc/src/maker.rs:958 | {n} connection point{} say{} nothing of which way {} face{} ({why}): written with where {} {}, and no facing;… | {n} connection points say nothing of facing. Written with place, no facing. Set with plumbline connection. |
| 27 | 264 | crates/world/src/building/room_figures.rs:442 | the room's floor line along its walls: each side of the room at its walls' faces that lies along a wall, less… | floor line along walls, less doorways; room lines count none |
| 28 | 262 | crates/app/src/bring.rs:255 | Brought in {} starter items, trade by trade, at typical sizes: each size is Assumed until the product is chos… | {n} starter items. Sizes Assumed until product is chosen. |
| 29 | 261 | crates/world/src/editing/shapes.rs:196 | {:?} is a starter shape's name, and this job holds a shape of its own under it, which is drawn ahead of the s… | {name} is a starter name; job shape ahead of it. Keep under another name. |
| 30 | 260 | crates/plans/src/found/ceiling.rs:127 | the ceiling is not one height: {}; each wall is judged against the ceiling over it (a wall between two rooms,… | Ceiling is not one height: {list}. Each wall judged against the ceiling over it; step in top not drawn. |
| 31 | 254 | crates/ifc/src/bringing.rs:139 | {} of the model's levels {} placed {} from where {} its floor is (the building, or the site, is placed at a h… | {n} levels placed {x} from where their floor is. Each floor's height is the level's. |
| 32 | 253 | crates/cli/src/found.rs:258 | find-walls takes the job's file, a scan (a PLY, LAS, LAZ or E57 point cloud) and --level <level>: plumbline f… | Find-walls: <file> <scan> --level <level> [--units] [--up] [--lay]. |
| 33 | 253 | crates/app/src/main.rs:1473 | \n  {}: left as it was, {} ({}): the new assembly's quantity comes out in another unit than this line is pric… | {line}: kept {x}; unit differs from new ({x}, {$}). |
| 34 | 251 | crates/cli/src/main.rs:744 |   {}: left as it was, {} ({}): the new assembly's quantity comes out in another unit than this line is priced… | {line}: kept {x}; unit differs; new writes {x}, {$}. |
| 35 | 251 | crates/world/src/editing/measure.rs:207 | this measurement puts the floor above lower than walls on this level that stand to their own height, so they … | This puts the floor lower than walls above ({why}). Measure those walls first. |
| 36 | 250 | crates/cli/src/look.rs:304 | The gable ends, as they are worked out from what is drawn. A wall under a rake, or under the high edge of a s… | Gable ends, worked out from the drawing. A wall under a rake rises to the roof; priced by net_area + gable_area; gable frame not counted. |
| 37 | 249 | crates/world/src/building/clash.rs:428 | a beam, a post and a pad footing are not tested against walls, floors, footings or each other: framing bears … | Beams, posts, pads aren't tested against walls, floors, footings. Framing bears on framing. |
| 38 | 248 | crates/cli/src/main.rs:290 | NOTE: {} traced over {name} before its scale or its place was changed, and not moved: {}. The figures above c… | NOTE: {n} traced over {name} not moved when scale or place changed: {list}. Check against the sheet. |
| 39 | 248 | crates/world/src/editing/items.rs:936 | {thing} cost line {name:?} is made of the item itself, so its price is the item's and not the line's: give it… | {thing} {line}: priced by the item. Enter its price in a price list or the Unit cost column. |
| 40 | 246 | crates/app/src/tools.rs:537 | Added the item {name:?}: its sizes are Assumed, as typed, until they are checked against its maker's sheet. I… | Item added: {name}. Sizes Assumed. Trade not set. |
| 41 | 245 | crates/world/src/roof.rs:303 | {} and {} share an edge {span} but disagree about its height: {} puts its ends at {} and {}, {} at {} and {}.… | {a} and {b} share an edge {span}; {a} puts ends at {x},{x}, {b} at {x},{x}. Each edge listed. |
| 42 | 244 | crates/sheets/src/lib.rs:130 | its cells are parted by semicolons, not commas: read that way. A list written like this often has a comma for… | Cells split by semicolons; read so. Check any figure with a comma. |
| 43 | 243 | crates/cli/src/found.rs:902 | the scale of {name} is {words}, {status:?}, from {source}: string {n}, {}, would make it {}. A Known scale is… | Scale of {name} is {x} ({status}, {source}); string {n}, {x}, would make it {x}. Known isn't replaced unasked; --anyway takes it (Assumed). |
| 44 | 241 | crates/world/src/view.rs:922 | {n} thing{} priced by an allowance and no cost line ({money}): {} carried in the job cost and the price as {}… | {n} {kind} on allowance only ({$}): in job cost and price as allowance, until given cost lines. |
| 45 | 240 | crates/app/src/bring.rs:301 | Wrote {shown}, beside the job: {n} to verify in the field, the most dollars first, each with where it is, wha… | {shown} exported: {n} to verify, by dollars. |
| 46 | 240 | crates/world/src/job.rs:796 | {what} is priced in {}; this change would make it a line in {priced}, and a price does not carry from one to … | {what} is priced in {x}; a price doesn't carry to {x}. Mark its unit cost Unknown first. |
| 47 | 240 | crates/world/src/building/shape.rs:262 | shape {:?}, block {}: its {axis} runs from {} to {} (on an item {sizes}, and the same way at every size a sha… | Shape {x}, block {n}: {axis} runs {x} to {x}; to must exceed from. |
| 48 | 239 | crates/world/src/check.rs:316 | {path}: the height of a {} is not set this way. It is given when the thing is drawn, or comes from its level;… | {path}: {kind} height is not set here. Measure it. |
| 49 | 238 | crates/app/src/panels.rs:2005 | KeyB base \u{b7} SB sink base \u{b7} DB drawer base \u{b7} W wall (width, then height) \u{b7} T tall \u{b7} F… | B base, SB sink base, DB drawer base, W wall, T tall, F filler, BLB blind, LS turning; number is inches. |
| 50 | 236 | crates/ifc/src/entry.rs:210 | {said}. To bring this model in, take out of the job what is already there on that ground (here, the floor), o… | {said}. Remove what's there on that ground (the floor), or import into a new job. |

## Teaching sentences

Count: 251 of 2638 messages. Each only explains, instructs where to click, or teaches; the proposed line keeps the fact (if any) and drops the lesson, which belongs in the manual or the field's own hint.

| letters | file:line | message (cut) | proposed |
|---|---|---|---|
| 191 | crates/app/src/bench.rs:275 | On the bench: {name}, {sizes}. Nothing of the house is drawn here. Type a size … | Bench: {name}, {sizes}. Edit a size on its panel. |
| 155 | crates/app/src/bring.rs:124 | {file}: there are no words on its first page to read. A scanned sheet is a pict… | {file}: no text to read (scanned). Add the item by hand. |
| 162 | crates/app/src/bring.rs:131 | {file}: \u{201c}{called}\u{201d} does not say what kind of thing it is. Type it… | {file}: kind unknown. Add fixture, equipment or furnishing after the name. |
| 87 | crates/app/src/bring.rs:144 | \nIts trade is not said yet: pick it under Trade, on the right, with the item s… | Trade not set. |
| 108 | crates/app/src/bring.rs:146 | \nIt is in the tool chest (Cabinets and items, then All items): click it there,… | In Items. |
| 136 | crates/app/src/bring.rs:216 | {} is a table. Say what it is: click Price list, Assemblies, Prior estimate or … | {file}: table of unknown kind. Choose Price list, Assemblies, Estimate or Items. |
| 109 | crates/app/src/bring.rs:229 | The starter assemblies are already in this job. Click a wall, a floor, a room o… | Starter assemblies already in this job. |
| 157 | crates/app/src/bring.rs:233 | Brought in {} starter assemblies: walls, floors, rooms, roofs, doors, windows a… | {n} starter assemblies imported, no prices. |
| 189 | crates/app/src/bring.rs:251 | The starter tool chest is already in this job, and each item was left as it is … | Starter items already in this job. |
| 262 | crates/app/src/bring.rs:255 | Brought in {} starter items, trade by trade, at typical sizes: each size is Ass… | {n} starter items. Sizes Assumed until product is chosen. |
| 240 | crates/app/src/bring.rs:301 | Wrote {shown}, beside the job: {n} to verify in the field, the most dollars fir… | {shown} exported: {n} to verify, by dollars. |
| 191 | crates/app/src/bring.rs:306 | Wrote {shown}, beside the job: the job's tool chest, {} under their headings. O… | {shown} exported: {n} items. |
| 109 | crates/app/src/bring.rs:380 | If that is not the size of the house, choose the other measure at the head of t… | Not the house size? Choose the other measure and import again. |
| 113 | crates/app/src/bring.rs:433 | \nWhich way is up is not clear from the scan. If the house looks to be lying on… | Up unclear. If on its side, flip. |
| 112 | crates/app/src/bring.rs:466 | \nIt is a drawing under the level on show, to scale and in the scan's own place… | Underlay, to scale, in the scan's place. |
| 66 | crates/app/src/clusters.rs:175 | Show See throughShow SizesShow Known, Assumed, UnknownShow Clashes | Show Known, Assumed, Unknown |
| 63 | crates/app/src/clusters.rs:524 | The next step is put away. It is under Help, in the job's menu. | Next step closed. Under Help. |
| 102 | crates/app/src/clusters.rs:811 | Tilt as I zoom in is on: the view leans over as the wheel brings it down, and r… | Tilt on zoom: on. |
| 73 | crates/app/src/clusters.rs:811 | Tilt as I zoom in is off: the wheel keeps the angle you left the view at. | Tilt on zoom: off. |
| 60 | crates/app/src/main.rs:204 | Took the recovered work. It is not saved yet: Save keeps it. | Recovered work taken. Not saved. |
| 69 | crates/app/src/main.rs:206 | A new job, not yet saved. Next, at the top left, says where to start. | New job. Not saved. |
| 83 | crates/app/src/main.rs:325 | On foot. W A S D to walk, drag with the right button to look around, V to come … | Walking. W A S D, right-drag to look, V to exit. |
| 161 | crates/app/src/main.rs:386 | On plan: {}, north is up. A plan is of one level: Page Up and Page Down go to t… | Plan: north up. Page Up and Page Down change level. |
| 149 | crates/app/src/main.rs:448 | \nEdge {edge} was {}, Known ({}). It is now {}, Assumed: what was measured is n… | Edge {edge}: was {x} Known ({src}), now {x} Assumed. Measure again or undo. |
| 156 | crates/app/src/main.rs:453 | \nThe roof's footprint was Known ({points_from}). With an edge moved here it is… | Footprint was Known ({src}); now Assumed. Measure again or undo. |
| 53 | crates/app/src/main.rs:712 |  What is being typed is not in it yet: Enter sets it. | Not entered yet. Press Enter. |
| 75 | crates/app/src/main.rs:766 | {}: {} is still to be typed. Then Enter, and click on the plan. | {tool}: {field} still to type. |
| 84 | crates/app/src/main.rs:770 | Cost line: {name} is still to be typed. Enter adds the line once all three are … | Cost line: {field} still to type. |
| 82 | crates/app/src/main.rs:774 | New item: {name} is still to be typed. Enter adds the item once all five are in. | New item: {field} still to type. |
| 77 | crates/app/src/main.rs:777 | Where the run starts along the wallThe boxes' codes, like B18 SB36 B24A field | Start along wall. |
| 77 | crates/app/src/main.rs:777 | Where the run starts along the wallThe boxes' codes, like B18 SB36 B24A field | Box codes: B18 SB36 B24. |
| 77 | crates/app/src/main.rs:778 | Cabinets: {name} is still to be typed. Enter sets the run once both are in. | Cabinets: {field} still to type. |
| 55 | crates/app/src/main.rs:782 | Its nameThe elevation of its floorFloor-to-floorA field | Floor elevation. |
| 85 | crates/app/src/main.rs:783 | Add level: {name} is still to be typed. Enter adds the level once all three are… | Level: {field} still to type. |
| 110 | crates/app/src/main.rs:859 | Length let go. The start is kept: click the next corner or type a length, or Es… | Length cleared. Next corner, or Esc to drop the start. |
| 131 | crates/app/src/main.rs:929 | {also} It is carried in the price as an allowance, and noted as one, until this… | Carried as allowance until cost lines are added. |
| 61 | crates/app/src/main.rs:1040 | Let go. Click a new start, or Esc again to put the tool away. | Cleared. New start, or Esc to put the tool away. |
| 131 | crates/app/src/main.rs:1071 | {first}\nA second reading came straight after that one and was not used. One re… | Second reading ignored. One reading to a value. |
| 131 | crates/app/src/main.rs:1083 | {first}\nA second reading came straight after that one and was not used. One re… | Second reading ignored. One reading to a value. |
| 159 | crates/app/src/main.rs:1086 | No run is started yet, so the boxes typed were not set. Click the wall's face w… | Boxes not set. Click the wall face first. |
| 139 | crates/app/src/main.rs:1088 | A reading came in with no value picked to take it, and was not used. Click the … | Reading not used. Pick a value first. |
| 123 | crates/app/src/main.rs:1271 | {} is in hand: {first}. A number typed now is not another tool. To change tools… | {tool} in hand. Click another tool, or Esc, to change. |
| 93 | crates/app/src/main.rs:1328 | Whole job shows the job from outside. On foot there is no outside: press V to c… | Walking has no outside. Press V first. |
| 62 | crates/app/src/main.rs:1383 | Pick an assembly for this {a} from the list on the right. | Pick an assembly for this {a}. |
| 153 | crates/app/src/main.rs:1385 | give an assemblythis job has no assembly that goes on a {a}. In the job's menu,… | No assembly for {a}. Import the starter assemblies. |
| 77 | crates/app/src/model.rs:603 | Only the item is on the bench. Back to the house (Esc) to pick anything else. | Bench holds only the item. Esc to go back. |
| 32 | crates/app/src/panels.rs:311 | The rest is under What was said. | More in Messages. |
| 44 | crates/app/src/panels.rs:757 | Looking straight down, north up.North is up. | Plan, north up. |
| 82 | crates/app/src/panels.rs:1033 | Picked {stem}: it has {n} pages. Pick the page to trace over from the list. | {stem}: {n} pages. Pick one. |
| 36 | crates/app/src/panels.rs:1037 | Picked {stem}. Enter brings it in. | {stem} picked. Press Enter. |
| 76 | crates/app/src/panels.rs:1046 | More than fit in this list: type the start of the name, or go into a folder. | List is long. Type the start of the name. |
| 40 | crates/app/src/panels.rs:1082 | {more}Enter brings it in. Esc cancels. | {more} Enter to import, Esc to cancel. |
| 56 | crates/app/src/panels.rs:1096 | {stem} has {n} pages. Pick the one to trace over. | {stem}: {n} pages. Pick one. |
| 104 | crates/app/src/panels.rs:1108 | More pages than fit in this list: type the page's number after the comma in the… | Too many pages to list. Type the number after the comma. |
| 68 | crates/app/src/panels.rs:1113 | Pick the plan (a PDF or a picture of it), or drop it on this window. | Pick the plan: PDF or picture. Or drop it here. |
| 87 | crates/app/src/panels.rs:1124 | Click the price list (a table or a workbook) to bring it in, or drop it on this… | Pick the price list: table or workbook. |
| 58 | crates/app/src/panels.rs:1125 | Click the model to bring it in, or drop it on this window. | Pick the model. |
| 87 | crates/app/src/panels.rs:1126 | Click the maker's sheet (a PDF) to make it an item to place, or drop it on this… | Pick the maker's sheet (PDF) to make an item. |
| 120 | crates/app/src/panels.rs:1127 | Click the scan of the house to bring it in, or drop it on this window. It is la… | Pick the scan. It lies under the plan. |
| 75 | crates/app/src/panels.rs:1128 | Click it (a table or a workbook) to bring it in, or drop it on this window. | Pick the table or workbook. |
| 38 | crates/app/src/panels.rs:1153 | A supplier's name can follow a comma.  | Supplier after a comma. |
| 90 | crates/app/src/panels.rs:1154 | If its name does not say what it is, say after a comma: fixture, equipment or f… | Kind after a comma: fixture, equipment or furnishing. |
| 122 | crates/app/src/panels.rs:1229 | Add a levelPress Levels at the lower right, then Add level. Type its name, the … | Add a level: name, floor elevation, floor-to-floor. |
| 72 | crates/app/src/panels.rs:1235 | Add a drawing (optional: walls are drawn)Add a drawing and set its scale | Add a plan (optional) and set scale |
| 136 | crates/app/src/panels.rs:1236 | In the job's menu press Bring in, then Add drawing, and pick the plan from the … | Add a plan: PDF, PNG or JPEG. |
| 110 | crates/app/src/panels.rs:1236 | Press Layers, then Set scale, then click the two ends of one dimension on the d… | Set scale: click two ends of a known dimension, type it. |
| 117 | crates/app/src/panels.rs:1238 | Draw the wallsClick Wall in the bar at the bottom, or press 1. Type its thickne… | Wall: type thickness and height, click corners. |
| 74 | crates/app/src/panels.rs:1243 | A door is in; no window yet. Click Window, then click the place on a wall. | Door in. Add a window. |
| 72 | crates/app/src/panels.rs:1244 | A window is in; no door yet. Click Door, then click the place on a wall. | Window in. Add a door. |
| 53 | crates/app/src/panels.rs:1245 | Click Door or Window, then click the place on a wall. | Add a door or window on a wall. |
| 32 | crates/app/src/panels.rs:1248 | Add the floor and name the rooms | Floor and rooms |
| 51 | crates/app/src/panels.rs:1248 | Click Room, click inside a room, and type its name. | Room: click inside, type a name. |
| 66 | crates/app/src/panels.rs:1248 | Click Floor, then anywhere on the level. Then Room, for each room. | Floor: click the level. Then Room for each. |
| 114 | crates/app/src/panels.rs:1249 | Add the roofClick Roof. Type its pitch and eave height, then click each corner … | Roof: pitch, eave height, then corners. |
| 31 | crates/app/src/panels.rs:1250 | Run the ducts, pipes and wiring | Ducts, pipes, wiring |
| 106 | crates/app/src/panels.rs:1250 | Click Duct, Pipe, Conduit or Cable, then click along its run. Equipment and Fix… | Duct, Pipe, Conduit or Cable: click along the run. |
| 414 | crates/app/src/panels.rs:1251 | Price itCost lines are on, with no price yet. On the sheet's Estimate tab click… | Lines have no price. Type unit costs on the Estimate tab. |
| 414 | crates/app/src/panels.rs:1251 | Price itCost lines are on, with no price yet. On the sheet's Estimate tab click… | Import starter assemblies, then Assembly on a wall or roof. |
| 188 | crates/app/src/panels.rs:1252 | Verify in field{unsure} to verify. The sheet's Verify in field tab lists them b… | {n} to verify. See Verify in field. |
| 65 | crates/app/src/panels.rs:1333 | Tab or Enter to the next. Enter on the last adds it. Esc cancels. | Tab or Enter for next. Esc cancels. |
| 73 | crates/app/src/panels.rs:1339 | Add level: type its name, the elevation of its floor, and floor-to-floor. | Level: name, floor elevation, floor-to-floor. |
| 84 | crates/app/src/panels.rs:1411 |  The work inside is tagged when the house is seen through (X) or its frame is s… | Work inside shows with X-ray or frame on. |
| 47 | crates/app/src/panels.rs:1550 | Some of it is inside: See through (X) shows it. | Some is inside. See through (X). |
| 59 | crates/app/src/panels.rs:1612 | No plan under this level. Bring one in from the job's menu. | No plan under this level. |
| 74 | crates/app/src/panels.rs:1636 | Add drawing: pick the plan from the list, or drop the file on this window. | Pick a plan, or drop the file here. |
| 79 | crates/app/src/panels.rs:1659 | {}: click the file in the list to bring it in, or drop it on this window. | {kind}: pick the file, or drop it here. |
| 65 | crates/app/src/panels.rs:1742 | Tab or Enter to the next. Enter on the last adds it. Esc cancels. | Tab or Enter for next. Esc cancels. |
| 111 | crates/app/src/panels.rs:1748 | New item: type what it is called, its kind (equipment, fixture or furnishing), … | Item: name, kind, width, depth, height. |
| 77 | crates/app/src/panels.rs:1781 | {called} in hand: click where one stands. Click it here again to put it away. | {item} in hand. Click to place; click again to put away. |
| 100 | crates/app/src/panels.rs:1819 | No items yet. Bring in the Starter tool chest (the job's menu, Bring in), or ma… | No items. Import starter items, or New item. |
| 139 | crates/app/src/panels.rs:1994 | This job has no cabinet boxes to set. Bring the starter tool chest in first (in… | No cabinet boxes. Import starter items first. |
| 49 | crates/app/src/panels.rs:2002 | Appliances{}   (type one with its brackets) | {list}; type with brackets. |
| 159 | crates/app/src/panels.rs:2004 | Marks on the planDW dishwasher \u{b7} REF refrigerator \u{b7} RNG range \u{b7} … | DW dishwasher, REF refrigerator, RNG range, WASH washer, DRY dryer; others as typed. |
| 238 | crates/app/src/panels.rs:2005 | KeyB base \u{b7} SB sink base \u{b7} DB drawer base \u{b7} W wall (width, then … | B base, SB sink base, DB drawer base, W wall, T tall, F filler, BLB blind, LS turning; number is inches. |
| 60 | crates/app/src/panels.rs:2192 | Tab to the next. Enter, then click on the plan. Esc cancels. | Tab for next. Enter, then click. |
| 57 | crates/app/src/panels.rs:2193 | Toward the pointer, like 24 ft or 12' 6\". Enter sets it. | Like 24 ft or 12' 6". Enter sets it. |
| 61 | crates/app/src/panels.rs:2194 | As the drawing says it, like 41' 3\" or 30 ft. Enter sets it. | Like 41' 3" or 30 ft. |
| 34 | crates/app/src/panels.rs:2195 | Like Kitchen. Enter adds the room. | Like Kitchen. Enter adds it. |
| 96 | crates/app/src/panels.rs:2196 | A box by its code, an appliance by its name in square brackets. Enter sets the … | Box code, or appliance in [brackets]. Enter sets the run. |
| 30 | crates/app/src/panels.rs:2344 | Out is +, like 1' 6\" or -6 in | Out is +, like 1' 6" or -6 in. |
| 39 | crates/app/src/panels.rs:2345 | Dollars per SF or LF, like 28 or $28.00 | $ per SF or LF, like 28. |
| 50 | crates/app/src/panels.rs:2346 | Dollars for what the line is priced in, like 31.50 | $ per pricing unit, like 31.50. |
| 82 | crates/app/src/panels.rs:2347 | A figure of the thing, a number, or the two worked together, like face area x 1… | A figure, a number, or both: face area x 1.10. |
| 42 | crates/app/src/panels.rs:2348 | The girth of the piece, like 24 in or 2 ft | Girth, like 24 in. |
| 54 | crates/app/src/panels.rs:2349 | How fast your crew does it, like 40 SF/hr or 0.5 hr/EA | Crew rate, like 40 SF/hr. |
| 63 | crates/app/src/panels.rs:2350 | Its number, 1 to 16, like 7 for Thermal and Moisture Protection | Division 1 to 16, like 7. |
| 30 | crates/app/src/panels.rs:2351 | A material of the job, by name | Material in the job, by name. |
| 37 | crates/app/src/panels.rs:2352 | A percentage of the job cost, like 12 | Percent of job cost, like 12. |
| 41 | crates/app/src/panels.rs:2353 | A percentage of cost and overhead, like 8 | Percent of cost plus overhead, like 8. |
| 54 | crates/app/src/panels.rs:2355 | height above its levelLike bottom 7' 10 3/4\", or same | Like bottom 7' 10 3/4", or same. |
| 35 | crates/app/src/panels.rs:2356 | As the tape or laser reads, or same | Tape or laser reading, or same. |
| 40 | crates/app/src/panels.rs:2359 | A name of its own, like Wall oven, 27 in | Own name, like Wall oven, 27 in. |
| 81 | crates/app/src/panels.rs:2360 | A name of its own, like vanity with a panel. The item is drawn as it from then … | Own name, like vanity with panel. |
| 78 | crates/app/src/panels.rs:2362 | A starter shape is not changed: keep it as a new shape first, then change that | Starter shape: keep a copy first. |
| 76 | crates/app/src/panels.rs:2364 | A length in width, depth and height, like height - 6 in or -width / 2 + 2 in | Like height - 6 in. |
| 51 | crates/app/src/panels.rs:2366 | timber, worktop, porcelain, fabric, steel or enamel | timber, worktop, porcelain, fabric, steel, enamel. |
| 57 | crates/app/src/panels.rs:2367 | A comparison, like width >= 30 in, or none for every size | Like width >= 30 in; or none. |
| 54 | crates/app/src/panels.rs:2371 | In words, like a 2 in drain and two cables, or nothing | Like 2 in drain, two cables, or nothing. |
| 95 | crates/app/src/panels.rs:3175 | Cost line: type what it is, what it is priced by, and its cost type. Enter on t… | Cost line: what, priced by, cost type. |
| 335 | crates/app/src/panels.rs:3204 | Priced by is one of its own figures (below), a formula, or a measure you type, … | Priced by: a figure, formula, or a typed measure (60 SF, Assumed). Cost type: material, subcontract, general, labor at 40 SF/hr, fabrication, supervision. |
| 93 | crates/app/src/panels.rs:3234 | This job has no materials yet. Bring in, Price list brings a supplier's, each w… | No materials. Import a price list. |
| 33 | crates/app/src/panels.rs:3240 | {pick}: Enter makes it of this. | {pick}: Enter to use it. |
| 101 | crates/app/src/panels.rs:3254 | Click one to change to it. Lines the two share keep their prices; the rest of t… | Same-line prices carry; the rest come off. |
| 64 | crates/app/src/panels.rs:3254 | Click one. Its cost lines go on, each to be priced on the sheet. | Click one. Lines come on, unpriced. |
| 52 | crates/app/src/panels.rs:3352 | Rename: type what the item is called. Enter sets it. | Item name. Enter sets it. |
| 98 | crates/app/src/panels.rs:3378 | Not priced: what is set down from it is in no line and no total until it is pri… | Not priced: no assembly, in no line or total. |
| 128 | crates/app/src/panels.rs:3393 | This job has no assembly that goes on this kind of thing. In the job's menu, un… | No assembly for this. Import starter assemblies. |
| 54 | crates/app/src/panels.rs:3395 | Click one: each of this item set down takes its lines. | Click one. Each placed takes its lines. |
| 96 | crates/app/src/panels.rs:3425 | Click one. Every one of this item already placed is drawn that way, inside the … | Click one. All placed items change. |
| 78 | crates/app/src/panels.rs:3464 | Which trade's item it is: where it is listed, and in a tool chest written out. | Trade: where it is listed, and in the items table. |
| 117 | crates/app/src/panels.rs:3496 | It is drawn as a plain box of its sizes: nothing to change here. Under Drawn as… | Plain box of its sizes. Pick a shape below. |
| 131 | crates/app/src/panels.rs:3532 | Keep as a new shape: type what it is called. The item is drawn as the copy, and… | Name the copy. Enter sets it. |
| 104 | crates/app/src/panels.rs:3537 | A starter shape is kept as the job's own before it is changed: its figures are … | Starter shape: copy it to change. |
| 62 | crates/app/src/panels.rs:3544 | Click a block to outline it on the bench and read its figures. | Click a block to outline it. |
| 109 | crates/app/src/panels.rs:3598 | In the wall: type what runs inside it, in words, like a 2 in drain and two cabl… | What runs in the wall: 2 in drain, two cables, or nothing. |
| 120 | crates/app/src/panels.rs:3621 | No scale yet. Click Set scale, then the two ends of one dimension on it. Nothin… | No scale. Set it before tracing. |
| 71 | crates/app/src/panels.rs:3776 | Nothing is drawn yet. Next steps, at the top left, says where to start. | Nothing drawn. See Next. |
| 75 | crates/app/src/panels.rs:3947 | joined lengthjoined lengthseach is runs joined end to end, through fittings | runs joined end to end, through fittings |
| 77 | crates/app/src/panels.rs:3949 | join with no fittingjoins with no fittinga run meets another along its length | a run meets another along its length |
| 146 | crates/app/src/panels.rs:3989 | Work (Existing, To demolish, New work) and Delete act on all that are selected.… | Work and Delete act on all selected. Others, on one. |
| 138 | crates/app/src/panels.rs:4189 | pricequote: Not typed here: it is what the price list says. To change it, bring… | Price comes from the price list. |
| 71 | crates/app/src/plans.rs:242 | No straight line 2 ft long or more shows on its sheet: trace it by eye. | No straight line 2 ft or more. Trace by eye. |
| 80 | crates/app/src/plans.rs:243 | Its sheet shows 1 straight line 2 ft long or more, for the Wall tool to land on. | 1 straight line, 2 ft or more, to snap to. |
| 88 | crates/app/src/plans.rs:244 | Its sheet shows {n} straight lines 2 ft long or more, for the Wall tool to land… | {n} straight lines, 2 ft or more, to snap to. |
| 123 | crates/app/src/plans.rs:280 | {} {}. Put it back beside the job, or take this drawing out and lay the file ag… | {file} {state}. Put it back or re-add the drawing. |
| 79 | crates/app/src/plans.rs:335 | {file} {}. Name it as it lies from the job's folder, like plans/a-1.pdf | {file} {state}. Use a path from the job folder. |
| 111 | crates/app/src/plans.rs:349 | Added drawing {name:?}. It has no scale yet: click Set scale, then the two ends… | Drawing "{name}" added. No scale. |
| 54 | crates/app/src/scene.rs:2487 | click on the floor or the ground, where it is to stand | Click the floor or ground. |
| 146 | crates/app/src/scene.rs:2503 | Set one down, but it cannot be drawn or tested for clashes yet: {why}. Select i… | Placed. Not drawn or checked for clashes: {why}. |
| 133 | crates/app/src/scene.rs:2507 | Set one down on {level_name}. It is in the same space as {what}. Pick it up to … | Placed on {level}. Clashes with {what}. |
| 96 | crates/app/src/scene.rs:2508 | Set one down on {level_name}. Pick it up to move it: press on it and carry it. … | Placed on {level}. |
| 82 | crates/app/src/scene.rs:2583 | {name}: in the same space as {what}. Keep going, or let go and it stands here. | {name}: clashes with {what}. |
| 57 | crates/app/src/scene.rs:2584 | {name}: clear of everything. Let go and it stands here. | {name}: clear. |
| 53 | crates/app/src/second.rs:781 | Draw in the model window. This window is for looking. | Draw in the model window. |
| 28 | crates/app/src/sheet.rs:641 | Where: room; east, north, up | Where: room; east, north, up. |
| 278 | crates/app/src/sheet.rs:792 | Try a job two ways and set the layouts side by side. Keep this job as another l… | Layouts: save a copy of the job and compare the two side by side. |
| 64 | crates/app/src/sheet.rs:819 | ITS TITLE (A COPY OF THIS JOB IS KEPT UNDER IT, BESIDE THIS ONE) | LAYOUT TITLE (A COPY IS KEPT) |
| 56 | crates/app/src/sheet.rs:821 | Enter keeps it and sets it beside this job. Esc lets go. | Enter saves. Esc cancels. |
| 39 | crates/app/src/sheet.rs:847 | PICK THE LAYOUT, FROM THIS JOB'S FOLDER | PICK A LAYOUT |
| 44 | crates/app/src/sheet.rs:847 | PICK THE JOB TO OPEN, FROM THIS JOB'S FOLDER | PICK A JOB |
| 73 | crates/app/src/sheet.rs:852 | No other job is kept here. Keep this one as another layout, then pick it. | No other job here. Save a layout first. |
| 119 | crates/app/src/sheet.rs:888 | No other layout is set beside this one. Press Keep this as another layout, or S… | No other layout set. |
| 92 | crates/app/src/sheet.rs:1459 | Labor: labor, fabrication and supervision. Sub, general: subcontract and genera… | Labor: labor, fabrication, supervision. Sub, general: subcontract, general conditions. |
| 119 | crates/app/src/sheet.rs:1538 | Nothing in this job has an allowance or a cost line. Select something in the mo… | Nothing priced. Select a thing, press B for an allowance. |
| 97 | crates/app/src/tools.rs:123 | Click the start, then each corner. Type a length to go that far. Shift keeps it… | Wall: click start, then corners. |
| 26 | crates/app/src/tools.rs:124 | Click the place on a wall. | Click a wall. |
| 75 | crates/app/src/tools.rs:126 | Click anywhere on the level. The floor fills the outline its walls enclose. | Click inside the walls. |
| 42 | crates/app/src/tools.rs:127 | Click inside the room, then type its name. | Click inside the room, then name it. |
| 63 | crates/app/src/tools.rs:128 | Parts two rooms where no wall stands: click each end. Esc ends. | Click each end. |
| 155 | crates/app/src/tools.rs:129 | Click a wall's face, on the room's side. The run starts where you click; type a… | Click a wall face, then type boxes: B18 SB36 B24. |
| 74 | crates/app/src/tools.rs:130 | Click each corner of the roof's outline, then the first again to close it. | Click each corner; click the first to close. |
| 73 | crates/app/src/tools.rs:131 | Click a point on it, then where that point goes; or press on it and drag. | Click a point, then where it goes. |
| 60 | crates/app/src/tools.rs:133 | Click where a run ends at a fixture or a piece of equipment. | Click the fixture or equipment. |
| 74 | crates/app/src/tools.rs:134 | Click the two ends of a dimension on the drawing, then type the dimension. | Click two ends, type the dimension. |
| 67 | crates/app/src/tools.rs:135 | Click a place on the drawing, then where that place is on the plan. | Click a place, then its place on the plan. |
| 119 | crates/app/src/tools.rs:374 | {carries}. Say which: Take its lines off, or Keep its lines priced, as work don… | {carries}. Take its lines off, or keep them priced? |
| 87 | crates/app/src/tools.rs:423 | Add a level to draw on first: its name, the elevation of its floor, and floor-t… | No level. Add one first. |
| 101 | crates/app/src/tools.rs:480 | {}: this is what it will place. Type over anything to change it. Enter, then cl… | {tool}: last values filled. Enter, then click. |
| 74 | crates/app/src/tools.rs:480 | {}: type each value, Tab to the next. Enter, then click on the plan. | {tool}: type values, Enter, then click. |
| 246 | crates/app/src/tools.rs:537 | Added the item {name:?}: its sizes are Assumed, as typed, until they are checke… | Item added: {name}. Sizes Assumed. Trade not set. |
| 131 | crates/app/src/tools.rs:716 | {} is in-house work, priced by the hour: say how fast it goes after the cost ty… | Labor needs a rate, like 40 SF/hr. |
| 77 | crates/app/src/tools.rs:729 |  Its quantity, {}, is Assumed: entered on screen, until it is measured. | Quantity Assumed. |
| 122 | crates/app/src/tools.rs:730 | Added to {on}: {:?}, {}, with no price yet.{typed} Click its price on the sheet… | Line added: {name}, {unit}. No price. |
| 60 | crates/app/src/tools.rs:800 | {}: from here. Click the next point, or type a length. | {tool}: next point, or type a length. |
| 88 | crates/app/src/tools.rs:833 |  Face is chosen, and no scan lies under this point: the wall is laid on its cen… | No scan here; wall on center line. |
| 34 | crates/app/src/tools.rs:876 | Room: type its name, like Kitchen. | Room name, like Kitchen. |
| 42 | crates/app/src/tools.rs:883 | Room line: from here. Click the other end. | Room line: click the other end. |
| 224 | crates/app/src/tools.rs:909 | Cabinets: the run starts where you click, {} along {wall}, in {room}; type anot… | Cabinets: start {ft-in} along {wall}, {room}. Type boxes, Enter. |
| 99 | crates/app/src/tools.rs:921 | add that cornerit is the one just clicked. Click the next, or the first again t… | Same corner. Click the next, or the first to close. |
| 86 | crates/app/src/tools.rs:925 | Roof: {n} corner{}. Click the next{}., or the first again to close it | Roof: {n} corners. Click the next. |
| 55 | crates/app/src/tools.rs:946 | Scale: from here. Click the other end of the dimension. | Scale: click the other end. |
| 49 | crates/app/src/tools.rs:950 | Scale: type the dimension between the two points. | Scale: type the dimension. |
| 58 | crates/app/src/tools.rs:958 | Line up: from here. Click where that place is on the plan. | Line up: click its place on the plan. |
| 37 | crates/app/src/tools.rs:985 | Move: from here. Click where it goes. | Move: click where it goes. |
| 119 | crates/app/src/tools.rs:1028 | {} still starts at ({}, {}): click the next corner, or press Esc to let it go.T… | {roof} at ({x}, {y}): next corner, or Esc. |
| 173 | crates/app/src/tools.rs:1205 | Laid by the scan's face: the wall's body is {}, so its center is {} off the lin… | Laid by scan face; center {x} off the line. Other side? |
| 153 | crates/app/src/tools.rs:1206 | The scan cannot tell which side the room is on: the wall's body is laid to the … | Room side unknown; laid right of the line. Other side? |
| 136 | crates/app/src/tools.rs:1207 | The scan shows both faces of this wall: {} between the faces, and the type is {… | Both faces on scan: {x}; type {x}. Centered. |
| 56 | crates/app/src/tools.rs:1242 | Wall: from here. Click the next point, or type a length. | Wall: click next point, or type a length. |
| 76 | crates/app/src/tools.rs:1245 | Wall: from here, on the scan's face. Click the next point, or type a length. | Wall: on scan face. Next point, or length. |
| 102 | crates/app/src/tools.rs:1248 | Wall: from here, on {wall}, which stands on the scan's face. Click the next poi… | Wall: from {wall}, on scan face. Next point, or length. |
| 121 | crates/app/src/tools.rs:1250 | Wall: from here. The scan shows no face here: this point stays where you clicke… | Wall: no scan face; point kept. Next point, or length. |
| 48 | crates/app/src/tools.rs:1440 | click on a wall's face, on the room's side of it | Click a wall face, on the room side. |
| 81 | crates/app/src/tools.rs:1523 | {}. The list above the field has the boxes and the appliances this job has. | List shows this job's boxes and appliances. |
| 106 | crates/app/src/tools.rs:1545 | Set {title} beside this job: the table is on the sheet, under Layouts. Nothing … | {title} set beside this job. Nothing saved. |
| 69 | crates/app/src/tools.rs:1599 | Keep this as another layout: type its title, then Enter. Esc lets go. | Layout title, then Enter. |
| 195 | crates/app/src/tools.rs:1634 | Kept a copy of this job as {title}, beside it, and set it beside this one: the … | Layout {title} saved and set beside this job. |
| 48 | crates/app/src/tools.rs:1650 | Save this job first, then open the other layout. | Save this job first. |
| 91 | crates/app/src/tools.rs:1747 | mark itnothing was typed. Type what the tape or the laser reads, or same if it … | Type the reading, or "same" if as drawn. |
| 145 | crates/app/src/tools.rs:1850 | {} SF inside its walls. If that is more than the room, a wall round it does not… | {x} SF inside walls. If too much, a wall is open. |
| 34 | crates/app/src/tools.rs:1854 | Click inside the next one, or Esc. | Next room, or Esc. |
| 85 | crates/app/src/tools.rs:1929 | say what is in the walltype it in words, like a 2 in drain and two cables, or n… | Type it: 2 in drain, two cables, or nothing. |
| 108 | crates/app/src/tools.rs:1980 | Selected all {n} {what}{} on {name}. Work and Delete act on all of them; Esc le… | {n} {kind} selected on {name}. |
| 115 | crates/app/src/tools.rs:2160 | Move: let go over a panel, where there is no place on the plan. Click where it … | Dropped on a panel. Click where it goes. |
| 124 | crates/app/src/tools.rs:2179 | Nothing was placed: the {}'s sizes are still open. {}Press Enter first, then cl… | Not placed: {list} still to type. |
| 128 | crates/app/src/tools.rs:2187 | Nothing was placed: the length typed is not set yet. Press Enter to go that far… | Not placed: press Enter to set the length. |
| 128 | crates/app/src/tools.rs:2192 | Nothing was set: the run's boxes are not entered yet. Press Enter to set the ru… | Not set: type the boxes, then Enter. |
| 35 | crates/app/src/trades.rs:28 | All: every switch as the job opens. | All: every switch as opened. |
| 55 | crates/app/src/trades.rs:28 | All: every switch as it was before a trade was pressed. | All: every switch as before the trade. |
| 125 | crates/app/src/trades.rs:62 | Foundation: the ground taken away, the footings and foundation walls solid and … | Foundation: footings and walls solid, rest glass. |
| 126 | crates/app/src/trades.rs:72 | Framing: the walls as their frames, with the joists, rafters, beams and posts, … | Framing: frames, joists, rafters, beams, posts; rest glass. |
| 39 | crates/app/src/trades.rs:75 | Outside: the house as it will be built. | Outside: house as built. |
| 57 | crates/app/src/trades.rs:83 | {trade}: the rest of the house shown as glass, sizes on. | {trade}: rest of house glass. |
| 66 | crates/app/src/trades.rs:88 | Inside: the roof off and the level looked into, with its finishes. | Inside: roof off, finishes shown. |
| 253 | crates/cli/src/found.rs:258 | find-walls takes the job's file, a scan (a PLY, LAS, LAZ or E57 point cloud) an… | Find-walls: <file> <scan> --level <level> [--units] [--up] [--lay]. |
| 210 | crates/cli/src/found.rs:475 | find-walls on a drawing: plumbline find-walls <file> <drawing> [--plan <n>] [--… | Find-walls on a drawing: <file> <drawing> [--plan] [--within] [--lay]. |
| 127 | crates/cli/src/look.rs:243 | The outside trim, as it is worked out from what is drawn. Nothing is priced her… | Outside trim, worked out from the drawing. Nothing priced here. |
| 70 | crates/cli/src/look.rs:244 | (~ is assumed, ? is not known; a corner is counted on both its walls.) | ~ Assumed, ? Unknown; corner counted on both walls. |
| 250 | crates/cli/src/look.rs:304 | The gable ends, as they are worked out from what is drawn. A wall under a rake,… | Gable ends, worked out from the drawing. A wall under a rake rises to the roof; priced by net_area + gable_area; gable frame not counted. |
| 120 | crates/cli/src/look.rs:305 | (~ is assumed, ? is not known; a top is how far along the wall's line from its … | ~ Assumed, ? Unknown; top is along the wall and above datum. |
| 158 | crates/cli/src/look.rs:350 | The outside trim, piece by piece: where each lies. A piece is drawn only where … | Outside trim, piece by piece. Drawn only where a cost line prices it. |
| 218 | crates/cli/src/look.rs:351 | (~ is assumed, ? is not known. Places are in feet: east, north, up. A piece's f… | ~ Assumed, ? Unknown. Feet: east, north, up. From and to are mid-back; width across face. |
| 130 | crates/cli/src/look.rs:419 | What carries the building. Every size here is what was typed on a type: nothing… | What carries the building. Every size is as typed on a type; nothing here sizes a member. |
| 100 | crates/cli/src/main.rs:140 | rename takes the item and what it is to be called: plumbline rename <file> \"<i… | Rename: <file> "<item>" "<new name>". |
| 89 | crates/cli/src/main.rs:166 | remove-cabinet-rule takes the letters of the rule: plumbline remove-cabinet-rul… | Remove-cabinet-rule: <file> X. |
| 51 | crates/cli/src/money.rs:28 | flags:  ~ Assumed    ? Unknown    (no mark) Known\n | ~ Assumed  ? Unknown  no mark Known |
| 51 | crates/cli/src/money.rs:169 | flags:  ~ Assumed    ? Unknown    (no mark) Known\n | ~ Assumed  ? Unknown  no mark Known |
| 87 | crates/cli/src/show.rs:7 | flags:  ~ Assumed    ? Unknown    (no mark) Known        = worked out from othe… | ~ Assumed  ? Unknown  no mark Known  = worked out |
| 154 | crates/files/src/marks.rs:97 |   each figure is what the mark itself says; ! marks where its points, at the sc… | Figure is the mark's own; ! points disagree; ? unreadable. |
| 76 | crates/world/src/carries.rs:985 | What size is the header over {name}? It is drawn {drawn} deep ({}). | Header over {name}: drawn {x} deep. Size? |
| 58 | crates/world/src/editing/boxes.rs:87 | a run needs boxes: give their codes, like \"B18 SB36 B24\" | Run needs boxes, like B18 SB36 B24. |
| 106 | crates/world/src/editing/boxes.rs:237 | wall boxes hang with their bottoms {} up, {} over a 36 in counter; the maker's … | Wall boxes hang {x} up, {x} over a 36 in counter. Maker's catalog governs. |
| 152 | crates/world/src/editing/changes.rs:326 | {p} carries {}, and {why}. Say which: take its lines off, or keep them priced a… | {p} carries {x}. Take its lines off, or keep them priced? |
| 53 | crates/world/src/editing/connections.rs:781 | typed {}; not checked against the maker's sheet | Typed. Not checked against maker's sheet. |
| 159 | crates/world/src/editing/items.rs:695 | To make it Known, say how sure and where from: plumbline set <file> \"{name}\" … | Known needs who measured and how: --status Known --source "<who>". |
| 87 | crates/world/src/editing/items.rs:712 | To check it, type {now} again on its {what}: that makes it Known, checked on si… | To check: type {value} again for {what}. |
| 248 | crates/world/src/editing/items.rs:936 | {thing} cost line {name:?} is made of the item itself, so its price is the item… | {thing} {line}: priced by the item. Enter its price in a price list or the Unit cost column. |
| 213 | crates/world/src/editing/measure.rs:563 | {name}'s scale is set from two points on the sheet and the dimension between th… | {name}: scale from two sheet points. Tape that dimension; say "same" or reset. |
| 100 | crates/world/src/editing/measure.rs:585 | {why}. How an edge of a roof rises is read with a pitch gauge: type it like 7:1… | {why}. Read pitch with a gauge: 7:12, or "same". |
| 102 | crates/world/src/editing/stretch.rs:167 | say how far, like \"4 ft west\", \"3 ft 6 in north and 2 ft east\", or \"4,0\" … | Say how far: 4 ft west, 3 ft 6 in north and 2 ft east, or 4,0. |
| 146 | crates/world/src/export.rs:169 | Each amount is a formula: change a quantity or a price here and the amounts, th… | Amounts are formulas: change a quantity or price and the recap follows. |

## Coined phrases inside messages

Count = messages whose template (as written in source) contains the phrase. Proposed replacements in the right column are the trade's word where the surveys confirm one; otherwise the plain US construction word.

| phrase | messages | the trade's word instead |
|---|---|---|
| set down | 30 | placed (item) / added |
| put away | 2 | closed / hidden |
| bring in / brought in / bringing in | 83 | Import / imported (survey: Buildertrend, Procore, PlanSwift) |
| write out / wrote / written out | 55 | Export / exported (survey: Buildertrend, Procore) |
| what was said / said (for 'told') | 39 | Messages / the plain statement |
| tool chest | 15 | Items or Catalog (survey: Cost Catalog, Procore, Buildertrend) |
| let go / lets go (for cancel) | 22 | Cancel / cancelled |
| laid (for placed) | 74 | placed / drawn |
| worked out (for calculated) | 29 | calculated / figured |
| kept beside / set beside | 26 | saved copy / Compare |
| carried in the price / carried as | 9 | included in / allowance |
| rests on (for depends on) | 13 | based on (flag stays: Assumed) |
| riding | 10 | at stake / exposure (confirm: Procore has no word; keep VIF dollars) |
| stands / stand (for is) | 98 | is |

## Messages that cannot honestly be cut to 12 words

299 proposed lines run over 12 words because each carries several facts (a flag plus a figure, or what a total leaves out). The shortest honest form is the one given. Every such line is marked in the tables only by its length; the first thirty:

- crates/cli/src/look.rs:304 (25 words): Gable ends, worked out from the drawing. A wall under a rake rises to the roof; priced by net_area + gable_area; gable frame not counted.
- crates/plans/src/found_188.rs:460 (25 words): Probably not the house. Check measure and which way is up (floor and ceiling {x} across cover {x} SF; try --up z or --up y).
- crates/plans/src/found_189.rs:1110 (24 words): Face {x} at {x} east, {x} north reaches ceiling not floor, nothing before it. Not a wall (hung from ceiling, or seen only above).
- crates/ifc/src/entry.rs:353 (24 words): Not read: {list}. A thing keeps shape, place, name, work mark, bearing mark, Assumed. What it's made of and other notes don't come in.
- crates/cli/src/found.rs:585 (23 words): Can't say walls close: {n} run to the edge of what shows (a cover, or the page edge); a wall may go on.
- crates/cli/src/found.rs:978 (23 words): Sheet not lined up: lower left taken as {x}, {y}; places are from the page corner, not the job's origin. Use lineup first.
- crates/cli/src/main.rs:926 (23 words): {x} doesn't fit how this is bought: {n} lines would come to no figure: {list}. Set an order factor (1.25 lb/SF, 32 SF/sheet).
- crates/plans/src/found_189.rs:528 (23 words): Scan thinner than measures were made for ({x} per SF, needs {x}). Walls to a few inches, openings to {x} in; check each.
- crates/plans/src/found/search.rs:25 (23 words): Scan thinner than measures were made for ({x} per SF, needs {x}). Walls to a few inches, openings to {x} in; check each.
- crates/app/src/panels.rs:3204 (23 words): Priced by: a figure, formula, or a typed measure (60 SF, Assumed). Cost type: material, subcontract, general, labor at 40 SF/hr, fabrication, supervision.
- crates/cli/src/found.rs:226 (22 words): A doorway is a clear opening from the floor. Scan can't tell a door from a doorway; each laid as a door.
- crates/cli/src/found.rs:229 (22 words): Squared: {n} of {n} wall faces within 1 degree of the scan's main directions ({x}, {x} from east); house laid as scanned.
- crates/cli/src/found.rs:340 (22 words): Level {x} is {x} high ({status}, {source}); scan reads {x}. Walls laid at the scan's height, Assumed; level unchanged. Measure to settle.
- crates/cli/src/found.rs:648 (22 words): {n} dashed lines {x} apart, {x} long, at {x}: overhead, hidden, or demolished. Not a wall; trace by eye if it is.
- crates/cli/src/found.rs:902 (22 words): Scale of {name} is {x} ({status}, {source}); string {n}, {x}, would make it {x}. Known isn't replaced unasked; --anyway takes it (Assumed).
- crates/world/src/formula.rs:142 (22 words): {x}: not allowed. Use names, numbers, + - * /, brackets, min, max; lengths with units (4 in, 3 ft 6 in).
- crates/plans/src/found_189.rs:1107 (22 words): Likely a wall: face {x} long reaches the ceiling; foot unseen over {x} (something low in front, or hung from the ceiling).
- crates/ifc/src/bringing.rs:132 (22 words): Job has no level with a height for the runs. Add levels first, or import the whole model into a new job.
- crates/world/src/building/room_figures.rs:440 (22 words): receptacles: one per 12 ft of wall run, none more than 6 ft from one (NEC 210.52(A)); no door is one run
- crates/cli/src/found.rs:527 (21 words): {n} drawings, {x} of wall. Nothing laid until you say the plan (--plan, or --within). A roof plan's lines aren't walls.
- crates/cli/src/found.rs:542 (21 words): No wall found: lines side by side are in sets of three or more (treads, boards, siding, or a middle line).
- crates/world/src/hidden.rs:96 (21 words): {wall} is bearing, comes down: beam, posts, footings by an engineer, shoring. None in this price unless a line says so.
- crates/app/src/panels.rs:2005 (21 words): B base, SB sink base, DB drawer base, W wall, T tall, F filler, BLB blind, LS turning; number is inches.
- crates/cli/src/found.rs:207 (20 words): Walls don't close: {n} meet nothing; room open there as far as the scan shows (a wall hidden or missing):
- crates/cli/src/found.rs:660 (20 words): Line {x} long in {n} short pieces near {x} (curved wall, bay, door swing). Curve not followed; no wall found.
- crates/cli/src/look.rs:206 (20 words): Corners counted twice ({x}, {x} SF) and inside corners in neither ({x}, {x} SF): {x} SF more than the roof.
- crates/plans/src/found/pieces.rs:479 (20 words): Gap between floor part and under-ceiling part ({x} to {x} up), wall behind: base cabinets and soffit, not a wall.
- crates/world/src/hidden.rs:97 (20 words): {wall} is bearing, cut for {x}: header by an engineer, shoring. None in this price unless a line says so.
- crates/ifc/src/bringing.rs:1624 (20 words): Model level "{called}" at {x} matches no job level: holds {x}; put on the level each stands in. None added.
- crates/ifc/src/entry.rs:357 (20 words): {n} numbers in the file are used by more than one thing; later read, earlier not. Something may be missing.

## Totals

- Messages inventoried: 2638 (rows above, one per source line that says something to a person)
- Over 80 letters: 1301
- Over 160 letters: 224
- Over 250 letters: 35
- Teaching sentences: 251
- Proposed lines over 12 words: 299
- Source files covered: 117

Not covered, and why: strings under 24 letters (short already, and fixed labels are the other worker's); the roofing crate (`crates/roofing`, a separate library with no screen); `crates/world/src/paper/*` and the raw file syntax in `crates/ifc` and BCF (not messages); `crates/app/src/nav.rs`, `glass.rs`, `theme.rs`, `dress.rs`, `skylight.rs` (no sentences); the command line's `usage` help list (one 30,000-letter block, a list of commands, not a message); strings inside test modules and comments. Rows marked "Formula text" are the plain-words descriptions the estimate shows beside a quantity, counted as messages. Several app messages are built from the model's `said()` sentences; those are inventoried under the model file that composes them.

FINISHED
