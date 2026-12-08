# Labels a person sees, with the trade's word beside each (2026-12-08)

Scope: fixed words and phrases drawn on screen (not messages). Sources: crates/app/src/*.rs and the words the window takes from the model. Survey lines cite `survey-words-estimating-1208.md` as EST s.N (section N) and `survey-words-trades-1208.md` as TRD s.N.
Read-only inventory; nothing in the program was changed.

## theme.rs (words the window shares: kind names, status chips, field examples)

Column order: words | where | file:line | kind | coined or trade's | surveyed word | proposed.

| words on screen | where it stands | file:line | kind | coined/trade | surveyed | proposed |
|---|---|---|---|---|---|---|
| Eave / Eaves | name of a roof line everywhere (lists, clashes, estimate) | theme.rs:159,202 | name | trade | TRD s.4 (EagleView "Total Eaves") | keep |
| Rake / Rakes | same | theme.rs:160,203 | name | trade | TRD s.4 | keep |
| Ridge / Ridges | same | theme.rs:161,204 | name | trade | TRD s.4 | keep |
| Hip / Hips | same | theme.rs:162,205 | name | trade | TRD s.4 | keep |
| Valley / Valleys | same | theme.rs:163,206 | name | trade | TRD s.4 | keep |
| Pitch change / Pitch changes | roof line name | theme.rs:164,207 | name | trade-ish | none found (TRD s.4 has only "pitch") | keep (not surveyed) |
| Headwall / Headwalls | roof line name | theme.rs:165,208 | name | trade | none found (roofing term) | keep (not surveyed) |
| Roof plane / Roof planes | roof element | theme.rs:166,209 | name | trade | none found | keep (not surveyed) |
| Low-slope area / Low-slope areas | roof element | theme.rs:167,210 | name | trade | none found | keep (not surveyed) |
| Parapet / Parapets | roof line name | theme.rs:168,211 | name | trade | none found | keep |
| Roof / Roofs | element name | theme.rs:169,212 | name | trade | TRD s.4 | keep |
| Job / Jobs | element name | theme.rs:170,213 | name | trade | EST s.18 ("Bid Item" recap view); Procore "project" | keep (Procore says Project; not surveyed as a swap) |
| Condition / Conditions | element name | theme.rs:171,214 | name | trade | EST s.10, TRD s.7 (OST, EDGE "Conditions") | keep |
| Level / Levels | element name (floor of a building) | theme.rs:172,215 | name | trade | none found (CoConstruct "Category"); US plain word | keep |
| Wall / Walls | element name | theme.rs:173,216 | name | trade | TRD s.5 "wall panel" | keep |
| Door / Doors | element name | theme.rs:174,217 | name | trade | TRD s.8 | keep |
| Window / Windows | element name | theme.rs:175,218 | name | trade | none found | keep |
| Floor / Floors | element name | theme.rs:176,219 | name | trade | TRD s.5 "floor system" | keep |
| Footing / Footings | element name | theme.rs:177,220 | name | trade | TRD s.6 | keep |
| Beam / Beams | element name | theme.rs:178,221 | name | trade | TRD s.5 | keep |
| Post / Posts | element name | theme.rs:179,222 | name | trade | TRD s.5 | keep |
| Pad footing / Pad footings | element name | theme.rs:180,223 | name | trade | none found (TRD s.6 "footing") | keep |
| System / Systems | element name (a run of duct/pipe/wire) | theme.rs:181,224 | name | trade | none found | keep |
| Duct / Ducts | element name | theme.rs:182,225 | name | trade | TRD s.3 | keep |
| Pipe / Pipes | element name | theme.rs:183,226 | name | trade | TRD s.2 | keep |
| Conduit / Conduits | element name | theme.rs:184,227 | name | trade | TRD s.1 | keep |
| Cable / Cables | element name | theme.rs:185,228 | name | trade | TRD s.1 | keep |
| Equipment / Pieces of equipment | element name | theme.rs:186,229 | name | trade (plural coined) | TRD s.3 "equipment" | Equipment / Equipment (plural "Pieces of equipment" is wordy) |
| Fixture / Fixtures | element name | theme.rs:187,230 | name | trade | TRD s.1, s.2 | keep |
| Furnishing / Furnishings | element name | theme.rs:188,231 | name | trade-ish | none found | Furniture (not surveyed) |
| Type / Types | element name (a shared definition) | theme.rs:189,232 | name | coined (software) | none found | Item type? not surveyed; keep "Type" |
| Fitting / Fittings | element name | theme.rs:190,233 | name | trade | TRD s.2 | keep |
| Room / Rooms | element name | theme.rs:191,234 | name | trade | none found | keep |
| Room line / Room lines | element name | theme.rs:192,235 | name | coined | none found | Room boundary (not surveyed) |
| Material / Materials | element name | theme.rs:193,236 | name | trade | TRD s.shared "material" 7; EST s.9 Sage "Material" | keep |
| Drawing / Drawings | element name (a plan sheet) | theme.rs:194,237 | name | trade | EST s.7, s.18 (Houzz, Togal "Drawings") | keep |
| Prior estimate / Prior estimates | element name (a brought-in estimate) | theme.rs:195,238 | name | coined-ish | none found | keep (not surveyed) |
| Architectural / Mechanical / Electrical / Plumbing | trade name on a system or item | theme.rs:519-522 | name | trade | TRD headings 1-3 | keep |
| Supply Air, Return Air, Exhaust Air, Refrigerant, Domestic Cold Water, Domestic Hot Water, Sanitary, Vent, Power, Lighting | system names that colour a run | theme.rs:502-511 | name | trade | none found (plumbing/HVAC terms) | keep |
| Known | chip beside a value | theme.rs (status_chip, via Status) | chip | Patrick's rule | n/a | keep |
| Assumed | chip | theme.rs:275 | chip | Patrick's rule | n/a | keep |
| Unknown | chip | theme.rs:276 | chip | Patrick's rule | n/a | keep |
| like 9 ft (the "like " prefix of every field example) | grey example in every empty field | theme.rs:457 | placeholder | coined | none found (apps show example alone or "e.g.") | "e.g. 9 ft" (not surveyed) |
| N, S, E, W prefixes and "H" in a place | place written "E 4' 0"" | panels.rs:208-212 | field text | trade | none found | keep |
| 6:12 pitch | pitch written | theme.rs:486 | value | trade | TRD s.4 (pitch as rise over 12) | keep |

## panels.rs (model window: layout, dock, Show list, level and drawing lists, element panel, sun card, roof/price panels)

Words an element panel takes from the model's rows (`pretty(label)`, e.g. "net area") are in the section "words from the model" near the end.

| words on screen | where | file:line | kind | coined/trade | surveyed | proposed |
|---|---|---|---|---|---|---|
| BuildOS | name at the top left | panels.rs:118 | heading | name | n/a | keep |
| Take the recovered work / Leave it | card on opening a job with unsaved work | panels.rs:458-459 | button | coined | none found | Recover / Discard (not surveyed) |
| Tools / More tools | dock opener | panels.rs:515 | button | plain | none found | Tools / More (not surveyed) |
| Cabinets and items | dock menu | panels.rs:2245 | button | plain | EST s.12 "Add Item" | Cabinets (items sit in Items) |
| Systems | dock menu | panels.rs:2246 | button | trade | TRD s.1-3 | keep |
| Move | dock | panels.rs:2258 | button | trade | none found | keep |
| Delete | dock, panel | panels.rs:2262,3672 | button | trade | EST s.4,s.7 "Delete" | keep |
| 3D / Plan / Walk | view switch in the bar | panels.rs:652 | tab | plain | none found | keep |
| On foot | chip naming the Walk view | panels.rs:2077 | chip | coined; same as "Walk" at :652 | none found | Walk |
| Bench | chip, and button to open an item alone | panels.rs:2077,3336 | chip/button | coined | none found | Preview (not surveyed) |
| Whole job | view button | panels.rs:665,707 | button | coined | none found | Zoom all (not surveyed) |
| North up | view row | panels.rs:725 | switch | trade | none found | keep |
| Time of day / Earlier / Later | sun card | panels.rs:837 | field/button | plain | none found | Time / keep |
| Month / Month before / Month after | sun card | panels.rs:845 | field/button | plain | none found | keep |
| 12:00 noon | sun card | panels.rs:820 | value | plain | none found | keep |
| This job's folder / In {folder} | file list heading | panels.rs:959 | heading | coined | EST s.17 "Browse Computer" | Folder |
| Up one folder | file list row | panels.rs:985 | button | plain | none | Up |
| Folder {name} / File {name} | file list rows (reader names) | panels.rs:992,1004 | row | plain | none | keep |
| PDF / picture / table / workbook / BIM model / scan | kind beside each file | panels.rs:1060-1065 | chip | mixed ("picture", "table" coined; "workbook" fine) | EST s.8,s.18 "Excel" | PDF / Image / CSV / Excel / IFC / Scan |
| Or type its name | field in file list | panels.rs:1081 | field | coined | none | File name |
| Add drawing | panel heading, button | panels.rs:1086,1633 | heading/button | trade | EST s.7,s.18 "Drawings" | keep |
| Page {n} | page rows of a PDF | panels.rs:1099 | row | trade | EST s.4 "Pages" | keep |
| OR ANOTHER PLAN | divider under page list | panels.rs:1110 | heading | coined | none | Other file |
| Bring in: {price list...} | panel heading | panels.rs:1121 | heading | coined | EST s.1,s.8 "Import" (6 of 18) | Import: {x} |
| Measured in meters / Measured in feet | two buttons for a scan | panels.rs:1135,1139 | switch | plain | none | Meters / Feet |
| Add a level | Next steps row | panels.rs:1229 | step | plain | none | Level |
| Add a drawing and set its scale | Next steps row | panels.rs:1235 | step | plain | EST s.4 "Set Scale" | Drawing and scale |
| Draw the walls | Next steps row | panels.rs:1238 | step | plain | none | Walls |
| Add doors and windows | Next steps row | panels.rs:1241 | step | plain | none | Doors, windows |
| Add the floor and name the rooms | Next steps row | panels.rs:1248 | step | plain | none | Floors, rooms |
| Add the roof | Next steps row | panels.rs:1249 | step | plain | none | Roof |
| Run the ducts, pipes and wiring | Next steps row | panels.rs:1250 | step | plain | none | Systems |
| Price it | Next steps row; main button of an element | panels.rs:1251,4073 | step/button | plain | EST s.1 "Create Proposal" | Price |
| Verify in field | Next steps row; sheet tab; chip | panels.rs:1252 | step/tab | coined (drawing note VIF) | EST s.152 "not seen on software"; "VIF" a drawing note | VIF (see clash of names section) |
| Save | Next steps row | panels.rs:1253 | step | trade | EST s.(h) "Save" | keep |
| All levels | level list top row | panels.rs:1267,1276 | row | plain | none | keep |
| Level {name} / Show level {name} | rows and switches | panels.rs:1288,1306 | row | plain | none | keep |
| no elevation | level row | panels.rs:1305 | empty state | plain | none | no elevation |
| Name / Elevation / Floor-to-floor | add-level fields | panels.rs:1323 | field | trade | none | keep |
| (examples) Ground / 0 ft / 9 ft | field examples | panels.rs:1323 | example | plain | none | keep |
| Add level | button | panels.rs:1337 | button | plain | none | keep |
| Ground | Show switch | panels.rs:1351 | switch | plain | none | keep |
| Finishes | Show switch | panels.rs:1355 | switch | trade | none | keep |
| Trim | Show switch | panels.rs:1358 | switch | trade | none | keep |
| Existing, shown pale | Show switch | panels.rs:1361 | switch | coined | none | Existing |
| Demolition / Demolition, shown red | Show switch | panels.rs:1364,1423 | switch | trade | none | Demo |
| Framing | Show switch | panels.rs:1368 | switch | trade | TRD s.5 | keep |
| Roof | Show switch | panels.rs:1372 | switch | trade | none | keep |
| Building / Systems / On the model | Show group headings | panels.rs:1432,1511,1523 | heading | plain | none | Building / Systems / View |
| See through | Show switch | panels.rs:1524 | switch | plain | none | Transparent (not surveyed); keep |
| Sizes | Show switch | panels.rs:1528 | switch | coined | none | Dimensions (not surveyed) |
| Known, Assumed, Unknown | Show switch | panels.rs:1532 | switch | rule | n/a | keep |
| Clashes | Show switch | panels.rs:1556 | switch | trade | EST s.6,s.14 "Clash" | keep |
| finding / findings | count beside Clashes | panels.rs:1566 | chip | coined | EST s.14 "Clashes", "Conflicts" | Clash / Clashes |
| to verify in the field | count beside Clashes | panels.rs:1566 | chip | coined | none | to verify |
| reading its page | drawing row status | panels.rs:1590 | empty state | coined | none | Reading |
| its page cannot be shown | drawing row status | panels.rs:1592 | empty state | coined | none | Not shown |
| its file has changed since it was added | drawing row status | panels.rs:1594 | empty state | wordy | none | File changed |
| no scale yet | drawing row status | panels.rs:1599 | empty state | plain | EST s.4 "Scale" | No scale |
| Drawing {name} | drawing rows | panels.rs:1602 | row | trade | EST s.7 | keep |
| Set scale | drawing panel button | panels.rs:1615 | button | trade | EST s.4 "Set Scale", "Calibrate" | keep |
| Line up | drawing panel button | panels.rs:1616 | button | coined | none | Align (not surveyed) |
| Starter assemblies | job menu button | panels.rs:1640 | button | coined | EST s.2 "Sample Assemblies", "Starter Packs" | Sample assemblies |
| Starter tool chest | job menu button | panels.rs:1646 | button | coined | EST s.2 "Sample Parts"; "Catalog" | Sample items |
| System {name} / Show system {name} | rows, switches | panels.rs:1689,1705 | row | trade | none | keep |
| New item | button | panels.rs:1746 | button | trade | EST s.1 "+ Item" | keep |
| Name / Kind / Width / Depth / Height | new item fields | panels.rs:1732 | field | plain | none | Name / Type / Width / Depth / Height ("Kind" is software) |
| Wall oven, 27 in / fixture or equipment | field examples | panels.rs:1732 | example | plain | none | keep |
| No trade said | row | panels.rs:1758 | empty state | coined | none | No trade |
| Item {name} | item rows | panels.rs:1763 | row | trade | EST s.1 "Item" | keep |
| Change | on an item row | panels.rs:1794 | button | plain | none | keep |
| No items yet. Bring in the Starter tool chest ... (sentence) | empty Items list | panels.rs:1819 | empty state | wordy | none | No items |
| Boxes / Corner boxes | cabinet card lines | panels.rs:1997,1999 | heading | coined (cabinet "boxes") | TRD s.8 "carcass" | Cabinets / Corner cabinets |
| Appliances | cabinet card line | panels.rs:2002 | heading | trade | none | keep |
| Marks on the plan | cabinet card line | panels.rs:2004 | heading | wordy | none | Legend (not surveyed) |
| Key | cabinet card line | panels.rs:2005 | heading | plain | none | Legend |
| Set by / Centerline / Face / Other side | wall/cabinet set card | panels.rs:2141-2146 | field/button | trade; "Other side" coined | none | Set by / Centerline / Face / Flip |
| Starts at / Boxes | cabinet run fields | panels.rs:2155 | field | plain | none | Start / Cabinets |
| Countertop | switch and tag | panels.rs:2171 | switch | trade | TRD s.8 "countertop" | keep |
| Length / How far / Dimension / Room name | tool field names | panels.rs:2181-2183 | field | plain | none | keep ("How far" -> Move by) |
| Room line | button | panels.rs:2189 | button | coined | none | Room boundary (not surveyed) |
| Enter / sets / Esc / cancels | key hint under tool | panels.rs:2386-2389 | hint | plain | EST s.(h) | keep |
| Pitch of {x} / Move the eave of {x} / Allowance for {x} / Unit cost of {x} / Production rate of {x} / Division of {x} / Material of {x} / Overhead on the job / Profit on the job | entry field names | panels.rs:2303-2313 | field | plain | EST s.1 "Unit Cost" | Pitch / Eave out / Allowance / Unit cost / Production rate / Division / Material / Overhead / Profit |
| What {line} is priced by | entry field name | panels.rs:2307 | field | wordy | EST s.1 "Quantity/Unit" | Unit |
| Stretch-out of {line} | entry field name | panels.rs:2308 | field | trade (Patrick's) | not seen (EST "Words none use") | keep (not surveyed) |
| Measured on site / Checked on site | entry field name | panels.rs:2322-2326 | field | trade | none | keep |
| What {name} is called | rename field | panels.rs:2328 | field | wordy | none | Name |
| What is in {name} | in-the-wall field | panels.rs:2329 | field | wordy | none | In the wall |
| What the new shape is called | field | panels.rs:2330 | field | wordy | none | Name |
| Block {n}, its form / What block is made of / When block is there | shape fields | panels.rs:2333-2336 | field | coined | none | Form / Made of / When |
| Cost lines / Cost lines: {n} | cluster row | panels.rs:3694 | heading | coined; also "Cost lines" in sheet | EST s.1 "Item", s.11 "Each line item" | Line items |
| Pitch / Steeper / Flatter / Move eave / Eave out 6 in / Eave in 6 in / Gable | roof edit buttons | panels.rs:3108-3114 | button | trade | none | keep |
| Whole roof | button | panels.rs:3119 | button | coined | none | Roof |
| Turn a quarter | button | panels.rs:3125 | button | coined | none | Rotate 90 |
| Select all on this level | button | panels.rs:3133 | button | plain | none | Select all |
| Take its lines off / Keep its lines | buttons | panels.rs:3143-3144 | button | coined | none | Remove lines / Keep lines |
| Existing / To demolish / New work | work buttons | panels.rs:3147 | switch | trade | none | Existing / Demo / New |
| Assembly | button (key C) | panels.rs:3165 | button | trade | EST s.2,s.3 (5 products) | keep |
| Allowance, $/{unit} | button | panels.rs:3169 | button | trade | TRD s.9 "Allowances" | keep |
| Unit cost | button (key U) | panels.rs:3172 | button | trade | EST s.1,s.5 | keep |
| Add cost line | button | panels.rs:3173 | button | coined | EST s.12 "Add Cost Line", s.1 "+ Item" | Add item |
| Material | button (key N) | panels.rs:3180 | button | trade | EST s.18 | keep |
| Labor on or off | button (key L) | panels.rs:3181 | switch | wordy | EST s.9 "Labor" | Labor |
| A cost line on {name} | heading | panels.rs:3192 | heading | coined | none | Add item |
| What it is / Priced by / Cost type | cost line fields | panels.rs:3194 | field | coined / trade | EST s.1 "Description", "Quantity/Unit", "Cost Type" | Description / Unit / Cost type |
| Siding labor / 1 / labor at 40 SF/hr | field examples | panels.rs:3194 | example | plain | none | keep |
| Priced by: its own takeoff | heading | panels.rs:3207 | heading | coined | none | Takeoff |
| Priced by {x} | rows | panels.rs:3211 | row | coined | none | keep with "Unit" |
| Materials of the job | heading | panels.rs:3232 | heading | wordy | EST s.12 "Catalog" | Materials |
| Material {name} | rows | panels.rs:3238 | row | trade | none | keep |
| Assemblies for a {kind} | heading | panels.rs:3251 | heading | wordy | EST s.2 | Assemblies |
| Assembly {name} | rows | panels.rs:3262 | row | trade | none | keep |
| on it now / {n} lines / 1 line | row notes | panels.rs:3267 | chip | plain | none | on / {n} lines |
| Back to the house | item panel button | panels.rs:3331 | button | coined | none | Back |
| Rename item / Delete item | buttons | panels.rs:3349,3355 | button | trade | none | Rename / Delete |
| Priced as | button and heading | panels.rs:3384 | button | coined | EST s.1 "Item from cost catalog" | Assembly |
| Not priced | choice | panels.rs:3399 | row | plain | none | No price |
| as it is now | note on choice | panels.rs:3419,3459 | chip | wordy | none | now |
| Drawn as | heading | panels.rs:3424 | heading | coined; also "Shape" at :3491 for the same thing | none | Shape (not surveyed) |
| What its name says / Box | choices | panels.rs:3430-3431 | row | coined / plain | none | By name / Box |
| the job's own | note on choice | panels.rs:3456 | chip | coined | none | Custom |
| Trade / Trade {n} | heading, rows | panels.rs:3463,3469 | heading | trade | EST s.8 "Trade" (Procore) | keep |
| Shape / Shape block {n} | heading, rows | panels.rs:3491,3506 | heading | plain | none | keep |
| not there at this size | note on a block | panels.rs:3515 | chip | wordy | none | not at this size |
| Add block / Take block away | buttons | panels.rs:3523,3526 | button | coined | none | Add block / Remove block |
| Keep as a new shape | button | panels.rs:3529 | button | wordy | none | Save as new shape |
| BLOCK {n} / Form / Made of / There when / always | block card | panels.rs:3549-3557 | heading/field | coined | none | Block / Form / Material / When / always |
| Behind the wall | heading | panels.rs:3580 | heading | coined | none | In the wall |
| Bearing / Not bearing | switch | panels.rs:3585 | switch | trade | none | keep |
| In the wall | field/button | panels.rs:3592,3595 | button | trade | none | keep |
| Scale | heading (drawing panel) | panels.rs:3618 | heading | trade | EST s.4,s.7 | keep |
| File | heading | panels.rs:3626 | heading | plain | none | keep |
| Not read from it | heading | panels.rs:3640 | heading | coined | none | Not read |
| Copy | button | panels.rs:3668 | button | trade | none | keep |
| Job | panel title | panels.rs:3774 | heading | trade | none | keep |
| Price | cluster title | panels.rs:3783 | heading | trade | EST s.8 | keep |
| Job cost | stat | panels.rs:3795 | stat | trade | EST s.1 "Total Cost" | Cost |
| Overhead / Profit | stats and markup rows | panels.rs:3797-3818 | stat | trade | EST s.18 recap | keep |
| no figure / not set / not said / not entered / unknown / no total / none | empty values (six wordings of "no value") | panels.rs:139,3792,3821,3871,4028 | empty state | coined | none | one mark: "-" with status Unknown |
| By division | heading | panels.rs:3801 | heading | coined | EST s.18 "recap" | Recap |
| In no division | row | panels.rs:3808 | row | wordy | none | No division |
| Allowances | row | panels.rs:3812 | row | trade | TRD s.9 | keep |
| Markup / Set | heading, button | panels.rs:3817,3823 | heading/button | trade | EST s.1,s.12 "Markup" | keep |
| Level: {name} | heading | panels.rs:3831 | heading | trade | none | keep |
| Walls / Footings / Floor / Rooms | totals rows | panels.rs:3832-3846 | row | trade | none | keep |
| Wall face, less openings | row | panels.rs:3833 | row | wordy | none | Net wall |
| Footing concrete | row | panels.rs:3837 | row | trade | none | Concrete |
| measured inside their walls | note | panels.rs:3847 | hint | wordy | none | inside |
| Doors and windows | row | panels.rs:3851 | row | trade | none | keep |
| Roof: {name} | heading | panels.rs:3855 | heading | trade | none | keep |
| Surface / Squares / Predominant pitch / Roof planes | roof stats | panels.rs:3864-3873 | stat | trade | TRD s.4 | Surface / SQ / Pitch / Planes |
| No length worked out / drawn broken | row | panels.rs:3885 | empty state | wordy | none | No length |
| Open items | heading | panels.rs:3892 | heading | coined | none | Open |
| Runs / Pieces / Runs by size | systems stats | panels.rs:3911-3923 | stat | trade | TRD s.1 "wire runs" | keep |
| Connections | heading | panels.rs:3945 | heading | plain | none | keep |
| joined length(s), join(s) with no fitting, open end, to look at, not checked | notes in connections | panels.rs:3947-3958 | row | coined | none | Runs / Missing fitting / Open end / Review / Unchecked |
| Fittings / Equipment and fixtures | headings | panels.rs:3962,3968 | heading | trade | TRD s.2 | keep |
| Item (as kind name of a placed item) | panel title | panels.rs:3986 | heading | trade | EST s.1 | keep |
| Length / Face / Net face / Opening / Floor area / Perimeter / Duct surface / Weight / Height / Concrete / Forms / Area | element stats | panels.rs:3997-4008 | stat | trade | none | keep ("Opening" -> Opening area) |
| Gable / Pitch / On the tape | roof edge stats | panels.rs:4022-4032 | stat | trade; "On the tape" coined | none | Gable / Pitch / Tape |
| Cost / Allowance / All in | stat labels | panels.rs:4041-4049 | stat | trade | EST s.1 "Total Cost" | Cost / Allowance / Total |
| Measure | main button | panels.rs:4063 | button | trade | EST s.4 "Measure" | keep |
| Cost lines | heading | panels.rs:4093 | heading | coined | see above | Line items |
| Remove line | button | panels.rs:4107 | button | plain | none | Remove |
| Where it came from | disclosure | panels.rs:4142 | heading | wordy | none | Source |
| Finish / Corners / East / North / Height | headings, corner fields | panels.rs:4145-4163 | heading | trade | none | keep |
| As drawn | heading | panels.rs:4182 | heading | coined | none | Drawn |
| Measure / Check | per-value buttons | panels.rs:4195 | button | trade | none | keep |
| Takeoff / Work | headings | panels.rs:4208,4215 | heading | trade | EST s.10 "Takeoff" | keep |
| more below | scroll strip | panels.rs:4378 | hint | plain | none | More |
| Less / More | card toggle | panels.rs:2901 | button | plain | none | keep |
| It is lying on its side: stand it up | card button | panels.rs:2915 | button | wordy | none | Stand up |
| Put the message away | card button | panels.rs:2924 | button | wordy | none | Dismiss |

## clusters.rs (job menu, price and next-step cluster, view cluster, Layers/Levels/Keys sheets)

| words on screen | where | file:line | kind | coined/trade | surveyed | proposed |
|---|---|---|---|---|---|---|
| Job menu | name of the job's menu sheet (map) / opener "Job" | clusters.rs:64 | button | plain | none | keep |
| Bring in | job menu row; sheet title | clusters.rs:65,235,594,631 | button | coined | EST (a): "Import" 6 of 18; "Words none use": "Bring in" | Import |
| plans, prices, models | sub-line under Bring in | clusters.rs:594 | hint | plain | none | Plans, prices, models (drop; or "PDF, CSV, IFC") |
| Write out | job menu row; sheet title | clusters.rs:66,236,598,638 | button | coined | EST (a) "Export" 6 of 18; "Words none use": "Write out" | Export |
| estimate, models | sub-line under Write out | clusters.rs:598 | hint | plain | none | drop |
| Save job | job menu row | clusters.rs:602 | button | trade | EST (h) "Save" | Save |
| Save a copy | job menu row | clusters.rs:603 | button | trade | none ("Save and Create New" is nearest) | Save as |
| under another title | sub-line under Save a copy | clusters.rs:603 | hint | wordy | none | drop |
| Messages | job menu row; opener | clusters.rs:68,238,609 | button | plain; also called "What was said" (:640 title) | EST (g) "Activity Log", "Activity Feed" | Activity log |
| what was said | sub-line under Messages | clusters.rs:609 | hint | coined | EST "Words none use": "What was said" | drop |
| What was said | sheet title of the Messages sheet | clusters.rs:640 | heading | coined | EST "Words none use" | Activity log |
| Nothing has been said yet. | empty Messages | clusters.rs:642 | empty state | coined | none | No activity |
| Keys | job menu row; opener; sheet title | clusters.rs:69,239,613,669 | button | plain | EST (h) "Keyboard shortcuts" (Bluebeam) | Shortcuts |
| Help | job menu row; opener of Next steps | clusters.rs:237,617 | button | trade | EST (h) "Help" (Bluebeam), "Help Center" | keep |
| the first job | sub-line under Help | clusters.rs:617 | hint | plain | EST (i) "Getting started" | Getting started |
| Next steps / Next steps sheet | menu name (map), sheet title "The first job" | clusters.rs:67,639 | heading | plain; also "Help", "The first job" for same thing | EST (i) "Getting started" | Getting started |
| The first job | sheet title | clusters.rs:639 | heading | coined | EST (i) | Getting started |
| Next: {step} . {n} of {m} done | line under the cluster | clusters.rs:488 | chip | wordy | none | {step} ({n}/{m}) |
| Smaller / Larger (lettering) | job menu buttons | clusters.rs:624 | button | plain | none | Text smaller / Text larger |
| Lettering: regular / large / larger / largest | said in the card | screen.rs (see there) | message-ish | trade-ish | none | Text size |
| Levels | cluster opener; sheet title | clusters.rs:70,240,648 | button | trade | none | keep |
| Layers | cluster opener; sheet title | clusters.rs:71,241,775 | button | trade | EST (b) "Layers" in rules; STACK "Plan Overlay" | keep |
| Layers: {n} off | opener when switched off | clusters.rs:835 | button | wordy | none | Layers ({n} off) |
| Keep open / Kept open | pin on Layers sheet | clusters.rs:779 | switch | coined | none | Pin |
| Plans | group heading in Layers | clusters.rs:787 | heading | plain | none | Plans (or Drawings, see below) |
| Sun | Layers row; sun card | clusters.rs:201,800 | button | plain | none | keep |
| the light on the house | sub-line | clusters.rs:806 | hint | wordy | none | drop |
| Tilt as I zoom in | Layers switch | clusters.rs:201,809 | switch | wordy, first person | none | Tilt on zoom |
| View | cluster opener; sheet title | clusters.rs:72,242,650,899 | button | plain | none | keep |
| All items | sheet opener and its row | clusters.rs:73,244,931 | button | plain | EST s.1 "Cost catalog", s.8 "Catalog" | Items |
| Tool chest | Items sheet title; tooltip "Put the tool chest away" | clusters.rs:651-659 | heading | coined; same thing as "All items" and "Cabinets and items" | EST (d) "Catalog" 5 of 18 | Catalog |
| Cabinets and items | menu opener | clusters.rs:74,245 | button | wordy | none | Cabinets |
| Systems | menu opener | clusters.rs:75,246 | button | trade | none | keep |
| More tools | menu opener | clusters.rs:76,247 | button | plain | none | More |
| Undo / Redo | bar buttons | clusters.rs:382,383 | button | trade | EST (h) "Undo", "Redo" | keep |
| Save / Saved | bar button | clusters.rs:387 | button | trade | EST (h) | keep |
| Price | bar title for the price cluster | clusters.rs:421 | heading | trade | none | keep |
| nothing priced yet | price cluster empty | clusters.rs:414 | empty state | plain | none | No price yet |
| {n} thing(s) not priced / {n} line(s) not priced | price cluster note (also in sheet) | clusters.rs:436,439 | chip | plain | none | {n} unpriced |
| Add cost line / Remove line: {l} | map names of the price controls | clusters.rs:292,304 | button | see panels.rs | see panels.rs | Add item / Remove |
| Where it came from | name of a disclosure | clusters.rs:314 | heading | wordy | none | Source |
| KEYS sheet rows (the key, and what it does): | Keys sheet | clusters.rs:682-709 | key row | | | |
| 1 to 6 : Wall, Door, Window, Floor, Room, Roof | Keys row | clusters.rs:687 | key row | plain | EST (h) | keep |
| 7 to 0 : Duct, Pipe, Conduit, Cable | Keys row | clusters.rs:688 | key row | plain | none | keep |
| P, M and G : A roof plane's pitch, eave and gable | Keys row | clusters.rs:689 | key row | wordy | none | Pitch, eave, gable |
| Delete : Delete what is selected | Keys row | clusters.rs:690 | key row | wordy | none | Delete |
| Esc : Let go of the tool, the selection, or the message | Keys row | clusters.rs:691 | key row | wordy ("Let go") | none | Cancel |
| T : Plan, and back to 3D | Keys row | clusters.rs:692 | key row | plain | none | Plan / 3D |
| V : Walk, and back out | Keys row | clusters.rs:693 | key row | plain | none | Walk |
| F : Bring the whole job into view | Keys row | clusters.rs:694 | key row | coined | none | Zoom all |
| X : See through the house | Keys row | clusters.rs:695 | key row | wordy | none | Transparent |
| Drag : Slides the ground with your hand | Keys row | clusters.rs:696 | key row | wordy | none | Pan |
| Right-drag : Turns the view about what is under the pointer | Keys row | clusters.rs:697 | key row | wordy | none | Orbit |
| Wheel : Closes on what is under the pointer | Keys row | clusters.rs:698 | key row | wordy | none | Zoom |
| Double-click : Flies to a thing | Keys row | clusters.rs:699 | key row | wordy | none | Fly to |
| Tab : Put every panel away, and bring them back | Keys row | clusters.rs:700 | key row | wordy | none | Hide panels |
| Shift and Tab : The next plane of the roof | Keys row | clusters.rs:701 | key row | plain | none | Next roof plane |
| Q : Turn a thing set down a quarter | Keys row | clusters.rs:702 | key row | coined | none | Rotate 90 |
| C : Pick an assembly for what is selected | Keys row | clusters.rs:703 | key row | wordy | none | Assembly |
| U : Type a unit cost | Keys row | clusters.rs:704 | key row | wordy | none | Unit cost |
| B : Type an allowance | Keys row | clusters.rs:705 | key row | wordy | none | Allowance |
| F2 (Ctrl+S) : Save the job | Keys row | clusters.rs:706 | key row | plain | EST (h) | Save |
| Ctrl and Z : Undo / Ctrl and Y : Redo | Keys rows | clusters.rs:707-708 | key row | plain | EST (h) | Undo / Redo |
| F12 : Take a picture of both windows | Keys row | clusters.rs:709 | key row | plain | none | Screenshot |

## model.rs (names of the write-out list and the bring-in list, as the window draws them)

| words on screen | where | file:line | kind | coined/trade | surveyed | proposed |
|---|---|---|---|---|---|---|
| BIM model | Write out list button | model.rs:63 | button | trade | none ("IFC" is the file kind) | IFC |
| Estimate workbook | Write out list | model.rs:64 | button | trade | EST (a) "Export Excel", "Excel" | Estimate (Excel) |
| Estimate list | Write out list | model.rs:65 | button | coined | EST none ("CSV" not on screens) | Estimate (CSV) |
| For suppliers | Write out list | model.rs:66 | button | trade | none | Supplier |
| For subcontractors | Write out list | model.rs:67 | button | trade | EST s.9 "Sub" | Subcontractor |
| For the PM | Write out list | model.rs:68 | button | trade | none | PM |
| Tool chest, to keep | Write out list | model.rs:69 | button | coined | EST (d) "Catalog" | Catalog |
| Field list | Write out list | model.rs:70 | button | plain | none ("Punch list" is Procore's) | VIF list |
| Price list | Bring in list button | model.rs:118 | button | trade | EST (d) "Price lists" (Buildxact) | Price list |
| Assemblies | Bring in list | model.rs:119 | button | trade | EST (c) "Assembly" 5 | keep |
| Prior estimate | Bring in list | model.rs:120 | button | plain | EST s.1 "Estimate From Excel" | Estimate |
| Designer's model | Bring in list | model.rs:121 | button | coined | none | IFC model |
| Maker's sheet | Bring in list | model.rs:122 | button | plain | none ("spec sheet" not surveyed) | Spec sheet (not surveyed) |
| Tool chest file | Bring in list | model.rs:123 | button | coined | EST (d) "Catalog" | Catalog |
| Scan file | Bring in list | model.rs:124 | button | plain | none | Scan |
| Known / Assumed / Unknown | status word | model.rs:1180-1182 | chip | rule | n/a | keep |
| Plane {n} | roof plane names | model.rs:739 | name | trade | none | keep |

## sheet.rs (estimate window: tabs, reports, columns, empty states)

| words on screen | where | file:line | kind | coined/trade | surveyed | proposed |
|---|---|---|---|---|---|---|
| Estimate | tab 1 of the estimate window | sheet.rs:230 | tab | trade | EST s.8 tab "Estimating"; EST (c) "estimate" | keep |
| Budget | tab (allowance against detail) | sheet.rs:232 | tab | trade-ish; the report itself is titled "Allowance against detail" at :1541 | EST s.12 "Budget" tab; Buildertrend none | Budget (title the report the same) |
| Verify in field | tab | sheet.rs:233,744 | tab | coined; "VIF" is a drawing note | EST "Words none use": not seen | VIF |
| Clashes | tab | sheet.rs:237 | tab | trade | EST s.6, s.14 | keep |
| Layouts | tab | sheet.rs:239,791 | tab | coined | none ("Options"/"Alternate pricing", TRD s.7,s.9) | Alternates |
| Building | tab | sheet.rs:241 | tab | plain | EST s.9 (Sage "Takeoff") | Takeoff |
| Roof | tab | sheet.rs:242 | tab | trade | TRD s.4 | keep |
| This job has no roof. / This job has no levels: no walls or floors are entered. / No walls, floors or rooms are drawn on this level. | empty states | sheet.rs:283,464,476 | empty state | wordy | none | No roof / No levels / Empty level |
| none / no figure / no total / not said / unknown / nothing | six empty values | sheet.rs:320-330,383,1558 | empty state | coined | none | one mark: "-" |
| the roof has no planes | note | sheet.rs:320 | empty state | wordy | none | No planes |
| on the slope | note under Surface | sheet.rs:326 | hint | plain | none | keep |
| Surface / Squares / Predominant pitch / Roof planes | roof stat cards | sheet.rs:326-332 | stat | trade | TRD s.4 "Squares" | Surface / SQ / Pitch / Planes |
| 100 SF each | note | sheet.rs:327 | hint | trade | TRD s.4 | keep |
| most of the surface | note | sheet.rs:329 | hint | wordy | none | drop |
| Open items | table heading | sheet.rs:355 | heading | coined | none | Open |
| Planes / Plane / Pitch / Surface / Roofing | roof table | sheet.rs:372-373 | heading/column | trade | TRD s.4 | keep ("Roofing" -> Material) |
| none priced yet | cell | sheet.rs:399 | empty state | plain | none | Not priced |
| Total | row and column | sheet.rs:407,1505 | row | trade | EST s.1 "Total" | keep |
| Name / Kind / On the tape / Length | roof lines table | sheet.rs:440 | column | coined "On the tape", software "Kind" | none | Name / Type / Measured / Length |
| floor at {x} / height unknown | storey subtitle | sheet.rs:469 | hint | plain | none | keep |
| Wall or floor, and its type / Length / Face, one side / Openings / Net, one side | walls table | sheet.rs:480 | column | wordy | none | Item / Length / Gross SF / Openings / Net SF |
| Walls, total / Rooms, total / Footings, {n}: their length, and their concrete | totals rows | sheet.rs:515,571,526 | row | wordy | none | Walls / Rooms / Footings |
| Room / Perimeter / To wall centers / Inside the walls | rooms table | sheet.rs:550 | column | trade | none | Room / Perimeter / Gross SF / Net SF |
| Set down on this level | table heading | sheet.rs:592 | heading | coined ("set down") | EST "Words none use": "Set down" | Placed |
| What | column (clashes, verify) | sheet.rs:637,680,745,1542 | column | plain | none | Item |
| Where: room; east, north, up | column | sheet.rs:641,680 | column | wordy | none | Location |
| finding / findings | count above clashes list | sheet.rs:630 | chip | coined | EST s.14 "Clashes" | Clash / Clashes |
| In the same space | clashes list heading | sheet.rs:671 | heading | coined | EST s.6 "Hard", "Clearance" | Hard clashes |
| Set against: not clashes | heading | sheet.rs:674 | heading | coined | EST s.6 "Clearance" | Clearance |
| In each other by / Set into it by | column | sheet.rs:671,674 | column | wordy | EST s.6 "Tolerance" | Overlap / Depth |
| Through a wall or a floor: holes to cut | heading | sheet.rs:679 | heading | wordy | none | Penetrations (trade; not surveyed) |
| a hole to cut / 1 hole | note | sheet.rs:696,698 | hint | plain | none | Penetration |
| Laid in a floor or a wall: no hole to cut | heading | sheet.rs:707 | heading | wordy | none | Embedded |
| Not tested | heading | sheet.rs:713 | heading | plain | none | Not tested |
| Riding on it | column in VIF list | sheet.rs:745 | column | coined | EST "Words none use": "Riding" | Cost at risk (not surveyed) / Dollars |
| Where | column | sheet.rs:745 | column | plain | none | Location |
| no dollars / nothing priced rides on these yet | cell, heading | sheet.rs:740,761 | empty state | coined | none | No cost |
| Layouts (heading) / Keep this as another layout / Set beside another layout / Open another layout / Layout title / Take it away | layouts tab | sheet.rs:791-834 | heading/button | coined | none | Alternates / Save as alternate / Compare / Open / Title / Remove |
| ITS TITLE (A COPY ...) / PICK THE LAYOUT ... / PICK THE JOB TO OPEN ... | headings | sheet.rs:819,847 | heading | wordy | none | Title / Pick alternate / Pick job |
| Beside this one: {title} | row | sheet.rs:830 | row | wordy | none | Compared: {title} |
| This job and the layouts beside it | table heading | sheet.rs:902 | heading | wordy | none | Alternates |
| none entered / not entered / not set / no figure | empty values for overhead and profit | sheet.rs:956,1078 | empty state | coined | none | one mark |
| needs both / needs overhead and profit / needs overhead / needs profit | price cell | sheet.rs:976-978 | empty state | coined | none | needs O&P (RSMeans "O&P", EST s.18) |
| Nothing in this job has a cost line or an allowance. | empty state | sheet.rs:1006 | empty state | wordy | none | No lines |
| The recap | table heading | sheet.rs:1016 | heading | trade | EST s.18 "Recaps tab" | Recap |
| {n} lines / no lines / {n} to price | cell notes | sheet.rs:1028,1052,1054 | chip | plain | none | keep |
| Allowances / Job cost / Overhead / Profit / Price | recap rows | sheet.rs:1065-1075 | row | trade | EST s.1,s.12,s.18 | Allowances / Cost / Overhead / Profit / Price |
| of the job cost / of the job cost and overhead | note under markup | sheet.rs:1100 | hint | wordy | none | % of cost / % of cost + OH |
| Left out of the job cost: / and {n} more left out ... | note | sheet.rs:1148,1154 | hint | wordy | none | Excluded: |
| switched off, out of every total: | note | sheet.rs:1158 | hint | wordy | none | Off |
| By division / {n} of 16 with work in them | table heading | sheet.rs:1170 | heading | coined | EST s.18 recap views | Divisions |
| In no division: in the job cost, and in none of the sixteen | row | sheet.rs:1199 | row | wordy | none | No division |
| Allowances: carried in the job cost as allowances, in none of the sixteen | row | sheet.rs:1211 | row | wordy | none | Allowances |
| The estimate, by item / {n} items, added up from the {m} lines below | table heading | sheet.rs:1222 | heading | wordy | EST s.1 "Item" | Items |
| Division {n} {title} / No division | group headings | sheet.rs:1228,1278 | heading | trade | none (EST: "Division" not confirmed) | keep |
| no quantity | cell | sheet.rs:1250 | empty state | plain | none | -, Unknown |
| The sheet / {n} lines | table heading | sheet.rs:1264 | heading | coined | EST s.1 "worksheet" | Estimate lines |
| Line / Quantity / Unit cost / Material / Labor / Sub, general | sheet columns | sheet.rs:1297 | column | trade; "Sub, general" coined | EST s.9 "Material, Other, Labor, Equip, Sub"; "Quantity", "Unit Cost" | Item / Quantity / Unit cost / Material / Labor / Sub |
| made of {x} / material not said / no cost type | under a line | sheet.rs:1314-1317 | hint | plain | EST s.1 "Cost Type" | Material {x} / No material / No cost type |
| Div {n} / no division | line field | sheet.rs:1335 | field | trade | none | keep |
| stretch-out / not set | line field | sheet.rs:1344 | field | trade (Patrick's) | not seen | keep (not surveyed) |
| at {rate} / no production rate | line field | sheet.rs:1357 | field | trade | TRD s.7 "Production Rate" | Rate |
| Labor on / Labor off | line switch | sheet.rs:1368 | switch | trade | EST s.9 | keep |
| no price | cell | sheet.rs:1403 | empty state | plain | none | No price |
| off ({money}) | cell | sheet.rs:1419 | empty state | plain | none | Off |
| no cost type: it is in no column and no row of the recap | note | sheet.rs:1438 | hint | wordy | none | No cost type |
| its quantity: {note} | note | sheet.rs:1441 | hint | wordy | none | Quantity: {note} |
| Column totals | table heading | sheet.rs:1458 | heading | plain | none | Totals |
| Labor: labor, fabrication and supervision. Sub, general: subcontract and general conditions. | hint | sheet.rs:1459 | hint | wordy | none | drop |
| MATERIAL / LABOR / SUB, GENERAL | column totals | sheet.rs:1468 | heading | trade | EST s.9 | keep |
| Suppliers, side by side / {n} lines made of a material | table heading | sheet.rs:1480 | heading | wordy | EST (c) STATUS "three suppliers side by side" | Suppliers |
| Generic | column | sheet.rs:1482 | column | plain | none | Generic |
| no quote | cell | sheet.rs:1497,1508 | empty state | trade | EST s.11 "Quote" | No quote |
| Lines in the total | row | sheet.rs:1518 | row | wordy | none | Lines |
| Allowance against detail / {n} items | table heading (tab Budget) | sheet.rs:1541 | heading | wordy | none | Budget |
| What / Priced by / Allowance / Detail / Comes to / Difference | budget columns | sheet.rs:1542 | column | coined ("Comes to", "Priced by") | EST s.12 "Original", "Revised", "Difference" | Item / Unit / Allowance / Detail / Total / Difference |
| nothing / over {n} item(s) | cell | sheet.rs:1558,1588 | empty state | plain | none | -, {n} items |
| over / under / even | difference words | sheet.rs:1570 | chip | plain | none | over / under |
| The job | table heading | sheet.rs:1582 | heading | plain | none | Total |
| left out: {path}: {why} | note | sheet.rs:1601 | hint | wordy | none | Excluded |
| nothing has an allowance that comes to a figure / nothing has a detail that is whole | empty rows | sheet.rs:1604-1605 | empty state | wordy | none | None |
| Like for like: ... / the detail is the same / the detail is $x over | summary row | sheet.rs:1609-1619 | row | wordy | none | Detail vs allowance |
| Not priced at all: {n} that could be | note | sheet.rs:1627 | hint | wordy | none | Unpriced: {n} |
| This job has no {trade} systems. | empty state | sheet.rs:1638 | empty state | plain | none | No {trade} |
| Run / Size / Pieces / Length | system tab columns | sheet.rs:1663 | column | trade | TRD s.1 "wire runs" | keep |
| Fitting (default title) | cell | sheet.rs:1685 | cell | trade | none | keep |
| Cost lines / on {element} | table heading in the element's sheet | sheet.rs:1722 | heading | coined | EST s.1 "Item" | Line items |
| like 40 SF/hr / like 2.10 / like 24 in / 1 to 16 / like 10 | field examples | sheet.rs:107-111 | example | coined prefix | none | e.g. 40 SF/hr |

## tools.rs (tool names, tool field labels and their examples, the standing hint under each tool)

| words on screen | where | file:line | kind | coined/trade | surveyed | proposed |
|---|---|---|---|---|---|---|
| Wall / Door / Window / Floor / Room / Roof | tool names (dock and bar) | tools.rs:64-77 | button | trade | none | keep |
| Duct / Pipe / Conduit / Cable | tool names | tools.rs:67-70 | button | trade | TRD s.1-3 | keep |
| Equipment / Fixture | tool names | tools.rs:71-72 | button | trade | TRD s.1-3 | keep |
| Room line | tool name | tools.rs:75 | button | coined | none | Room boundary (not surveyed) |
| Cabinets | tool name | tools.rs:76 | button | trade | TRD s.8 | keep |
| Move | tool name | tools.rs:78 | button | trade | none | keep |
| Fitting | tool name | tools.rs:79 | button | trade | TRD s.2 | keep |
| Connect | tool name | tools.rs:80 | button | plain | none | keep |
| Set scale | tool name | tools.rs:81 | button | trade | EST s.4 "Set Scale" | keep |
| Line up | tool name | tools.rs:82 | button | coined | none | Align (not surveyed) |
| Thickness / Height | wall fields | tools.rs:100 | field | trade | none | keep |
| Width / Height / Sill height | door and window fields | tools.rs:101-102 | field | trade | none | keep |
| Size / Height AFF / System | run fields | tools.rs:103-105 | field | trade | none | keep (AFF is a trade abbreviation) |
| What it is | item field (equipment, fixture) | tools.rs:106-107 | field | coined | EST s.1 "Description" | Name |
| Size L x W x H, ft | item field | tools.rs:106-107 | field | wordy | none | Size |
| Thickness | floor field | tools.rs:108 | field | trade | none | keep |
| Pitch / Eave height | roof fields | tools.rs:109 | field | trade | TRD s.4 | keep |
| (examples) 6 in, 9 ft, 3 ft, 7 ft, 0 ft, 4 ft, 6:12, Supply Air, Domestic Cold Water, Power, Boiler, Lavatory, 2 x 2 x 3 | field examples | tools.rs:100-109 | example | trade | none | keep (shown after "like ") |
| Click the start, then each corner. Type a length to go that far. Shift keeps it square. Esc ends. | standing hint under Wall/Run | tools.rs:123 | hint | wordy | none | Click start, then each corner |
| Click the place on a wall. | hint under Door/Window | tools.rs:124 | hint | plain | none | Click on a wall |
| Click where it stands. | hint | tools.rs:125 | hint | plain | none | Click to place |
| Click anywhere on the level. The floor fills the outline its walls enclose. | hint | tools.rs:126 | hint | wordy | none | Click on the level |
| Click inside the room, then type its name. | hint | tools.rs:127 | hint | plain | none | Click in the room, type a name |
| Parts two rooms where no wall stands: click each end. Esc ends. | hint | tools.rs:128 | hint | wordy | none | Click each end |
| (Cabinets hint, long) | hint | tools.rs:129 | hint | wordy | none | Click a wall face, type the cabinets |
| Click each corner of the roof's outline, then the first again to close it. | hint | tools.rs:130 | hint | wordy | none | Click each corner, then the first |
| Click a point on it, then where that point goes; or press on it and drag. | hint | tools.rs:131 | hint | wordy | none | Click a point, then where it goes |
| Click where runs meet. / Click where a run ends at a fixture or a piece of equipment. | hints | tools.rs:132-133 | hint | plain | none | Click at the joint / Click at the fixture |
| Click the two ends of a dimension on the drawing, then type the dimension. | hint | tools.rs:134 | hint | plain | EST s.4 Bluebeam "Calibrate" | Click both ends, type the length |
| Click a place on the drawing, then where that place is on the plan. | hint | tools.rs:135 | hint | wordy | none | Click a point, then its match |
| Cost lines (field names "What it is", "Priced by", "Cost type") | see panels.rs:3194 | | | | | |

## bench.rs (an item looked at alone) and second.rs (the second window's bar)

| words on screen | where | file:line | kind | coined/trade | surveyed | proposed |
|---|---|---|---|---|---|---|
| width / depth / height (dimension tags) | on the item at the bench | bench.rs:197-199 | tag | trade | none | W / D / H or keep |
| {n} wide, deep, high; no {noun} known | description line | bench.rs:223-225 | hint | wordy | none | W x D x H |
| Known / Assumed / Unknown | tag status | bench.rs:217 | chip | rule | n/a | keep |
| PRICE | second-window title | second.rs:897 | heading | trade | EST s.8 | Price |
| Estimate | mode button (second window) | second.rs:916 | button | trade | EST s.8 | keep |
| Plan | mode button | second.rs:919 | button | trade | none | keep |
| One plan / Two plans | mode button | second.rs:928 | button | plain | none | 1 plan / 2 plans |
| Layers | each plan's switch row | second.rs:949 | button | trade | EST rules "Layers" | keep |
| Walls and floors / Roof / Mechanical / Electrical / Plumbing | layer names of a plan (also sheet-side) | second.rs:80 | switch | trade | TRD headings | keep |
| level {p} / sheet {p} | what a plan shows | second.rs:66-67 | chip | plain | none | Level / Sheet |
| BuildOS: sheet / BuildOS: sheet, plan(s) {names} | title of the second window | second.rs:635-638 | heading | plain | none | BuildOS Estimate (second window is the estimate; call it by its tab) |
| Plan {n} shows | map name only | second.rs:947 | (map) | never drawn | n/a | n/a |

## screen.rs, bring.rs, plans.rs, trades.rs, main.rs, nav.rs, glass.rs (what each draws as a label)

glass.rs draws no words. map.rs holds map-only names (never drawn): skipped. plans.rs and most of bring.rs and tools.rs hold messages (another worker). screen.rs `PANEL_WORDS` (Job, Details, Tools) is the settings file only: never drawn.

| words on screen | where | file:line | kind | coined/trade | surveyed | proposed |
|---|---|---|---|---|---|---|
| Lettering: regular / large / larger / largest | text-size buttons' state, in the card | screen.rs:134 | chip | plain; "Lettering" is a printer's word | none | Text size: regular / large / larger / largest |
| Ctrl / Cmd | key names in hints | screen.rs:165 | key row | plain | none | keep |
| less than a minute ago / {n} minute(s) ago / hour / day | age of recovered work | screen.rs:340-343 | hint | plain | none | keep |
| All / Foundation / Framing / Outside / Plumbing / HVAC / Electrical / Inside | trade view buttons at the top of the Layers sheet | trades.rs:11 | button | trade; "Outside"/"Inside" plain | TRD headings 1-3 | keep ("Outside" -> Exterior, "Inside" -> Interior: not surveyed) |
| Allowance / Unit cost / Quantity / Production rate / Stretch-out | names of what an entry is (history labels in Undo) | main.rs:883-886 | hint | trade | EST s.1,s.11 | keep |
| BuildOS: model | title bar of the model window | nav.rs:101 | heading | plain; "model" | none | BuildOS |
| BuildOS: sheet | title bar of the second window; the window is named "Estimate" on its tab and "sheet" here; called "the sheet" in many hints | nav.rs:301 | heading | coined | EST s.8 "Estimating" | BuildOS: Estimate |
| Brought in the {kind}: ... / Wrote {file}, beside the job ... | messages (not labels) | bring.rs:56,287 | message | n/a | n/a | (messages worker) |
| Field list | tab name inside the workbook written for the field | bring.rs:299 | tab | coined | none | VIF list |
| Estimate workbook, under Write out | words naming the button in the old-error rewrite | bring.rs:507 | message | n/a | n/a | (messages worker) |
| price / assembly / item / line (and plurals) | the noun in "Brought in the price list: n read" | bring.rs:51-54 | chip | trade/plain | EST s.1 | keep |
| Joists: direction not said | tag on the 3D house | panels.rs:2820 | tag | wordy | none | Joists: direction? or "Joists: Unknown" |
| {a} and {b} (clash tag: "duct and pipe", "two pipes") | tag on the clash in the 3D house | theme.rs:244 | tag | wordy | EST s.6 "Item 1 / Item 2" | Duct / Pipe |
| {name}, {size} | tag on a run in the 3D house | panels.rs:2597 | tag | trade | none | keep |

## Words the window takes from the model (view.rs, components.rs, vif.rs, files kind.rs)

| words on screen | where | file:line | kind | coined/trade | surveyed | proposed |
|---|---|---|---|---|---|---|
| General Requirements, Site Construction, Concrete, Masonry, Metals, Wood and Plastics, Thermal and Moisture Protection, Doors and Windows, Finishes, Specialties, Equipment, Furnishings, Special Construction, Conveying Systems, Mechanical, Electrical | the sixteen division names, in Recap, sheet headings, field (Division 1 to 16) | components.rs:623-638 | heading | trade (MasterFormat 1995) | EST s.(c): "Division" not seen on a page | keep (Patrick's rule) |
| Material / Labor / Fabrication / Supervision / Subcontract / General conditions | cost type of a line | components.rs:707-712 | field | trade | EST s.9 "Material, Other, Labor, Equip, Sub"; EST s.1 "Cost Type" | Material / Labor / Equipment / Sub / Other (Fabrication, Supervision fold into Labor in the Sheet's column) |
| Bend / Tee / Cross / Transition / Coupling | fittings | building/model.rs:509-513 | name | trade | TRD s.2 "Fittings" | keep |
| surface area, plan length, true length, plan area, section area, opening area, wall area, net area, face area, form area, floor area, net length, perimeter, gross area | figure names in an element's panel (underscore removed) | view.rs:495 (`words`) | field | trade | TRD s.4 "area", "length"; EST s.4 "Area", "Perimeter" | Area, Length, Perimeter; "plan"/"true"/"net"/"face"/"surface" kept as qualifiers |
| slope factor, rafter length, rafter longest, joist length, joist longest, plate length, header length, sill length, rim length, ridge length, rake length, eave length, hip length, valley length, headwall length, end offset | figure names | derive/figures (model) | field | trade | TRD s.4 | keep |
| drawn as / priced as / trade / type / maker / model / weight / solved roof / condition (shown as "assembly") / cost code / extension / price / height is to its | row labels in an element panel | panels.rs:168-175; view.rs rows | field | mixed ("drawn as", "priced as" coined; "condition" is relabelled "assembly") | EST s.1,s.5 "Cost Code", "Assembly" | Shape / Assembly / Trade / Type / Maker / Model / Weight / (hide) / Assembly / Cost code / Extension / Price |
| comes to, allowance / detail / detail rate / difference / difference percent | said as "allowance comes to", "detail comes to", "detail, all in", "detail over allowance", "detail over allowance, %" | panels.rs:169-175 | field | coined | EST s.12 "Difference" | Allowance / Detail / Detail rate / Difference / Difference % |
| Done / Riding on it / Where / What / What to do / As found | headings of the field list workbook | vif.rs:555 | column | coined | EST "Words none use": "Riding"; Procore RFI "Status", "Location" | Done / Cost / Location / Item / Action / Found |
| no figure yet / no dollars / a point inside it → "where it is" / its assembly / whether it is bearing / what is in the wall | VIF row texts | vif.rs:130,463-470 | hint | wordy | none | - / - / Location / Assembly / Bearing / In the wall |
| a plan / a maker's sheet / a scan / a designer's model / a maker's model / a field sheet / my database / assemblies / items / shapes / connections / cabinet rules / a price list / a prior estimate / a job / measured marks | what a file is said to be (shown when a file is picked) | files/src/kind.rs:37-52 | chip | mixed; "designer's model", "maker's model", "field sheet", "shapes", "connections", "measured marks" coined | EST s.8,s.18 "Excel", "Takeoff"; none for IFC wording | Plan / Spec sheet / Scan / IFC model / Maker model / VIF list / Database / Assemblies / Items / Shapes / Connections / Cabinet rules / Price list / Estimate / Job / Takeoff marks |
| a CSV file / an XLSX workbook / not a table | table sort said | files/src/kind.rs:211-213 | hint | plain | EST s.18 "Export Excel" | CSV / Excel / not a table |

## panels.rs, standing hints and empty states (sentences that stay on a panel)

These are sentences, but they stand on screen permanently under a heading, so they are counted here; the messages worker does the reply-to-action ones. All are "coined/wordy"; the surveys show no such text on any product (EST (g): 5 to 15 words at most, and only as messages).

| words on screen | where | file:line | kind | coined/trade | surveyed | proposed |
|---|---|---|---|---|---|---|
| More than fit in this list: type the start of the name, or go into a folder. | file list foot | panels.rs:1046 | hint | wordy | none | Type to narrow the list |
| More pages than fit in this list: type the page's number after the comma in the field below, then Enter. | file list foot | panels.rs:1108 | hint | wordy | none | Type a page number |
| Pick the plan (a PDF or a picture of it), or drop it on this window. | Add drawing | panels.rs:1113 | hint | wordy | none | Pick a PDF or image |
| Click the price list (a table or a workbook) to bring it in, or drop it on this window. | Import price list | panels.rs:1124 | hint | wordy | none | Pick a CSV or Excel file |
| Click the model to bring it in, or drop it on this window. | Import model | panels.rs:1125 | hint | wordy | none | Pick an IFC file |
| Click the maker's sheet (a PDF) to make it an item to place, or drop it on this window. | Import spec sheet | panels.rs:1126 | hint | wordy | none | Pick a PDF |
| Click the scan of the house to bring it in, or drop it on this window. It is laid under the plan on show, to trace over. | Import scan | panels.rs:1127 | hint | wordy | none | Pick a scan |
| Click it (a table or a workbook) to bring it in, or drop it on this window. | Import (other) | panels.rs:1128 | hint | wordy | none | Pick a CSV or Excel file |
| A supplier's name can follow a comma. | price list field | panels.rs:1153 | hint | wordy | none | Supplier name after a comma |
| If its name does not say what it is, say after a comma: fixture, equipment or furnishing. | maker's sheet field | panels.rs:1154 | hint | wordy | none | Type after a comma: fixture, equipment or furniture |
| Tab or Enter to the next. Enter on the last adds it. Esc cancels. | add level / new item | panels.rs:1333,1742 | hint | wordy | none | Tab next. Enter adds. Esc cancels. |
| Some of it is inside: See through (X) shows it. | Show list note | panels.rs:1550 | hint | wordy | none | Hidden inside. X shows it. |
| No plan under this level. Bring one in from the job's menu. | Layers sheet empty | panels.rs:1612 | empty state | wordy | none | No plan |
| This job has no cabinet boxes to set. Bring the starter tool chest in first (...). Esc cancels. | cabinet card empty | panels.rs:1994 | empty state | wordy | none | No cabinets in the catalog |
| Priced by is one of its own figures (below), a formula, or a measure you type, like 60 SF ... (five lines) | add cost line card | panels.rs:3204 | hint | wordy | none | drop; one-line example under each field |
| This job has no materials yet. Bring in, Price list brings a supplier's, each with its price. | Materials empty | panels.rs:3234 | empty state | wordy | none | No materials |
| This job has no assembly that goes on this kind of thing. In the job's menu, under Bring in, Starter assemblies brings in a set. | Assemblies empty | panels.rs:3393 | empty state | wordy | none | No assemblies |
| Click one: each of this item set down takes its lines. | Priced as hint | panels.rs:3395 | hint | wordy | none | Pick an assembly |
| Click one. Every one of this item already placed is drawn that way, inside the box of its sizes. | Drawn as hint | panels.rs:3425 | hint | wordy | none | Pick a shape |
| Which trade's item it is: where it is listed, and in a tool chest written out. | Trade hint | panels.rs:3464 | hint | wordy | none | Trade |
| It is drawn as a plain box of its sizes: nothing to change here. Under Drawn as, below, a shape can be picked for it. | Shape hint | panels.rs:3496 | hint | wordy | none | Box. Pick a shape below |
| A starter shape is kept as the job's own before it is changed: its figures are shown here and not typed. | Shape hint | panels.rs:3537 | hint | wordy | none | Sample shape: keep a copy to change |
| Click a block to outline it on the bench and read its figures. | Shape hint | panels.rs:3544 | hint | wordy | none | Click a block |
| Nothing is drawn yet. Next steps, at the top left, says where to start. | Job panel empty | panels.rs:3776 | empty state | wordy | EST (i) "Getting started" | Empty job. See Help |
| Work (Existing, To demolish, New work) and Delete act on all that are selected. Every other button acts on this one only. Esc lets go of them all. | multi-select hint | panels.rs:3989 | hint | wordy | none | Applies to all selected |
| Parts two rooms where no wall stands. It is not built and not priced. | Room line panel | panels.rs:3992 | hint | wordy | none | Separates rooms. Not priced |
| The sun card goes no earlier than 6:00 am. / The sun stands {n} degrees high, in the {point}. / Worked for a site {n} degrees north: the job holds no site yet. | sun card notes | panels.rs:804-850 | hint | wordy | none | Sun: {n} deg {point} |

## The same thing under two names

| the thing | the names | where | proposed one word |
|---|---|---|---|
| bringing a file in | "Bring in" (menu, sheet title, panel heading "Bring in: x", Next steps) ; "Add drawing"; "Brought in" (messages) ; "Import" used in surveys 6 of 18 | clusters.rs:65,594,631; panels.rs:1121 | Import |
| sending a file out | "Write out" (menu, sheet) ; "Wrote" (messages) ; "Export" in the surveys 6 of 18 | clusters.rs:66,598,638; model.rs:61 | Export |
| the item catalog | "Tool chest" (sheet title, Write out "Tool chest, to keep", Bring "Tool chest file", "Starter tool chest") ; "All items" (menu opener, sheet row) ; "Cabinets and items" (opener) ; "Items" (list) | clusters.rs:73-74,651-654; model.rs:69,123; panels.rs:1646,1819 | Catalog (surveyed: 5 of 18); the rows inside "Items" |
| starter content | "Starter assemblies" / "Starter tool chest" / "starter shape" ; surveyed "Sample Assemblies", "Sample Parts", "Starter Packs" (PlanSwift) | panels.rs:1640,1646,3537 | Sample |
| the message log | "Messages" (menu row, opener) ; "What was said" (sheet title, sub-line, SAID_REST) ; "Nothing has been said yet" | clusters.rs:68,609,640; panels.rs:311 | Activity log |
| keyboard help | "Keys" (menu, sheet) ; hints "Esc cancels", "Enter sets" | clusters.rs:69,613,669 | Shortcuts |
| the first-job help | "Next steps" (menu name) ; "Help" (opener word) ; "The first job" (sheet title) ; "Next: ... of ... done" (line) | clusters.rs:67,237,639,488 | Getting started |
| verify-in-field | "Verify in field" (tab, step, list heading) ; "to verify in the field" (count, Show chip) ; "Field list" (Write out, workbook tab) ; "VIF" in call text | sheet.rs:233; panels.rs:1252,1566; model.rs:70; bring.rs:299 | VIF (tab, list, workbook) |
| cost line | "Cost lines" (cluster, element heading, sheet table) ; "Cost line" (add) ; "line" (sheet); "item" (Buildertrend, Buildxact) ; "Item" (Bring list "assembly/item") ; "The sheet" (table) | panels.rs:3173,3694,4093; sheet.rs:1264,1722 | Line items |
| the second window | "sheet" (window title "BuildOS: sheet", hints "the sheet's Estimate tab") ; "Estimate" (tab/mode button) ; "second window" | nav.rs:301; second.rs:635,916 | Estimate |
| the first window | "model" (title "BuildOS: model") ; "house" ("Back to the house") ; "the model window" | nav.rs:101; panels.rs:3331 | Model |
| a walk-through view | "Walk" (switch) ; "On foot" (chip naming it) | panels.rs:652,2077 | Walk |
| item preview | "Bench" (chip, button) ; "bench" in hints ("put on the bench") | panels.rs:2077,3336 | Preview |
| the shape of an item | "Drawn as" (heading) ; "Shape" (heading below it) ; "Form" (block field) ; "What its name says" | panels.rs:3424,3491,3555 | Shape |
| assembly | "Assembly" (button/key) ; "Priced as" (button, heading) ; "condition" (internal, shown as assembly) ; "Assemblies for a wall" | panels.rs:3165,3384,168,3251 | Assembly |
| markup totals | "Overhead"/"Profit" ; "Markup" heading ; "Set" button ; "% of job cost" | panels.rs:3817-3823; sheet.rs:1075,1100 | Markup (heading), Overhead, Profit |
| total cost | "Job cost" (panel, recap) ; "Cost" (stat) ; "Price" (cluster; sheet) ; "All in" ; "Comes to" ; "Total" | panels.rs:3795; sheet.rs:1070,1542,1505 | Cost / Price / Total (three distinct) |
| no value | "no figure" (89 places) ; "none" ; "not set" ; "not said" ; "not entered" ; "no total" ; "unknown" ; "nothing" ; "no price" ; "no quote" ; "no lines" | panels.rs, sheet.rs | one mark with status Unknown ("-") |
| a clash | "clash" (tab, switch) ; "finding" / "findings" ; "In the same space" ; "question" ; "Set against" ; "conflicts" in BIMcollab | sheet.rs:630,671; panels.rs:1566 | Clash |
| drawing | "Drawing" (kind, rows) ; "plan" (second window, hints, tools) ; "sheet" (page of a PDF: "Page {n}") ; "Add drawing" vs "OR ANOTHER PLAN" | panels.rs:1086,1110,1602 | Drawing for the file, Plan for the view |
| removing | "Remove line" ; "Delete" ; "Take it away" ; "Take block away" ; "Take its lines off" ; "Put away" ; "Leave it" | panels.rs:4107,2262; sheet.rs:834; panels.rs:3526,3143 | Remove (list items) / Delete (model elements) |
| rooms | "Room line" (tool, element) ; "Parts two rooms" | tools.rs:75 | Room boundary |
| floors | "Floor" (tool) ; "Level" (storey) ; "Floor-to-floor" | tools.rs:73; theme.rs:172 | keep (distinct) |
| a figure typed | "Unit cost" ; "Priced by" ; "Unit" in surveys ("Quantity/Unit") ; "What it is priced in" | panels.rs:3194; main.rs:884 | Unit / Unit cost |
| existing / demolish / new | "Existing" / "To demolish" / "New work" (buttons) ; "Existing, shown pale" / "Demolition, shown red" (switches) | panels.rs:3147,1361,1364 | Existing / Demo / New in both |

## Coined phrases, by count

Count = lines in the app, world and files sources (strings, not comments) holding the phrase; includes messages and map names, so it overstates the labels alone.

| phrase | lines | where seen as a label | proposed |
|---|---|---|---|
| no figure | 89 | everywhere a value is empty | "-" with Unknown (one mark) |
| like (the example prefix) | 76 | every field's example | "e.g." |
| cost line | 73 | cluster, element panel, sheet | Line item |
| set down | 52 | "Set down on this level", messages | Placed |
| tool chest | 25 | menus, Write out, Bring in | Catalog |
| Bring in | 16 | menus, headings, steps | Import |
| left out | 18 | totals, recap | Excluded |
| in the field | 16 | Show chip, steps | VIF |
| put away | 11 | panels, card | Hide |
| Starter | 9 | menu rows, hints | Sample |
| Write out | 8 | menu, sheet | Export |
| Whole job | 8 | view | Zoom all |
| Drawn as | 7 | item panel | Shape |
| Stretch-out | 7 | line field, entry (trade's, not coined; keep) | keep |
| Cabinets and items | 7 | opener | Cabinets |
| Lettering | 7 | text size | Text size |
| Layouts | 6 | tab | Alternates |
| Cost type | 6 | line field (Buildertrend "Cost Type": keep) | keep |
| Room line | 6 | tool, element | Room boundary |
| Keys | 5 | menu | Shortcuts |
| Messages | 5 | menu | Activity log |
| Priced by | 5 | field, heading | Unit |
| Verify in field | 5 | tab, step, heading | VIF |
| Line up | 5 | tool | Align |
| Priced as | 4 | button, heading | Assembly |
| What was said | 4 | sheet title | Activity log |
| Riding on it | 4 | VIF column | Cost |
| Sizes (switch) | 4 | Show | Dimensions |
| Next steps | 3 | menu | Getting started |
| findings | 3 | clash count | Clashes |
| Set beside / Keep open / Take it away | 2 / 1 / 1 | layouts, pin | Compare / Pin / Remove |
| On the tape | 2 | roof table | Measured |
| Measured on site | 3 | entry field (trade; keep) | keep |

## Longest labels (thirty, single labels; letters only, counted)

- 112 letters: Work (Existing, To demolish, New work) and Delete act on all that are selected. Every other button acts on this one only. Esc lets go of the (panels.rs:3989)
- 99 letters: This job has no assembly that goes on this kind of thing. In the job's menu, under Bring in, Starter assemblies brings in a set. (panels.rs:3393)
- 90 letters: Click the scan of the house to bring it in, or drop it on this window. It is laid under the plan on show, to trace over. (panels.rs:1127)
- 88 letters: It is drawn as a plain box of its sizes: nothing to change here. Under Drawn as, below, a shape can be picked for it. (panels.rs:3496)
- 81 letters: More pages than fit in this list: type the page's number after the comma in the field below, then Enter. (panels.rs:1108)
- 81 letters: A starter shape is kept as the job's own before it is changed: its figures are shown here and not typed. (panels.rs:3537)
- 76 letters: Labor: labor, fabrication and supervision. Sub, general: subcontract and general conditions. (sheet.rs:1459)
- 75 letters: Click one. Every one of this item already placed is drawn that way, inside the box of its sizes. (panels.rs:3425)
- 74 letters: Click the start, then each corner. Type a length to go that far. Shift keeps it square. Esc ends. (tools.rs:123)
- 72 letters: This job has no materials yet. Bring in, Price list brings a supplier's, each with its price. (panels.rs:3234)
- 70 letters: This job has no cabinet boxes to set. Bring the starter tool chest in first (...). Esc cancels. (panels.rs:1994)
- 69 letters: If its name does not say what it is, say after a comma: fixture, equipment or furnishing. (panels.rs:1154)
- 65 letters: Click the price list (a table or a workbook) to bring it in, or drop it on this window. (panels.rs:1124)
- 64 letters: Click the maker's sheet (a PDF) to make it an item to place, or drop it on this window. (panels.rs:1126)
- 61 letters: Click anywhere on the level. The floor fills the outline its walls enclose. (tools.rs:126)
- 59 letters: Which trade's item it is: where it is listed, and in a tool chest written out. (panels.rs:3464)
- 59 letters: Click the two ends of a dimension on the drawing, then type the dimension. (tools.rs:134)
- 59 letters: Allowances: carried in the job cost as allowances, in none of the sixteen (sheet.rs:1211)
- 58 letters: Click each corner of the roof's outline, then the first again to close it. (tools.rs:130)
- 57 letters: More than fit in this list: type the start of the name, or go into a folder. (panels.rs:1046)
- 55 letters: Click it (a table or a workbook) to bring it in, or drop it on this window. (panels.rs:1128)
- 55 letters: Click a point on it, then where that point goes; or press on it and drag. (tools.rs:131)
- 54 letters: Parts two rooms where no wall stands. It is not built and not priced. (panels.rs:3992)
- 54 letters: Nothing is drawn yet. Next steps, at the top left, says where to start. (panels.rs:3776)
- 52 letters: Click a place on the drawing, then where that place is on the plan. (tools.rs:135)
- 49 letters: Tab or Enter to the next. Enter on the last adds it. Esc cancels. (panels.rs:1333,1742)
- 49 letters: Pick the plan (a PDF or a picture of it), or drop it on this window. (panels.rs:1113)
- 49 letters: Parts two rooms where no wall stands: click each end. Esc ends. (tools.rs:128)
- 49 letters: Click a block to outline it on the bench and read its figures. (panels.rs:3544)
- 47 letters: Right-drag : Turns the view about what is under the pointer (clusters.rs:697)

## Counts

Rows in the tables above: 480 (grouped rows stand for several labels each: a count of single labels is about 700 including the 37 kinds and the 23 Keys rows, the sixteen divisions, six trade words, five cost types).

Not classified: the words of map.rs (never drawn, skipped); the figure names that come out of the model in derive and building/figures.rs are listed as a group (their full list lies in the model, not the window); the Cabinets card's box codes (B18, SB36, BLB, LS, TK) and the plan marks (DW, REF, RNG, WASH, DRY) are trade codes and were not changed; the pitch, edge and sun-card sentence fragments were counted as hints; scene.rs draws no fixed words other than tags.

FINISHED
