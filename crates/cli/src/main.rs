//! The command line over the job world. It reads and edits the same saved job the
//! desktop application will.
//!
//!   buildos sample <file>                      write the sample job
//!   buildos house <file>                       write the sample whole house, with its MEP
//!   buildos takeoff <file>                     each storey's walls and floors, and each system's runs by size
//!   buildos show   <file>                      every element and value, flagged
//!   buildos set    <file> <path> <field> <value|unknown> --status <Known|Assumed|Unknown> --source "<where from>" [--line "<cost line>"]
//!
//! A value is typed the way the drawing or the tape gives it and is kept in that unit:
//! a length as `2.5 ft`, `30 in`, `19 1/2"` or `25' 6 1/2"`; a pitch as `6`, `6:12` or
//! `1/4:12`. A length with no unit is refused, never read as feet.
//!
//!   buildos check  <file>                      load, re-derive, confirm the file is exactly what a save would write
//!   buildos lines  <file>                      the lines the planes imply, set against the lines entered
//!   buildos apply  <file> <path> <condition> --source "<who says>"   give an element a condition's cost lines
//!   buildos roof   <file> <name> --points "0,0 40,0 40,30 0,30" --pitch 6:12 --eave-height "10 ft" [--overhang "1 ft"] --status <S> --source "<where from>"
//!                                                a new roof solved from a footprint (coordinates in feet): the points are the
//!                                                eave line, or with an overhang the walls' corners
//!
//! On a roof solved from a footprint, `set` also takes `edge:<n>` (a pitch, or `gable`) and
//! `move:<n>` (a length; the edge moves out by it, in if it is negative), and solves again.

use buildos_world::name::WORD;
use std::fmt::Write as _;
use std::io::Write as _;
use std::process::ExitCode;

mod cad;
mod copyback;
mod feel;
mod found;
mod marks;

use buildos_world::value::Status;
use buildos_world::units::{self, Len};
use buildos_world::{file, plans, roof, sample, solve, view, Footprint, Rise, Val};

/// Print a line. A reader that has stopped listening (`| head -1`) is not an error and
/// must not be a panic, which is what `println!` makes of it.
macro_rules! say {
    ($($arg:tt)*) => {{
        let _ = writeln!(std::io::stdout(), $($arg)*);
    }};
}

mod crew;
mod drawing;
mod look;
mod money;
mod show;
mod tables_cmd;

use drawing::*;
use look::*;
use money::*;
use show::*;
use tables_cmd::*;

fn main() -> ExitCode {
    // An argument that is not text is refused, not a panic.
    let mut args: Vec<String> = Vec::new();
    for a in std::env::args_os().skip(1) {
        match a.into_string() {
            Ok(s) => args.push(s),
            Err(bad) => {
                eprintln!("{WORD}: the argument {:?} is not readable text", bad.to_string_lossy());
                return ExitCode::FAILURE;
            }
        }
    }
    // Not a verb a person types: the program run again to read a maker's body apart, under a limit (call 302; buildos_bodies::apart).
    if args.first().map(String::as_str) == Some("body-reader") {
        return ExitCode::from(buildos_bodies::child_main(&args[1..]) as u8);
    }
    // Who is working on this machine is said in the source of each change (contract 379C); with no name kept, nothing is.
    let args = if args.first().is_some_and(|a| a == "me") { args } else { copyback::signed(args) };
    let before = job_before(&args);
    match run(&args) {
        Ok(()) => {
            // A kind carried at once says each thing it changed itself.
            let verb = if carries_a_kind(&args).is_some() { Some(CARRY_A_KIND) } else { args.first().map(String::as_str) };
            for said in before.map(|(path, was)| replied(&path, &was, verb)).unwrap_or_default() {
                say!("  {said}");
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{WORD}: {}", plainly(&e, &args));
            ExitCode::FAILURE
        }
    }
}

/// `set <file> walls carry lines`, as `replied` is told of it.
const CARRY_A_KIND: &str = "carry a kind";

/// The kind a `set <file> <kind> carry <lines or allowance>` names; None for any other command.
fn carries_a_kind(args: &[String]) -> Option<buildos_world::Kind> {
    match args {
        [verb, _, element, field, ..] if verb == "set" && field == "carry" => buildos_world::editing::kind_said(element),
        _ => None,
    }
}

/// `set <file> walls allowance 24`: an allowance is put on one thing at a time, and how, on the first of them (contract
/// 499O point 6). None where the words name no kind, or a kind that takes none.
fn allowance_on_a_kind(path: &str, element: &str, value: Option<&str>) -> Option<String> {
    let kind = buildos_world::editing::kind_said(element).filter(|k| k.allowance_by().is_some())?;
    let (mut job, _) = read(path).ok()?;
    let Some(first) = view::elements(&mut job).into_iter().find(|e| e.kind == kind) else { return Some(format!("this job has no {}", kind.said())) };
    let typed = match value.map(str::trim) {
        Some(v) if v.eq_ignore_ascii_case("off") => "off".to_string(),
        v => format!("{} --status Known --source \"<where from>\"", v.unwrap_or("<rate>")),
    };
    Some(format!("an allowance is put on one {} at a time, and none was changed. On {}: {WORD} set {path} {} allowance {typed}", kind.said(), first.name, first.path))
}

/// The job file a command was given and its text as it stood: the first of its words that
/// names one. None where there is none.
fn job_before(args: &[String]) -> Option<(String, String)> {
    args.iter().skip(1).take(2).find_map(|path| {
        let text = std::fs::read_to_string(path).ok().filter(|t| t.contains("\"pl::"))?;
        Some((path.clone(), text))
    })
}

/// What a command that changed the job is to say after its own reply: what carries each thing with an allowance that it
/// touched (`carried_said`), and what it put in the price twice, or may have (call 480 point 6).
fn replied(path: &str, before: &str, verb: Option<&str>) -> Vec<String> {
    let holds = |text: &str| text.contains(buildos_world::components::K_ALLOWANCE);
    let Some(now) = std::fs::read_to_string(path).ok().filter(|now| *now != before) else { return Vec::new() };
    let priced = |text: &str| holds(text) || text.contains(buildos_world::components::K_COST);
    if !priced(&now) && !priced(before) {
        return Vec::new();
    }
    let Ok((mut is, _)) = file::load(&now) else { return Vec::new() };
    let twice = view::pricing(&mut is).counted_twice_said();
    let allowances = holds(&now) || holds(before);
    if twice.is_empty() && !allowances {
        return Vec::new();
    }
    let Ok((mut was, report)) = file::load(before) else { return Vec::new() };
    let mut out = if allowances { carried_said(path, &mut was, &report, &mut is, verb) } else { Vec::new() };
    if !twice.is_empty() {
        out.extend(view::newly_twice(&view::pricing(&mut was).counted_twice_said(), &twice));
    }
    out
}

/// What a command that changed the job is to say of each thing with an allowance that it
/// touched: what carries it, what its lines come to, how many are to price and the
/// difference (call 462 point 1), and where every line is priced or the allowance is of
/// nothing, what is typed next. A job saved before the choice was kept says once which of
/// its things are carried by their lines (point 5).
fn carried_said(path: &str, was: &mut buildos_world::Job, report: &file::LoadReport, is: &mut buildos_world::Job, verb: Option<&str>) -> Vec<String> {
    let mut out: Vec<String> = report.carried_by_lines_said().into_iter().collect();
    let before = view::carry_states(was);
    let changed = if verb == Some(CARRY_A_KIND) { Vec::new() } else { view::carry_changed(&before, view::carry_states(is)) };
    const MOST: usize = 3;
    for e in changed.iter().take(MOST) {
        out.extend(e.carry_said());
        if e.not_new.is_some() {
            continue;
        }
        if e.allowance.as_ref().and_then(|d| d.value).is_none_or(|x| x == 0.0) {
            out.push(format!("  to take it off: {WORD} set {path} {} allowance off", e.path));
        } else if e.allowance_stands() && e.live > 0 && e.to_price == 0 && e.no_type == 0 {
            out.push(format!("  to have its lines carry it: {WORD} set {path} {} carry lines", e.path));
        }
    }
    if changed.len() > MOST {
        out.push(format!("and {} more with an allowance: {WORD} price {path}", changed.len() - MOST));
    }
    // An allowance that a mark took out of the price, or put back in it: what the job cost was and is (call 480 point 2).
    if verb == Some("mark") && changed.iter().any(|e| before.iter().any(|b| b.0.path == e.path && b.0.allowance_in_the_price() != e.allowance_in_the_price())) {
        out.push(buildos_world::pricelist::job_cost_said(buildos_world::pricelist::job_cost_now(was), buildos_world::pricelist::job_cost_now(is)));
    }
    out
}

/// The job's overhead or its profit as it is entered: "10 %".
fn markup_said(est: &view::Estimate, field: &str) -> String {
    let v = est.markup.as_ref().map(|m| if field == "profit" { &m.profit } else { &m.overhead });
    v.and_then(|v| v.value).map(|x| format!("{x} %")).unwrap_or_else(|| "not entered".into())
}

fn usage() -> String {
    format!("usage:\n  {WORD} sample <file>\n  {WORD} house <file>\n  {WORD} sixteen <file>   (the sample whole house with a made-up price on everything, in all sixteen divisions)\n  {WORD} sixteen <file> --assembled   (the same house priced as a job is: the starter's assemblies, and a made-up price list of three made-up yards and the estimator's own)\n  {WORD} show <file> [<thing>]   (a thing alone, with its rows; a wall also says what stands on it and what it stands on)\n  {WORD} set <file> <path> <field> <value|unknown> --status <Known|Assumed|Unknown> --source \"<where from>\" [--line \"<cost line>\"] [--with \"name=value\"]\n  {WORD} set <file> <item or material, by its name> price <$/unit|unknown> [--supplier \"<name>\"] --status <Known|Assumed|Unknown> --source \"<where from>\"   (the estimator's price, or a named supplier's with --supplier (a supplier new to the job is added); unknown: no price, never $0.00; it says the lines the price prices, on how many things, and the job cost before and after; the same price again changes nothing; a material by its path goes by the same road)\n  {WORD} set <file> <thing> made_of \"<material>\" --line \"<line>\"   (the line is priced from that material of the price list, its own price and \"ordered at\" dropped; a price or an \"ordered at\" set on the line makes them its own again)\n  {WORD} set <file> <item> priced_as \"<assembly>\"|unknown   (what an item is priced as: an assembly that goes on its kind, which each of it set down takes, those already set down following; unknown: priced as nothing, and what came by it comes off; no --status or --source: it is a name)\n  {WORD} set <file> \"<wall, floor, door or window type>\" priced_as \"<assembly>\"|unknown   (what each drawn of the type is priced as: those drawn take it, and each drawn after; one given its own is left; unknown: what came by it comes off)\n  {WORD} set <file> <rooms|roofs|roof planes|eaves|rakes|hips|ridges|valleys|low-slope areas> priced_as \"<assembly>\"|unknown   (the same, for a kind of thing that has no type)\n  {WORD} check <file>\n  {WORD} lines <file>\n  {WORD} takeoff <file>\n  {WORD} drawings <file>\n  {WORD} clashes <file> [--clearance \"2 in\"]\n  {WORD} vif <file>   (what is still to be verified in the field, and the dollars riding on each)\n  {WORD} trim <file> [--pieces]   (--pieces: where each piece of outside trim lies, one by one, drawn only where a cost line prices it, with each kind's total beside what its lines price; the outside trim's figures, worked from what is drawn and priced by nothing here: each eave's and rake's length and how far it overhangs the wall under it, each wall's outside corners and the corner board they take, each window's and door's casing; a cost line names the figure it is priced by, like \"true_length * overhang\")\n  {WORD} gable <file>   (each wall that rises to the roof under a rake or the high edge of a shed roof: the gable's area, which a line prices as \"outside_net_area + gable_area\", and the wall's top as points, how far along the wall and how high; a wall under an eave, or with no roof over it, has none and says so; the frame of a gable is not counted)\n  {WORD} finishes <file>   (what each wall, roof plane, window and door is finished with, read from what is priced on it)\n  {WORD} price <file> [list]   (list: the price list, a row for each material of the job and each item a line is made of or that has a price; what a line waits on is first, what no line is made of last: its unit, the estimator's price and each supplier's, how sure and where from, the lines it prices, the things they are on and the dollars riding)\n  {WORD} estimate <file> [by-item]   (every line under the thing it is on; by-item: each item once, with its places, division by division)\n  {WORD} priced <file>\n  {WORD} material <file> \"<name>\" <unit it is bought by: lb, sheet, SF>\n  {WORD} proposal <file> [--good-until <2027-01-31>]   (the homeowner's page, as export owner writes it)\n  {WORD} line <file> <path> \"<description>\" <quantity, or a measure like \"60 SF\" with --status and --source> [--cost-type <material|labor|...>] [--division <1 to 16>] [--of-material]\n  {WORD} remove-line <file> <path> \"<cost line>\"   (takes that one line off the thing)\n  {WORD} division <file> <path> <1 to 16, or its title> [--line \"<cost line>\"]\n  {WORD} trade <file> <path> <1 to 16, its title, or a trade of your own like Painter> [--line \"<cost line>\"]   (whose crew does a labor line, where it is not its division's)\n  {WORD} crew <file>   (each trade: its labor lines, their hours, its rate an hour and what they come to)\n  {WORD} crew <file> <trade> <$/hr|unknown> --status <Known|Assumed> --source \"<where from>\"   (what an hour of that trade costs: it prices every labor line of the trade; a rate on a line stands over it)\n  {WORD} export crew-rates <file> <out.csv|out.xlsx>   (the crew rates, a row a trade, to fill in and bring back)\n  {WORD} import crew-rates <file> <a table of crew rates: CSV or XLSX> [--sheet \"<name>\"]\n  {WORD} cost-type <file> <path> <material|labor|fabrication|supervision|subcontract|general> [--line \"<cost line>\"]\n  {WORD} labor <file> <path> <on|off> [--line \"<cost line>\"]\n  {WORD} apply <file> <path> <assembly> --source \"<who says>\" [--change]   (--change: in place of the assembly it has; lines the two share keep their prices, and take the new assembly's quantity where nobody changed it by hand; each is named with what it was and what it is)\n  {WORD} apply <file> <walls|doors|windows|floors|rooms|roof planes|eaves|hips|ridges|...> <assembly> [--source \"<who says>\"]   (once, now, on every one of the kind that has no assembly; one that has one is left; nothing is held for what is drawn after: that is priced_as)\n  {WORD} export <prices|assemblies> <file> <out.csv|out.xlsx>\n  {WORD} export estimate <file> <out.xlsx|out.csv>   (.xlsx: a workbook whose amounts, recap and price are formulas; .csv: the lines as values)\n  {WORD} export ifc <file> <out.ifc>   (the building as an IFC4 model, for another trade or a designer)\n  {WORD} export gltf <file> <out.glb>   (the house as one file to look at in a browser, on a phone or in any 3D program, in metres, each wall, floor, roof plane and thing a named part coloured by what it is finished in; what it does not carry is said)\n  {WORD} export page <file> <out.html> --for <owner|architect|supplier|subcontractor|pm> [--division <1 to 16>] [--system <name, or Plumbing or HVAC>] [--good-until <2027-01-31>]   (the job as one page that party opens in a browser, on a phone, with nothing installed: the house in 3D with a switch for each trade, and what that party is given; none of our prices where its sheet has none)\n  {WORD} export bcf <file> <out.bcfzip> [--holes]   (the clashes as an issue list another program opens, each naming its two things as the IFC file does; --holes adds each hole to cut)\n  {WORD} export <supplier|subcontractor|pm> <file> <out.xlsx|out.csv> [--division <1 to 16>] [--system \"<name>\"]   (--division and --system cut the subcontractor's list to one trade's or one system's scope; one lens on the estimate: what to quote, with an empty Price column for the yard to fill; the bid request, with a Unit price and an Amount to fill, of every line of the division or system it is cut to, or uncut of the lines of cost type Subcontract; the lines, budget and what is to verify)\n  {WORD} import prices <file> <a price list, or the sheet to quote filled in: CSV or XLSX> [--sheet \"<name>\"] [--supplier \"<whose prices>\"] [--add] [--take-far] [--status <Known|Assumed> --source \"<where from>\"]\n  {WORD} import assemblies <file> <an assembly library this program wrote: CSV or XLSX> [--sheet \"<name>\"]\n  {WORD} import assemblies <file> starter   (the starter library the program ships with: whole assemblies for walls, floors, rooms, roofs, openings and runs, a line in every division, each material line made of a material of the price list, no prices)\n  {WORD} import items <file> <an item library: CSV or XLSX, or the word starter for the one the program ships with> [--sheet \"<name>\"]   (the things that can be placed, by trade: each row an item, its kind, what it is drawn as and its sizes; a row whose item the job has changes it)\n  {WORD} export owner <file> <out.pdf> [--good-until <2027-01-31>]   (the homeowner's page: the Price, the work by part, the allowances, what is not included and what is still to be checked; no cost, quantity, overhead or profit on it)\n  {WORD} export items <file> <out.csv>   (the job's items as that table, to open, change and bring back in)\n  {WORD} export vif <file> <out.xlsx|out.csv>   (what is to verify in the field, as a sheet to print and take to the job: a box to tick, the dollars riding, where, what, what to do, and a blank for what was found)\n  {WORD} export field-sheet <file> <out.xlsx|out.csv>   (the same list as a sheet to fill on site: a row for each value to measure, the most dollars first, each with a reference of its own and what the job has now; fill As found, Measured by and On)\n  {WORD} import field-sheet <file> <filled.xlsx|filled.csv> [--anyway]   (each row with something As found sets that value Known, as a typed measurement does; all of it or none of it, a refusal named by its row; --anyway puts a row over a value changed or measured since the sheet went out)\n  {WORD} export database <file> <my database.xlsx, or a folder>   (every table of the job, items, shapes, where the items connect, assemblies and prices, one tab each, to keep or to take to another program)\n  {WORD} import database <file> <my database.xlsx, a folder of tables, or starter>   (each tab by its own table, whole or not at all; a tab or a column it does not know is named and left alone)\n  {WORD} export shapes <file> <out.csv>   (the shapes the job's items are drawn as, one row a block: each figure a formula in width, depth and height, such as min(100 mm, 0.14 * height); across from the middle, back from the back, up from the foot; the rest of the tool chest with the items)\n  {WORD} export cabinet-rules <file> <out.csv|out.xlsx>   (how the codes of cabinets are read, one row a rule: the letters (B, SB, W), what it is, how its number reads, its width, depth and height, where it stands, what it is drawn as and the widths stocked, each Assumed; to open, change and bring back in)\n  {WORD} import cabinet-rules <file> <a table of cabinet rules: CSV or XLSX, or the word starter for the one the program ships with> [--sheet \"<name>\"]   (a code the tool chest has not is made by its rule when a run asks for it; boxes already made keep their sizes)\n  {WORD} import shapes <file> <a shape table: CSV or XLSX> [--sheet \"<name>\"]   (shapes of your own, for items to be drawn as; bring them in before the items that name them; a shape that cannot be worked is not used and says which block and which figure)\n  {WORD} items <file> [\"<item>\"]   (the job's items, trade by trade, each with how many connections it has and, after them, how many of the starter items have none; with an item's name, its shape's blocks and its connections at its sizes, each between its figures)\n  {WORD} connection <file> \"<item>\" add \"<name>\" --takes <pipe|duct|conduit|power> [--carries <cold|hot|waste|vent|storm|gas>] [--goes <in|out|both>] --across \"-4 in\" --back \"0\" --up \"height - 12 in\" [--faces <back|front|left|right|up|down>] [--size \"1/2 in\"] --status Assumed --source \"<where from>\"   (a place on the item where a pipe, a duct, a conduit or power meets it: across from the middle, back from the back, up from the foot, each a formula in width, depth and height, and on or inside the item at its own size; every thing set down from the item has it, and it says how many)\n  {WORD} connection <file> \"<item>\" set \"<name>\" <takes|carries|goes|across|back|up|faces|size> \"<value>\" [--status Assumed --source \"<where from>\", for a size]   (one thing about a connection changed; a size typed with nothing else says it was typed at the command line; the things set down from the item follow, and a run left standing off its connection is counted)\n  {WORD} connection <file> \"<item>\" take \"<name>\"   (a connection taken away from the item and from what is set down from it)\n  {WORD} export connections <file> <out.csv>   (where the job's items connect, one row a connection, to open, change and bring back in)\n  {WORD} import connections <file> <a connections table: CSV or XLSX, or the word starter for the one the program ships with> [--sheet \"<name>\"]   (an item that has connections already keeps them when the starter ones come in; one that is not in the job is not used)\n  {WORD} shape <file> [\"<shape>\"]   (the job's own shapes; with a name, its blocks, and the items drawn as it)\n  {WORD} shape <file> keep \"<item>\" \"<new name>\"   (the shape the item is drawn as is copied into the job under a new name, and the item is drawn as the copy)\n  {WORD} shape <file> add \"<shape>\" [--made timber|worktop|porcelain|fabric|steel|enamel]   (a block the whole size of the item)\n  {WORD} shape <file> set \"<shape>\" <block> \"<across from|across to|back from|back to|up from|up to|made of|form|there when>\" \"<value>\"   (form: box or round; there when: none for always; a figure is a formula in width, depth and height)\n  {WORD} shape <file> take \"<shape>\" <block>   (a block taken away; the others are numbered again; a starter shape is never changed: keep it first)\n  {WORD} import prior <file> <an estimate made before: CSV or XLSX> [--sheet \"<name>\"] [--name \"<what to call it>\"] --status <Known|Assumed> --source \"<where from>\"\n  {WORD} import bid <file> <the bid request filled in: CSV or XLSX> --from \"<whose bid>\" [--tab \"<name>\"]   (a subcontractor's bid, by the row or one Total, kept beside the estimate and in none of its figures; a second from the same name on the same scope takes the first's place)\n  {WORD} bids <file> [--division <1 to 16>]   (the bids on the job, each beside the Estimate for the same lines)\n  {WORD} award <file> <bid> --status <Known|Assumed> --source \"<where from>\"   (the bid taken, marked so in bids; it moves no figure of the estimate)\n  {WORD} decline <file> <bid> --status <Known|Assumed> --source \"<where from>\"   (the bid not taken)\n  {WORD} import scan <file> <a scan: a PLY, LAS, LAZ or E57 point cloud> --level <level> [--units m|ft] [--up z|y] [--cut \"4 ft\"]   (a scan of the building, cut above its floor into a sheet to trace over: to scale, in the scan's own place, Assumed; taken as meters with z up unless said, or unless a LAS or LAZ file says its own unit, which is then said; a LAZ or E57 that cannot be read is said so and what to save it as)\n  {WORD} find-walls <file> <a scan: a PLY point cloud> --level <level> [--units m|ft] [--up z|y] [--by-ceiling] [--lay [--outside \"<wall type>\"] [--take <n>] [--anyway]]   (the walls, doors and windows a scan shows, said in full and not laid; --by-ceiling finds them by the points near the ceiling, where furniture does not reach: the dense parts of those points laid on the plan, their outlines made straight, opposite faces paired into walls; --lay lays them with the model's own wall, door and window, all Assumed, sourced to the scan: two faces make a wall and give its thickness, a wall seen from one side is laid as the wall type named with --outside, and not laid without one; what stood short of the ceiling is not a wall, and what is not seen behind something is taken as wall, both said)\n  {WORD} find-walls <file> <a drawing of the job, scaled> [--plan <n>] [--within \"x,y\" \"x,y\"] [--dimensions] [--scale-by <n> [--anyway]] [--lay [--take <n>] [--doors \"<head>\"] [--windows \"<sill>\" \"<head>\"]]   (the walls, doors and windows a drawn plan shows, said in full and not laid; a sheet of more than one drawing of like size (a plan and a roof plan), or where the wall found outside the largest drawing is half of it or more, says so and lays none until --plan <n> (the drawings are numbered, largest first; it takes that drawing's walls and no others) or --within (two corners, in feet on the plan; it says which walls it cuts) says which is the plan; walls within 8 ft of one another are one drawing, and a gap in a wall wider than 8 ft is an opening only where something is drawn in it, else two walls; a wall drawn with its faces twice is found once, and says how many pairs of lines were joined; lines inside a wall with a room on both sides and its faces running on past them (a shower's glass) are no window, and a tag is no opening; where the page holds its dimensions as words, --dimensions lists each string with where it is and the line it stands by, and the scale most of them give, and says which do not agree, and --scale-by <n> scales the sheet by one (Assumed, its source the string; nothing else is changed, and what was traced or laid at the scale it had is named as not moved; a scale that is Known is not replaced unless you say --anyway; a lone string is said to be alone; a string of no length, inches alone or metric is counted and not used); the drawing is a PDF with lines of its own, and must have its scale; two lines a wall's thickness apart make a wall and give its thickness, a line across ends it, evenly spaced lines (treads, boards) are not walls, a pair that meets nothing is in doubt and laid only with --take; a break in both lines is a door, or a window if lines are drawn across it inside the wall, and a pier between two openings is part of its wall however short; a wall drawn in its layers (several lines a side) is one wall, a line already a wall's face is no second wall, and a house drawn with one line a wall is told so; a wall's lines are solid, so dashed lines (a beam, cabinets above, a property line, a wall to be demolished) are never walls and are said as what they may be; where part of the sheet is a picture, or a clip or the page's edge cuts the lines off, it says so and the walls are not said to close; a scale no drawing is made at is cautioned, with the nearest; a sheet not lined up with the job says where it lays the walls; a plan gives no head or sill, so --doors and --windows say them (each above the floor, a head above its sill) and an opening they do not say is not laid, the walls then standing across it; dimension lines, lettering, the border, the title block and the key are left out and counted, and what could not be told is said with where; --lay lays them with the model's own wall, door and window, all Assumed, sourced to the sheet, and a second laying from the same sheet is refused)\n  {WORD} import spec <file> <a maker's sheet: PDF> [--page <n>] [--as <equipment|fixture|furnishing>] [--name \"<what it is called>\"]   (an item to place: its name, maker, model, width, depth, height and weight read off the sheet, each Assumed and sourced to its line; what is not there is Unknown)\n  {WORD} import maker-model <file> <a maker's model: IFC2x3 or IFC4> [--as <equipment|fixture|furnishing>]   (items to place, one for each kind of thing in a maker's own model, which needs no building and no level and sets nothing down: its sizes are the extent of its body, its maker and model are read off the model's manufacturer information, where it connects is read off its connection points; each Assumed and sourced to the file, what the model does not say Unknown; an item is drawn as a box of its sizes, and the body's own shape is not kept; a thing of no stated kind is left out and named unless --as says what such things are; a name the tool chest has is refused for that item and the rest come in)\n  {WORD} import maker-model <file> <a maker's OBJ, STEP or DWG file> --as <equipment|fixture|furnishing> [--unit <in|ft|mm|cm|m>] [--up y] [--name \"<name>\"]   (one item, sized by the extent of its body; the file does not say what the thing is, so --as does; an OBJ file states no unit and without --unit its sizes are Unknown; --up y is for a file that stands on y; the body is read apart, under a limit of 60 s and 2 GB)\n  {WORD} import ifc <file> <a model: IFC2x3 or IFC4> --status <Known|Assumed> --source \"<where from>\" [--only runs]   (--only runs: of a model another trade made of the same building, only its runs and what they serve: ducts, pipes, conduit and cable, their fittings, every fixture and piece of equipment, whether a run reaches it or not (an air handler is wanted before its ducts are drawn), their systems and what is connected to what; its walls, floors, roofs, footings, doors, windows and rooms are not asked for and are counted as that; no level is added, a run on a level at a height the job does not have goes on the job's level it stands within; it says how many clashes the things brought in make with what the job has, by kind, and the job's own count of each before and after)\n  {WORD} plan-set <file> <level> <out.pdf> [--scale \"1/4\"] [--paper \"ARCH A\"] [--date <the day>] [--list]   (the plan of a level as it stands, the demolition plan and the proposed plan, a page each, as line work to print: walls joined, doors and windows, room names and areas, a dimension along each wall (VIF after a length that is not Known), a title box and notes; 1/4 in to the foot unless said (1/8, 3/16, 1/4, 3/8, 1/2); the smallest of ARCH A, B, C and D it fits unless said; a level with no mark on anything gets one page, FLOOR PLAN; --list says what is on each page, wall by wall; the name ends .pdf; a plan set already there is written over and it says so, and a file there that is not a PDF is not; the job is not changed)\n  {WORD} page <file> [--page <n>] [--lines [--longer-than <points>]] [--png <out.png>]   (what a page of a PDF holds as this program reads it: its size, the straight lines it draws; --png writes the page as a picture)\n  {WORD} marks <a marked-up PDF> [--page <n>]   (the measured marks on a page, in the page's own order: each length, run of lengths, area and count with its label and the figure the mark itself says, and where it is; a note that measures nothing is a note; where a mark's points, at the scale it carries, work out to another figure, both are said and the mark is flagged; what cannot be read is named and why)\n  {WORD} import marks <file> <a marked-up PDF> [--page <n>] [--counts]   (each measured mark a line of the estimate under the file's name: its label, its figure in LF, SF or EA, Assumed, naming the mark, the page and the file, not priced, with no division until one is set; symbols of one label are one count, which the file does not state and so comes in as a line only with --counts (the line says how many symbols of which label it counted); brought in again, a mark is known by its name in the file and is not added twice, a figure that changed moves its line, a mark gone from the file is named and its line left; what cannot be read is named and left out)\n  {WORD} compare <file>\n  {WORD} me \"<name>\" \"<trade>\"   (who is working on this machine, said in the source of each change made from then on; me alone says who; me none forgets)\n  {WORD} copy <job> <file> --for \"<party>\" [--with <costs|price>]   (a copy of the job for another party, which says which job it was made from and when: every thing, line and quantity, and that party's own prices; no costs, no markup and no other party's prices; --with costs: your unit costs and labor rates too; --with price: those, overhead, profit and the price)\n  {WORD} compare <job> <copy>   (a copy that came back: what it added, removed and changed, what both changed, and the job cost with each taken)\n  {WORD} take <job> <copy> --all | --only \"<name>\" \"<name>\" | --but \"<name>\" | --use-copy \"<row>\"   (the copy's changes made in the job, each taken or left; what both changed is left, or the copy's side of one row of it taken with --use-copy)\n  {WORD} options <layout> <layout> [<layout>]   (two or three layouts of a job, each a job file, set side by side: each room's floor area, the walls by what the work does to them, the job cost and each division; the last less the first, and the lines each job cost leaves out; nothing is changed)\n  {WORD} rename <file> \"<item>\" \"<new name>\"   (an item called something else: each of it set down is called that too, and the price list has it under the new name)\n  {WORD} remove-cabinet-rule <file> <code>   (a cabinet rule taken away: a rule of the job's own goes; one of the program's own that the job changed goes back to the program's own; one the job does not carry is said to be the program's own and is left; boxes already made by it stay in the tool chest)\n  {WORD} price-item <file> \"<item>\" '$180' --status <Known|Assumed|Unknown> --source \"<where from>\"   (one price on the line named for the item, on every one of it set in the job; it says how many; one set later takes none)\n\ndrawing (each but new and system takes --status <Known|Assumed> --source \"<where from>\"; points are x,y in feet):\n  {WORD} new <file> \"<title>\"\n  {WORD} level <file> \"<name>\" --elevation \"0 ft\" --height \"9 ft\"\n  {WORD} type <file> wall \"<name>\" --thickness \"6 in\"\n  {WORD} type <file> floor \"<name>\" --thickness \"4 in\"\n  {WORD} type <file> <door|window|opening> \"<name>\" --width \"3 ft\" --height \"7 ft\" [--operation <swing|pair|sliding|pocket|bypass|bifold|overhead>]   (--operation: how a door of it opens, a door's alone; only one that swings has a hinge, a swing and a hand)\n  {WORD} type <file> <duct|pipe|conduit|cable> \"<name>\" (--round \"6 in\" | --width \"12 in\" --depth \"8 in\")\n  {WORD} system <file> \"<name>\" \"<Supply Air|Domestic Cold Water|...>\"\n  {WORD} wall <file> <level> <type> --points \"0,0 20,0 20,10\" [--closed] [--face outside|inside|center] [--side left|right] (--height \"9 ft\" | --top <level>)   (the points are on the walls' center line unless --face is given: outside or inside, the face the dimensions are to; a run that does not close says which side of the points its walls are on, --side left or right, walking the points in order; it says each wall's length)\n  {WORD} type <file> footing \"<name>\" --width \"24 in\"\n  {WORD} type <file> <beam|post|pad> \"<name>\" (--round \"6 in\" | --width \"3 1/2 in\" --depth \"11 7/8 in\") [--weight \"18 lb/ft\"]   (a beam's, a post's or a pad footing's section, typed: nothing here sizes anything; --weight is a beam's, what a foot of it weighs)\n  {WORD} beam <file> <level> <type> --points \"12,0 12,16\" --top \"9 ft\"   (a beam for each pair of points, its top that high above the level's floor)\n  {WORD} post <file> <level> <type> --at \"12,0\" [--height \"8 ft\"] [--base \"0 ft\"]   (with no height it stands to its level's height, Assumed)\n  {WORD} pad <file> <level> <type> --at \"12,0\" --thickness \"18 in\" --top \"-1 ft\"   (a pad footing: a post laid flat; its top above the level's floor, below it a minus height)\n  {WORD} carries <file> [<level or wall>]   (for each wall, what is drawn standing on it and what it stands on, worked from the levels above and below and the roof; it is what is drawn and no engineer's finding; and how many walls whose bearing is not said have something standing on them)\n  {WORD} structure <file>   (what carries the building, for the engineer: the walls the work opens, each beam, post and pad footing with its size, how sure that is and where it came from; and how many are to be sized)\n  {WORD} footing <file> <level> <type> --points \"0,0 40,0 40,28\" [--closed] --depth \"12 in\"   (strip footings under a level's floor; the type gives the width)\n  {WORD} <door|window|opening> <file> <wall> <type> (--offset \"5 ft\" | --at \"5,0\") --sill \"0 ft\" [--hinge <first|second>] [--swing <left|right>]   (opening: a cased opening, a pass-through or an arch, with no door or window in it; a door's --hinge: the end of the wall's line its hinges are nearer; --swing: the side of that line, first end to second, it opens to; its hand is worked out from the two, and set changes either)\n  {WORD} floor <file> <level> <type> (--walls [--at \"60,10\"] [--open \"20,20\"] [--edge <outside|center>] | --points \"0,0 30,0 30,20 0,20\")   (--walls: the outline the level's walls enclose, followed when they change; --at: the outline that point is in, the largest without it; --open: a closed space left out of the floor, by a point in it; --edge: to the outside face or the center lines of the walls, by its type's words without it)\n  {WORD} room <file> <level> \"<name>\" --at \"6,8\"\n  {WORD} room-line <file> <level> --points \"24,0 24,16\"   (parts the rooms of a level where no wall stands: one room line for each pair of points that follow one another; it is no wall, and is not priced or counted)\n  {WORD} low-slope <file> \"<name>\" --points \"0,0 48,0 48,48 0,48\" --pitch 1/4:12 --height \"11 ft\"   (a low-slope roof: its outline, the slope it finishes at, how high its deck is)\n  {WORD} drains <file> <low-slope area> --at \"24,24\" --at-drain \"1/2 in\"   (its roof drains; the tapered insulation is laid out to them at the area's pitch, NRCA's four-way layout)\n  {WORD} roof <file> \"<name>\" --points \"0,0 30,0 30,20 0,20\" --pitch 6:12 --eave-height \"8 ft\" [--overhang \"1 ft\"]   (a hip roof over its footprint: every edge rises at the pitch; the points are the eave line, or, with an overhang, the walls' corners, and the eaves go out from the walls' outside face)\n  {WORD} run <file> <level> <duct|pipe|conduit|cable> <type> --points \"2,2 14,2\" --height \"8 ft\" [--system <system>]\n  {WORD} run <file> <level> <duct|pipe|conduit|cable> <type> --points \"6,5\" --height \"2 ft\" --rises-to \"9 ft\" [--system <system>]   (a riser: one upright piece, from one height up to the other; pieces end to end are one riser)\n  {WORD} place <file> <level> <fixture|equipment|furnishing> \"<what>\" --at \"14,7\" --offset \"0 ft\" [--size \"2,2,6\"] [--system <system>]\n  {WORD} place <file> <level> <item> --at \"x,y\" [--offset \"0 ft\"] --status <Known|Assumed> --source \"<where from>\"   (one of an item made from a maker's sheet: its size is the item's)\n  {WORD} cabinets <file> <level> <wall> --in <room> --from \"1 ft\" --boxes \"B18 SB36 B24\" [--countertop] --status <Known|Assumed> --source \"<where from>\"   (a run of cabinet boxes by their codes, side by side along the wall's face on the room's side, backs to the wall, from so far along the wall from its first end; base and tall boxes stand on the floor, wall boxes (W...) hang 54 in up; each box carries one line, 1 EA, Division 12, to be priced; any item of the job goes in by its name, a name with a space or a comma in square brackets (\"B18 [Dishwasher] SB36 [Range, 30 in]\"), standing on the floor like a base box; --countertop sets one over the base boxes and what stands no taller than they do, 25 1/2 in deep; a box that would stand in another thing, or across a window, is refused; it says the run's length and what is left to the corner)\n  {WORD} drawing <file> <level> \"<name>\" --file <a PDF, PNG, JPEG, TIFF or CAD drawing (DXF) of the plan> [--page 1]   (a TIFF may be of several pages: --page picks one; the measured marks of a marked-up PDF are kept with the sheet; a CAD drawing comes in at true size where it says what it is drawn in, its scale Assumed from that; its layers come with it, the ones its file has off off; what it holds that is not brought in is counted by kind; a DWG, a Revit or a SketchUp file is refused by name, with what to save it as)\n  {WORD} layers <file> <drawing>   (a CAD drawing's layers, each on or off, with what it holds)\n  {WORD} layer <file> <drawing> \"<layer>\" <on|off>   (a layer of a CAD drawing switched; what is off is not among the lines to snap to, and the walls finder does not see it)\n  {WORD} export dxf <file> <out.dxf> --level <level>   (the plan of a level as a CAD drawing, in inches at true size: walls as drawn on plan, doors, windows, room names and areas, things set in place as outlines, runs by their centerlines, each on a layer named the way US practice names them; what is not written is said)\n  {WORD} calibrate <file> <drawing> --from \"126,90\" --to \"666,90\" --distance \"30 ft\"   (two places on the page and the dimension between them)\n  {WORD} lineup <file> <drawing> --page-point \"126,126\" --plan-point \"0,0\"\n  tracing: wall, floor, door, window, room, run and place take --on <drawing> in place of --status and --source; their points are then places on the drawing's page\n  {WORD} mark <file> <path> [<path> ...] <new|existing|demolish|temporary> [--clear|--keep]   (what the work does to a thing; --clear takes the lines for building it off, --keep leaves them priced as work done to it; what is to demolish bounds no room and is in nothing's way; a thing with no mark is new)\n  {WORD} turn <file> <fixture or equipment> --by <degrees> --status <Known|Assumed> --source \"<where from>\"   (turned that many degrees counter-clockwise from east, and further than it was; 90 is a quarter turn; what is joined to its connections is not moved)\n  {WORD} move <file> <door or window> (--by \"5 ft east\" | --offset \"6 ft\" [--to <wall>]) --status <Known|Assumed> --source \"<where from>\"   (a door or a window slid along its wall, or put at a distance from the first end of its wall, or put in another wall; its middle is what is measured; refused where it would run past an end of its wall or lie over another opening, saying by how much; each wall's face less openings follows)\n  {WORD} copy <file> <thing> --by \"6 ft north\" [--source \"<who copies>\"]   (a copy is Assumed whatever it was copied from, and says what it was copied from; a wall is copied with its doors and windows; a fixture, equipment, a furnishing, a run, a footing or a wall)\n  {WORD} repeat <file> <thing> --times 4 --apart \"3 ft east\" [--source \"<who copies>\"]   (a row of copies, each that far from the last; all of it or none, and a refusal says which copy)\n  {WORD} try <file> <wall|door|window|run|place|move|turn|copy|repeat> <as that verb takes it>   (what it would make, what it would be in the same space as, what hole it would cut, or why it would be refused; the file is not changed; any other verb that makes or takes away a thing (floor, room, footing, level, remove, ...) is tried on a copy and says what the verb says)\n  {WORD} find <file> \"<words>\"   (every level, room, thing, type, item, system and line of the estimate with those words in its name: the whole name first, then names that begin with it, then names with every word)\n  {WORD} move <file> <path> --by \"3,2\" [--alone]   (a wall takes with it the ends of the walls that meet it, and says which followed; --alone moves it and nothing else)\n  {WORD} measure <file> <path> \"<the value, as it is listed: level height, sill, ...>\" <what was read: 8' 10 1/2\", or same> [--anyway: take a reading over twice or under half what was drawn] [--to <bottom|center|top>] [--line \"<cost line>\", for a value entered on it]  --source \"<who measured, or with what>\" [--on <the day, 2026-12-20; today where none is given>]\n  {WORD} remove <file> <path>\n  {WORD} fitting <file> <level> --at \"10,2\" [--height \"8 ft\"] [--kind <bend|tee|cross|transition|coupling>]\n  {WORD} fitting <file> --all [--system <system>]\n  {WORD} connect <file> <fixture or equipment> <run>\n  {WORD} size <file> <duct, pipe or conduit> \"<8 in round, 16 x 8 in, or 3/4 in>\"   (another size for a run)\n  {WORD} split <file> <run> --at \"6,2\"\n\nfields: pitch (6, 6:12, 1/4:12), joists_span (\"the short way\" or \"the long way\": which way a floor's joists run), edge (outside or center: which line of its walls a floor laid by them is measured to), joists_bear_on (the walls and beams of the job a floor's joists bear on between their ends, by name, parted by commas), type (a beam's, a post's or a pad footing's, another type of its kind), height, eave_height, on a roof drawn from its footprint edge:<n> (a pitch, or gable) and move:<n> (how far that edge moves out, like \"6 in\"), stretch_out (2.5 ft, 30 in, 19 1/2\", 25' 6 1/2\"), assembly, wbs, allowance (28, $28.00/SF; or off), carry (allowance or lines: which of the two is the price of a thing with an allowance, or of every one of a kind: walls, floors, roofs, rooms; carry and off take no --status and no --source), material (a material's name)\non the job: overhead (10), profit (8)\non a material: price ($4.10/lb), order (\"1.25 lb/SF\", \"30 SF/sheet\"), quote ($4.25/lb --supplier \"<name>\")\non a cost line (--line): a stretch-out and the quantity that uses it go on together (set <file> <path> quantity \"plan_length * stretch_out\" --line \"<line>\" --with \"stretch_out=19 1/2 in\"); once it is on, stretch_out alone changes it; quantity (\"plan_length * stretch_out\"), waste (10), order (\"30 SF/sheet\", \"1.25 lb/SF\"), unit_cost (4.25, $4.25/SF), or a value the formula names (spacing \"12 in\")")
}

fn read(path: &str) -> Result<(buildos_world::Job, file::LoadReport), String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    file::load(&text).map_err(|e| format!("{path}: {e}"))
}

fn run(args: &[String]) -> Result<(), String> {
    let cmd = args.first().map(String::as_str).ok_or_else(usage)?;
    // A command that takes one file takes nothing after it: an argument that would be
    // ignored is refused instead.
    if cmd == "roof" {
        return new_roof(args);
    }
    if cmd == "export" && args.get(1).map(String::as_str) == Some("dxf") {
        return cad::export(args);
    }
    if cmd == "export" && args.get(1).map(String::as_str) == Some("page") {
        return page_out(args);
    }
    if cmd == "export" && args.get(1).map(String::as_str) == Some("owner") {
        return export_owner(args);
    }
    if cmd == "proposal" {
        return proposal(args);
    }
    if matches!(cmd, "layers" | "layer") {
        return cad::layers(args);
    }
    if matches!(cmd, "export" | "import") {
        return tables(args);
    }
    if cmd == "bids" {
        return bids_verb(args);
    }
    if matches!(cmd, "award" | "decline") {
        return award_verb(args);
    }
    if cmd == "marks" {
        return marks::list(args);
    }
    if cmd == "kind" {
        return kind_verb(args);
    }
    if cmd == "plan-set" {
        return plan_set_verb(args);
    }
    if cmd == "page" {
        return page_verb(args);
    }
    if cmd == "find-walls" {
        return found::run(args);
    }
    // A copy of the job for another party, and what came back in it (contract 379C).
    match cmd {
        "me" => return copyback::me(args),
        "copy" if copyback::is_for_a_party(args) || copyback::party_forgotten(args) => return copyback::copy(args),
        "compare" if args.len() == 3 => return copyback::compare(args),
        "take" => return copyback::take(args),
        _ => {}
    }
    // How tools feel (call 219): a change tried and taken back, a door or a window moved, a copy, a row of copies, a search by name.
    if matches!(cmd, "find" | "try" | "copy" | "repeat") || (cmd == "move" && feel::is_opening_move(args)) {
        return feel::run(args);
    }
    if cmd == "options" {
        let files = &args[1..];
        if files.len() < 2 || files.len() > 3 {
            return Err(format!("options sets two or three layouts side by side, each a job file; {} {} given", if files.is_empty() { "none".to_string() } else { files.len().to_string() }, if files.len() == 1 || files.is_empty() { "was" } else { "were" }));
        }
        let mut jobs = Vec::new();
        for f in files {
            jobs.push(read(f)?.0);
        }
        let mut refs: Vec<&mut buildos_world::Job> = jobs.iter_mut().collect();
        let _ = std::io::stdout().write_all(options_said(&view::options(&mut refs), files).as_bytes());
        return Ok(());
    }
    if cmd == "price-item" {
        return price_item(args);
    }
    // An item called something else, as the window's Rename item does (call 206 point 14).
    if cmd == "rename" {
        let [_, path, item, name] = args else {
            return Err(format!("rename takes the item and what it is to be called: {WORD} rename <file> \"<item>\" \"<new name>\""));
        };
        let (mut job, _) = read(path)?;
        let item_path = item_path_of(&mut job, item)?;
        let at = job.find(&item_path).ok_or("the item is not there")?;
        let was = job.world.get::<buildos_world::Node>(at).map(|n| n.name.clone()).unwrap_or_default();
        let done = buildos_world::editing::rename_item_counted(&mut job, &item_path, name)?;
        job.derive();
        std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
        let placed = done.set_down;
        let mut tail = match placed {
            0 => "; none is set down".to_string(),
            1 if done.renamed == 1 => "; the 1 set down from it is called that too, and its line made of the item".to_string(),
            n if done.renamed == n => format!("; the {n} set down from it are called that too, and their lines made of the item"),
            n => format!("; {} of the {n} set down from it are called that too, and their lines made of the item", done.renamed),
        };
        // Names a person gave since are theirs, and are left (call 209 point 2).
        if !done.kept.is_empty() {
            tail.push_str(&format!("; {} keep{} the name a person gave: {}", done.kept.len(), if done.kept.len() == 1 { "s" } else { "" }, done.kept.join(", ")));
        }
        say!("{was:?} is now called {:?}{tail}", name.trim());
        return Ok(());
    }
    // A cabinet rule taken away (call 226 point 4).
    if cmd == "remove-cabinet-rule" {
        let [_, path, code] = args else {
            return Err(format!("remove-cabinet-rule takes the letters of the rule: {WORD} remove-cabinet-rule <file> X"));
        };
        let (mut job, _) = read(path)?;
        let (changed, said) = buildos_world::tables::cabinet_rule_away(&mut job, code)?;
        if changed {
            std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
        }
        say!("{said}");
        return Ok(());
    }
    if cmd == "compare" {
        let [_, path] = args else {
            return Err(format!("compare takes one file and nothing else\n{}", usage()));
        };
        let (mut job, _) = read(path)?;
        let _ = std::io::stdout().write_all(compared_said(&mut job).as_bytes());
        return Ok(());
    }
    if matches!(cmd, "new" | "level" | "storey" | "type" | "system" | "wall" | "footing" | "low-slope" | "drains" | "mark" | "floor" | "door" | "window" | "opening" | "room" | "room-line" | "run" | "place" | "cabinets" | "beam" | "post" | "pad" | "move" | "turn" | "measure" | "remove" | "size" | "split" | "fitting" | "connect" | "drawing" | "calibrate" | "lineup") {
        return draw(args);
    }
    if matches!(cmd, "sample" | "house" | "sixteen" | "priced" | "show" | "check" | "lines" | "takeoff" | "price" | "estimate") && args.len() > 2 && !(cmd == "estimate" && args.len() == 3) && !(cmd == "show" && args.len() == 3) && !(cmd == "price" && args.len() == 3) && !(cmd == "sixteen" && args.len() == 3 && args[2] == "--assembled") {
        return Err(format!("{cmd} takes one file and nothing else; {:?} would be ignored\n{}", args[2], usage()));
    }
    match cmd {
        "sample" | "house" | "sixteen" | "priced" => {
            let out = args.get(1).ok_or_else(usage)?;
            // A made-up job is not written over a file, any more than a new job is
            // (J17A-16): the name typed may be the name of somebody's own job.
            if std::path::Path::new(out).exists() {
                return Err(format!("{out} is already there; a made-up job is not written over a file. Give it a name that is not in use"));
            }
            let mut job = match cmd {
                "house" => sample::house(),
                // --assembled: the same house priced from the starter's assemblies and a made-up price list (call 399).
                "sixteen" if args.get(2).is_some_and(|a| a == "--assembled") => sample::house_assembled(),
                "sixteen" => sample::house_priced(),
                "priced" => sample::priced(),
                _ => sample::sample(),
            };
            std::fs::write(out, file::save(&mut job)).map_err(|e| format!("cannot write {out}: {e}"))?;
            say!("wrote {out}");
            Ok(())
        }
        "show" => {
            let path = args.get(1).ok_or_else(usage)?;
            let (mut job, report) = read(path)?;
            // Written in one piece, and a closed pipe (`| head`) is not an error.
            let text = match args.get(2) {
                None => show(&mut job, &report),
                Some(thing) => show_one(&mut job, thing)?,
            };
            let _ = std::io::stdout().write_all(text.as_bytes());
            Ok(())
        }
        // What stands on each wall and what each stands on (call 176): every wall, a level's, or one.
        "carries" => carries_verb(args),
        "check" => {
            let path = args.get(1).ok_or_else(usage)?;
            let text = std::fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
            let (mut job, report) = file::load(&text).map_err(|e| format!("{path}: {e}"))?;
            if !report.stale.is_empty() {
                return Err(format!("figures in the file do not agree with what is drawn for: {}", report.stale.join(", ")));
            }
            let saved = file::save(&mut job);
            if saved != text {
                // Where: the first line the two part at, and what each has there.
                let (have, writes): (Vec<&str>, Vec<&str>) = (text.lines().collect(), saved.lines().collect());
                let n = have.iter().zip(&writes).position(|(a, b)| a != b).unwrap_or(have.len().min(writes.len()));
                let at = |lines: &[&str]| lines.get(n).map(|l| if l.trim().is_empty() { "an empty line".to_string() } else { format!("\u{201c}{}\u{201d}", l.trim()) }).unwrap_or_else(|| "nothing more".to_string());
                return Err(format!("{path} reads, but it is not what saving this job writes. They part at line {}: the file has {}; saving writes {}. Opened and saved, it is written the program's way", n + 1, at(&have), at(&writes)));
            }
            say!("{path}: reads, its figures agree with what is drawn, and saving it back writes the same file");
            // What the job holds that cannot be drawn now, and is said of one saved before (call 179, B5 and B6).
            for (_, said) in buildos_world::building::drawn_faults(&mut job) {
                say!("! {said}");
            }
            // An item drawn as a shape that stands outside its box at its own sizes (call 206 point 2).
            for (_, said) in buildos_world::editing::shapes::items_outside_their_boxes(&mut job) {
                say!("! {said}");
            }
            // An item whose connections stand outside its box at its own sizes (call 211).
            for (_, said) in buildos_world::editing::connections_outside_their_boxes(&mut job) {
                say!("! {said}");
            }
            // A shape of the job's own held under a starter shape's name (call 208 point 3).
            for (_, said) in buildos_world::editing::shapes::shapes_under_starter_names(&mut job) {
                say!("! {said}");
            }
            // A room past its floor, a wall off its footing (call 179, B1).
            for (_, said) in buildos_world::building::reach_cautions(&mut job) {
                say!("! {said}");
            }
            // What a bearing wall that the work opens needs, and that it is not in the price (call 160).
            for said in buildos_world::hidden::cautions(&mut job.world) {
                say!("! {}", said.1);
            }
            // What stands on a wall the work opens, and a wall said not bearing with something on it (call 176).
            for said in buildos_world::carries::cautions(&mut job) {
                say!("! {}", said.1);
            }
            // A floor whose joists are said to bear on what cannot bear them (call 434).
            for said in buildos_world::building::bearing_cautions(&mut job) {
                say!("! {}", said.1);
            }
            // A lump line and the things it stands for, both in the price (call 162).
            for lump in view::lump_lines(&mut job) {
                say!("! {}", lump.said());
            }
            Ok(())
        }
        "lines" => {
            let path = args.get(1).ok_or_else(usage)?;
            let (mut job, _) = read(path)?;
            let _ = std::io::stdout().write_all(lines(&mut job).as_bytes());
            Ok(())
        }
        "takeoff" => {
            let path = args.get(1).ok_or_else(usage)?;
            let (mut job, _) = read(path)?;
            let mut out = takeoff(&mut job);
            // What was traced before its sheet was rescaled or moved is counted above
            // as it lies. It is said here too, not only where the drawings are listed.
            let drawings: Vec<(String, String)> = {
                let mut q = job.world.query::<(&buildos_world::Node, &buildos_world::Kind)>();
                q.iter(&job.world).filter(|(_, k)| **k == buildos_world::Kind::Drawing).map(|(n, _)| (n.path.clone(), n.name.clone())).collect()
            };
            for (path, name) in drawings {
                let left: Vec<String> = buildos_world::plans::stale(&mut job, &path).unwrap_or_default().into_iter().flat_map(|s| s.traced).collect();
                if !left.is_empty() {
                    let _ = writeln!(out, "NOTE: {} traced over {name} before its scale or its place was changed, and not moved: {}. The figures above count {} as {} lie{}; check {} against the sheet ({WORD} drawings).", count(left.len(), "thing was", "things were"), left.join(", "), if left.len() == 1 { "it" } else { "them" }, if left.len() == 1 { "it" } else { "they" }, if left.len() == 1 { "s" } else { "" }, if left.len() == 1 { "it" } else { "each" });
                }
            }
            let _ = std::io::stdout().write_all(out.as_bytes());
            Ok(())
        }
        "drawings" => {
            let path = args.get(1).ok_or_else(usage)?;
            let (mut job, _) = read(path)?;
            let _ = std::io::stdout().write_all(drawings(&mut job, path).as_bytes());
            Ok(())
        }
        "clashes" => {
            let path = args.get(1).ok_or_else(usage)?;
            let clearance = match &args[2..] {
                [] => None,
                [flag, typed] if flag == "--clearance" => {
                    let (len, unit) = units::parse_length(typed)?;
                    Some(len.feet(unit)?)
                }
                _ => return Err(usage()),
            };
            let (mut job, _) = read(path)?;
            let _ = std::io::stdout().write_all(clashes(&mut job, clearance)?.as_bytes());
            Ok(())
        }
        // What carries the building, for the engineer (call 164).
        "structure" => {
            let path = args.get(1).ok_or_else(usage)?;
            if args.len() > 2 {
                return Err(format!("structure takes one file and nothing else; {:?} would be ignored", args[2]));
            }
            let (mut job, _) = read(path)?;
            let _ = std::io::stdout().write_all(structure(&mut job).as_bytes());
            Ok(())
        }
        // The outside trim's figures: each as it is worked out from what is drawn (call 185).
        "trim" => {
            let path = args.get(1).ok_or_else(usage)?;
            let pieces = args.get(2).map(String::as_str) == Some("--pieces");
            if args.len() > if pieces { 3 } else { 2 } {
                return Err(format!("trim takes one file and nothing else; {:?} would be ignored", args[if pieces { 3 } else { 2 }]));
            }
            let (mut job, _) = read(path)?;
            let said = if pieces { trim_pieces_said(&mut job) } else { trim_said(&mut job) };
            let _ = std::io::stdout().write_all(said.as_bytes());
            Ok(())
        }
        // Each wall's gable: its area and its top (call 192).
        "gable" => {
            let path = args.get(1).ok_or_else(usage)?;
            if args.len() > 2 {
                return Err(format!("gable takes one file and nothing else; {:?} would be ignored", args[2]));
            }
            let (mut job, _) = read(path)?;
            let _ = std::io::stdout().write_all(gable_said(&mut job).as_bytes());
            Ok(())
        }
        // What is still to be verified in the field, and the dollars riding on each.
        "vif" => {
            let path = args.get(1).ok_or_else(usage)?;
            let (mut job, _) = read(path)?;
            let _ = std::io::stdout().write_all(vif(&mut job).as_bytes());
            Ok(())
        }
        // The job's items: the things that can be placed, trade by trade, each with
        // what it is drawn as, its sizes with how sure each is, and how many of it
        // are placed.
        "items" => {
            let path = args.get(1).ok_or_else(usage)?;
            let (mut job, _) = read(path)?;
            match args.get(2) {
                Some(item) => {
                    let said = item_blocks_said(&mut job, item)?;
                    let _ = std::io::stdout().write_all(said.as_bytes());
                }
                None => {
                    let _ = std::io::stdout().write_all(items_said(&mut job).as_bytes());
                }
            }
            Ok(())
        }
        // Where an item connects, changed by hand (call 211): a connection added, one thing about it set, or taken away. Each says what
        // follows: how many things set down from the item have it now, and how many runs are left standing off their connection.
        "connection" => {
            use buildos_world::building::Facing;
            use buildos_world::editing as ed;
            use buildos_world::{ConnectorKind, Domain, Flow};
            let path = args.get(1).ok_or_else(usage)?;
            let item = args.get(2).ok_or_else(usage)?;
            let word = args.get(3).map(String::as_str).ok_or_else(usage)?;
            let (mut job, _) = read(path)?;
            let item_path = item_path_of(&mut job, item)?;
            let done = match word {
                "add" => {
                    let name = args.get(4).ok_or_else(|| format!("connection add needs the connection's name\n{}", usage()))?.clone();
                    let mut given: Vec<(String, String)> = Vec::new();
                    let mut rest = args[5..].iter();
                    while let Some(flag) = rest.next() {
                        if !["--takes", "--carries", "--goes", "--across", "--back", "--up", "--faces", "--size", "--status", "--source"].contains(&flag.as_str()) {
                            return Err(format!("connection add does not take {flag}\n{}", usage()));
                        }
                        if given.iter().any(|(f, _)| f == flag) {
                            return Err(format!("{flag} given twice"));
                        }
                        given.push((flag.clone(), rest.next().cloned().ok_or_else(|| format!("{flag} needs a value"))?));
                    }
                    let flag = |n: &str| given.iter().find(|(f, _)| f == n).map(|(_, v)| v.as_str());
                    let need = |n: &str, like: &str| flag(n).ok_or_else(|| format!("{n} is required, like {like}"));
                    let takes = need("--takes", "pipe (pipe, duct, conduit or power)")?;
                    let takes = [ConnectorKind::Pipe, ConnectorKind::Duct, ConnectorKind::Conduit, ConnectorKind::Power].into_iter().find(|k| buildos_world::building::connections::kind_word(*k).eq_ignore_ascii_case(takes)).ok_or_else(|| format!("{takes:?} is not something a connection takes: pipe, duct, conduit or power"))?;
                    let carries = match flag("--carries") {
                        None => None,
                        Some(said) => Some([Domain::Cold, Domain::Hot, Domain::Waste, Domain::Vent, Domain::Storm, Domain::Gas].into_iter().find(|d| buildos_world::building::connections::domain_word(*d).eq_ignore_ascii_case(said)).ok_or_else(|| format!("{said:?} is not something a pipe carries: cold, hot, waste, vent, storm or gas"))?),
                    };
                    let goes = match flag("--goes") {
                        None => Flow::Both,
                        Some(said) => [Flow::In, Flow::Out, Flow::Both].into_iter().find(|f| buildos_world::building::connections::flow_word(*f).eq_ignore_ascii_case(said)).ok_or_else(|| format!("{said:?} is not a way a connection goes: in, out or both"))?,
                    };
                    // Which way it faces may be left out: a connection nobody says the facing of says nothing of it.
                    let faces = match flag("--faces") {
                        None => None,
                        Some(said) if said.eq_ignore_ascii_case("none") => None,
                        Some(said) => Some(Facing::named(said).ok_or_else(|| format!("{said:?} is not a way a connection faces: back, front, left, right, up or down, or none"))?),
                    };
                    let status = match need("--status", "Assumed")? {
                        "Known" => Status::Known,
                        "Assumed" => Status::Assumed,
                        other => return Err(format!("{other:?} is not a status a connection can be written with; use Assumed (a place is Known only where somebody measures it on the thing)")),
                    };
                    let source = need("--source", "\"a typical rough-in; the product is not chosen\"")?;
                    let row = ed::connection_row_facing(&name, takes, carries, goes, need("--across", "\"-4 in\"")?, need("--back", "\"0\"")?, need("--up", "\"height - 12 in\"")?, faces, flag("--size"), ed::Entered { status, source })?;
                    ed::connection_add(&mut job, &item_path, row)?
                }
                "set" => {
                    if args.len() < 7 {
                        return Err(format!("connection set takes the item, the connection, what to set and its value\n{}", usage()));
                    }
                    // A size says how sure it is and where from, as every value does (call 213 point 9); the other things set are words and places.
                    let (mut status, mut source) = (None, None);
                    let mut rest = args[7..].iter();
                    while let Some(flag) = rest.next() {
                        let value = rest.next().cloned().ok_or_else(|| format!("{flag} needs a value"))?;
                        match flag.as_str() {
                            "--status" => status = Some(value),
                            "--source" => source = Some(value),
                            other => return Err(format!("connection set does not take {other}\n{}", usage())),
                        }
                    }
                    if (status.is_some() || source.is_some()) && !args[5].trim().eq_ignore_ascii_case("size") {
                        return Err("--status and --source go with a connection's size: the other things set are words and places, which stay Assumed".to_string());
                    }
                    let how = match (status.as_deref(), source.as_deref()) {
                        (None, None) => None,
                        (Some(st), Some(src)) => Some(ed::Entered { status: match st { "Known" => Status::Known, "Assumed" => Status::Assumed, other => return Err(format!("{other:?} is not a status; use Assumed")) }, source: src }),
                        _ => return Err("a size says how sure it is and where from: give both --status and --source, or neither".to_string()),
                    };
                    ed::connection_set_how(&mut job, &item_path, &args[4], &args[5], &args[6], ed::Asked::CommandLine, how)?
                }
                "take" => {
                    if args.len() != 5 {
                        return Err(format!("connection take takes the item and the connection\n{}", usage()));
                    }
                    ed::connection_take(&mut job, &item_path, &args[4])?
                }
                other => return Err(format!("connection {other:?}: add, set or take\n{}", usage())),
            };
            std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
            say!("{}", done.said());
            Ok(())
        }
        // A shape changed by hand (call 205): kept as a new shape, a block added, set, taken away. Each says what follows.
        "shape" => {
            use buildos_world::building::forms::Made;
            use buildos_world::editing::{self as ed, BlockSet};
            let path = args.get(1).ok_or_else(usage)?;
            let (mut job, _) = read(path)?;
            let word = args.get(2).map(String::as_str);
            let arg = |n: usize, what: &str| args.get(n).cloned().ok_or_else(|| format!("shape {} needs {what}\n{}", word.unwrap_or(""), usage()));
            let block_no = |text: &str| text.trim().parse::<usize>().map_err(|_| format!("{text:?} is not a block number: blocks are numbered from 1"));
            let done = match word {
                None => {
                    let _ = std::io::stdout().write_all(shapes_said(&mut job, None)?.as_bytes());
                    return Ok(());
                }
                Some("keep") => {
                    let item = arg(3, "the item and the new shape's name")?;
                    let item_path = item_path_of(&mut job, &item)?;
                    ed::keep_shape_as(&mut job, &item_path, &arg(4, "the new shape's name")?)?
                }
                Some("add") => {
                    let mut made = None;
                    let mut rest = args[3.min(args.len())..].iter();
                    let name = rest.next().ok_or_else(|| format!("shape add needs the shape's name\n{}", usage()))?.clone();
                    while let Some(a) = rest.next() {
                        match a.as_str() {
                            "--made" => {
                                let w = rest.next().ok_or("--made needs what it is made of")?;
                                made = Some(Made::named(w).ok_or_else(|| format!("{w:?} is not a material: {}", Made::ALL.map(Made::word).join(", ")))?);
                            }
                            other => return Err(format!("unexpected {other:?}\n{}", usage())),
                        }
                    }
                    ed::shape_block_add(&mut job, &name, made)?
                }
                Some("set") => {
                    let name = arg(3, "the shape's name")?;
                    let block = block_no(&arg(4, "the block's number")?)?;
                    let what = arg(5, "what to set")?.to_lowercase();
                    let value = arg(6, "its value")?;
                    let set = match FIGURES_SAID.iter().position(|f| *f == what) {
                        Some(n) => BlockSet::Figure(n, value),
                        None => match what.as_str() {
                            "made of" | "made" | "material" => BlockSet::Made(Made::named(&value).ok_or_else(|| format!("{value:?} is not a material: {}", Made::ALL.map(Made::word).join(", ")))?),
                            "form" => match value.trim().to_lowercase().as_str() {
                                "box" => BlockSet::Round(false),
                                "round" => BlockSet::Round(true),
                                other => return Err(format!("a block's form is box or round, not {other:?}")),
                            },
                            "there when" | "when" => BlockSet::When(if matches!(value.trim().to_lowercase().as_str(), "none" | "always" | "") { None } else { Some(value) }),
                            other => return Err(format!("{other:?} is not something a block has: {}, made of, form, there when", FIGURES_SAID.join(", "))),
                        },
                    };
                    ed::shape_block_set(&mut job, &name, block, set)?
                }
                Some("take") => {
                    let name = arg(3, "the shape's name")?;
                    ed::shape_block_take(&mut job, &name, block_no(&arg(4, "the block's number")?)?)?
                }
                Some(name) => {
                    let _ = std::io::stdout().write_all(shapes_said(&mut job, Some(name))?.as_bytes());
                    return Ok(());
                }
            };
            std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
            say!("{}", done.said());
            Ok(())
        }
        "finishes" => {
            // What each wall, roof plane, window and door is finished with, read from
            // what is priced on it: what the model window dresses the house in.
            let path = args.get(1).ok_or_else(usage)?;
            let (mut job, _) = read(path)?;
            let lines = buildos_world::finish::report(&mut job);
            let mut out = String::from("FINISHES: what each thing is dressed in, and what priced on it says so\n");
            if lines.is_empty() {
                out.push_str("  nothing in the job takes a finish yet\n");
            }
            for l in lines {
                out.push_str("  ");
                out.push_str(&l);
                out.push('\n');
            }
            let _ = std::io::stdout().write_all(out.as_bytes());
            Ok(())
        }
        "price" => {
            let path = args.get(1).ok_or_else(usage)?;
            let (mut job, _) = read(path)?;
            let said = match args.get(2).map(String::as_str) {
                None => price(&mut job),
                Some("list") => price_list_said(&mut job),
                Some(other) => return Err(format!("{other:?} is not a way to read the price: `{WORD} price <file>` is the job's price, `{WORD} price <file> list` is the price list, a row for each material and item")),
            };
            let _ = std::io::stdout().write_all(said.as_bytes());
            Ok(())
        }
        "estimate" => {
            let path = args.get(1).ok_or_else(usage)?;
            let (mut job, _) = read(path)?;
            let said = match args.get(2).map(String::as_str) {
                None => estimate(&mut job),
                Some("by-item") => estimate_by_item(&mut job),
                Some(other) => return Err(format!("{other:?} is not a way to read the estimate: `{WORD} estimate <file>` is every line, `{WORD} estimate <file> by-item` is each item once")),
            };
            let _ = std::io::stdout().write_all(said.as_bytes());
            Ok(())
        }
        // A material the job can be made of: its name and the unit it is bought and priced by.
        "material" => {
            let [_, path, name, unit] = args else { return Err(usage()) };
            let (mut job, _) = read(path)?;
            let made = job.add_material(name, unit)?;
            job.derive();
            std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
            say!("added material {name:?} as {made}, priced by the {unit}; its price is not entered yet");
            Ok(())
        }
        // A cost line typed by hand onto an element (or onto the job, for general conditions).
        "line" => {
            let [_, path, element, description, quantity, rest @ ..] = args else { return Err(usage()) };
            let (mut class, mut of_material, mut division) = (None, false, None);
            let (mut status, mut source): (Option<String>, Option<String>) = (None, None);
            let mut it = rest.iter();
            while let Some(a) = it.next() {
                match a.as_str() {
                    "--status" | "--source" if (a == "--status" && status.is_some()) || (a == "--source" && source.is_some()) => return Err(format!("{a} given twice")),
                    "--status" => status = Some(it.next().cloned().ok_or("--status needs a value")?),
                    "--source" => source = Some(it.next().cloned().ok_or("--source needs a value")?),
                    "--class" | "--cost-type" => class = Some(buildos_world::Class::parse(it.next().ok_or("--cost-type needs a cost type")?)?),
                    "--division" => division = Some(buildos_world::Division::parse(it.next().ok_or("--division needs a division, 1 to 16")?)?),
                    "--of-material" => of_material = true,
                    other => return Err(format!("unexpected {other:?}\n{}", usage())),
                }
            }
            let (mut job, _) = read(path)?;
            // "60 SF": a measure typed outright, a value entered on the line (call 159). It
            // says how sure it is and where it came from, as every entered value does.
            // What is typed as a number and a word is read as a measure, as estimators write
            // one (1,200 SF, 60 sq ft, 24 ft); one that is not right is refused for what is
            // wrong, with the units a measure takes (call 167).
            let typed_measure = buildos_world::units::looks_like_measure(quantity);
            let mut typed_said = quantity.trim().to_string();
            if typed_measure {
                let (x, unit) = buildos_world::units::parse_measure_on_line(quantity)?;
                typed_said = buildos_world::units::show_length(&buildos_world::Len::One(x), unit);
                let status = match status.as_deref() {
                    Some("Known") => Status::Known,
                    Some("Assumed") => Status::Assumed,
                    Some("Unknown") => Status::Unknown,
                    Some(other) => return Err(format!("{other:?} is not a status; use Known, Assumed or Unknown")),
                    None => return Err(format!("{quantity:?} is a measure typed on the line, so --status is required: say whether it is Known or Assumed")),
                };
                let source = source.as_deref().ok_or_else(|| format!("{quantity:?} is a measure typed on the line, so --source is required: say where it came from"))?;
                job.add_line_measured(element, description, quantity, class, of_material, status, source)?;
            } else if status.is_some() || source.is_some() {
                return Err(format!("--status and --source go with a measure typed on the line, like \"60 SF\"; {quantity:?} is a formula or a count"));
            } else {
                job.add_line(element, description, quantity, class, of_material)?;
            }
            if let Some(division) = division {
                job.set_division(element, Some(description), division)?;
            }
            job.derive();
            std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
            say!("added to {element}: {description:?} = {}{}{}", if typed_measure { format!("{} ({}, {})", typed_said, status.as_deref().unwrap_or_default(), source.as_deref().unwrap_or_default()) } else { quantity.to_string() }, if of_material { ", made of the element's material".to_string() } else { ", with no price yet".to_string() }, division.map(|d| format!("; {}", d.said())).unwrap_or_default());
            Ok(())
        }
        // One cost line taken off a thing, with whatever was entered on it (call 166).
        "remove-line" => {
            let [_, path, element, description] = args else {
                return Err(format!("remove-line takes the thing and the line to take off it: {WORD} remove-line <file> <thing> \"<line>\""));
            };
            let (mut job, _) = read(path)?;
            // What the line came to before it goes, as the estimate has it.
            job.derive();
            let before = view::estimate(&mut job);
            let was = before.lines.iter().find(|l| l.path == *element && l.description == *description).map(|l| (l.quantity.value, l.quantity.unit.clone(), l.amount.value, l.under_allowance));
            let line = job.remove_line(element, description);
            // What was entered on it, against its assembly's line (call 206 point 1).
            let entered = match &line {
                Ok(l) => {
                    // (the line is off the thing: put back for a moment is not needed; its assembly is on the thing still)
                    let t = job.took_of(element, l);
                    t.entered
                }
                Err(_) => Vec::new(),
            };
            line?;
            job.derive();
            std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
            let stood = match was {
                Some((Some(q), unit, Some(amount), under)) => format!("{} {unit}, {}{}", view::num(q), view::money(amount), if under { ", in no total" } else { "" }),
                Some((Some(q), unit, None, _)) => format!("{} {unit}, with no price on it", view::num(q)),
                _ => "with no figure on it".to_string(),
            };
            let entered = buildos_world::Took { line: description.clone(), entered, ..Default::default() }.tail();
            say!("took {description:?} off {element}: {stood}{entered}");
            Ok(())
        }
        // Which row of the recap a line lands in; and a Labor line switched off or on.
        // Which of the sixteen divisions a line's work is.
        "division" => {
            let [_, path, element, value, rest @ ..] = args else { return Err(usage()) };
            let line = match rest {
                [] => None,
                [flag, line] if flag == "--line" => Some(line.as_str()),
                _ => return Err(usage()),
            };
            let (mut job, _) = read(path)?;
            let division = buildos_world::Division::parse(value)?;
            job.set_division(element, line, division)?;
            job.derive();
            std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
            say!("{element}{}: {}", line.map(|l| format!(" {l:?}")).unwrap_or_default(), division.said());
            Ok(())
        }
        // Which trade's crew does a labor line, where it is not its division's own (call 464 part B).
        "trade" => {
            let [_, path, element, trade, rest @ ..] = args else {
                return Err(format!("trade takes the thing and the trade: {WORD} trade <file> <thing> \"Painter\" --line \"<cost line>\""));
            };
            let line = match rest {
                [] => None,
                [flag, line] if flag == "--line" => Some(line.as_str()),
                _ => return Err(usage()),
            };
            let (mut job, _) = read(path)?;
            let name = job.set_trade(element, line, trade)?;
            job.derive();
            std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
            let rate = job.crew_rates().of(&name).map(|(_, v)| buildos_world::crews::said(v)).unwrap_or_else(|| "no rate".into());
            say!("{element}{}: {name} crew, {rate}", line.map(|l| format!(" {l:?}")).unwrap_or_default());
            Ok(())
        }
        // What an hour of each trade costs (call 464 part B): the list, or one trade's rate set.
        "crew" => crew::crew(args),
        // A line's cost type; "class" is the word this verb had before and is still taken.
        "cost-type" | "class" | "labor" => {
            let [_, path, element, value, rest @ ..] = args else { return Err(usage()) };
            let line = match rest {
                [] => None,
                [flag, line] if flag == "--line" => Some(line.as_str()),
                _ => return Err(usage()),
            };
            let (mut job, _) = read(path)?;
            if cmd != "labor" {
                let class = buildos_world::Class::parse(value)?;
                job.set_class(element, line, class)?;
                say!("{element}{}: cost type is {}", line.map(|l| format!(" {l:?}")).unwrap_or_default(), class.title());
            } else {
                let off = match value.as_str() {
                    "off" => true,
                    "on" => false,
                    other => return Err(format!("{other:?} is not on or off")),
                };
                job.set_off(element, line, off)?;
                say!("{element}{}: labor is {value}", line.map(|l| format!(" {l:?}")).unwrap_or_default());
            }
            job.derive();
            std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
            Ok(())
        }
        "apply" => {
            let [_, path, element, condition, rest @ ..] = args else { return Err(usage()) };
            // Every one of a kind that has no assembly, now and once (call 363 point 9): a kind is named by its word, not a path.
            if let Some(kind) = buildos_world::editing::kind_said(element) {
                let (mut job, _) = read(path)?;
                if job.find(element).is_none() {
                    let mut source = None;
                    let mut it = rest.iter();
                    while let Some(a) = it.next() {
                        match a.as_str() {
                            "--source" if source.is_none() => source = Some(it.next().cloned().ok_or("--source needs a value")?),
                            "--change" => return Err(format!("--change is one thing's: give the {} that is to change by its path", kind.said())),
                            other => return Err(format!("unexpected {other:?}\n{}", usage())),
                        }
                    }
                    let source = source.unwrap_or_else(|| format!("applied to every {}: {condition}", kind.said()));
                    let done = buildos_world::editing::apply_to_kind(&mut job, kind, condition, &source)?;
                    if !done.took.is_empty() {
                        std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
                    }
                    say!("{}", done.said());
                    return Ok(());
                }
            }
            // --change: in place of the assembly the thing has, as the window's list does it.
            let (source, change) = match rest {
                [flag, source] if flag == "--source" => (source, false),
                [flag, source, change] | [change, flag, source] if flag == "--source" && change == "--change" => (source, true),
                _ => return Err("--source is required: say who says this thing is that assembly".into()),
            };
            let (mut job, report) = read(path)?;
            if !report.stale.is_empty() {
                say!("WARNING: before this change, the file's figures did not agree with what is drawn for: {}. They have been worked out again.", report.stale.join(", "));
            }
            let priced_before = view::estimate(&mut job);
            // A slab's assembly on a floor by its walls moves it as one on its type does (call 466 point 6).
            let changed = buildos_world::editing::all_or_nothing(&mut job, |job| if change { job.change_assembly_said(element, condition, Status::Known, source) } else { Ok(buildos_world::Changed { added: job.apply(element, condition, source)?, ..Default::default() }) })?;
            let followed = buildos_world::editing::floors_followed_said(&mut job);
            let buildos_world::Changed { added, taken, took, rewritten, left, trades } = changed;
            job.derive();
            let came_off = view::came_off_said(&priced_before, &mut job);
            // What came in with the new one, and what the two did together (call 480 point 11): said where money moved.
            let came_in = if change { view::came_in_said(&priced_before, &mut job, element) } else { None };
            let cost = view::estimate(&mut job).job_cost;
            std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
            say!("{element} is now {:?} and has gained {} cost {}:", job.shown(element, "condition", None).unwrap_or_default(), added.len(), if added.len() == 1 { "line" } else { "lines" });
            for line in followed {
                say!("  {line}");
            }
            // On a thing that is existing or coming down these are not lines for building
            // it, and that is said where they go on (judged 2026-11-21).
            if let Some(w) = job.find(element).and_then(|e| job.world.get::<buildos_world::components::Work>(e)).and_then(|w| w.status.value).filter(|w| matches!(w, buildos_world::components::WorkStatus::Existing | buildos_world::components::WorkStatus::Demolish)) {
                say!("! {element} is {}: an assembly's lines are for building a thing new, and these are now priced on it. Take off what is not done to it", w.said());
            }
            for d in added {
                say!("  {d}");
            }
            // A line both assemblies have keeps its price, its waste, how it is ordered and whether it is off; its quantity is the
            // new assembly's where it read as the old one wrote it (call 199), and each is named, with what it was and what it is.
            if !rewritten.is_empty() {
                say!("{} it already had {} the new assembly's quantity, and kept its price, its waste and how it is ordered:", if rewritten.len() == 1 { "1 cost line".to_string() } else { format!("{} cost lines", rewritten.len()) }, if rewritten.len() == 1 { "now reads as" } else { "now read as" });
                for r in &rewritten {
                    say!("  {}: {} to {} ({} to {})", r.line, r.was, r.now, r.was_written, r.now_written);
                }
            }
            for t in &trades {
                say!("  {t}");
            }
            if !left.is_empty() {
                say!("{} it already had {} left as {}:", if left.len() == 1 { "1 cost line".to_string() } else { format!("{} cost lines", left.len()) }, if left.len() == 1 { "was" } else { "were" }, if left.len() == 1 { "it is" } else { "they are" });
                for l in &left {
                    match l.why {
                        buildos_world::LeftAsIs::Entered => say!("  {}: left as entered, {} ({}); the new assembly writes {}, which comes to {}", l.line, l.has, l.has_written, l.would_written, l.would),
                        buildos_world::LeftAsIs::OldAssemblyGone => say!("  {}: left as it was, {} ({}): the assembly it had is not in this job, so what it wrote cannot be compared with this line; the new assembly writes {}, which comes to {}", l.line, l.has, l.has_written, l.would_written, l.would),
                        buildos_world::LeftAsIs::Unit => say!("  {}: left as it was, {} ({}): the new assembly's quantity comes out in another unit than this line is priced and ordered in, and a price does not carry from one to the other; the new assembly writes {}, which comes to {}", l.line, l.has, l.has_written, l.would_written, l.would),
                    }
                }
            }
            if !taken.is_empty() {
                say!("{} of the assembly it had came off, with whatever was priced on {}:", if taken.len() == 1 { "1 cost line".to_string() } else { format!("{} cost lines", taken.len()) }, if taken.len() == 1 { "it" } else { "them" });
                for d in taken {
                    // With what a person had entered on it, and what it came to (call 206 point 1).
                    let mut t = took.iter().find(|t| t.line == d).cloned().unwrap_or(buildos_world::Took { line: d.clone(), ..Default::default() });
                    t.came_to(priced_before.lines.iter().find(|l| l.path == *element && l.description == d));
                    say!("  {d}{}", t.tail());
                }
                if let Some(said) = came_off {
                    say!("  {said}");
                }
            }
            if priced_before.job_cost.value != cost.value {
                if let Some(said) = came_in {
                    say!("  {said}");
                }
                if change {
                    say!("  {}", buildos_world::pricelist::job_cost_said((priced_before.job_cost.value, priced_before.job_cost.left_out.len()), (cost.value, cost.left_out.len())));
                }
            }
            Ok(())
        }
        "set" => {
            // What a type or a kind is priced as, said with nothing after it: asked for, in one line (call 367 point 6).
            if let [_, _, element, field] = args {
                if field.trim().replace(' ', "_").eq_ignore_ascii_case("priced_as") {
                    return Err(format!("say what {element:?} is priced as: name the assembly, or unknown"));
                }
                if field.trim().eq_ignore_ascii_case("carry") {
                    return Err(format!("carry takes lines or allowance after it: what carries {element} in the price"));
                }
            }
            if let [_, path, element, field, value @ ..] = args {
                if field.trim().eq_ignore_ascii_case("allowance") {
                    if let Some(said) = allowance_on_a_kind(path, element, value.first().map(String::as_str)) {
                        return Err(said);
                    }
                }
            }
            let [_, path, element, field, value, rest @ ..] = args else { return Err(usage()) };
            // Nothing of a bid is typed over: it is his (call 499).
            if element.starts_with("bid-") && read(path)?.0.find(element).is_some() {
                return Err(format!("a bid is awarded or declined: {WORD} award {path} {element} --status Known --source \"<where from>\", or {WORD} decline; what he wrote is his, and a new sheet from him takes its place"));
            }
            // A field is named by its words, joined or not: "unit cost" is unit_cost.
            let field = &field.trim().replace(' ', "_");
            let said = view::words(&field.to_lowercase());
            let mut status = None;
            let mut source = None;
            let mut line = None;
            let mut supplier: Option<String> = None;
            let mut with: Vec<(String, String)> = Vec::new();
            let mut it = rest.iter();
            while let Some(a) = it.next() {
                match a.as_str() {
                    "--status" | "--source" | "--line" if (a == "--status" && status.is_some()) || (a == "--source" && source.is_some()) || (a == "--line" && line.is_some()) => return Err(format!("{a} given twice")),
                    "--line" => line = Some(it.next().cloned().ok_or("--line needs the cost line's description")?),
                    "--supplier" => supplier = Some(it.next().cloned().ok_or("--supplier needs the supplier's name")?),
                    "--with" => {
                        let pair = it.next().ok_or("--with needs name=value, like --with \"turn_up=8 in\"")?;
                        let (name, typed) = pair.split_once('=').ok_or_else(|| format!("--with {pair:?} is not name=value"))?;
                        // A name is given by its words, joined or not: "turn up" is turn_up.
                        let name = name.trim().replace(' ', "_");
                        if with.iter().any(|(have, _)| *have == name) {
                            return Err(format!("--with gives {:?} twice", view::words(&name)));
                        }
                        with.push((name, typed.trim().to_string()));
                    }
                    "--status" => status = Some(it.next().cloned().ok_or("--status needs a value")?),
                    "--source" => source = Some(it.next().cloned().ok_or("--source needs a value")?),
                    other => return Err(format!("unexpected {other:?}\n{}", usage())),
                }
            }
            // An item is priced as an assembly: a name, not a value that is Known or Assumed (call 196).
            if matches!(field.to_lowercase().as_str(), "priced_as" | "assembly") {
                let (mut job, _) = read(path)?;
                let is_item = job.world.query::<(&buildos_world::Node, &buildos_world::Item)>().iter(&job.world).any(|(n, _)| n.path == *element || n.name.eq_ignore_ascii_case(element.trim()));
                if is_item {
                    if status.is_some() || source.is_some() || line.is_some() {
                        return Err("what an item is priced as is the name of an assembly, not a value with a status: leave --status, --source and --line off".into());
                    }
                    let followed = buildos_world::editing::item_priced_as(&mut job, element, if value == "unknown" { None } else { Some(value.as_str()) })?;
                    std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
                    for said in followed.said() {
                        say!("{said}");
                    }
                    return Ok(());
                }
                // A wall, floor, door or window type, or a kind of thing that has no type (call 363 point 8): each drawn of
                // it takes the assembly, and each drawn after.
                use buildos_world::editing as ed;
                let is_type = ed::type_named(&mut job, element)?.is_some();
                let kind = if is_type { None } else { ed::kind_said(element) };
                if is_type || kind.is_some() {
                    if status.is_some() || source.is_some() || line.is_some() {
                        return Err("what a type or a kind is priced as is the name of an assembly, not a value with a status: leave --status, --source and --line off".into());
                    }
                    let assembly = if value == "unknown" { None } else { Some(value.as_str()) };
                    let followed = match kind {
                        Some(kind) => ed::kind_priced_as(&mut job, kind, assembly)?,
                        None => ed::type_priced_as(&mut job, element, assembly)?,
                    };
                    std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
                    for said in followed.said() {
                        say!("{said}");
                    }
                    return Ok(());
                }
                // A word that is none of those is answered as that, and not asked for a status (call 367 point 6).
                if field.eq_ignore_ascii_case("priced_as") {
                    return Err(ed::not_a_rule_word(element));
                }
            }
            // An item's width, depth or height typed with no status is the item's size typed (contract 200P): a
            // size that differs is the item changed, Assumed; the same again is the check, Known, checked on site;
            // each thing set down from it follows. --source, where given, says who checked it.
            if matches!(field.to_lowercase().as_str(), "width" | "depth" | "height") && line.is_none() {
                let (mut job, _) = read(path)?;
                let item_path = job.world.query::<(&buildos_world::Node, &buildos_world::Item)>().iter(&job.world).find(|(n, _)| n.path == *element || n.name.eq_ignore_ascii_case(element.trim())).map(|(n, _)| n.path.clone());
                if let Some(item_path) = item_path {
                    use buildos_world::editing as ed;
                    let what = field.to_lowercase();
                    // At the command line the same size typed again is no check (call 213 points 5 and 6): a value becomes Known the way every
                    // other does, with how sure and where from. Without them it is typed, Assumed, and says it was typed here.
                    let done = match status.as_deref() {
                        None => ed::item_size_asked(&mut job, &item_path, &what, &value, source.as_deref().unwrap_or(""), ed::Asked::CommandLine)?,
                        Some("Known") => ed::item_size_known(&mut job, &item_path, &what, &value, source.as_deref().ok_or("--source is required: say who measured it, or with what")?)?,
                        Some("Assumed") => ed::item_size_asked(&mut job, &item_path, &what, &value, source.as_deref().ok_or("--source is required: say where the value came from")?, ed::Asked::CommandLine)?,
                        Some(other) => return Err(format!("{other:?} is not a status an item's size can be typed with; use Known (measured, with --source) or Assumed")),
                    };
                    std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
                    say!("{}", done.said());
                    return Ok(());
                }
            }
            // One opening's size is its type's, and its type is its own to change (contract 499P): no line is asked for on this path.
            if line.is_none() && matches!(field.to_lowercase().as_str(), "width" | "height" | "type") {
                use buildos_world::editing as ed;
                let (mut job, _) = read(path)?;
                if !field.eq_ignore_ascii_case("type") {
                    if let Some(why) = ed::size_is_its_types(&mut job, element, &field.to_lowercase())? {
                        return Err(why);
                    }
                } else if job.kind(element).is_some_and(|k| k.is_opening()) {
                    if value.trim().eq_ignore_ascii_case("unknown") || status.as_deref() == Some("Unknown") {
                        return Err(format!("say what type {element} is, by its name"));
                    }
                    // As an item's size is typed: with no status it is Assumed, and says it was typed here.
                    let (status, source) = match (status.as_deref(), &source) {
                        (None, from) => (Status::Assumed, from.clone().unwrap_or_else(|| "typed at the command line".into())),
                        (Some(word @ ("Known" | "Assumed")), Some(from)) => (if word == "Known" { Status::Known } else { Status::Assumed }, from.clone()),
                        (Some("Known" | "Assumed"), None) => return Err("--source is required: say where the value came from".into()),
                        (Some(other), _) => return Err(format!("{other:?} is not a status a type can be given with; use Known or Assumed")),
                    };
                    let said = ed::retype_opening(&mut job, element, value, ed::Entered { status, source: &source })?;
                    std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
                    for line in said {
                        say!("{line}");
                    }
                    return Ok(());
                }
            }
            // What a line is made of is a material's name, not a value with a status (call 385).
            if field == "made_of" {
                if status.is_some() || source.is_some() {
                    return Err("what a line is made of is the name of a material of the price list, not a value with a status: leave --status and --source off".into());
                }
                let (mut job, _) = read(path)?;
                let dropped = job.set_made_of(element, line.as_deref(), &value)?;
                job.derive();
                std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
                let made = job.line_made_of(element, line.as_deref()).unwrap_or_else(|| value.clone());
                say!("{element}{}: made of {made:?}, priced from the price list", line.as_deref().map(|l| format!(" {l:?}")).unwrap_or_default());
                if !dropped.is_empty() {
                    say!("  the line's own {} dropped", match dropped.as_slice() { [one] => format!("{one} is"), many => format!("{} are", many.join(" and ")) });
                }
                return Ok(());
            }
            // What carries a thing, its allowance or its lines, and an allowance taken off, are choices and not values (call 462).
            let off = field == "allowance" && value.trim().eq_ignore_ascii_case("off");
            if field == "carry" || off {
                if status.is_some() || source.is_some() || line.is_some() {
                    return Err(format!("set {element} {field} {value} is a choice, not a value with a status: leave --status, --source and --line off"));
                }
                let (mut job, _) = read(path)?;
                // Every thing of a kind at once: the same change, once for each, all or none.
                if let Some(kind) = carries_a_kind(args) {
                    use buildos_world::components::Carry;
                    let carry = match value.trim().to_ascii_lowercase().as_str() {
                        "lines" => Carry::Lines,
                        "allowance" => Carry::Allowance,
                        _ => return Err(format!("carry takes allowance or lines: what carries the {} in the price", kind.plural())),
                    };
                    let before = buildos_world::pricelist::job_cost_now(&mut job);
                    let done = view::carry_kind(&mut job, kind, carry)?;
                    if !done.changed.is_empty() {
                        std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
                    }
                    for (e, _) in view::carry_states(&mut job).into_iter().filter(|(e, _)| done.changed.contains(&e.path)) {
                        say!("{}: carried by its {}", e.name, value.trim().to_ascii_lowercase());
                        if let Some(said) = e.carry_said() {
                            say!("  {said}");
                        }
                    }
                    say!("  {}", buildos_world::pricelist::job_cost_said(before, buildos_world::pricelist::job_cost_now(&mut job)));
                    say!("{}", done.said());
                    return Ok(());
                }
                job.derive();
                let was = view::pricing(&mut job).elements.into_iter().find(|e| e.path == *element);
                let before = buildos_world::pricelist::job_cost_now(&mut job);
                job.set(element, field, Some(value.as_str()), Status::Known, "")?;
                job.derive();
                std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
                let name = was.as_ref().map(|e| e.name.clone()).unwrap_or_else(|| element.clone());
                if off {
                    let of = was.as_ref().and_then(|e| e.allowance.as_ref()).and_then(|d| d.value).map(|x| format!(" of {}", view::money(x))).unwrap_or_default();
                    let now = if was.map_or(0, |e| e.live) > 0 { "its lines carry it".to_string() } else { view::priced_by_its_roof(&mut job, element).unwrap_or_else(|| "nothing prices it now".into()) };
                    say!("{name}'s allowance{of} is off: {now}");
                } else {
                    say!("{name}: carried by its {}", value.trim().to_ascii_lowercase());
                }
                say!("  {}", buildos_world::pricelist::job_cost_said(before, buildos_world::pricelist::job_cost_now(&mut job)));
                return Ok(());
            }
            let status = match status.as_deref() {
                Some("Known") => Status::Known,
                Some("Assumed") => Status::Assumed,
                Some("Unknown") => Status::Unknown,
                Some(other) => return Err(format!("{other:?} is not a status; use Known, Assumed or Unknown")),
                None => return Err("--status is required: say whether the value is Known, Assumed or Unknown".into()),
            };
            let source = source.ok_or("--source is required: say where the value came from")?;
            let value = if value == "unknown" { None } else { Some(value.as_str()) };
            let (mut job, report) = read(path)?;
            if !report.stale.is_empty() {
                say!("WARNING: before this change, the file's figures did not agree with what is drawn for: {}. They have been worked out again.", report.stale.join(", "));
            }
            // Which line of its walls a floor is measured to (call 460 point 2): the floor is worked again.
            if field == "edge" && line.is_none() && supplier.is_none() && with.is_empty() {
                let word = value.ok_or("a floor laid by its walls is measured to one line of them or the other: outside or center")?;
                let said = buildos_world::editing::floor_edge(&mut job, element, word, buildos_world::editing::Entered { status, source: &source })?;
                std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
                for line in said {
                    say!("{line}");
                }
                return Ok(());
            }
            // A price on an item, or on a material by its name: the price list's own change, which says what it priced (call 207).
            if matches!(field.as_str(), "price" | "quote") && line.is_none() && with.is_empty() {
                let by_name = job.world.query::<(&buildos_world::Node, &buildos_world::Kind, Option<&buildos_world::Item>)>().iter(&job.world).any(|(n, k, item)| {
                    let named = n.name.eq_ignore_ascii_case(element.trim()) || buildos_world::check::same_name(&n.name, element);
                    (item.is_some() && (n.path == *element || named)) || (item.is_none() && *k == buildos_world::Kind::Material && (n.path == *element || named))
                }) || job.find(element).is_none();
                // One road for a price, whoever sets it and however the material is named (call 208): the road a price list takes.
                if by_name {
                    if field == "quote" && supplier.is_none() {
                        return Err("a quote is a supplier's price: set <material or item> quote <price> --supplier \"<name>\"".into());
                    }
                    let done = buildos_world::pricelist::set_price(&mut job, element, supplier.as_deref(), value, buildos_world::editing::Entered { status, source: &source })?;
                    std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
                    for said in done.said() {
                        say!("{said}");
                    }
                    return Ok(());
                }
            }
            // A roof solved from a footprint: change the footprint and solve again.
            let on_footprint = field.starts_with("edge:") || field.starts_with("move:") || (field == "eave_height" && job.find(element).is_some_and(|e| job.world.get::<Footprint>(e).is_some()));
            if on_footprint {
                let typed = value.ok_or("mark an edge unknown in the file; a roof with an edge of no pitch cannot be solved")?;
                let number = |text: &str| text.parse::<usize>().map_err(|_| format!("{text:?} is not an edge number"));
                let change = if let Some(n) = field.strip_prefix("edge:") {
                    let rise = if typed.trim().eq_ignore_ascii_case("gable") { Val { value: Some(Rise::Gable), unit: String::new(), status, source: source.clone() } } else { Val { value: Some(Rise::Pitch(units::parse_pitch(typed)?)), unit: units::PITCH.into(), status, source: source.clone() } };
                    solve::Change::Rise { edge: number(n)?, rise }
                } else if let Some(n) = field.strip_prefix("move:") {
                    let (len, unit) = units::parse_length(typed)?;
                    solve::Change::MoveEdge { edge: number(n)?, by_ft: len.feet(unit)?, status, source: source.clone() }
                } else {
                    let (len, unit) = units::parse_length(typed)?;
                    solve::Change::EaveHeight(Val { value: Some(len), unit: unit.into(), status, source: source.clone() })
                };
                let before = file::save(&mut job);
                let priced_before = view::estimate(&mut job);
                let solved = solve::edit(&mut job, element, change)?;
                job.derive();
                let after = file::save(&mut job);
                std::fs::write(path, &after).map_err(|e| format!("cannot write {path}: {e}"))?;
                say!("set {element} {said} = {typed} ({status:?}) and solved the roof again");
                say_solve(&solved);
                // A plane that is gone took what was priced on it: said to the cent (J23-3), by its name, with a new one that
                // nothing is priced on (call 480 point 4).
                for did in view::roof_changed_said(&priced_before, &solved.added, &mut job) {
                    say!("  {did}");
                }
                if before == after {
                    say!("nothing changed");
                }
                return Ok(());
            }
            if !with.is_empty() && field != "quantity" {
                return Err("--with goes with a new quantity formula: it gives a value to a name the formula brings in".into());
            }
            if (field == "quote") != supplier.is_some() {
                return Err("a quote is a supplier's price for a material: set <material> quote <price> --supplier \"<name>\"".into());
            }
            if supplier.is_some() {
                // A quote is set by the one road, `set_price`, for a material or an item (call 208): what is left is a thing that is neither.
                return Err(format!("{element} is neither a material nor an item: a supplier quotes a material or an item"));
            }
            let units_before = job.line_units(element, line.as_deref());
            // A price or an "ordered at" typed on a line made of a material makes it the line's own (call 385).
            let followed = if matches!(field.as_str(), "unit_cost" | "order") { job.line_made_of(element, line.as_deref()) } else { None };
            // A material's order factor reaches every line made of it: which of them
            // come to a figure now, to see that none loses it (J17A-13).
            // An "ordered at" changed moves money with no price changed (call 433): the job cost before, to say it after.
            // An allowance put on, changed or marked unknown moves it too (call 462).
            let cost_before = (matches!(field.as_str(), "order" | "allowance") && line.is_none()).then(|| buildos_world::pricelist::job_cost_now(&mut job));
            // Overhead and profit move the price and no measure: what each was, and the price before (contract 499C).
            let markup = matches!(field.as_str(), "overhead" | "profit") && line.is_none();
            let price_before = markup.then(|| {
                let est = view::estimate(&mut job);
                (markup_said(&est, field), est.price.value)
            });
            let had: Vec<(String, String)> = if field == "order" && line.is_none() { view::estimate(&mut job).lines.iter().filter(|l| !l.off && l.amount.value.is_some()).map(|l| (l.path.clone(), l.description.clone())).collect() } else { Vec::new() };
            let dropped = if field == "quantity" {
                let formula = value.ok_or("a quantity is a formula; it cannot be marked unknown")?;
                job.set_formula(element, line.as_deref(), formula, &with, status, &source)?
            } else {
                // A unit cost typed on a line made of a material that the material answers (calls 392, 393): it priced the
                // material, it was its own figure, or nothing was there to clear. Said as the model says it; the job is
                // written only where it changed.
                if let Some(done) = job.set_on_line_priced(element, field, line.as_deref(), value, status, &source)? {
                    if done.changed {
                        std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
                    }
                    for said in &done.said {
                        say!("{said}");
                    }
                    return Ok(());
                }
                Vec::new()
            };
            let changed = job.derive();
            if !had.is_empty() {
                let now = view::estimate(&mut job);
                let lost: Vec<String> = now.lines.iter().filter(|l| l.amount.value.is_none() && had.contains(&(l.path.clone(), l.description.clone()))).map(|l| format!("{:?} on {} ({})", l.description, l.element, l.amount.note)).collect();
                if !lost.is_empty() {
                    return Err(format!(
                        "{} does not fit how this material is bought and what is made of it is measured in: with it, {} that {} to a figure now would come to none: {}. An order factor turns what a line measures into what is bought (1.25 lb/SF, 32 SF/sheet); a material bought by what its lines already measure needs none. Nothing was changed",
                        value.unwrap_or("that"),
                        if lost.len() == 1 { "1 line".to_string() } else { format!("{} lines", lost.len()) },
                        if lost.len() == 1 { "comes" } else { "come" },
                        lost.join("; ")
                    ));
                }
            }
            std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
            // Reported back as the job now holds it, in the unit it was entered in.
            let shown = job.shown(element, field, line.as_deref()).unwrap_or_else(|| value.unwrap_or("unknown").to_string());
            if field == "quantity" {
                say!("set {element} {said} = {shown}");
                for (name, _) in &with {
                    say!("  with {name} = {} ({status:?})", job.shown(element, name, line.as_deref()).unwrap_or_default());
                }
                for name in &dropped {
                    say!("  {name} is no longer used by the formula and has been taken off the line");
                }
            } else {
                // A waste over half is taken, and answered (call 421 point 4).
                let over = if field == "waste" && value.and_then(|v| buildos_world::units::parse_number(v.trim().trim_end_matches('%').trim_end()).ok()).is_some_and(|w| w > 50.0) { ": over half again; check it" } else { "" };
                say!("set {element} {said} = {shown} ({status:?}){over}");
                // A price of $0.00 is taken, as a thing can be free, and said (call 206 point 13).
                if matches!(field.as_str(), "unit_cost" | "price") && zero_price(value) {
                    say!("  ! that price is $0.00: it is taken, as a thing can be free; nothing is charged for it, and the estimate marks the line");
                }
                // Overhead or profit over 100 % is taken, and answered (J23-8).
                if let Some(large) = value.filter(|_| matches!(field.as_str(), "overhead" | "profit")).and_then(view::markup_large_said) {
                    say!("  {large}");
                }
            }
            if let Some(before) = cost_before {
                let after = buildos_world::pricelist::job_cost_now(&mut job);
                say!("  {}", buildos_world::pricelist::job_cost_said(before, after));
                if before != after && field == "order" {
                    say!("  its price is as it was: check it is the price of what is now bought");
                }
            }
            if let Some((was, price)) = &price_before {
                let money = |p: &Option<f64>| p.map(view::money).unwrap_or_else(|| "no figure".into());
                let est = view::estimate(&mut job);
                let (is, now) = (markup_said(&est, field), est.price.value);
                say!("  {field} {}", if *was == is { format!("is as it was: {is}") } else { format!("was {was} and is now {is}") });
                say!("  the price {}", if now == *price { format!("is as it was: {}", money(&now)) } else { format!("was {} and is now {}", money(price), money(&now)) });
            }
            if let Some(m) = &followed {
                // Marked unknown, the line has no price at all, and is not said to have one of its own (call 393, T1).
                say!("  {}", if value.is_none() { view::left_material_unpriced_said(m) } else { view::left_material_said(m) });
            }
            // A line that now comes out in another unit, or is priced by another, says so.
            if let (Some((was, was_priced)), Some((now, now_priced))) = (units_before, job.line_units(element, line.as_deref())) {
                if was != now {
                    say!("  the line now comes out in {now}; it came out in {was}");
                }
                // Said only where both are known and differ (call 386, M4).
                if was_priced != now_priced && !was_priced.is_empty() && !now_priced.is_empty() {
                    say!("  it is now priced in {now_priced}; it was priced in {was_priced}");
                }
            }
            if changed.is_empty() && markup && report.stale.is_empty() {
                // What it moved is said above: the price.
            } else if changed.is_empty() && !report.stale.is_empty() {
                say!("no measure changed beyond those recomputed above");
            } else if changed.is_empty() && matches!(field.as_str(), "pitch" | "eave_height") && job.find(element).is_some_and(|e| job.world.get::<buildos_world::Solved>(e).is_some()) {
                // Put on the roof this plane is solved from, which was solved again (J23-1).
                say!("it is held on the roof this plane is solved from, which was solved again: its planes and their eaves, hips, valleys and ridges follow");
            } else if changed.is_empty() {
                say!("no measure changed");
            } else {
                say!("figures worked out again on: {}", changed.join(", "));
            }
            Ok(())
        }
        _ => Err(usage()),
    }
}

