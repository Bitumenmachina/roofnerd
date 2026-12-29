//! What the command line takes: every verb's own line, and the notes under it. A verb with a word missing prints its own (call 465,
//! row 27 of the judgment); the program with no verb prints every line without its notes.

use buildos_world::name::WORD;
use std::sync::OnceLock;

/// The words typed, for `usage` to answer the verb among them.
static TYPED: OnceLock<Vec<String>> = OnceLock::new();

/// A note longer than this is broken at its clauses.
const LONG: usize = 300;

pub(crate) fn typed(args: &[String]) {
    let _ = TYPED.set(args.to_vec());
}

/// The lines of the verb typed, or every verb's where none was typed or it is none of them.
pub(crate) fn usage() -> String {
    let typed = TYPED.get().map(Vec::as_slice).unwrap_or_default();
    typed.first().and_then(|verb| of_verb(verb, typed.get(1).map(String::as_str))).unwrap_or_else(whole)
}

fn verbs() -> String {
    format!(
        "  {WORD} sample <file>
  {WORD} house <file>
  {WORD} sixteen <file>   (the sample whole house with a made-up price on everything, in all sixteen divisions)
  {WORD} sixteen <file> --assembled   (the same house priced as a job is: the sample assemblies, and a made-up price list of three made-up yards and the estimator's own)
  {WORD} show <file> [<thing>]   (a thing alone, with its rows; a wall also says what stands on it and what it stands on)
  {WORD} set <file> <path> <field> <value|unknown> --status <Known|Assumed|Unknown> --source \"<where from>\" [--line \"<line item>\"] [--with \"name=value\"] [--take-far]
  {WORD} set <file> <item or material, by its name> price <$/unit|unknown> [--supplier \"<name>\"] --status <Known|Assumed|Unknown> --source \"<where from>\"   (the estimator's price, or a named supplier's with --supplier (a supplier new to the job is added); unknown: no price, never $0.00; it says the lines the price prices, on how many things, and the job cost before and after; the same price again changes nothing; a material by its path goes by the same road)
  {WORD} set <file> <thing> made_of \"<material>\" --line \"<line>\"   (the line is priced from that material of the price list, its own price and \"ordered at\" dropped; a price or an \"ordered at\" set on the line makes them its own again)
  {WORD} set <file> <item> priced_as \"<assembly>\"|unknown   (what an item is priced as: an assembly that goes on its kind, which each of it placed takes, those already placed following; unknown: priced as nothing, and what came by it comes off; no --status or --source: it is a name)
  {WORD} set <file> \"<wall, floor, door or window type>\" priced_as \"<assembly>\"|unknown   (what each drawn of the type is priced as: those drawn take it, and each drawn after; one given its own is left; unknown: what came by it comes off)
  {WORD} set <file> <rooms|roofs|roof planes|eaves|rakes|hips|ridges|valleys|low-slope areas> priced_as \"<assembly>\"|unknown   (the same, for a kind of thing that has no type)
  {WORD} check <file>
  {WORD} lines <file>
  {WORD} takeoff <file>
  {WORD} drawings <file>
  {WORD} clashes <file> [--clearance \"2 in\"]
  {WORD} vif <file> [--row <n>]   (what is still to be verified in the field, and the cost impact of each; --row: the line items one row's dollars are, by its place on the list or by its name)
  {WORD} trim <file> [--pieces]   (--pieces: where each piece of outside trim lies, one by one, drawn only where a line item prices it, with each kind's total beside what its lines price; the outside trim's figures, worked from what is drawn and priced by nothing here: each eave's and rake's length and how far it overhangs the wall under it, each wall's outside corners and the corner board they take, each window's and door's casing; a line item names the figure it is priced by, like \"true_length * overhang\")
  {WORD} gable <file>   (each wall that rises to the roof under a rake or the high edge of a shed roof: the gable's area, which a line prices as \"outside_net_area + gable_area\", and the wall's top as points, how far along the wall and how high; a wall under an eave, or with no roof over it, has none and says so; the frame of a gable is not counted)
  {WORD} finishes <file>   (what each wall, roof plane, window and door is finished with, read from what is priced on it)
  {WORD} price <file> [list]   (list: the price list, a row for each material of the job and each item a line is made of or that has a price; what a line waits on is first, what no line is made of last: its unit, the estimator's price and each supplier's, how sure and where from, the lines it prices, the things they are on and the cost impact)
  {WORD} estimate <file> [by-item]   (every line under the thing it is on; by-item: each item once, with its places, division by division)
  {WORD} priced <file>
  {WORD} material <file> \"<name>\" <unit it is bought by: lb, sheet, SF>
  {WORD} proposal <file> [--good-until <2027-01-31>]   (the homeowner's page, as export owner writes it)
  {WORD} line <file> <path> \"<description>\" <a formula, or a measure like \"60 SF\" or a count like \"4\" with --status and --source> [--cost-type <material|labor|...>] [--division <1 to 16>] [--of-material]
  {WORD} remove-line <file> <path> \"<line item>\"   (takes that one line off the thing)
  {WORD} division <file> <path> <1 to 16, or its title> [--line \"<line item>\"]
  {WORD} trade <file> <path> <1 to 16, its title, or a trade of your own like Painter> [--line \"<line item>\"]   (whose crew does a labor line, where it is not its division's)
  {WORD} crew <file>   (each trade: its labor lines, their hours, its rate an hour and what they come to)
  {WORD} crew <file> <trade> <$/hr|unknown> --status <Known|Assumed> --source \"<where from>\"   (what an hour of that trade costs: it prices every labor line of the trade; a rate on a line stands over it)
  {WORD} export crew-rates <file> <out.csv|out.xlsx>   (the crew rates, a row a trade, to fill in and import again)
  {WORD} import crew-rates <file> <a table of crew rates: CSV or XLSX> [--sheet \"<name>\"]
  {WORD} cost-type <file> <path> <material|labor|fabrication|supervision|subcontract|general> [--line \"<line item>\"]
  {WORD} labor <file> <path> <on|off> [--line \"<line item>\"]
  {WORD} apply <file> <path> <assembly> --source \"<who says>\" [--change]   (--change: in place of the assembly it has; lines the two share keep their prices, and take the new assembly's quantity where nobody changed it by hand; each is named with what it was and what it is)
  {WORD} apply <file> <walls|doors|windows|floors|rooms|roof planes|eaves|hips|ridges|...> <assembly> [--source \"<who says>\"]   (once, now, on every one of the kind that has no assembly; one that has one is left; nothing is held for what is drawn after: that is priced_as)
  {WORD} export <prices|assemblies> <file> <out.csv|out.xlsx>
  {WORD} export estimate <file> <out.xlsx|out.csv>   (.xlsx: a workbook whose amounts, recap and price are formulas; .csv: the lines as values)
  {WORD} export ifc <file> <out.ifc>   (the building as an IFC4 model, for another trade or a designer)
  {WORD} export gltf <file> <out.glb>   (the house as one file to look at in a browser, on a phone or in any 3D program, in meters, each wall, floor, roof plane and thing a named part colored by what it is finished in; what it does not carry is said)
  {WORD} export page <file> <out.html> --for <owner|architect|supplier|subcontractor|pm> [--division <1 to 16>] [--system <name, or Plumbing or HVAC>] [--good-until <2027-01-31>]   (the job as one page that party opens in a browser, on a phone, with nothing installed: the house in 3D with a switch for each trade, and what that party is given; none of our prices where its sheet has none)
  {WORD} export bcf <file> <out.bcfzip> [--holes]   (the clashes as an issue list another program opens, each naming its two things as the IFC file does; --holes adds each hole to cut)
  {WORD} export <supplier|subcontractor|pm> <file> <out.xlsx|out.csv> [--division <1 to 16>] [--system \"<name, or Plumbing or HVAC>\"]   (--division and --system cut the subcontractor's list to one trade's or one system's scope; one lens on the estimate: what to quote, with an empty Price column for the yard to fill; the bid request, with a Unit price and an Amount to fill, of every line of the division or system it is cut to, or uncut of the lines of cost type Subcontract; what is drawn of that trade with no price of ours has its row too; the lines, budget and what is to verify)
  {WORD} import prices <file> <a price list, or the sheet to quote filled in: CSV or XLSX> [--sheet \"<name>\"] [--supplier \"<whose prices>\"] [--add] [--take-far] [--status <Known|Assumed> --source \"<where from>\"]
  {WORD} import assemblies <file> <an assembly library: CSV or XLSX> [--sheet \"<name>\"] [--change]   (its headings in any order: Assembly, Goes on, Line, Cost type, Quantity and Unit cost, and any other this program writes; --change: an assembly the job has is changed to the file's, and what is priced with it follows)
  {WORD} import assemblies <file> starter   (the sample library the program ships with: whole assemblies for walls, floors, rooms, roofs, openings and runs, a line in every division, each material line made of a material of the price list, no prices)
  {WORD} import items <file> <an item library: CSV or XLSX, or the word starter for the one the program ships with> [--sheet \"<name>\"]   (the things that can be placed, by trade: each row an item, its kind, what it is drawn as and its sizes; a row whose item the job has changes it)
  {WORD} export owner <file> <out.pdf> [--good-until <2027-01-31>]   (the homeowner's page: the Price, the work by part, the allowances, what is not included and what is still to be checked; no cost, quantity, overhead or profit on it)
  {WORD} export items <file> <out.csv>   (the job's items as that table, to open, change and import again)
  {WORD} export vif <file> <out.xlsx|out.csv>   (what is to verify in the field, as a sheet to print and take to the job: a box to tick, the cost impact, where, what, what to do, and a blank for what was found)
  {WORD} export field-sheet <file> <out.xlsx|out.csv>   (the same list as a sheet to fill on site: a row for each value to measure, the most dollars first, each with a reference of its own and what the job has now; fill As found, Measured by and On)
  {WORD} import field-sheet <file> <filled.xlsx|filled.csv> [--anyway]   (each row with something As found sets that value Known, as a typed measurement does; a row that is refused is named and the others are taken; --anyway puts a row over a value changed or measured since the sheet went out)
  {WORD} export database <file> <my database.xlsx, or a folder>   (every table of the job, items, shapes, where the items connect, assemblies and prices, one tab each, to keep or to take to another program)
  {WORD} import database <file> <my database.xlsx, a folder of tables, or starter>   (each tab by its own table, whole or not at all; a tab or a column it does not know is named and left alone)
  {WORD} export shapes <file> <out.csv>   (the shapes the job's items are drawn as, one row a block: each figure a formula in width, depth and height, such as min(100 mm, 0.14 * height); across from the middle, back from the back, up from the foot; the rest of the catalog with the items)
  {WORD} export cabinet-rules <file> <out.csv|out.xlsx>   (how the codes of cabinets are read, one row a rule: the letters (B, SB, W), what it is, how its number reads, its width, depth and height, where it stands, what it is drawn as and the widths stocked, each Assumed; to open, change and import again)
  {WORD} import cabinet-rules <file> <a table of cabinet rules: CSV or XLSX, or the word starter for the one the program ships with> [--sheet \"<name>\"]   (a code the catalog has not is made by its rule when a run asks for it; boxes already made keep their sizes)
  {WORD} import shapes <file> <a shape table: CSV or XLSX> [--sheet \"<name>\"]   (shapes of your own, for items to be drawn as; import them before the items that name them; a shape that cannot be worked is not used and says which block and which figure)
  {WORD} items <file> [\"<item>\"]   (the job's items, trade by trade, each with how many connections it has and, after them, how many of the sample items have none; with an item's name, its shape's blocks and its connections at its sizes, each between its figures)
  {WORD} connection <file> \"<item>\" add \"<name>\" --takes <pipe|duct|conduit|power> [--carries <cold|hot|waste|vent|storm|gas>] [--goes <in|out|both>] --across \"-4 in\" --back \"0\" --up \"height - 12 in\" [--faces <back|front|left|right|up|down>] [--size \"1/2 in\"] --status Assumed --source \"<where from>\"   (a place on the item where a pipe, a duct, a conduit or power meets it: across from the middle, back from the back, up from the foot, each a formula in width, depth and height, and on or inside the item at its own size; every one placed from the item has it, and it says how many)
  {WORD} connection <file> \"<item>\" set \"<name>\" <takes|carries|goes|across|back|up|faces|size> \"<value>\" [--status Assumed --source \"<where from>\", for a size]   (one thing about a connection changed; a size typed with nothing else says it was typed at the command line; those placed from the item follow, and a run left standing off its connection is counted)
  {WORD} connection <file> \"<item>\" take \"<name>\"   (a connection taken away from the item and from what is placed from it)
  {WORD} export connections <file> <out.csv>   (where the job's items connect, one row a connection, to open, change and import again)
  {WORD} import connections <file> <a connections table: CSV or XLSX, or the word starter for the one the program ships with> [--sheet \"<name>\"]   (an item that has connections already keeps them when the sample ones come in; one that is not in the job is not used)
  {WORD} shape <file> [\"<shape>\"]   (the job's own shapes; with a name, its blocks, and the items drawn as it)
  {WORD} shape <file> keep \"<item>\" \"<new name>\"   (the shape the item is drawn as is copied into the job under a new name, and the item is drawn as the copy)
  {WORD} shape <file> add \"<shape>\" [--made lumber|countertop|porcelain|fabric|steel|enamel]   (a block the whole size of the item)
  {WORD} shape <file> set \"<shape>\" <block> \"<across from|across to|back from|back to|up from|up to|made of|form|there when>\" \"<value>\"   (form: box or round; there when: none for always; a figure is a formula in width, depth and height)
  {WORD} shape <file> take \"<shape>\" <block>   (a block taken away; the others are numbered again; a sample shape is never changed: keep it first)
  {WORD} import prior <file> <an estimate made before: CSV or XLSX> [--sheet \"<name>\"] [--name \"<what to call it>\"] --status <Known|Assumed> --source \"<where from>\"
  {WORD} import bid <file> <the bid request filled in: CSV or XLSX> --from \"<whose bid>\" [--tab \"<name>\"]   (a subcontractor's bid, by the row or one Total, kept beside the estimate and in none of its figures until it is awarded; a second from the same name on the same scope takes the first's place)
  {WORD} bids <file> [--division <1 to 16>]   (the bids on the job, each beside the Estimate for the same lines)
  {WORD} award <file> <bid> --status <Known|Assumed> --source \"<where from>\" [--beside]   (the bid taken: its Total is in the price in place of our figures for the lines it prices; --beside: awarded, and no figure of the estimate moves)
  {WORD} decline <file> <bid> --status <Known|Assumed> --source \"<where from>\"   (the bid not taken; one that was in the price is out of it, and our figures are back)
  {WORD} import scan <file> <a scan: a PLY, LAS, LAZ or E57 point cloud> --level <level> [--units m|ft] [--up z|y] [--cut \"4 ft\"]   (a scan of the building, cut above its floor into a sheet to trace over: to scale, in the scan's own place, Assumed; taken as meters with z up unless said, or unless a LAS or LAZ file says its own unit, which is then said; a LAZ or E57 that cannot be read is said so and what to save it as)
  {WORD} find-walls <file> <a scan: a PLY point cloud> --level <level> [--units m|ft] [--up z|y] [--by-ceiling] [--lay [--outside \"<wall type>\"] [--take <n>] [--anyway]]   (the walls, doors and windows a scan shows, said in full and not laid; --by-ceiling finds them by the points near the ceiling, where furniture does not reach: the dense parts of those points laid on the plan, their outlines made straight, opposite faces paired into walls; --lay lays them with the model's own wall, door and window, all Assumed, sourced to the scan: two faces make a wall and give its thickness, a wall seen from one side is laid as the wall type named with --outside, and not laid without one; what stood short of the ceiling is not a wall, and what is not seen behind something is taken as wall, both said)
  {WORD} find-walls <file> <a drawing of the job, scaled> [--plan <n>] [--within \"x,y\" \"x,y\"] [--dimensions] [--scale-by <n> [--anyway]] [--lay [--take <n>] [--doors \"<head>\"] [--windows \"<sill>\" \"<head>\"]]   (the walls, doors and windows a drawn plan shows, said in full and not laid; a sheet of more than one drawing of like size (a plan and a roof plan), or where the wall found outside the largest drawing is half of it or more, says so and lays none until --plan <n> (the drawings are numbered, largest first; it takes that drawing's walls and no others) or --within (two corners, in feet on the plan; it says which walls it cuts) says which is the plan; walls within 8 ft of one another are one drawing, and a gap in a wall wider than 8 ft is an opening only where something is drawn in it, else two walls; a wall drawn with its faces twice is found once, and says how many pairs of lines were joined; lines inside a wall with a room on both sides and its faces running on past them (a shower's glass) are no window, and a tag is no opening; where the page holds its dimensions as words, --dimensions lists each string with where it is and the line it stands by, and the scale most of them give, and says which do not agree, and --scale-by <n> scales the sheet by one (Assumed, its source the string; nothing else is changed, and what was traced or laid at the scale it had is named as not moved; a scale that is Known is not replaced unless you say --anyway; a lone string is said to be alone; a string of no length, inches alone or metric is counted and not used); the drawing is a PDF with lines of its own, and must have its scale; two lines a wall's thickness apart make a wall and give its thickness, a line across ends it, evenly spaced lines (treads, boards) are not walls, a pair that meets nothing is in doubt and laid only with --take; a break in both lines is a door, or a window if lines are drawn across it inside the wall, and a pier between two openings is part of its wall however short; a wall drawn in its layers (several lines a side) is one wall, a line already a wall's face is no second wall, and a house drawn with one line a wall is told so; a wall's lines are solid, so dashed lines (a beam, cabinets above, a property line, a wall to be demolished) are never walls and are said as what they may be; where part of the sheet is a picture, or a clip or the page's edge cuts the lines off, it says so and the walls are not said to close; a scale no drawing is made at is cautioned, with the nearest; a sheet not lined up with the job says where it lays the walls; a plan gives no head or sill, so --doors and --windows say them (each above the floor, a head above its sill) and an opening they do not say is not laid, the walls then standing across it; dimension lines, lettering, the border, the title block and the key are left out and counted, and what could not be told is said with where; --lay lays them with the model's own wall, door and window, all Assumed, sourced to the sheet, and a second laying from the same sheet is refused)
  {WORD} import spec <file> <a maker's sheet: PDF> [--page <n>] [--as <equipment|fixture|furnishing>] [--name \"<what it is called>\"] [--model \"<model>\"]   (an item to place: its name, maker, model, width, depth, height and weight read off the sheet, each Assumed and sourced to its line; what is not found, and a range, is Unknown; the lines with a figure not read are quoted; a sheet of more than one model lists them, and --model says which)
  {WORD} import maker-model <file> <a maker's model: IFC2x3 or IFC4> [--as <equipment|fixture|furnishing>]   (items to place, one for each kind of thing in a maker's own model, which needs no building and no level and places nothing: its sizes are the extent of its body, its maker and model are read off the model's manufacturer information, where it connects is read off its connection points; each Assumed and sourced to the file, what the model does not say Unknown; an item is drawn as a box of its sizes, and the body's own shape is not kept; a thing of no stated kind is left out and named unless --as says what such things are; a name the catalog has is refused for that item and the rest come in)
  {WORD} import maker-model <file> <a maker's OBJ, STEP or DWG file> --as <equipment|fixture|furnishing> [--unit <in|ft|mm|cm|m>] [--up y] [--name \"<name>\"]   (one item, sized by the extent of its body; the file does not say what the thing is, so --as does; an OBJ file states no unit and without --unit its sizes are Unknown; --up y is for a file that stands on y; the body is read apart, under a limit of 60 s and 2 GB)
  {WORD} import ifc <file> <a model: IFC2x3 or IFC4> --status <Known|Assumed> --source \"<where from>\" [--only runs | --take [--take-out]]   (this job's own model, come back with changes, says thing by thing what differs and changes nothing; --take makes those changes, each with the file as its source, and says what it leaves; what is in the job and not in the model stays and is named, and goes only with --take-out, with the dollars that go with it; --only runs: of a model another trade made of the same building, only its runs and what they serve: ducts, pipes, conduit and cable, their fittings, every fixture and piece of equipment, whether a run reaches it or not (an air handler is wanted before its ducts are drawn), their systems and what is connected to what; its walls, floors, roofs, footings, doors, windows and rooms are not asked for and are counted as that; no level is added, a run on a level at a height the job does not have goes on the job's level it stands within; it says how many clashes the things brought in make with what the job has, by kind, and the job's own count of each before and after)
  {WORD} plan-set <file> <level> <out.pdf> [--scale \"1/4\"] [--paper \"ARCH A\"] [--date <the day>] [--list]   (the plan of a level as it stands, the demolition plan and the proposed plan, a page each, as line work to print: walls joined, doors and windows, room names and areas, a dimension along each wall (VIF after a length that is not Known), a title box and notes; 1/4 in to the foot unless said (1/8, 3/16, 1/4, 3/8, 1/2); the smallest of ARCH A, B, C and D it fits unless said; a level with no mark on anything gets one page, FLOOR PLAN; --list says what is on each page, wall by wall; the name ends .pdf; a plan set already there is written over and it says so, and a file there that is not a PDF is not; the job is not changed)
  {WORD} page <file> [--page <n>] [--lines [--longer-than <points>]] [--png <out.png>]   (what a page of a PDF holds as this program reads it: its size, the straight lines it draws; --png writes the page as a picture)
  {WORD} marks <a marked-up PDF> [--page <n>]   (the measured marks on a page, in the page's own order: each length, run of lengths, area and count with its label and the figure the mark itself says, and where it is; a note that measures nothing is a note; where a mark's points, at the scale it carries, work out to another figure, both are said and the mark is flagged; what cannot be read is named and why)
  {WORD} import marks <file> <a marked-up PDF> [--page <n>] [--counts]   (each measured mark a line of the estimate under the file's name: its label, its figure in LF, SF or EA, Assumed, naming the mark, the page and the file, not priced, with no division until one is set; symbols of one label are one count, which the file does not state and so comes in as a line only with --counts (the line says how many symbols of which label it counted); brought in again, a mark is known by its name in the file and is not added twice, a figure that changed moves its line, a mark gone from the file is named and its line left; what cannot be read is named and left out)
  {WORD} compare <file>
  {WORD} builder <file> [\"<name>\"|none]   (whose price it is: said on the homeowner's page, the proposal, a bid request and the PM's sheet)
  {WORD} me \"<name>\" \"<trade>\"   (who is working on this machine, said in the source of each change made from then on; me alone says who; me none forgets)
  {WORD} copy <job> <file> --for \"<party>\" [--with <hours|price|costs>]   (a copy of the job for another party, which says which job it was made from and when: every thing, line and quantity, and that party's own prices; no hours, no costs, no markup and no other party's prices; --with hours: your hours and production rates too; --with price: the price and each part's price, as sent, and nothing they are made of; --with costs: your unit costs, labor rates, hours, overhead and profit, and the price)
  {WORD} compare <job> <copy>   (a copy that came back: what it added, removed and changed, what both changed, and the job cost with each taken)
  {WORD} take <job> <copy> --all | --only \"<name>\" \"<name>\" | --but \"<name>\" | --use-copy \"<row>\"   (the copy's changes made in the job, each taken or left; what both changed is left, or the copy's side of one row of it taken with --use-copy)
  {WORD} taken <job>   (what was taken into the job from its copies, the newest first: the day, who took it and whose copy, and each change with what it was before)
  {WORD} options <alternate> <alternate> [<alternate>]   (two or three alternates of a job, each a job file, set side by side: each room's floor area, the walls by what the work does to them, the job cost and each division; the last less the first, and the lines each job cost leaves out; nothing is changed)
  {WORD} rename <file> \"<item>\" \"<new name>\"   (an item called something else: each of it placed is called that too, and the price list has it under the new name)
  {WORD} remove-cabinet-rule <file> <code>   (a cabinet rule taken away: a rule of the job's own goes; one of the program's own that the job changed goes back to the program's own; one the job does not carry is said to be the program's own and is left; boxes already made by it stay in the catalog)
  {WORD} price-item <file> \"<item>\" '$180' --status <Known|Assumed|Unknown> --source \"<where from>\"   (one price on the line named for the item, on every one of it set in the job; it says how many; one placed with no line that buys it is given one, and an item priced before it is placed has its price when it is; a box set later in a run of cabinets takes none)"
    )
}

/// What draws; `DRAWING` is said of each.
fn drawing() -> String {
    format!(
        "  {WORD} new <file> \"<title>\"
  {WORD} level <file> \"<name>\" --elevation \"0 ft\" --height \"9 ft\"
  {WORD} type <file> wall \"<name>\" --thickness \"6 in\"
  {WORD} type <file> floor \"<name>\" --thickness \"4 in\"
  {WORD} type <file> <door|window|opening> \"<name>\" --width \"3 ft\" --height \"7 ft\" [--operation <swing|pair|sliding|pocket|bypass|bifold|overhead>]   (--operation: how a door of it opens, a door's alone; only one that swings has a hinge, a swing and a hand)
  {WORD} type <file> <duct|pipe|conduit|cable> \"<name>\" (--round \"6 in\" | --width \"12 in\" --depth \"8 in\")
  {WORD} system <file> \"<name>\" \"<Supply Air|Domestic Cold Water|...>\"
  {WORD} wall <file> <level> <type> --points \"0,0 20,0 20,10\" [--closed] [--face outside|inside|center] [--side left|right] (--height \"9 ft\" | --top <level>)   (the points are on the walls' center line unless --face is given: outside or inside, the face the dimensions are to; a run that does not close says which side of the points its walls are on, --side left or right, walking the points in order; it says each wall's length)
  {WORD} type <file> footing \"<name>\" --width \"24 in\"
  {WORD} type <file> <beam|post|pad> \"<name>\" (--round \"6 in\" | --width \"3 1/2 in\" --depth \"11 7/8 in\") [--weight \"18 lb/ft\"]   (a beam's, a post's or a pad footing's section, typed: nothing here sizes anything; --weight is a beam's, what a foot of it weighs)
  {WORD} beam <file> <level> <type> --points \"12,0 12,16\" --top \"9 ft\"   (a beam for each pair of points, its top that high above the level's floor)
  {WORD} post <file> <level> <type> --at \"12,0\" [--height \"8 ft\"] [--base \"0 ft\"]   (with no height it stands to its level's height, Assumed)
  {WORD} pad <file> <level> <type> --at \"12,0\" --thickness \"18 in\" --top \"-1 ft\"   (a pad footing: a post laid flat; its top above the level's floor, below it a minus height)
  {WORD} carries <file> [<level or wall>]   (for each wall, what is drawn standing on it and what it stands on, worked from the levels above and below and the roof; it is what is drawn and no engineer's finding; and how many walls whose bearing is not said have something standing on them)
  {WORD} structure <file>   (what carries the building, for the engineer: the walls the work opens, each beam, post and pad footing with its size, how sure that is and where it came from; and how many are to be sized)
  {WORD} footing <file> <level> <type> --points \"0,0 40,0 40,28\" [--closed] --depth \"12 in\"   (strip footings under a level's floor; the type gives the width)
  {WORD} <door|window|opening> <file> <wall> <type> (--offset \"5 ft\" | --at \"5,0\") --sill \"0 ft\" [--hinge <first|second>] [--swing <left|right>]   (--offset: to its center, along the wall's line from its first point; opening: a cased opening, a pass-through or an arch, with no door or window in it; a door's --hinge: the end of the wall's line its hinges are nearer; --swing: the side of that line, first end to second, it opens to; its hand is worked out from the two, and set changes either)
  {WORD} floor <file> <level> <type> (--walls [--at \"60,10\"] [--open \"20,20\"] [--edge <outside|center>] | --points \"0,0 30,0 30,20 0,20\")   (--walls: the outline the level's walls enclose, followed when they change; --at: the outline that point is in, the largest without it; --open: a closed space left out of the floor, by a point in it; --edge: to the outside face or the center lines of the walls, by its type's words without it)
  {WORD} room <file> <level> \"<name>\" --at \"6,8\"
  {WORD} room-line <file> <level> --points \"24,0 24,16\"   (a room divider: parts the rooms of a level where no wall stands: one for each pair of points that follow one another; it is no wall, and is not priced or counted)
  {WORD} low-slope <file> \"<name>\" --points \"0,0 48,0 48,48 0,48\" --pitch 1/4:12 --height \"11 ft\"   (a low-slope roof: its outline, the slope it finishes at, how high its deck is)
  {WORD} drains <file> <low-slope area> --at \"24,24\" --at-drain \"1/2 in\"   (its roof drains; the tapered insulation is laid out to them at the area's pitch, NRCA's four-way layout)
  {WORD} roof <file> \"<name>\" --points \"0,0 30,0 30,20 0,20\" --pitch 6:12 --eave-height \"8 ft\" [--overhang \"1 ft\"] [--height-above-plate \"2 in\"] [--over]   (a hip roof over its footprint: every edge rises at the pitch; the points are the eave line, or, with an overhang, the walls' corners, and the eaves go out from the walls' outside face; the height above plate is plumb from the top outside edge of the plate to the rafter's top edge, 0 ft where none is said; both are changed afterwards by set <file> <roof> overhang or height_above_plate; a roof over ground another roof is over is refused, unless --over says it is meant: a dormer, a lower roof under a higher)
  {WORD} run <file> <level> <duct|pipe|conduit|cable> <type> --points \"2,2 14,2\" --height \"8 ft\" [--system <system>]
  {WORD} run <file> <level> <duct|pipe|conduit|cable> <type> --points \"6,5\" --height \"2 ft\" --rises-to \"9 ft\" [--system <system>]   (a riser: one upright piece, from one height up to the other; pieces end to end are one riser)
  {WORD} place <file> <level> <fixture|equipment|furnishing> \"<what>\" --at \"14,7\" --offset \"0 ft\" [--size \"2,2,6\"] [--system <system>]
  {WORD} place <file> <level> <item> --at \"x,y\" [--offset \"0 ft\"] --status <Known|Assumed> --source \"<where from>\"   (one of an item made from a maker's sheet: its size is the item's)
  {WORD} cabinets <file> <level> <wall> --in <room> --from \"1 ft\" --boxes \"B18 SB36 B24\" [--countertop] --status <Known|Assumed> --source \"<where from>\"   (a run of cabinet boxes by their codes, side by side along the wall's face on the room's side, backs to the wall, from so far along the wall from its first end; base and tall boxes stand on the floor, wall boxes (W...) hang 54 in up; each box carries one line, 1 EA, Division 12, to be priced; any item of the job goes in by its name, a name with a space or a comma in square brackets (\"B18 [Dishwasher] SB36 [Range, 30 in]\"), standing on the floor like a base box; --countertop sets one over the base boxes and what stands no taller than they do, 25 1/2 in deep; a box that would stand in another thing, or across a window, is refused; it says the run's length and what is left to the corner)
  {WORD} drawing <file> <level> \"<name>\" --file <a PDF, PNG, JPEG, TIFF or CAD drawing (DXF) of the plan> [--page 1]   (a TIFF may be of several pages: --page picks one; the measured marks of a marked-up PDF are kept with the sheet; a CAD drawing comes in at true size where it says what it is drawn in, its scale Assumed from that; its layers come with it, the ones its file has off off; what it holds that is not brought in is counted by kind; a DWG, a Revit or a SketchUp file is refused by name, with what to save it as)
  {WORD} layers <file> <drawing>   (a CAD drawing's layers, each on or off, with what it holds)
  {WORD} layer <file> <drawing> \"<layer>\" <on|off>   (a layer of a CAD drawing switched; what is off is not among the lines to snap to, and the walls finder does not see it)
  {WORD} export dxf <file> <out.dxf> --level <level>   (the plan of a level as a CAD drawing, in inches at true size: walls as drawn on plan, doors, windows, room names and areas, things set in place as outlines, runs by their centerlines, each on a layer named the way US practice names them; what is not written is said)
  {WORD} calibrate <file> <drawing> --from \"126,90\" --to \"666,90\" --distance \"30 ft\"   (two places on the page and the dimension between them)
  {WORD} lineup <file> <drawing> --page-point \"126,126\" --plan-point \"0,0\"
  {WORD} mark <file> <path> [<path> ...] <new|existing|demolish|temporary> [--clear|--keep]   (what the work does to a thing; --clear takes the lines for building it off, --keep leaves them priced as work done to it; what is to demolish bounds no room and is in nothing's way; a thing with no mark is new)
  {WORD} turn <file> <fixture or equipment> --by <degrees> --status <Known|Assumed> --source \"<where from>\"   (turned that many degrees counter-clockwise from east, and further than it was; 90 is a quarter turn; what is joined to its connections is not moved)
  {WORD} move <file> <door or window> (--by \"5 ft east\" | --offset \"6 ft\" [--to <wall>]) --status <Known|Assumed> --source \"<where from>\"   (a door or a window slid along its wall, or put at a distance from the first end of its wall, or put in another wall; its middle is what is measured; refused where it would run past an end of its wall or lie over another opening, saying by how much; each wall's face less openings follows)
  {WORD} copy <file> <thing> --by \"6 ft north\" [--source \"<who copies>\"]   (a copy is Assumed whatever it was copied from, and says what it was copied from; a wall is copied with its doors and windows; a fixture, equipment, a furnishing, a run, a footing or a wall)
  {WORD} repeat <file> <thing> --times 4 --apart \"3 ft east\" [--source \"<who copies>\"]   (a row of copies, each that far from the last; all of it or none, and a refusal says which copy)
  {WORD} try <file> <wall|door|window|run|place|move|turn|copy|repeat> <as that verb takes it>   (what it would make, what it would clash with, what hole it would cut, or why it would be refused; the file is not changed; any other verb that makes or takes away a thing (floor, room, footing, level, remove, ...) is tried on a copy and says what the verb says)
  {WORD} find <file> \"<words>\"   (every level, room, thing, type, item, system and line of the estimate with those words in its name: the whole name first, then names that begin with it, then names with every word)
  {WORD} move <file> <path> --by \"3,2\" [--alone]   (a wall takes with it the ends of the walls that meet it, and says which followed; --alone moves it and nothing else)
  {WORD} measure <file> <path> \"<the value, as it is listed: level height, sill, ...>\" <what was read: 8' 10 1/2\", or same> [--anyway: take a reading over twice or under half what was drawn] [--to <bottom|center|top>] [--line \"<line item>\", for a value entered on it]  --source \"<who measured, or with what>\" [--on <the day, 2026-12-20; today where none is given>]
  {WORD} remove <file> <path>
  {WORD} fitting <file> <level> --at \"10,2\" [--height \"8 ft\"] [--kind <elbow|tee|cross|transition|coupling>]
  {WORD} fitting <file> --all [--system <system>]
  {WORD} connect <file> <fixture or equipment> <run>
  {WORD} size <file> <duct, pipe or conduit> \"<8 in round, 16 x 8 in, or 3/4 in>\"   (another size for a run)
  {WORD} split <file> <run> --at \"6,2\""
    )
}

const DRAWING: &str = "each but new and system takes --status <Known|Assumed> --source \"<where from>\"; points are x,y in feet";
const TRACING: &str = "tracing: wall, floor, door, window, room, run and place take --on <drawing> in place of --status and --source; their points are then places on the drawing's page";
const TRACED: [&str; 7] = ["wall", "floor", "door", "window", "room", "run", "place"];

const FIELDS: &str = "fields:
  pitch (6, 6:12, 1/4:12)
  joists_span (\"the short way\" or \"the long way\": which way a floor's joists run)
  edge (outside or center: which line of its walls a floor laid by them is measured to)
  joists_bear_on (the walls and beams of the job a floor's joists bear on between their ends, by name, parted by commas)
  type (a beam's, a post's or a pad footing's, another type of its kind)
  height, eave_height, on a roof drawn from its footprint edge:<n> (a pitch, or gable) and move:<n> (how far that edge moves out, like \"6 in\")
  stretch_out (2.5 ft, 30 in, 19 1/2\", 25' 6 1/2\")
  assembly, wbs, allowance (28, $28.00/SF; or off)
  carry (allowance or lines: which of the two is the price of a thing with an allowance, or of every one of a kind: walls, floors, roofs, rooms; carry and off take no --status and no --source)
  material (a material's name)
on the job:
  overhead (10)
  profit (8)
on a material:
  price ($4.10/lb)
  order (\"1.25 lb/SF\", \"30 SF/sheet\")
  quote ($4.25/lb --supplier \"<name>\")
on a line item (--line):
  a stretch-out and the quantity that uses it go on together (set <file> <path> quantity \"plan_length * stretch_out\" --line \"<line>\" --with \"stretch_out=19 1/2 in\"); once it is on, stretch_out alone changes it
  quantity (\"plan_length * stretch_out\")
  waste (10)
  order (\"30 SF/sheet\", \"1.25 lb/SF\")
  unit_cost (4.25, $4.25/SF)
  or a value the formula names (spacing \"12 in\")";

/// Whether a word of a usage line is the word typed: itself, or one of `<door|window|opening>`.
fn is_word(of: &str, typed: &str) -> bool {
    of == typed || of.strip_prefix('<').and_then(|w| w.strip_suffix('>')).is_some_and(|w| w.contains('|') && w.split('|').any(|w| w == typed))
}

/// A line of the usage apart from the note after it.
fn apart(line: &str) -> (&str, Option<&str>) {
    line.split_once("   (").map_or((line, None), |(line, note)| (line, Some(note.strip_suffix(')').unwrap_or(note))))
}

fn of_verb(verb: &str, second: Option<&str>) -> Option<String> {
    let verb = match verb {
        "storey" => "level",
        "class" => "cost-type",
        verb => verb,
    };
    let (all, drawn) = (verbs(), drawing());
    let word = |line: &str, n: usize| line.split_whitespace().nth(n).map(str::to_string).unwrap_or_default();
    let its = |text: &str| text.lines().filter(|l| is_word(&word(l, 1), verb)).map(str::to_string).collect::<Vec<_>>();
    let (mut lines, draws) = (its(&all), its(&drawn));
    let a_drawing = !draws.is_empty();
    lines.extend(draws);
    if let Some(second) = second {
        let narrower: Vec<String> = lines.iter().filter(|l| is_word(&word(l, 2), second)).cloned().collect();
        if !narrower.is_empty() {
            lines = narrower;
        }
    }
    if lines.is_empty() {
        return None;
    }
    let mut out = String::from("usage:");
    for line in &lines {
        let (line, note) = apart(line);
        out.push('\n');
        out.push_str(line);
        match note {
            Some(note) if note.len() > LONG => {
                for clause in note.split("; ") {
                    out.push_str("\n      ");
                    out.push_str(clause);
                }
            }
            Some(note) => out.push_str(&format!("   ({note})")),
            None => {}
        }
    }
    if a_drawing && !matches!(verb, "new" | "system") && lines.iter().any(|l| !l.contains("--status") && !l.contains("--source")) {
        out.push_str(&format!("\n  {DRAWING}"));
    }
    if TRACED.contains(&verb) {
        out.push_str(&format!("\n  {TRACING}"));
    }
    if verb == "set" {
        out.push_str(&format!("\n\n{FIELDS}"));
    }
    Some(out)
}

fn whole() -> String {
    let bare = |text: String| text.lines().map(|l| apart(l).0.to_string()).collect::<Vec<_>>().join("\n");
    format!("usage:\n{}\n\ndrawing ({DRAWING}):\n{}\n  {TRACING}\n\n{FIELDS}\n\nA command typed alone says what it takes, with its notes: {WORD} set", bare(verbs()), bare(drawing()))
}
