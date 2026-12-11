# Words of the estimate window against VOCABULARY.md (V4 survey, 2026-12-11)

Read-only survey; nothing was built or run. S = `crates/app/src/sheet.rs`. SE = `crates/app/src/second.rs`. TH = `crates/app/src/theme.rs`. PA = `crates/app/src/panels.rs`. CL = `crates/app/src/clusters.rs`. MO = `crates/app/src/model.rs`. W = `crates/world/src`.
Column key (part A): file:line | exact words | kind | governing VOCABULARY row (or rule) | the word VOCABULARY gives (`-` = already right; `NIV` = not in VOCABULARY, no row covers it) | length note.
"Rule 5" = empty values are None / Unknown / Not entered (beside them only Not priced, No quote, Off). "Rule 3" = message of 12 words or fewer. "Rule 1" = label of one to three words.
Every figure's text (`amount()`, `view::money`) is a number with its unit and is not a word; units (SF, LF, EA, hr) are as rule 7 and are not listed. Map-only names (`theme::named`, `Named { name }`) are marked "map only": not seen by a person, but scripts read them.

## A. The estimate window, top to bottom

### A1. Title bar and foot (the window's own frame; SE and PA, not S)

| file:line | words | kind | governing row | VOCABULARY word | length |
|---|---|---|---|---|---|
| PA:118 | `BuildOS` | wordmark | - | - | |
| SE:887 | the job's title (`one_line(&snap.title, 30)`) | title | | (J53: cut at 30 letters) | |
| SE:916 | `Estimate` | button (the window) | "The two windows" Model; Estimate | - (J14: also the first tab's name) | |
| SE:919 | `Plan` | button | "The three views" 3D, Plan, Walk | - | |
| SE:928 | `One plan` / `Two plans` | button (only while a plan) | NIV | - | |
| SE:917,920 | `Window Estimate`, `Window Plan` | map only | | | |
| PA:123 | `{n} values known` | chip (tally) | rule 6 (Known stays) | NIV for `values` (J55); `Known` stays | 3 |
| PA:125 | `{n} assumed` | chip | rule 6 | - | |
| PA:128 | `{n} unknown` | chip | rule 6 | - | |
| SE:897 | `PRICE` (only when the window is a plan) | caption | "The three sums": Job cost, Price, Total | - | |
| TH:594,595 | `Assumed`, `Unknown` | chip beside a figure (`status_chip`) | rule 6 | - | |
| S:305-315 (`foot`) | the last message, from `bar_message` (`doc.message`) | foot line | rules 3, 4 | NIV (V6 cuts the messages) | up to `BAR_HOLDS` letters |

### A2. Tabs (`rebuild`, S:226-290)

| file:line | words | kind | governing row | VOCABULARY word | length |
|---|---|---|---|---|---|
| S:230 | `Estimate` | tab | "A row of the estimate"; "The two windows" | - | |
| S:232 | `Budget` | tab | Words that stay (Budget) | - | |
| S:233 | `Verify in field` | tab | "A question for the field": VIF ("VIF list") | `VIF list` (J35, J40, J50) | |
| S:237 | `Clashes` | tab | "Two things in one place": Clash | - | |
| S:239 | `Layouts` | tab | "A second version of part of the job": Alternate ("Alternates") | `Alternates` (J6, J14, J50) | |
| S:241 | `Building` | tab | "Counted quantities of the building": Takeoff (Not: Building (the tab)) | `Takeoff` (J6, J14, J50) | |
| S:242 | `Roof` | tab | Words that stay (Roof) | - | |
| S:244 | `Mechanical`, `Electrical`, `Plumbing` (from `theme::discipline_name`, TH:835-841) | tab | NIV (names of trades; "Systems" stays) | - | |
| S:269 | each tab's name, then its count | tab and number | | | |

### A3. Roof tab (S:282-460)

| file:line | words | kind | governing row | VOCABULARY word | length |
|---|---|---|---|---|---|
| S:283 | `This job has no roof.` | empty state | rule 5 (none) | NIV; says "no roof": ok | 5 |
| S:320 | `none` | stat-card value | rule 5 | `None` | |
| S:320 | `the roof has no planes` | stat-card line | rule 5 | NIV | 5 |
| S:322 | `no figure` | stat-card value | rule 5 | `Unknown` | |
| S:322 | `too small to say in {unit} ({n} planes)` | stat-card line | NIV | NIV | 7 |
| S:323 | `no total` | stat-card value | rule 5 | `Unknown` | |
| S:323 | `{k} of {n} have no figure` | stat-card line | rule 5 | NIV (`no figure` = Unknown) | 6 |
| S:326 | `Surface` | stat-card label (shown upper-case, S:92) | NIV | - | |
| S:326 | `on the slope` | stat-card line | NIV | - | 3 |
| S:327 | `Squares` | stat-card label | Words that stay (Squares) | - | |
| S:327 | `100 SF each` | stat-card line | NIV | - | |
| S:329,330 | `Predominant pitch` | stat-card label | Words that stay (Pitch) | NIV (`Pitch` stays; the phrase has no row) | 2 |
| S:329 | `most of the surface` | stat-card line | NIV | - | 4 |
| S:330 | `not said` | stat-card value | rule 5 | `Unknown` (or `Not entered`) | |
| S:330 | `totals.pitch_note` (W: model text) | stat-card line | | D | |
| S:332 | `Roof planes` | stat-card label | NIV | - | 2 |
| S:342 | `{kind_name}  ·  {n}` (kind from TH:157) | summary label | | see D | |
| S:355 | `Open items` | table title (what is not yet Known) | NIV | - | 2 |
| S:372 | `Planes` | table title | NIV | - | |
| S:373 | `Plane` | column | NIV | - | |
| S:373 | `Pitch` | column | Words that stay | - | |
| S:373 | `Surface` | column | NIV | - | |
| S:373 | `Roofing` | column | NIV | - | |
| S:383 | `unknown` | cell | rule 5 | `Unknown` | |
| S:399 | `none priced yet` | cell | rule 5 | `Not priced` | 3 |
| S:407 | `Total` | row label | "The three sums": Total | - | |
| S:409 | `no total` | cell | rule 5 | `Unknown` | |
| S:412 | `{k} of {n} have no area` | cell | rule 5 | NIV | 6 |
| S:428-434 | table title built from kinds: `Eaves, hips and ridges` ("{kind}s" joined with ", " and " and ") | table title | Words that stay (Eave, Ridge, Hip, Valley, Rake) | - | |
| S:440 | `Name` | column | NIV | - | |
| S:440 | `Kind` | column | NIV (software word, see F) | - | |
| S:440 | `On the tape` | column | NIV | - | 3 |
| S:440 | `Length` | column | NIV | - | |

### A4. Building tab (S:462-585)

| file:line | words | kind | governing row | VOCABULARY word | length |
|---|---|---|---|---|---|
| S:464 | `This job has no levels: no walls or floors are entered.` | empty state | rule 3; J6 | NIV; explains itself (J6) | 11 |
| S:469 | `floor at {ft in}` / `height unknown` | table count | rule 5 | `height unknown` is `Unknown` | |
| S:471 | `{at}  ·  {n door(s)}, {n window(s)}` (`view::so_many`, D) | table count | | | |
| S:476 | `No walls, floors or rooms are drawn on this level.` | empty state | rule 3 | NIV | 10 |
| S:480 | `Wall or floor, and its type` | column | rule 1 | NIV | 6 (over rule 1) |
| S:480 | `Length` | column | | - | |
| S:480 | `Face, one side` | column | NIV | - | 3 |
| S:480 | `Openings` | column | NIV | - | |
| S:480 | `Net, one side` | column | NIV | - | 3 |
| S:515 | `Walls, total` | row | "The three sums": Total | NIV | 2 |
| S:526 | `Footings, {n}: their length, and their concrete` | row | NIV; Footing stays | NIV | 7 |
| S:539 | `{type name}, all of that type` | row | NIV | NIV | 5 |
| S:550 | `Room` | column | Words that stay | - | |
| S:550 | `Perimeter` | column | NIV | - | |
| S:550 | `To wall centers` | column | NIV | - | 3 |
| S:550 | `Inside the walls` | column | NIV | - | 3 |
| S:571 | `Rooms, total` | row | Total | NIV | 2 |
| S:592 | `Set down on this level` | column head | "An item put in the model": Place; "placed" (Not: Set down, laid) | `Placed on this level` | 4 |
| S:596 | `Set down on {level}: {said}` | map only | same | `Placed on ...` (scripts read it) | |
| S:594,605 | `{n} {kind}`, then `{names}`; then W:`set_down.said()` lines (D) | rows | | see D | |

### A5. Clashes tab (S:609-725)

| file:line | words | kind | governing row | VOCABULARY word | length |
|---|---|---|---|---|---|
| S:617 | `Clashes could not be worked out: {why}` | message | rule 3 | NIV | 6+why |
| S:618 | `Clashes have not been worked out.` | message | rule 3 | NIV | 6 |
| S:622 | `{room}: {e}, {n}, {up}` | location cell | "Where a thing is": Location | - | |
| S:630 | `{n} finding` / `{n} findings` | count in table head | "Two things in one place": Clash (Not: finding) | `{n} clash` / `clashes` (a Known clash) | |
| S:633 | `{n} to verify in the field` | count in table head | VIF (Not: to verify in the field) | `{n} VIF` | 5 |
| S:637 | `What` | column | "A row of the estimate's columns": Item (Not: What) | `Item` | |
| S:641 | `Where: room; east, north, up` | column | "Where a thing is": Location (Not: Where) | `Location` (+ explain) | 5 |
| S:649 | `{a} and {b}` | row | | | |
| S:649 | `{kind a and kind b}` / `two {kinds}` from `theme::clash_pair` (TH:244) | row sub-line | | see D | |
| S:651 | `{x} in` / `not worked out` | cell | rule 5 | `not worked out` -> `Unknown` | |
| S:668 | `Nothing is in the same space as anything else: {n} things tested.` | empty state | "In the same space" retired for Hard; rule 3 | NIV; rewrite with Hard (12+ words) | 12 |
| S:671 | `In the same space` | table title | "The two kinds of clash": Hard (Not: In the same space) | `Hard` | |
| S:671 | `In each other by` | column | "The two kinds of clash" (Hard) | NIV (depth of overlap) | 4 |
| S:674 | `Set against: not clashes` | table title | "The two kinds of clash": Clearance (Not: Set against) | `Clearance` | |
| S:674 | `Set into it by` | column | same | NIV | 4 |
| S:678 | `{n}  ·  {k} to verify in the field` | count | VIF | `{k} VIF` | |
| S:679 | `Through a wall or a floor: holes to cut` | table title | NIV | NIV | 9 |
| S:680 | `What` ; `Where: room; east, north, up` | columns | Item ; Location | `Item` ; `Location` | |
| S:695 | `, through {n} pieces of the run` | row sub-line | NIV | NIV | |
| S:696 | `1 hole, {size}{kind}{...}` | row sub-line | | | |
| S:698 | `a hole to cut` | row sub-line | NIV | NIV | 4 |
| S:707 | `Laid in a floor or a wall: no hole to cut` | table title | NIV | NIV | 10 |
| S:710 | `everything with a shape was; what follows never is` | table count | NIV | NIV | 9 |
| S:711 | `{n} with no shape; and what follows never is` | table count | NIV | NIV | 8 |
| S:713 | `Not tested` | table title | NIV | NIV | |
| S:720 | four sentences, W:`building/clash.rs:92` `NEVER_TESTED` (D) | rows | | D | up to 26 |

### A6. Verify in field tab (S:726-785)

| file:line | words | kind | governing row | VOCABULARY word | length |
|---|---|---|---|---|---|
| S:736 | `Nothing to verify: every value that can be measured is Known, and no clash is a question.` | empty state | VIF; rule 4 | `Nothing in the VIF list ...` (rewrite) | 17 |
| S:739 | `{$} riding  ·  {n lines} of the estimate, each counted once` | table count | "Dollars that turn on a VIF": Cost impact (Not: Riding on it); "A row of the estimate": Line item | `{$} cost impact  ·  {n} line items ...` | 10 |
| S:740 | `nothing priced rides on these yet` | table count | Cost impact | NIV (`rides`) | 6 |
| S:743 | `{...}  ·  {n} more with no price yet` | table count | Line item; Not priced | `{n} more line items, not priced` | |
| S:744 | `Verify in field` | table title | VIF ("VIF list") | `VIF list` | |
| S:744 | `{n}  ·  {riding}` | table count | | | |
| S:745 | `Riding on it` | column | "Dollars that turn on a VIF": Cost impact | `Cost impact` | |
| S:745 | `What` | column | Item | `Item` | |
| S:745 | `Where` | column | Location | `Location` | |
| S:754 | `Verify {name}` | map only (scripts click it: moneyw.sh, fieldw.sh) | VIF | (scripts read) | |
| S:761 | `no dollars` | cell | rule 5 | `None` | |
| S:763 | `{n} line(s)` under the dollars (`view::so_many(n,"line")`) | cell sub-line | "A row of the estimate": Line item | `{n} line item(s)` | |
| S:766 | `{what} ({kind lower-case})` | row | | D | |
| S:767 | the to-do sentence from W:`vif.rs:506` `Question::to_do` through `theme::trade`/`panels::places` | row sub-line | | D (contains "In the same space", "Set against", "still to verify") | long |
| S:770 | `q.where_said()` W:`vif.rs:493` | cell | Location | D | |
| S:781 | `The clashes are not on this list: they could not be worked out ({why}).` | message | rule 3 | NIV (`list` -> VIF list) | 14 (over 12) |

### A7. Layouts tab (S:786-940)

| file:line | words | kind | governing row | VOCABULARY word | length |
|---|---|---|---|---|---|
| S:791 | `Layouts` | card title | Alternates | `Alternates` | |
| S:792 | `Try a job two ways and set the layouts side by side. Keep this job as another layout, change either one, and set them side by side: each is a job kept in this job's folder. Rooms are matched by name. Setting side by side writes nothing; keeping a layout writes only the new one.` | explanation under the title | rules 1, 3 ("No line of explanation") | cut; Getting started / manual | 54 |
| S:794 | `Keep this as another layout` | button | Alternate; Save as | `Save as alternate` (reading) | 5 |
| S:801 | `Set beside another layout` | button | "Two versions side by side": Compare (Not: Set beside) | `Compare alternate` / `Compare` | 4 |
| S:808 | `Two other layouts are set beside this one, which is the most. Take one away to set another.` | message | Compare; Remove; rule 3 | rewrite | 18 |
| S:810 | `Open another layout` | button | Alternate; Open | `Open alternate` | 3 |
| S:819 | `ITS TITLE (A COPY OF THIS JOB IS KEPT UNDER IT, BESIDE THIS ONE)` | field heading | rule 1 | rewrite | 13 |
| S:820 | `Layout title` | field label | Alternate | `Alternate title` | 2 |
| S:821 | `Enter keeps it and sets it beside this job. Esc lets go.` | hint | "Stop what is in hand": Cancel (Not: Let go); rule 3 | `Enter saves. Esc cancels.` | 11 |
| S:830 | `Beside this one: {title}` | row | Compare | NIV | 4 |
| S:834 | `Take it away` | button | "Take a thing out of the model": Delete (Not: Take it away); "Take a line off the estimate": Remove | `Remove` | 3 |
| S:847 | `PICK THE LAYOUT, FROM THIS JOB'S FOLDER` | heading | rule 1 | NIV; rewrite | 7 |
| S:847 | `PICK THE JOB TO OPEN, FROM THIS JOB'S FOLDER` | heading | rule 1 | NIV; rewrite | 9 |
| S:849 | `This job has changes that are not saved: Save first ({key}), then pick.` | message | Save; rule 3 | NIV | 13 |
| S:852 | `No other job is kept here. Keep this one as another layout, then pick it.` | message | Alternate | NIV | 14 |
| S:865 | `Layout {stem}` | map only | Alternate | (scripts read) | |
| S:888 | `No other layout is set beside this one. Press Keep this as another layout, or Set beside another layout and pick a job.` | empty state | rule 3 | rewrite | 22 |
| S:899 | `{last title} less {first title}` | column head | NIV | NIV | |
| S:900 | `~ Assumed   ? Unknown   (no mark) Known` | key | rule 6 | - | |
| S:901 | `Flags: {key}. A figure a layout has none of reads none; one with no value reads no figure, and its difference is not worked.` | explanation | rules 3, 5 | cut | 27 |
| S:902 | `This job and the layouts beside it` | table title | Alternates; Compare | NIV | 7 |
| S:902 | `{n} layouts` | table count | Alternates | `{n} alternates` | |
| S:904,937 | `Layouts heading \| {...}`, `Layouts row \| {label} \| {figs} \| {diff}` | map only (layoutsw.sh reads both) | Alternates | (scripts read) | |
| S:940 | `job cost`, `all rooms` (row labels; the strings come from W: `view.rs:1687+`, D) | row labels | "The three sums": Job cost | `Job cost` capital | |
| S:943 | `none`, `no figure` | cell | rule 5 | `None`, `Unknown` | |
| S:946 | `not worked`, `same` (W: `difference_said`, D) | cell | rule 5 | `Unknown` | |

### A8. Estimate tab: the recap (S:1000-1160)

| file:line | words | kind | governing row | VOCABULARY word | length |
|---|---|---|---|---|---|
| S:956 | `none entered` | cell (helper `dollars`, S:953) | rule 5 | `Not entered` | |
| S:960 | `no figure` | cell | rule 5 | `Unknown` | |
| S:976 | `needs both` | cell | NIV (rule 5: waits on a person = `Not entered`) | `Not entered` | |
| S:976 | `needs overhead and profit` | cell | same | `Not entered` | 4 |
| S:977 | `needs overhead`; S:978 `needs profit` | cell | same | `Not entered` | |
| S:996 | `{kinds} {is/are} set down and not priced.` (also `set_down_said`) | message under Price | Place (Not: Set down); Not priced; rule 3 | `{kinds} placed, not priced.` | 7 |
| S:1006 | `Nothing in this job has a cost line or an allowance.` | empty state | "A row of the estimate": Line item (Not: Cost line) | `Nothing in this job has a line item or an allowance.` | 11 |
| S:1016 | `The recap` | table title | "The estimate, summed by cost type and division": Recap | `Recap` | |
| S:1028 | `{n} line` / `{n} lines` (`lines_of`) | recap row sub-line | Line item | `{n} line item(s)` | |
| S:1029 | `${x} of it rests on something assumed` | recap row note | rules 4, 6 | - (a figure with its Assumed; keep) | 7 |
| S:1035 | `  {h} hr` | recap row sub-line | | - | |
| S:1037 | `{hours}, and {more}` with W:`hours_unpriced_said` (D) | sub-line | | D | |
| S:1049 | `Material`, `Labor`, `Fabrication`, `Supervision`, `Subcontract`, `General conditions` (W:`Class::title`, `components.rs:703-712`) | recap row names | "The estimate's columns": Cost type, Material, Labor | D (words match VOCABULARY or are NIV: `Fabrication`, `Supervision`, `Subcontract`, `General conditions`) | |
| S:1052 | `no lines` | recap row value | rule 5 | `None` | |
| S:1054 | `{n line(s)} to price` | recap row | Line item; Not priced | `{n} line item(s), not priced` | |
| S:1055 | `no figure` | recap row value | rule 5 | `Unknown` | |
| S:1065 | `Allowances` | recap row | "A sum carried before detail": Allowance | `Allowances` ok (plural) | |
| S:1065 | `{n} thing(s), no cost lines yet` | recap row sub-line | Line item | `... no line items yet` | |
| S:1066 | `{n} thing(s), none with a figure` | recap row sub-line | rule 5 | NIV | |
| S:1066 | `no figure` | recap row value | rule 5 | `Unknown` | |
| S:1070 | `Job cost` | recap row | "The three sums": Job cost | - | |
| S:1070 | `allowances only`, `{n lines} and allowances` | sub-line | Line item | `{n} line items and allowances` | |
| S:1071 | `no line with a cost type comes to a figure` | sub-line | NIV | NIV | 9 |
| S:1073 | `at {x} %` | row | | - | |
| S:1075 | `Overhead`, `Profit`, `Price` | recap row names | Words that stay; "Overhead and profit together": Markup; O&P | `Overhead`, `Profit` stay; `Price` - | |
| S:1078 | `not entered` / `not set` | field text | rule 5 | `Not entered` / NIV (`not set`) | |
| S:1095 | `{Overhead|Profit} percent` | map only (scripts click "Overhead percent") | | | |
| S:105-111 | `like 10` (percent), `like 40 SF/hr` (Production rate), `like 2.10` (Unit cost), `like 24 in` (Stretch-out), `1 to 16` (Division) | field hints (shown while a field is opened empty) | rule 2: "e.g. 9 ft" | `e.g. 10`, `e.g. 40 SF/hr`, `e.g. 2.10`, `e.g. 24 in`, `e.g. 1 to 16` | |
| S:1100 | `of the job cost` | row sub-line | | NIV | 4 |
| S:1100 | `of the job cost and overhead` | row sub-line | J51 | NIV | 6 |
| S:1114 | the price's note, `d.note` (W, D) | line under a figure | | D | |
| S:1122,1132,1137 | `{said}.` of W:`twice_said`, `board_twice_said`, `not_priced_said`, `allowances_alone_said` (D) | red / ink lines under Price | rule 3 | D (long: 40-60 words) | |
| S:1148 | `Left out of the job cost: ` + `{who}: {why}` | line under recap | "Not in a total": Excluded (Not: Left out) | `Excluded from job cost: ...` | 5 |
| S:1154 | `and {n} more left out of the job cost, each marked on its line below` | line | Excluded | `and {n} more excluded` | 13 |
| S:1158 | `switched off, out of every total: {path}: {desc:?} ({$})` | line | Off; Excluded | `Off, excluded from every total: ...` | 7+ |

### A9. Estimate tab: by division, by item, the sheet, suppliers (S:1160-1535)

| file:line | words | kind | governing row | VOCABULARY word | length |
|---|---|---|---|---|---|
| S:1167 | `; 1 line of the job cost is in no division` | table count | Line item | `; 1 line item is in no division` | |
| S:1168 | `; {n} lines of the job cost are in no division` | table count | Line item | `; {n} line items ...` | |
| S:1170 | `By division` | table title | Words that stay (Division) | - | |
| S:1170 | `{n} of 16 with work in them{aside}` | table count | J52 ("wordy") | NIV | 7 |
| S:1184 | `{n line(s)} to price` | cell | Line item; Not priced | `{n} line item(s), not priced` | |
| S:1185 | `{n line(s)}, {w} to price` | cell | same | same | |
| S:1180 | `{n} line` / `{n} lines` | cell | Line item | `line item(s)` | |
| S:1190 | `no figure` | cell | rule 5 | `Unknown` | |
| S:1191 | `no lines` | cell | rule 5 | `None` | |
| S:1199 | `In no division: in the job cost, and in none of the sixteen` | row | rule 1/3 | NIV | 12 |
| S:1200 | `1 line` / `{n} lines` | cell | Line item | `line item(s)` | |
| S:1201 | `no figure` | cell | rule 5 | `Unknown` | |
| S:1211 | `Allowances: carried in the job cost as allowances, in none of the sixteen` | row | Allowance | NIV | 13 |
| S:1212 | `{n} allowance(s)` | cell | Allowance | - | |
| S:1213 | `no figure` | cell | rule 5 | `Unknown` | |
| S:1222 | `The estimate, by item` | table title | Item; Recap | NIV | 4 |
| S:1222 | `{n} item(s), added up from the {n} line(s) below` | table count | Line item | `... from the {n} line items below` | 9 |
| S:1228 | `Division {n}  {title}` ; `No division` | section row | Division stays | - (titles: W `components.rs:621`, D) | |
| S:1245 | `{n} places` | cell | NIV | NIV (`places`: ambiguous with Place) | |
| S:1249 | `{q} {unit}` | cell | rule 7 | - | |
| S:1250 | `no quantity` | cell | rule 5 | `Unknown` | |
| S:1254 | W:`no_one_price_said`: `no price`, `{n} of {m} priced`, `prices vary` (D) | cell | rule 5; Not priced | D | |
| S:1258 | `no figure` | cell | rule 5 | `Unknown` | |
| S:1264 | `The sheet` | table title | "A row of the estimate": Not: The sheet | `Line items` | |
| S:1264 | `{n} lines` | table count | Line item | `{n} line items` | |
| S:1278 | `Division {n}  {title}` ; S:1283 `No division` ; `no figure` | section row | | - ; `Unknown` | |
| S:1297 | `Line` | column | "The estimate's columns": Item | `Item` | |
| S:1297 | `Quantity` | column | Quantity | - | |
| S:1297 | `Unit cost` | column | Unit cost | - | |
| S:1297 | `Material` | column | Material | - | |
| S:1297 | `Labor` | column | Labor | - | |
| S:1297 | `Sub, general` | column | Cost type is a column: NIV (the VOCABULARY list has no row for it) | NIV | 2 |
| S:1314 | `made of {m}` | line sub-line | NIV | NIV | |
| S:1315 | `material not said` | line sub-line | rule 5 | `Not entered` | |
| S:1317 | `no cost type` | line sub-line | Cost type; rule 5 | `Not entered` ("Cost type" is the column word) | |
| S:1335 | `Div {n}` | editable field | Division | - | |
| S:1335 | `no division` | editable field | rule 5 | `Not entered` | |
| S:1336 | `Division of {desc} on {element}` | map only | | | |
| S:1344 | `stretch-out` | field label | "A length of formed metal's girth": Stretch-out | `Stretch-out` stays | |
| S:1345 | `not set` | field text | rule 5 | NIV (`Not entered`) | |
| S:1347 | `Stretch-out of {} on {}` | map only | | | |
| S:1357 | `at {rate}` | field text | "A labor rate of work": Rate | `Rate`? row says "Rate (Not: production rate)" | `at {rate}` ok; see next | |
| S:1357 | `no production rate` | field text | "A labor rate of work": Rate (Not: production rate) | `No rate` -> rule 5 `Not entered` | 3 |
| S:1359 | `Production rate of {} on {}` | map only (scripts click) | Rate | (scripts read) | |
| S:1368 | `Labor off`, `Labor on` | field text | Words that stay (Labor on, Labor off) | - | |
| S:1368 | `Labor of {} on {}` | map only | | | |
| S:1373 | `{path}: {line:?} switched {on|off}.` (via `doc.say`) | foot message | rule 3 | NIV | |
| S:1390 | `Quantity of {} on {}` | map only | | | |
| S:1403 | `no price` | field text | rule 5; "No quote"/"Not priced" | `Not priced` | |
| S:1409 | `Unit cost of {} on {}` | map only | | | |
| S:1419 | `off ({$})` | cell | rule 5 (Off) | `Off ({$})` capital | |
| S:1421 | `no figure` | cell | rule 5 | `Unknown` | |
| S:1438 | `no cost type: it is in no column and no row of the recap` (+ ` (it comes to {$})`) | line under a line | Cost type; Recap | NIV; rewrite | 14 |
| S:1441 | `its quantity: {note}` | line under a line | | NIV | |
| S:1458 | `Column totals` | row | Total | NIV (`Totals`) | 2 |
| S:1459 | `Labor: labor, fabrication and supervision. Sub, general: subcontract and general conditions.` | explanation under the row | rules 1, 3 ("No line of explanation") | cut | 12 |
| S:1468 | `MATERIAL`, `LABOR`, `SUB, GENERAL` (upper-cased) | column head over the totals | as the columns | `Material`, `Labor`; `Sub, general` NIV | |
| S:1471 | `no figure` / `no lines` | cell | rule 5 | `Unknown` / `None` | |
| S:1480 | `Suppliers, side by side` | table title | "Two versions side by side": Compare (Not: Set beside, Kept beside) | NIV (suppliers are `Quote` columns); not changed by the row | 3 |
| S:1480 | `{n} lines made of a material` | table count | Line item | `{n} line items ...` | 6 |
| S:1482 | `Line` | column | Item | `Item` | |
| S:1482 | `Generic` | column | NIV | NIV | |
| S:1482 | supplier names (`est.suppliers`, model: price-list names) | columns | | D | |
| S:1497 | `no quote` | cell | rule 5 ("No quote") | `No quote` | |
| S:1505 | `Total` | row | Total | - | |
| S:1508 | `no quote`, `no lines`, `no figure` | cell | rule 5 | `No quote`, `None`, `Unknown` | |
| S:1518 | `Lines in the total` | row | Line item | `Line items in total` | 4 |
| S:1521 | `{n} of {m}` | cell | | - | |
| S:1526 | `{generic|supplier} leaves out {who}: {why}` | line | "Not in a total": Excluded | `{s} excludes {who}: {why}` | |

### A10. Budget tab (S:1530-1635)

| file:line | words | kind | governing row | VOCABULARY word | length |
|---|---|---|---|---|---|
| S:1538 | `Nothing in this job has an allowance or a cost line. Select something in the model and press B to give it an allowance.` | empty state | Line item; rule 3 | `... a line item.`; second sentence cut | 23 |
| S:1541 | `Allowance against detail` | table title | Allowance | NIV | 3 |
| S:1541 | `{n} items` | table count | Item | - | |
| S:1542 | `What` | column | Item | `Item` | |
| S:1542 | `Priced by` | column | "What a thing is priced as": Assembly (Not: Priced as); the Quantity column of "The estimate's columns" lists Not: "Priced by" | `Quantity` | |
| S:1542 | `Allowance` | column | Allowance | - | |
| S:1542 | `Detail` | column | NIV | NIV | |
| S:1542 | `Comes to` | column | "The estimate's columns": Total (Not: Comes to) | `Total` | |
| S:1542 | `Difference` | column | NIV | NIV | |
| S:1558 | `nothing` | cell | rule 5 | `None` | |
| S:1571 | `${x} over` / `under` / `even`  (+ `{p} %`) | cell | NIV | NIV | |
| S:1582 | `The job` | table title | "The three sums" | NIV | |
| S:1588 | `over {n} item(s)` | row sub-line | Item | - | |
| S:1592 | `${x} of it rests on something assumed` | row note | rules 4, 6 | - | |
| S:1597 | `no lines` / `no figure` | cell | rule 5 | `None` / `Unknown` | |
| S:1601 | `left out: {path}: {why}` | line | Excluded | `Excluded: {path}: {why}` | |
| S:1604 | `Allowances` ; `nothing has an allowance that comes to a figure` | row ; sub-line | Allowance; rule 5 | NIV | 8 |
| S:1605 | `Detail` ; `nothing has a detail that is whole` | row ; sub-line | NIV | NIV | 7 |
| S:1609 | `Like for like: nothing has both an allowance and a whole detail` | row | NIV | NIV | 11 |
| S:1614 | `the detail is the same` | text | | NIV | |
| S:1617 | `the detail is ${x} over` / `under` (+ `({p} %)`) | text | | NIV | |
| S:1619 | `Like for like, over the {n} with both: allowances ${a}, detail ${d}: {said}` | row | | NIV | 20 |
| S:1627 | `Not priced at all: {n} that could be ({kinds})` | row | rule 5 (Not priced) | `Not priced: ...` | 8 |

### A11. Systems tabs (Mechanical, Electrical, Plumbing) (S:1630-1710)

| file:line | words | kind | governing row | VOCABULARY word | length |
|---|---|---|---|---|---|
| S:1638 | `This job has no {discipline} systems.` | empty state | Words that stay (Systems) | - | 6 |
| S:1654 | `{n} straight pieces` | header sub-line | NIV | NIV | |
| S:1663 | `Run` | column | NIV | - | |
| S:1663 | `Size` | column | NIV | - | |
| S:1663 | `Pieces` | column | NIV | - | |
| S:1663 | `Length` | column | | - | |
| S:1667,1698 | kind names (`theme::kind_name`, D) | cell | | D | |
| S:1685 | `Fitting` | cell | Words that stay (Fixture) / NIV | - | |
| S:1688,1701 | `{n} EA` | cell | rule 7 | - | |
| S:1654 etc. | `Assumed`, `Unknown` (`status_chip`) | chip | rule 6 | - | |

### A12. Cost lines of the selected thing (S:1718-1745)

| file:line | words | kind | governing row | VOCABULARY word | length |
|---|---|---|---|---|---|
| S:1722 | `Cost lines` | table title | "A row of the estimate": Line item(s) (Not: Cost line) | `Line items` | |
| S:1722 | `on {name}` | table count | | | |
| S:1726-1735 | `{what}` (a label's left of ": "), `{value}`, `{basis}  ({note})` from `view::Row` (W: D) | row | Source | D | |

### A13. Notes under any tab (S:350-368)

| file:line | words | kind | governing row | VOCABULARY word | length |
|---|---|---|---|---|---|
| S:355 | `Open items` | table title | NIV | - | |
| S:355-366 | each note: `what` and `why`, both built in MO:1088-1163 (D) | rows | | D | |

(The tab names, A2, are the only labels in S:226-290. No tooltips exist in S: `grep tooltip|hover` finds only a comment at S:1576. A figure's "where it came from" is reached by selecting its row, which fills A12.)


## B. VIF words outside S that must change with the tab

"Shown" = on screen to a person; "File" = written into a file or a report; "Code" = comment or identifier only.

| file:line | exact words | where | what it is | VOCABULARY word |
|---|---|---|---|---|
| CL:449 | `{n} to verify, ${x} riding` | Shown | price cluster caption (model window, top right; J39: blocks acceptance) | `{n} VIF, ${x} cost impact` |
| CL:450 | `{n} to verify` | Shown | same, when nothing is priced | `{n} VIF` |
| CL:447 | `it opens Verify in field` | Code (comment) | | |
| CL:396-397, 402, 486 | "to verify", "Verify in field", "The dollars riding", "85 to verify" | Code (comments) | | |
| CL (`next_said`, called from PA:1252 and the Getting-started pill) | `Next: {step} · {done} of {total}` with the step name `Verify in field` | Shown | next-step pill (J40) | `VIF` / `VIF list` |
| PA:1252 | `Verify in field` | Shown | Getting-started step name (`what`) | `VIF` (J35) |
| PA:1252 | `{n} to verify. The sheet's Verify in field tab lists them by the dollars riding on each. Click one, click a value marked Measure, and type what the tape or laser reads.` | Shown | Getting-started step text (`how`) | VIF; Cost impact; V6 cuts (35 words) |
| PA:1566 | `finding` / `findings`; `to verify in the field` | Shown | the Clashes switch's counts (model window panel) | `clash` / `clashes`; `VIF` |
| PA:4748 | `Next: Verify in field · 9 of 10` (and `"Verify in field"` at PA:4748 call) | Code (a unit test expects it) | | follow the table |
| PA:477, 4729, 4738 | "question to verify", "nothing to verify" | Code (comments, a test message) | | |
| BR:301 | `Wrote {shown}, beside the job: nothing is to verify in the field, so it has its headings and no rows.` | Shown (message after exporting the field sheet) | `Exported ...` (V1/V6) | VIF; rule 3 |
| BR:301 | `Wrote {shown}, beside the job: {n} to verify in the field, the most dollars first, each with where it is, what to do, a box to tick and a blank for what was found. Print it, take it to the job, and type what was measured back in here.` | Shown | same | `Exported ...` ; 47 words |
| BR:318 | `the lines, the budget and what is to verify, with no overhead, profit or price` | Shown (PM report message) | | VIF; Line item |
| BR:293-294 | "What is to verify in the field, as a sheet to print ... dollars riding" | Code (comments) | | |
| MO:55, 225 | "What is to verify in the field", "the dollars riding on each" | Code (comments on `Tab::Verify`) | | |
| S:188 | `Count of In the same space: 3  ·  3 to verify in the field` | Code (comment about the map name) | | |
| S:233, 744, 745 | see A2 and A6 | Shown | the tab, the title, the `Riding on it` column | `VIF list`, `Cost impact` |

(Abbreviation BR = `crates/app/src/bring.rs`.) Words of the same family that live outside the window crate (model, files, CLI) are not in this table; they are V5's (D, below): `W:vif.rs:511,512`, `W:fieldsheet.rs:344-350,484`, `W:export.rs:634,637,638,661` (a workbook's sheet named `Verify in field`, a column `Riding on it`, written into a file: rule 8), `crates/cli/src/look.rs:16-23,34,45,94`, `crates/cli/src/tables_cmd.rs:182`, `crates/files/src/write.rs:117,150,260,270,288`.

## C. Who reads these words: tests and demonstrations

Counts are lines containing the word. Files under `crates/app/src` are shown with a count that includes the source itself; the other groups are tests and demonstrations. "window" means the file drives the window through the map (`w.sh`, `found sheet`, `sheet "..."`); the others read the command line or the model, so the same word there is V5's, not V4's. A count is not a promise that the demonstration reads the window's word: it is the number of lines to look at.

Totals over the changed estimate-window words (patterns below): **100 files** (38 in `crates/*/tests`, 56 `demos/*.sh`, 6 `demos/*.md`); of the scripts, **18 are window demonstrations (`*w.sh`)**.
The ones that read the estimate window's own words (tab, table title, column, map name):

| word in the window (VOCABULARY word) | files that read it (count) |
|---|---|
| `Verify in field` (tab; `VIF list`) | window: `demos/fieldw.sh` 2 (`sheet "Verify in field"` at fieldw.sh:52,74), `demos/moneyw.sh` 1 (moneyw.sh:67), `demos/twoplansw.sh` 1; also `demos/vif.sh` 4, `demos/hidden.sh` 4, `demos/partwork.sh` 1, `demos/export.sh` 1, `demos/filesw.md` 1, `demos/estimatew.md` 1, `crates/world/tests/export.rs` 1 (the workbook's tab, rule 8); app/src: `sheet.rs` 3, `panels.rs` 2, `clusters.rs` 2 |
| `Verify {name}` (map name of a verify row; not shown) | `demos/fieldw.sh` (fieldw.sh:53), `demos/moneyw.sh` (moneyw.sh:68) |
| `to verify` (`VIF`) | `demos/fieldw.sh` 4, `demos/moneyw.sh` 2, `demos/twoplansw.sh` 1, `demos/quietw.sh` 1, `demos/quietw.md` 1, `demos/clashw.sh` 1, `demos/estimatew.md` 1; command-line and model: `demos/ifc-runs.sh` 2, `demos/field.sh` 2, `demos/field-sheet.sh` 2, `demos/export.sh` 2, `demos/clash.sh` 2, `demos/bcf.sh` 2, `demos/vif.sh` 1, `demos/structure.sh` 1, `demos/model.sh` 1; tests `crates/world/tests/vif.rs` 3, `crates/cli/tests/call234m.rs` 2, `crates/cli/tests/call228m.rs` 2, `crates/world/tests/export.rs` 1, `crates/ifc/tests/call228m.rs` 1, `crates/cli/tests/call168.rs` 1; app/src: `sheet.rs` 5, `panels.rs` 5, `clusters.rs` 4, `bring.rs` 3, `model.rs` 1 |
| `riding`, `Riding on it` (`Cost impact`) | window: `demos/quietw.sh` 10, `demos/quietw.md` 2, `demos/moneyw.sh` 2, `demos/fieldw.sh` 2, `demos/partwork.sh` 1; command-line: `demos/pricelist.sh` 6, `demos/planwalls.sh` 5, `demos/vif.sh` 4, `demos/carries.sh` 4, `demos/hidden.sh` 3; tests: `crates/world/tests/vif.rs` 13, `call207m.rs` 9, `call191.rs` 2, `call234m.rs` 1, `call180.rs` 1, `call167.rs` 1 (`vif.rs` also has `Riding on it`, 1); app/src: `sheet.rs` 6, `clusters.rs` 3, `panels.rs` 1, `model.rs` 1, `bring.rs` 1 |
| `Layouts` tab and its buttons (`Alternates`; `Compare`; `Remove`) | window: `demos/layoutsw.sh` 24 (also 25 lines with the window-only patterns: it reads the map names `Layouts heading \| ...` and `Layouts row \| ...` at layoutsw.sh:203-210, and clicks `Keep this as another layout`, `Set beside another layout`, `Open another layout`, `Take it away`), `demos/twoplansw.sh` 1, `demos/estimatew.md` 1; app/src: `sheet.rs` 17, `tools.rs` 14, `model.rs` 4, `clusters.rs` 1 (`tools.rs` writes the messages for these buttons) |
| `Building` tab (`Takeoff`) | window: `demos/fixes209w.sh` 2 (fixes209w.sh:134,183), `demos/fixes197w.sh` 1 (fixes197w.sh:92), `demos/twoplansw.sh` 1, `demos/estimatew.md` 1; `demos/house.sh` 1 (house.sh:73, a command-line script that names the tab in a comment); app/src: `panels.rs` 2, `sheet.rs` 1 |
| `In the same space` table title (`Hard`) | window: `demos/clashw.sh` 3, `demos/tradesw.sh` 2 (it reads the map name `Count of In the same space: n` at tradesw.sh:190,407), `demos/turnw.sh` 4, `demos/tools-feel.sh` 3, `demos/fieldw.sh` 2, `demos/saidw.sh` 1, `demos/saidw.md` 1, `demos/carryw.sh` 1; command-line: `demos/clash.sh` 10, `demos/bcf.sh` 6, `demos/vif.sh` 5, `demos/sweep-money.sh` 4, `demos/ifc-runs.sh` 4, `demos/field.sh` 3, `demos/model.sh` 2, `demos/found.sh` 2, `demos/connections.sh` 2, and 9 more at 1; tests: `crates/world/tests/call219m.rs` 3, `crates/cli/tests/call228m.rs` 3, `crates/ifc/tests/call210.rs` 2, and 3 more at 1; app/src: `scene.rs` 9, `sheet.rs` 5, `theme.rs` 1, `model.rs` 1, `main.rs` 1 |
| `Set against`, `Set into it by`, `In each other by` (`Clearance`) | `demos/sweep-money.sh` 4, `demos/bcf.sh` 2, `demos/tradesw.sh` 1, `demos/saidw.sh` 1, `demos/ifc-runs.sh` 1, `demos/devices.sh` 1; app/src: `sheet.rs` 2 |
| `finding` / `findings` (`clash`) | `crates/ifc/tests/call228m.rs` 8, `demos/bcf.sh` 7, `demos/field.sh` 4, `demos/vif.sh` 3, `demos/fieldw.sh` 3, `demos/field-sheet.sh` 3, `crates/world/tests/call234m.rs` 3, `crates/cli/tests/call228m.rs` 3, and 23 more files at 1 or 2 (incl. `demos/sheetsw.md`, `demos/waysw.sh`, `demos/trimw.sh`, `demos/toolsw.sh`, `demos/tracew.sh`, `demos/quietw.md`); app/src: `panels.rs` 4, `sheet.rs` 3, `scene.rs` 1, `main.rs` 1. (Many of these are the model's or the command line's word, V5.) |
| `left out` / `Left out` (`Excluded`) | window: `demos/layoutsw.sh` 4, `demos/tradesw.sh` 3, `demos/scanw.sh` 3, `demos/vocab1w.md` 1, `demos/quietw.md` 1, `demos/filesw.md` 1; command-line and tests: about 45 more files (`demos/planwalls.sh` 8, `demos/findwalls.sh` 6, `crates/ifc/tests/whole.rs` 5, ...), mostly the model's and the command line's own word (V5); app/src: `sheet.rs` 3, `panels.rs` 3, `tools.rs` 2, `theme.rs` 2, `second.rs` 1, `scene.rs` 1, `model.rs` 1, `clusters.rs` 1 |
| `no lines` (`None`) | `demos/plan.sh` 3, `demos/planwalls.sh` 2, `demos/hidden.sh` 1, `crates/world/tests/call207m.rs` 1, `crates/plans/tests/tiff.rs` 1, `crates/plans/tests/plans.rs` 1; app/src: `sheet.rs` 7, `panels.rs` 1, `bring.rs` 1 |
| `values known` | app/src: `panels.rs` 1 (the chip); no demonstration or test contains the words |
| `Priced by`, `Comes to` (`Quantity`, `Total`) | `demos/quantityw.sh` 2 (priced by), `demos/moneyw.sh` 1, `demos/found.sh` 1, `crates/world/tests/world_later.rs` 2, `crates/world/tests/call175.rs` 1; app/src: `panels.rs` 4, `sheet.rs` 1 (+1 `Comes to`) |
| `Cost lines` (`Line items`) | `crates/world/tests/world_clashes.rs` 1; app/src: `panels.rs` 7, `sheet.rs` 1 |
| `Sub, general` | app/src: `sheet.rs` 2; none in tests or demonstrations |
| `rests on something assumed` | `demos/d4.sh` 2, `demos/d5.sh` 1 (command line: `crates/cli/src/money.rs:218,455`); app/src: `sheet.rs` 2 |
| `Suppliers, side by side`, `Column totals`, `Like for like`, `Allowance against detail`, `The recap`, `The sheet`, `By division`, `Open items` (title words) | no test or demonstration contains `Suppliers, side by side`, `Column totals` or `Like for like`; the others were not searched exhaustively (Window demonstrations that click by name use `Overhead percent`, `Production rate of`, `Unit cost of`, `Stretch-out of`, `Labor of`, `Quantity of`, `Division of`; those map names are not words VOCABULARY changes) |
| Tab-name `sheet "X"` calls, every tab | `sheet "Estimate"` is in 12 window demonstrations (`bringw.sh`, `cabinetsw.sh`, `d5w.sh`, `fieldw.sh`, `fixes197w.sh` x3, `fixes209w.sh`, `foundw.sh`, `gablew.sh`, `moneyw.sh`, `quantityw.sh`, `saidw.sh`, `shinglew.sh`); `sheet "Clashes"` in `clashw.sh`, `fieldw.sh`, `saidw.sh` x2, `tradesw.sh`; `sheet "Budget"` in `d4w.sh`. These tab names do not change. |
| Tests inside `crates/app/src` | `sheet.rs` tests (S:1741-1771) hold the tab names in a comment (S:1745) and numbers, not words; `panels.rs:4748` asserts `Next: Verify in field · 9 of 10` (a test for `clusters::next_said`) |

Patterns used: `Verify in field|to verify|[Rr]iding|Layouts|another layout|Beside this one|"Building"|Building [0-9]|In the same space|in the same space|Set against|Set into it by|In each other by|\bfindings?\b|[Ll]eft out|no lines|values known|Comes to|Priced by|Cost lines|Sub, general|rests on something assumed`, searched over `crates/*/tests`, `crates/app/src`, `demos/*.sh`, `demos/*.md`, `tools`.

## D. Words that come from the model or a helper, not written by sheet.rs

These are V5's (the model's words) or are shared helpers; V4 must not change them by accident. Where a helper is in the window's crate (`theme.rs`, `panels.rs`, `model.rs`) it is named separately.

In the world crate (V5):

| function | file:line | words it gives (that the estimate window shows) | used at |
|---|---|---|---|
| `view::so_many(n, one)` | W/view.rs:749 | `{n} line(s)`, `{n} item(s)`, `{n} thing(s)`, `{n} allowance(s)`, `{n} door(s)`, `{n} window(s)` | S:470,734,1054,1063,1180,1212,1222 |
| `Kind::so_many`, `Kind::said` | W/components.rs:157, 144 | `3 eaves`, `2 pieces of equipment`, `1 room line`, `assembly`, `pitch break` | S:594,995,1626 |
| `view::twice_said` | W/view.rs:864 | `counted twice: {roof} is priced whole, and {planes} priced on their own as well: what both carry (its sheathing, its shingles) is in the price twice; take one of the two off` | S:1117 |
| `view::board_twice_said` | W/view.rs:1150 | `counted twice: {room}'s walls are priced by its wall area, and {walls} board of their own: the board on those walls is in the price twice; take one of the two off` | S:1117 |
| `view::not_priced_said` | W/view.rs:875 | `nothing is priced on {n} thing(s) that could be ({kinds}): it is / they are in no line and no total above` | S:1127 |
| `Pricing::allowances_alone_said` | W/view.rs:919 | `{n} thing(s) priced by an allowance and no cost line ({$}): it is / they are carried in the job cost and the price as ..., and noted as such, until ... given cost lines` | S:1136 |
| `ClassTotal::hours_unpriced_said` | W/view.rs:1227 | `{h} hr more on {n} line(s) with no price` | S:1036,1046 |
| `SheetLine::rate_said` | W/view.rs:1197 | `{x} {unit}` (the rate) | S:1357 |
| `ItemTotal::no_one_price_said` | W/view.rs:1296 | `no price`, `{n} of {m} priced`, `prices vary` | S:1254 |
| `ItemTotal::quantity_said` | W/view.rs:1309 | the figure only | S:1245-1250 |
| `OptionFigure::said`, `OptionRow::difference_said` | W/view.rs:1593, 1613 | `none`, `no figure`, `{n} lines`, `same`, `not worked`, `+{n} line(s)` | S:935,938 |
| `view::options` row labels | W/view.rs:1687-1730 (pushes at about 1696, 1698, 1700, 1702, 1705, 1710-1717) | `job cost`, `all rooms`, `left out of the job cost`, `{n} {division title}`, room names | S:940 (bold test `"job cost" \| "all rooms"`) |
| `view::percent_not_entered` | W/view.rs:1379 | no words (a test of whether a percentage was entered) | S:973, 1077 |
| `view::pitch_said` | W/view.rs:478 | `6:12` | S:337 etc. |
| `Derived.note` (`d.note`, `l.amount.note`, `l.quantity.note`) | W/derive.rs, W/lines.rs (many places) | free sentences under figures: the reasons a figure is missing or assumed | S:1114, 1432, 1441, 1580 |
| `Division::title` | W/components.rs:621 | the sixteen titles (`General Requirements` ... `Electrical`) | S:1175, 1228, 1278 |
| `Class::title` | W/components.rs:705 | `Material`, `Labor`, `Fabrication`, `Supervision`, `Subcontract`, `General conditions` | S:1049-1050, 1315 |
| `FittingKind::title` | W/components.rs:~682 (`impl FittingKind`) | `Bend`, `Tee`, `Cross`, `Transition`, `Coupling` | S:1685 |
| `Question::what`, `Question::where_said`, `Question::to_do`, `to_do_word` | W/vif.rs:477, 493, 506, 461 | the VIF row's text; to-do sentences (`One passes through the other: a hole to cut. Where is still to verify.`, `Set against the other, not in its way. Where it stands is still to verify.`, `In the same space{by}. Measure either one.`, `Measure ...; check ...`, `its assembly`, `whether it is bearing`, `what is in the wall`, `where it is`) | S:766-770 |
| `clash::NEVER_TESTED` | W/building/clash.rs:92-97 | four sentences, 26, 17, 17 and 5 words (`walls and floors are not tested ...`, `a joint is not a clash ...`, `a door or a window is a hole in its wall ...`, `the roof's planes are not tested`) | S:720 |
| `Clashes::in_the_same_space`, `set_against`, `hole_rows`, `laid_in` | W/building/clash.rs:164-178 | no words (names of the sets; the function name `in_the_same_space` is an identifier) | S:663-665 |
| `SetDown::said` | W/building/takeoffs.rs:387 (strings at 389, 391, 396, 401) | `Nothing is set down on this level.`, `{kind}: {names}`, `{kinds} {is/are} set down and not priced.`, `{kinds} cannot be drawn: its size is not known.` | S:605 |
| `Vif` fields `riding`, `riding_lines`, `riding_unpriced`, `clashes_not_tested` | W/vif.rs:80-92 | identifiers (the words are made at S:739-743, 781) | S:738-743 |
| price-list names, `est.suppliers`, `l.element`, `l.description`, `l.material` | job data | the job's own words | S:1482, 1255, 1303 |

In the window crate (shared helpers; not sheet.rs, not the model):

| function | file:line | words | used at |
|---|---|---|---|
| `theme::kind_name` | TH:157-195 | `Eave`, `Rake`, `Ridge`, `Hip`, `Valley`, `Pitch change`, `Headwall`, `Roof plane`, `Low-slope area`, `Parapet`, `Roof`, `Job`, `Condition`, `Level`, `Wall`, `Door`, `Window`, `Floor`, `Footing`, `Beam`, `Post`, `Pad footing`, `System`, `Duct`, `Pipe`, `Conduit`, `Cable`, `Equipment`, `Fixture`, `Furnishing`, `Type`, `Fitting`, `Room`, `Room line` (VOCABULARY: `Room divider`), `Material`, `Drawing`, `Estimate` | S:342, 428, 452, 696, 766, 1667, 1698 |
| `theme::kinds_name` | TH:~200-239 | the plurals (`Room lines`, `Pieces of equipment`) | via `clash_pair` |
| `theme::clash_pair` | TH:244 | `{kind a} and {kind b}` or `two {kinds}` (row sub-line of the clash table) | S:649 |
| `theme::discipline_name` | TH:835 | `Architectural`, `Mechanical`, `Electrical`, `Plumbing` | S:244, 1638 |
| `theme::trade`, `panels::places` | TH:803, PA:222 | `6:12` for a pitch; `{n} corners`; compass words | S:767 |
| `theme::capital`, `theme::spoken` | TH:931, 307 | case only; names of things (`spoken`) | S:399, 1561 |
| `panels::tally_chips` | PA:122-130 | `{n} values known`, `{n} assumed`, `{n} unknown` | SE:897-ish (title card) |
| `panels::bar_message` | PA:351 | the foot message | S:308 |
| `panels::amount`, `panels::total` | PA:133, 155 | `unknown` (PA:139), `none` (PA:157), `no total, {k} of {n} missing` (PA:160) | many |
| `Snapshot::notes` (the `Open items` table) | MO:1088, 1138, 1153, 1159, 1163 | `{name}: its planes could not be worked out`, `{name}: worked out, with a note`, `{name}: {n} figures are not worked out`, `{name} ({path}) is not drawn`, `{... , and {n} more for the same reason}`, `Scan {n}, cut {h} above the floor: {status}`, `{thing}, taken from {file}, page {n}: {status}` | S:355-366 |

## E. J56: does the model say what the Price rests on by certainty?

**Partly.** The model carries a count of dollars on Assumed and the window shows it on the Job cost row and on each cost-type row, but not on the Price row, not per division, and not as a count of lines; Unknown is carried only as lines "left out" (no dollars).

- `W/view.rs:668-680` `MoneyTotal { value, status (worst), members, assumed: "How many dollars of it are from elements whose figure is Assumed", left_out }`; filled at `view.rs:934` (`money_total`) and `view.rs:1370` (`total_of`).
- Shown in the window as `${x} of it rests on something assumed` at S:1029 (the `rests` closure) for each cost-type row and the Job cost row (S:1070), and at S:1592 on the Budget tab's Allowances and Detail rows. The Price, Overhead and Profit rows pass `String::new()` (S:1076).
- Printed by the command line (`plumbline estimate`) at `crates/cli/src/money.rs:454-455`: `{blank, 22 spaces}{$}   of it rests on something assumed`, and at money.rs:217-218 `of which {$} rests on something assumed` (in `plumbline money`/`pricing`, the allowance/detail lines).
- Counts of values by certainty (not dollars): `view::tally` W/view.rs:337 gives `(known, assumed, unknown)`; shown as chips at PA:123-128 (`{n} values known`, `{n} assumed`, `{n} unknown`) and printed at `crates/cli/src/show.rs:25` as `{known} Known, {assumed} Assumed, {unknown} Unknown`.
- Nearest thing for dollars on Unknown: `Vif.riding` (`vif.rs:80`, "the dollars riding on the questions, each line counted once") with `riding_status`, `riding_lines`, `riding_unpriced`: that is the VIF list's total (`{$} riding` S:739). `fieldsheet.rs:350` says `(it rests on something not yet measured)` beside it when `riding_status` is not Known.
- Lines with no figure are in `job_cost.left_out` and named at S:1148-1154; their dollars are not known, so none are said.

## F. Words in the estimate window with no VOCABULARY row that read as software or machine

(Listed, not replaced.)

- `values` in `{n} values known` PA:123 (J55: "a software word"; the figures of the tally are every `Row` of the model).
- `Kind` as a column heading S:440; and `kind_name` words used as that column's cells (`Condition`, `System`, `Type`, `Job`, `Prior` -> `Estimate`) TH:157-195 (`Condition` and `Type` are model terms; `Condition` is "assembly" in `Kind::said` W:components.rs:150).
- `Open items` S:355 and `Open items` rows built in MO:1088-1163: `its planes could not be worked out`, `is not drawn`, `{n} figures are not worked out`.
- `not worked out` S:651; `not worked` W:view.rs:1614 (`difference_said`); `not set` S:1078, 1345; `not said` S:330; `nothing` S:1558; `no figure` (many; VOCABULARY's rule 5 replaces it by Unknown; "figure" itself is a builder's word).
- `Flags:` S:901 (`Flags: ~ Assumed ? Unknown (no mark) Known. A figure a layout has none of reads none; one with no value reads no figure ...`); `~` and `?` as marks are the program's own.
- `Layout title` S:820 and `layout` as a noun for a second version (Alternate is the word; the table covers the noun).
- `Face, one side`, `Net, one side` S:480 (a drafting term but the phrase is the program's); `To wall centers`, `Inside the walls` S:550.
- `Generic` S:1482 (the column of unquoted prices); `Detail` S:1542, 1605 and `Like for like` S:1609, 1619 (a software comparison term; `Detail` is the word of "allowance against detail", which VOCABULARY's "A sum carried before detail" row uses once).
- `Division of {} on {}`, `Production rate of {}`, `Unit cost of {}`, `Quantity of {}`, `Labor of {}`, `Stretch-out of {}`, `{name} percent` S:1095, 1336-1409 (map names a person does not see, but a screen reader and every script does).
- `Count of {title}: {count}` S:189, `Layouts heading |`, `Layouts row |` S:904, 937 (map names with a `|` delimiter: not shown).
- `to verify`, `rides` ("nothing priced rides on these yet" S:740), `riding` (retired by the table, listed above).
- `places` in `{n} places` S:1245 (the number of places an item is in; collides with `Place`/`placed`).
- `switched labor`, `switch labor` S:1372, 1375 (`doc.edit("switched labor")` is the undo label; `switch labor` the refusal's verb): a person sees them in the foot.
- `PRICE` (upper case) SE:897 and upper-cased table heads (`label.to_uppercase()`, S:92, 1468) read as a machine's screen; no row says case.
