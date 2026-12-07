# Survey before the wording pass (W1), 2026-12-07

Read from source only (`crates/app/src/*.rs`, `crates/world/src/view.rs`). Nothing run.
"(mine)" in a last column is the surveyor's suggestion; the lead decides every word.
Sample-house figures are those the seats read in `research/seats-manual-1207.md`.

## 1. Counts with no noun

| # | Where (file:line, function) | As a person sees it | What it counts (from the code) | What is so in the job |
|---|---|---|---|---|
| 1.1 | `panels.rs:122` `tally_chips` (model window's bar via `clusters.rs:416`, second window bar `second.rs:891`) | chips "3,575 known" "140 assumed" "255 unknown" (the seats read it as one "3,575 known / 140 assumed / 255 unknown"); in the model window's cluster the same three read "N Known, N Assumed, N Unknown" as a key (`clusters.rs:417`) | `view::tally` (`world/src/view.rs:337`): every VALUE ROW (a labelled figure in a thing's panel: a size, a pitch, a maker) of every element, by its status. Not lines, not things, not dimensions of the drawing. `Tallies` (view.rs:353) splits building from tool chest but `snap.tally` (`model.rs:882`) is the old whole count, chest included. | the number is large because one wall carries a dozen rows; it will never equal the estimate's line count (432 in the sample) |
| 1.2 | `sheet.rs:244`/`268` tab "Estimate 432" | tab name + faint number | `estimate.lines.len() + allowance_on.len()`: cost lines plus things carried as allowances | lines |
| 1.3 | `sheet.rs:233` tab "Budget N" | same | `pricing.elements.len()`: things that have an allowance or a cost line | things |
| 1.4 | `sheet.rs:234` tab "Verify in field 85" | same | `verify.questions.len()`: questions | questions (the model window says "85 to verify") |
| 1.5 | `sheet.rs:239` tab "Clashes 11" | same | `clashes.in_the_same_space().len()` (same count as the Layers row 1.12) | clashes in the same space; holes to cut (listed apart) and "set against" are NOT in it |
| 1.6 | `sheet.rs:240` tab "Layouts N" | same | `doc.beside.len()`: layouts kept beside this job | layouts; always offered, even at 0 |
| 1.7 | `sheet.rs:243` tab "Building 59" | same | walls + floors + rooms (`model.rs:1012`) + things set down on storeys (`storey.set_down`) | things of the building; a run or a pipe is not in it |
| 1.8 | `sheet.rs:244` tab "Roof 4" | same | `snap.planes.len()`: ROOF PLANES. (The seat note S7 guessed "lines"; the code says planes. The roofer reading "four planes" is right.) | planes |
| 1.9 | `sheet.rs:246` tabs "Mechanical 51", "Electrical 25", "Plumbing 94" | same | `snap.counts` (`model.rs:1005`): drawn pieces of that discipline: runs, fittings and placed things together (a duct run, a fitting and a diffuser each one) | pieces, not feet and not fixtures |
| 1.10 | `panels.rs:3473` "Shape block 1/2/3" rows | bare 1 2 3 in the shape list | the number of the block of a shape (an index, not a count) | see table 3, "blocks" |
| 1.11 | `clusters.rs:819` `layers_said` "Layers: 1 off" | chip over the model | `layers_state` rows (`panels.rs:1317`) that are switched off: counts SWITCHES, only of layers this job has (Ground, Finishes, Trim, Existing, Demolition, Framing, Roof, the four disciplines). `see through`/`Sizes`/`Known, Assumed, Unknown` are not in it. | a layer is off; which one is not said past two names (the comment at `clusters.rs:806` says "by name (up to two) or by count" but the code only counts) |
| 1.12 | `panels.rs:1395` Layers rows: faint number after the name ("Finishes 12", "Trim 8", "Existing 6", "Demolition 3", "Framing 40", "Roof 4", "Mechanical 51", "Clashes 11") | faint number, no noun | Finishes: walls with cladding/wainscot/barrier + base pieces (`panels.rs:1322`); Trim: trim pieces; Existing/Demolition: things so marked (`standing`, `coming_down`); Framing: walls framed + frames + beams + posts; Roof: planes; disciplines: drawn pieces (as 1.9); Clashes: `in_the_same_space` | six different units under one faint column |
| 1.13 | `sheet.rs:355` table "Open items N" | head count | `snap.notes.len()`: values not yet Known with what each rests on | notes |
| 1.14 | `sheet.rs:372` table "Planes N" | head count | planes | planes |
| 1.15 | `sheet.rs:439` Roof tab's lines table (title from the kinds) + `snap.lines.len()` | bare number | `snap.lines`: runs/lines of the roof edge kinds (ridge, eave, ...) | lines of drawn edge (LF), not cost lines |
| 1.16 | `sheet.rs:636` Clashes tables "In the same space 11 · 3 findings · 8 to verify in the field" | the first number bare, the others with nouns | `rows.len()`: clashes in that list | clashes; the same number is said "11" in two places and "12" in two others (seats S45) because the lists count differently |
| 1.17 | `sheet.rs:679` "Through a wall or a floor: holes to cut  66  ·  3 to verify in the field" | bare 66 | holes (clashes of things through a wall or floor) | holes |
| 1.18 | `sheet.rs:744` "Verify in field 85  ·  $17,060.62 riding  ·  N lines of the estimate, each counted once" | bare 85 | `list.questions.len()` | questions |
| 1.19 | `sheet.rs:1646` the Roof tab's table, a column of bare small numbers beside "On the tape" | bare 1/2/3 | `line.length.members`: how many measured pieces were added into the length | pieces measured |
| 1.20 | `panels.rs:3773` recap in a thing's panel "Allowances 2   $x" | bare 2 | `est.allowance_on.len()` | things carried as allowances |
| 1.21 | `panels.rs:1510` (Layers, Known/Assumed/Unknown open) | "12 drawn from what is known" | drawn pieces + planes by their worst status | has a noun ("drawn"), listed as the one count that says what it counts |
| 1.22 | Next chip "Next: Verify in field · 9 of 10" | (decided, call 281: add "done") | steps done of ten | -- |

Rows in table 1: 22.

Seats (rows of this table):
- Builder: reads every faint number as dollars-or-lines; 1.1 reads as if it were the lines of the estimate and does not add to 432; 1.9/1.12 "Mechanical 51" reads as lines. Only 1.2 and 1.4 are what he guesses.
- Trade: roofer reads "Roof 4" as four squares (it is four planes: he is nearly right, and one plane is one hip or one slope, not a square); electrician reads "Electrical 25" as 25 devices (it counts runs and fittings with devices); framer reads "Framing 40" as studs or members (it is walls framed + frames + beams + posts); mason "Finishes 12" as courses or SF (it is walls dressed + base).
- Builder's words (mine, column omitted from table for space): "432 lines", "85 questions", "4 planes", "51 pieces", "12 walls dressed".


## 2. "none", "no figure" and their neighbours

The code keeps three different facts under two words. Read in the code
(`world/src/view.rs`, `Estimate`, `MoneyTotal`, `Sum`, `percent_of`):
- **"none"** = a total over NOTHING: `value` is None and there is no member and
  nothing left out. It is not $0.00 (view.rs:671 says so). It is also used as the
  word for "the thing has no such figure at all".
- **"no figure"** = there IS work, and a figure could not be worked: a line with no
  price or no quantity, or a percentage never entered.
- **"none entered"** = `sheet::dollars(None)`: the markup row does not exist (`sheet.rs:956`).
- **"unknown"** = a value row with no number (`panels::amount`, stat cards).

| # | Where | Example as seen | What is so in the job when it shows | Is it zero / not priced / not known / not asked |
|---|---|---|---|---|
| 2.1 | `sheet.rs:1031` recap row of a cost type ("Labor", "Fabrication") | "Labor  none", "Fabrication  none" | `view.rs:1440`: no line that is switched on carries that cost type, and none of that type is left out. (A line switched OFF is out of every total, `view.rs:1437`, so a type whose only lines are off also reads none.) In the sample: the 432 lines are Material, Supervision and Subcontract; no line is Labor or Fabrication. | NOT ASKED: nothing is classed so; not zero, not left out. Labor in this job rides inside the Subcontract lines or was not taken off: the code cannot say which. |
| 2.2 | `sheet.rs:1034` same row | "3 lines to price   no figure" | lines of that type exist and none has a price or quantity (`left_out` not empty) | NOT PRICED |
| 2.3 | `sheet.rs:1050` recap "Job cost" | "no line with a cost type comes to a figure   none" | no classed line has a figure and no allowance | NOT PRICED / nothing classed |
| 2.4 | `sheet.rs:1045` recap "Allowances" | "2 things, none with a figure   no figure" | things carry an allowance row with no number | NOT KNOWN (allowance has no figure) |
| 2.5 | `sheet.rs:1153-1167` "By division" rows | "none" (no work) or "no figure" (work, nothing priced, with "N lines to price") | `none`: division has no member and nothing left out; `no figure`: has left-out lines | none = NOT ASKED (no work in the division); no figure = NOT PRICED. The only place the two are told apart by a comment, not by words |
| 2.6 | `sheet.rs:1177`, `:1189`, `:1259` "In no division", "Allowances" in By division | "no figure" | lines/allowances with no figure | NOT PRICED |
| 2.7 | `sheet.rs:956` `dollars()` used by the recap rows Overhead and Profit, by the model window's Price (`clusters.rs:403`), the price card (`panels.rs:3745`) and the second window's price (`second.rs`) | "Price  no figure", "Overhead  no figure", "none entered" | `view.rs:1490-1508`: price is refused when (a) there is no job cost, OR (b) overhead has never been entered, OR (c) profit has never been entered ("overhead has not been entered; enter a percentage, 0 if there is none"). A job with a job cost of $393,981 and no percentages entered reads **Price no figure** while the house's panels show Cost $432. | NOT ASKED. The program wants "0" typed; it is not zero and it is not unknown. The word "no figure" does not say that the person has an empty box to fill. This is the likeliest meaning of seats S86 and S100 ("Price no figure ... yet the wall panel says Cost $432.00") |
| 2.8 | `clusters.rs:403` price chip when `priced` is false | "nothing priced yet" | estimate has no lines and no allowances | NOT PRICED (nothing taken off) |
| 2.9 | `sheet.rs:1397` a cost line's amount | "no figure" (red) | line's amount None: price or quantity missing | NOT PRICED / quantity unknown (the line's note says which; the cell does not) |
| 2.10 | `sheet.rs:1447`, `:1485`, `:1571` column totals "MATERIAL / LABOR / SUB, GENERAL", supplier totals, "The job" table totals | "none" | `total.value` None: nothing in that column (1447, 1571) or nothing a supplier priced (1485; its sub-line reads "no quote" per line at `sheet.rs:1474`) | NOT ASKED / NOT QUOTED. `none` on a supplier column means no figure, not $0 |
| 2.11 | `sheet.rs:320-323` Roof tab cards (Surface, Eaves, ...) | "none  (the roof has no planes)" in red, "no figure  (too small to say in SQ ...)", "no total  (3 of 4 have no figure)" | planes zero; or sum has no member; or members lacking figures | none = NOT ASKED (no planes, drawn in red as Unknown); no figure = NOT KNOWN; no total = a sum that leaves members out. Three phrases for the same family of fact |
| 2.12 | `panels.rs:157` `total()` | "none" / "no total, 2 of 5 missing" | `Sum` with 0 members / with missing members | NOT ASKED / NOT KNOWN. Used by Job panel, systems list (`:1663`) and the on-the-tape column |
| 2.13 | `panels.rs:3819` Roof stat on the Job panel | "none" (Known ink); `panels.rs:3872` system "Runs none" (Known ink); `panels.rs:3988` a wall's/roof's "Pitch none" (Known ink) | zero members / no pitch row | Known that there is none (the code draws it as Known). Whereas the same word on `sheet.rs:320` is drawn Unknown (red). Same word, opposite certainty |
| 2.14 | `panels.rs:3753`, `:3763`, `:4006`; model.rs:1099 | thing's "Cost  no figure" / "Allowance  no figure"; "{label} of {thing} has no figure" (message) | the thing has an allowance or cost lines and none comes to a figure | NOT PRICED (a cost line without a price or without a quantity) |
| 2.15 | `panels.rs:4047` the header over a thing's cost lines (call 264, L9) | "3 lines, none" / "3 lines, none with an allowance" | the lines exist; the sum has no figure | NOT PRICED |
| 2.16 | `tools.rs:1957` message after Remove line (now "Took ... off ..." in the old words) | "Took "x" off wall 3: with no figure on it. Undo puts it back." | line had no amount | NOT PRICED. (The message still says "off"/"took off"; call 281's Remove line is not in the message.) |
| 2.17 | `sheet.rs:943` layouts rows ("none", "no figure"; the `difference` words "same", "not worked") | per-layout figures | a layout lacks the row / has a row without a value | none = NOT ASKED in that layout; no figure = NOT KNOWN |
| 2.18 | `panels.rs:139,3976,3992` value rows and stat cards | "unknown" | row has no number | NOT KNOWN (this word is the Unknown status; it is the program's own, and right) |
| 2.19 | `sheet.rs:469` storey head | "height unknown" | no elevation | NOT KNOWN |

Rows in table 2: 19.

Seats:
- Builder: reads "none" as zero dollars and "no figure" as an error; he cannot tell
  from the words that 2.1 ("Labor none") may mean "labor is in the subcontracts"
  and that 2.7 ("Price no figure") means "type 0 or a percentage into Overhead and Profit".
- Trade (plumber/electrician): "Labor none" on a house he knows has wiring reads as the labor of his trade being left out of the price; the code does not know if it is.  The roofer reads "Pitch none" on a plane as a flat roof (it is Known-ink "none": the pitch row is missing, and the plane is not necessarily flat).
- (mine) candidate words: "no lines" / "not entered" / "not priced yet" / "no quote" in place of the single "none"/"no figure".

## 3. The named words

| # | Word | Where made (file:line, function) | As a person sees it | What he has just done / what is so |
|---|---|---|---|---|
| 3.1 | "Opened." | `main.rs:208`, job start (`load`-time message built where the job is opened) | grey strip at the bottom left: "Opened." (or "Opened. Figures in the file did not match its geometry for X and were worked out again." `main.rs:209`) | He opened a saved job file (command line or the program started on a file). It is the only message given for it, so it names no job and no count. The 3 sibling messages in the same `if` chain: "Took the recovered work. It is not saved yet: Save keeps it.", "A new job, not yet saved. Next, at the top left, says where to start." |
| 3.2 | "Tool put down." | `main.rs:1037`, Esc with a tool in hand and nothing picked | "Tool put down." | He pressed Esc with Wall, Door, Run or another drawing tool in hand and nothing started. A tool is a thing he holds; "put down" is a word for the hand, and a carpenter hears "set down" as placing something in the house. Sibling at `main.rs:1040`: "Let go. Click a new start, or Esc again to put the tool down." (a start was picked) |
| 3.3 | "{item} put down." | `panels.rs:1740`, clicking an item in the tool chest that is already in hand | "Base cabinet put down." | He clicked the item he was holding: it is no longer in hand. Nothing was placed or set down in the house. The same word "put down" so says two things: stop holding (3.2, this) and the program's other use of "set down" for a thing placed on a level (`set_down`, tab Building) |
| 3.4 | "On an end" (and the six others) | `world/src/editing/snap.rs:69` `SnapKind::name`, shown by `panels.rs:4291` `write_pointer` | pointer readout "E 0' 1 1/8"  N 0' 0 3/8"  On an end" | He has a drawing tool in hand and the pointer is within reach of a thing the next click would catch. The seven words: On an end, On a middle, Where two cross, On a center, Square to it, On a line, On the angle; Free says nothing. It names what the next pick would be tied to; it does not say "the end of what" (the end of a wall, of a line of the drawing underneath) |
| 3.5 | "to snap to" | `panels.rs:3599` (a Drawing's panel: "Nothing on it to snap to.", "1 straight line to snap to.", "N straight lines to snap to."), `plans.rs:222` (message on adding a plan: "...its page is read (N drawn lines to snap to)" or "it is a scan: there are no drawn lines on it to snap to"), `files/src/said.rs:67-74` (same three), `plans/src/lib.rs:445,570,572,588,591,594,603,606` (the "Not read from it" list: "...nothing on it to snap to, and it is traced over by eye", "... not kept to snap to (hatching, arrowheads, ticks)", "the gaps in it are places to snap to as well") | many, per file | He added a PDF/DXF/picture. It counts straight lines of the drawing the traced wall can be tied to. The seats (S71, S123) read "snap" as a software word; the trade word is that a wall "picks up" or "catches" an end or "lines up". `cli/src/cad.rs:65,87` says the same on the command line |
| 3.6 | "Drawn as" | `panels.rs:3385` heading in an item's panel (`item_bench`); `panels.rs:3400` row names "Drawn as {shape}"; `panels.rs:3461` "Drawn as {name}, the job's own shape: 3 blocks." / "a starter shape"; `panels.rs:3457` hint "...Under Drawn as, below, a shape can be picked for it."; `world/src/editing/shapes.rs` messages "{item} is drawn as {name}, the job's own shape, wherever one stands." / "...drawn as its name says, wherever one stands."; `tools.rs`/`items.rs` column of the item table named "Drawn as" (`world/src/tables/items.rs`) | heading "Drawn as", hint "Click one. Every one of this item already placed is drawn that way, inside the box of its sizes.", then a list: What its name says, Box, Base cabinet, Wardrobe, Water closet, Lavatory, Bathtub, Table, ... | He opened an item (in the tool chest or on the bench) and wants to change what picture stands for it in the 3D house. It changes the DRAWING of every one placed; it changes no price. A trade man reads "Drawn as" as "drawn on the plan as" (a plan symbol), and in the model it is a 3D shape. "Tank" and "Outdoor unit" in the list: `world/src/building/forms.rs` forms; their words are the form names |
| 3.7 | "blocks" / "block" | `panels.rs:3461` (hint line "3 blocks"), `3467` (rows "Shape block N" on the map; seen as "1  timber, box"), `3484` button "Add block", `3487` "Take block away", `3505` hint "Click a block to outline it on the bench...", `3510` label "BLOCK N", `3533` "At its sizes: ...", `2294-2297` field names "Block N, its form" / "What block N is made of" / "When block N is there" (the entry card), `tools.rs:583-652` messages ("change the block", "no block is picked", "added a block", "took a block away", "is not a form a block can have: it is a box or a round", "is not something a block is made of: it is ..."), `world/src/editing/shapes.rs:83-87,269,279,284,297,299,309,313,318,319,334,337` (messages given as the window's: "block 4 added, the whole size of the item, made of timber until its figures are typed", "block 4 taken away; the blocks after it are numbered one less", "shape \"x\" has 3 blocks already; a shape has at most N", "a block has six figures, numbered 0 to 5", "a shape keeps at least one block") | many | He opened a shape on the bench (Shape section) to see or change how an item is drawn: each "block" is one box or round piece (one part, with six figures: where it starts and ends in length, width, height; its form; what it is made of; a "When" rule). The word is the program's own for "a part of a shape"; the seat reads "blocks" as software (S92, S96): a cabinet man says "parts" or "pieces"; a mason says "block" and means a CMU. For a mason, "block" is a material, and the list says "timber, box" in the same row |
| 3.8 | "Bench" / "Priced as" | (named by the seats with the above; not on the contract) `panels.rs:3280` `item_bench`; `bench.rs` | buttons | -- (listed for the lead; not surveyed more) |

Rows in table 3: 8 (3.1 to 3.7 are the contract's six words; 3.3 is a sibling the survey found of "Tool put down.").

Seats:
- Builder: "Opened." says nothing he did not know; "Tool put down." reads as "the tool was set down in the house". "Drawn as" and "blocks" are the program's own pictures-of-things; he does not need them: the choice is "what does it look like", which belongs to the trade man.
- Mason: "block" is concrete masonry and he expects it priced (the shape's "blocks" are not priced and not material; "made of timber/stone/..." is a column of the same row).
- Finish carpenter / cabinet man: reads "blocks" as parts; he would say "box, face frame, top"; a block is "timber, box" for a plywood carcass (S92).
- Plumber/electrician: "On an end" = the end of the pipe or wire he is drawing; it names a geometry catch of the drawing, not his run. "Snap to" is not his word ("tie to", "pick up"); "Tool put down." is not a thing he says.
- (mine) candidate words, for the lead to take or leave: "parts" or "pieces" for blocks; "Shown as" or "Picture" for Drawn as; "Tool put away." / "Let go." for Tool put down.; "Opened {job name}." for Opened.; "to pick up" / "to line up with" for snap; "End of a line" for On an end.

## 4. A clash's label on the house

Made at `panels.rs:2751-2770` (the overlay function, the block "Each clash's mark says
the room it is in (call 177)"). One label for each of `found.in_the_same_space()`
(`world/src/building/clash.rs:164`: `how == Hard`, not `through`, not `set_against`).
The words: `room` = `snap.clash_rooms.0[i]`, made by `clash::rooms_of`
(`clash.rs:261`): the NAME of the room (the room's node name) whose outline holds the
clash's point on the storey of whichever of the two things is not a wall or a floor,
else the literal "outside any room". The label is "in {room}" or "outside any room",
lower-cased by `theme::spoken`; its map name is "Tag clash {words}". The only other
difference between labels is the dot: red (`theme::clash`) where both things are
Known, orange (`clash_to_verify`) where either rests on something Assumed. It carries
no name of either thing, no kind, no size and no dollars. Shown while the Clashes
layer is on, or on the Clashes or Verify in field tab, and only on the 3D house (not on
the plan). Not labelled at all: holes to cut (`through`), things set against a wall,
runs laid in a floor or wall, and clearances (`ClashKind::Clearance` only appears in
the lists if asked).

Three of the made-up whole house's, as `demos/captured`-pictures and
`manual/pictures/clash.jpg` give them (I could not name the pair behind each from
the pictures: the Clashes tab's rows read "{a} and {b}" and the kinds under them,
`sheet.rs:650`, and the house picture does not show which mark is which row):

| # | Kind of clash (code) | Words on the house | Dot | What is so in the job |
|---|---|---|---|---|
| 4.1 | two things, both Known, in a room (a "finding") | "in kitchen" | red | the two things' sizes and places are Known; the model says they are in the same space, in the kitchen's outline |
| 4.2 | two things, one Assumed, in a room (a "question for the field"), the usual kind | "in utility" (twice in the picture, one beside the other), "in living room" | orange | one of the two rests on a traced size or a made-up place; a field measurement may clear it |
| 4.3 | two things where the point is in no room's outline on that storey: the three at the roof ("top of roof, ridge, valley" per seat S42) and any run outside the footprint | "outside any room" | orange (the three seen) or red | no room holds the point, or the thing is on no storey (`storey_of_pair` None: a roof thing has no storey, so the answer is always "outside any room" for it). The word says the room lookup failed, not that the thing is outside the house |

Rows in table 4: 3 (the contract's three; the seven kinds the code would label are
this one function with two inputs, room name and status).

Seats:
- Builder: the label places the clash in a room but says nothing of what it costs or
  what hits what; the dollars are on the Verify in field tab, the pair is on the
  Clashes tab, neither on the house. "outside any room" over the roof reads as the
  program's fault (S42).
- Electrician / plumber / HVAC man: reads "in utility" as the room for the work, and
  cannot tell if it is his run against a stud, a duct against a pipe or a fixture
  against a wall (S41). The plumber would want "pipe and duct" and a height.
  (mine) the pair already exists as `c.a_name`, `c.b_name`, and kind words
  `theme::kind_name(c.a_kind)` (they are used in the sheet row at `sheet.rs:650`), so
  "duct and pipe, in utility" would need no new fact.
- Framer: for a clash with a joist or stud he cannot tell wall from floor from the label.
- Homeowner (extra seat): a red mark on his siding reads as a defect, not a question.

Correction to row 4.3 (the surveyor could not run the house): the claim that a roof
thing "has no storey" is a guess from `rooms_of` (`storey_of_pair` returning None
gives "outside any room"); the code says only that any clash whose storey is not
found, or whose point no room outline holds, reads "outside any room".

## 5. Messages two lines of 78 letters do not hold

How a message gets to the strip: every message goes through `Doc::say`
(`model.rs:524`), which sets `doc.message`; `panels.rs:2002` says it in
`said_in_lines(&doc.message, 78)` (only the FIRST line, up to a newline; the rest is
in "What was said"). A message can also carry a second line from `doc.also` (what the
change took out of the price, `model.rs:539`), which is never in the strip, and a
"lost" prefix (`model.rs:529`: "something half typed that was let go is said first"),
which makes the first line longer still. Ways messages are made: 217 `say(`/`cant(`
call sites in `crates/app/src` (125 `say`, 92 `cant`, `cant` giving "Can't {what}: {why}"
with `why` a string from the model), and many `say` calls take a string built earlier
(`let said = ...`, `done.said()` of the model, `view_said`, `shared_lines_said`).
There is no other setter of `doc.message`.

Method and its limit: I lifted every string in those call sites, worked the first
line with `said_in_lines`' rule and a made-up value for each `{}`, and read the
callers of the variable ones where I could. I did not trace every model-built
`said()`; the list of model strings in 5.2 is therefore "can reach", not "was seen
to". Lengths are of the first line, in letters.

### 5.1 Messages written in the window (`crates/app/src`), over two lines of 78

Typical values: item "Base cabinet", level "First floor", count "85" or "149".

| # | Where (file:line, function) | Length | Words lost to the second line's end | Words (typical values) |
|---|---|---|---|---|
| 5.1.1 | `main.rs:386` `view_said` (plan view, with the T key) | 156 (known) | "3D." | On plan: First floor, north is up. A plan is of one level: Page Up and Page Down go to the others, and All levels shows the roof from above. T again for 3D. (140 without the key: fits) |
| 5.1.2 | `bench.rs:275` (opening the bench on an item) | 202 | "to the house, or Esc, goes back to where you were." (the last 52) | On the bench: {name}, {sizes}. Nothing of the house is drawn here. Type a size on its panel and everything set down from it follows. Back to the house, or Esc, goes back to where you were. |
| 5.1.3 | `bench.rs:282` (item that cannot be drawn) | 159 + the length of {why} | "were." (more with a long why) | On the bench: {name}, which cannot be drawn yet: {why}. Type what is missing on its panel. Back to the house, or Esc, goes back to where you were. |
| 5.1.4 | `bring.rs:251` (starter tool chest brought in a second time) | 189 | "one, then click where one stands." | The starter tool chest is already in this job, and each item was left as it is here. They are in the tool chest (Cabinets and items, then All items): click one, then click where one stands. |
| 5.1.5 | `bring.rs:255` (starter tool chest, first time) | 242 (with 149) | "items, then All items): click one, then click where one stands; Change opens its sizes." | Brought in 149 starter items, trade by trade, at typical sizes: each size is Assumed until the product is chosen. They are in the tool chest (Cabinets and items, then All items): click one, then click where one stands; Change opens its sizes. |
| 5.1.6 | `bring.rs:233` (starter assemblies) | 151 | fits at 2 digits, loses "Assembly." at 100 or more (156 limit) | Brought in 16 starter assemblies: walls, floors, rooms, roofs, doors, windows and runs, with no prices. Click one of those on the model, then Assembly. |
| 5.1.7 | `bring.rs:301` (Field list written out) | 241 | "for what was found. Print it, take it to the job, and type what was measured back in here." | Wrote {file}, beside the job: 85 to verify in the field, the most dollars first, each with where it is, what to do, a box to tick and a blank for what was found. Print it, take it to the job, and type what was measured back in here. (call 281 sends Write out's words to part B2) |
| 5.1.8 | `bring.rs:306` (tool chest written out) | 190 | "with Tool chest file, under Bring in." | Wrote {file}, beside the job: the job's tool chest, 149 items under their headings. Open it, change a size or add an item, and bring it back in with Tool chest file, under Bring in. |
| 5.1.9 | `main.rs:1086` (cabinet boxes typed with no run started) | 159 | "B24." | No run is started yet, so the boxes typed were not set. Click the wall's face where the run starts, on the room's side, then type the boxes, like B18 SB36 B24. |
| 5.1.10 | `scene.rs:2503` (a thing set down that cannot be drawn) | 153 + {why} | "follow." and more with a long why | Set one down, but it cannot be drawn or tested for clashes yet: {why}. Select it under Items and measure what is missing; this one will follow. |
| 5.1.11 | `scene.rs:2507` (set down, in the same space as another) | 117 + level + thing, 134 typical | fits typically; cut at ~157: a long level name plus a long thing name ("Set one down on Basement stair hall. It is in the same space as supply duct, trunk 1 ...") | Set one down on {level_name}. It is in the same space as {what}. Pick it up to move it: press on it and carry it. Q turns it a quarter. |
| 5.1.12 | `tools.rs:537` (New item added) | 252 | "Trade, on the right. It is under Items, on the left: click it there, then click where one stands." | Added the item "Base cabinet": its sizes are Assumed, as typed, until they are checked against its maker's sheet. Its trade is not said yet: pick it under Trade, on the right. It is under Items, on the left: click it there, then click where one stands. |
| 5.1.13 | `tools.rs:909` (Cabinets tool opened by a click on a wall) | 222 | "appliance by its name in square brackets, like [Dishwasher]), then Enter." | Cabinets: the run starts where you click, 3 ft 2 in along wall 4, in Kitchen; type another start in Starts at. Type the boxes, like B18 SB36 B24 (an appliance by its name in square brackets, like [Dishwasher]), then Enter. |
| 5.1.14 | `tools.rs:1634` (a layout kept) | 207 | "it to be changed; this job's own file is as it was." | Kept a copy of this job as {title}, beside it, and set it beside this one: the table is on the sheet, under Layouts. Open another layout opens it to be changed; this job's own file is as it was. |

Rows: 14. Of these, 5.1.1, 5.1.2, 5.1.4, 5.1.5, 5.1.7, 5.1.8, 5.1.9, 5.1.12, 5.1.13, 5.1.14 are over at every size. 5.1.3, 5.1.6, 5.1.10, 5.1.11 are at the edge and are cut with a longer value.

### 5.1b Messages within 156 with their typical values, but that can pass it (fixed words and what else goes in)

| Where | Fixed letters | Variable | Notes |
|---|---|---|---|
| `bring.rs:216` ("{} is a table. Say what it is: click Price list, Assemblies, Prior estimate or Tool chest file, in the job's menu, under Bring in.") | 128 | the file's name | cut at a name of 28 letters or more |
| `main.rs:1271` ("{} is in hand: {first}. A number typed now is not another tool. To change tools, click the tool, or press Esc first.") | 107 | tool name and its settings | cut when the settings text is ~49 letters |
| `main.rs:485` ("{what} on edge {edge} of {roof_path}. The roof is now {} planes; its eaves, hips, valleys and ridges follow{more}") | 75 | what was done, edge number, roof path, `more` | typical 100 to 140; `more` is a further clause; can pass 156 |
| `tools.rs:730` ("Added to {on}: \"{name}\", {class}, with no price yet.{typed} Click its price on the sheet's Estimate tab and type it.") | 90 | thing, line name, `typed` | typical 112; cut at ~45 letters of names and typed text |
| `tools.rs:1980` ("Selected all {n} {what}s on {name}. Work and Delete act on all of them; Esc lets go.{unmarked}") | 68 | kind, name, `unmarked` | `unmarked` is an added clause, longest case unread |
| `tools.rs:2187`, `2192` ("Nothing was placed: the length typed is not set yet. Press Enter to go that far toward the pointer, or Esc to let the length go." / "Nothing was set: the run's boxes ...") | 128 each | none | fit, with 28 letters to spare |
| `main.rs:1083`, `1071` ("{first}\nA second reading came ...") | first line only is shown; the second line (123) is in What was said | | the second line is not in the strip at all |
| `main.rs:1088` (139), `model.rs:565` (104), `tools.rs:2160` (115), `main.rs:516` (105 + the key name) | | | fit |
| `plans.rs:222-233` ("The drawing {path}: its page is read (N drawn lines to snap to); 3 things not read from it: select the drawing to see what; ITS FILE HAS CHANGED since the drawing was made from it") | ~100 plus path and parts | | cut when a changed file and the lost-parts clause are both there, about 190 letters: the trailing "ITS FILE HAS CHANGED..." is lost (the red one, the one that matters) |
| `plans.rs:356` ("Added drawing {name:?}. It has no scale yet: click Set scale, then the two ends of one dimension on it.{twice}") | 108 | file name; plus 87 letters when the page is already under this level | cut with the second clause: "...there are two of it now." |

### 5.2 Messages made in the model and said through `cant` or `say` (can reach the strip)

`cant` writes "Can't {what}: {why}" and `why` is the model's own error text, which has
no limit. The window's `what` is 27 to 31 letters at most (89 call sites: "bring in
the starter assemblies", "lay the walls on the other side", "keep this as another
layout" and shorter), leaving 116 to 140 letters for `why`. These strings from
`crates/world/src/editing` and its neighbours are the model's longest errors (letters,
fixed part only) and each is over that room by itself or with its names put in; not
traced one by one to their `cant` callers (not each is reached from the window):

`editing/shapes.rs:196` (253: "... is a starter shape's name, and this job holds a shape of its own under it..."),
`editing/shapes.rs:334` (180: "shape ... would have no blocks: ..."),
`editing/measure.rs:207` (243), `:563` (205), `:188` (164), `:496` (165), `:732` (158), `:798` (159),
`editing/connections.rs:582` (244), `:777` (164),
`editing/items.rs:936` (224),
`editing/join.rs:126` (158), `:326` (161),
`editing/boxes.rs:270` (152), `:293` (163),
`job.rs:629` (374: "... is not a field that can be set on {path}; an element takes pitch, height, eave_height, ..."), `:796` (216), `:840` (177),
`plans.rs:176` (256: "... is not a scale drawings are made at (the nearest are ...)"), `:663` (219),
`solve.rs:217` (187), `roof.rs:303` (173), `:327` (162),
`units.rs:413` (155), `:415` (193) (a typed length that has no unit, or has a comma),
`formula.rs:142` (167), `check.rs:316` (223), `:429` (299), `:461` (202), `:483`/`:484` (164/152), `:649` (167), `:660` (156).

Rows in table 5: 14 (5.1) + 10 (5.1b, at risk) + 29 world strings (5.2) = 53; of these 10 are over at every size.

Seats (a message is the strip at the foot): the builder reads the first line and
nothing of what he is to do next: 5.1.2, 5.1.5, 5.1.12, 5.1.13 all put the way to
go on in the second line that is lost. The trade man reads "Cabinets: the run starts where you click..." (5.1.13) and loses the sentence that tells him how a dishwasher is typed.

## 6. Fields whose example or usual value is wider than the field

A field is built in `theme::field` (`theme.rs:700`): the box is `width` wide with 6
units of padding each side and a 1 (1.5 when typing) border, so the room for text is
width - 14 (82 in a field of 96, 156 in one of 170). An empty field shows "like
{example}" at 12 type (the code is 12.0, not 13: about 6.1 a letter); a typed value
is 12.5 (about 6.4 a letter); the brief's 6.6 a letter is used as the high figure.
The label is 11 type above the box, no wrap, and may be wider than the box.
Widths: `panels.rs:2080` (96, or 170 for "System" and labels beginning "What");
Length and Dimension 110, Room name 170 (`panels.rs:2144`); the cabinet run's
"Starts at" 96 and "Boxes" 250 (`panels.rs:2113`); in the left panel `LEFT_W - 30`
(222) and in the right `RIGHT_W - 40` (280).

| # | Field (tool and label) | Example as the person sees it | Letters | Needs, at 6.1 / 6.6 a letter | Room | Cut? |
|---|---|---|---|---|---|---|
| 6.1 | Fixture, "Size L x W x H, ft" (`tools.rs:107`) | like 2 x 1.5 x 3 | 16 | 98 / 106 | 82 | cut at both (the contract's) |
| 6.2 | Equipment, "Size L x W x H, ft" (`tools.rs:106`) | like 2 x 2 x 3 | 14 | 85 / 92 | 82 | cut at both, barely at 6.1 |
| 6.3 | Pipe, "System" (`tools.rs:104`) | like Domestic Cold Water | 24 | 146 / 158 | 156 | cut at 6.6 only |
| 6.4 | Fixture / Equipment, "Size L x W x H, ft" usual typed value | 2.5 x 2.5 x 4.25 (16) or 24 x 21 x 34 in (15) | 15-16 | 96-102 (at 6.4) | 82 | cut; a value in feet and tenths or in inches with the unit passes 12 letters |
| 6.5 | Fixture/Equipment, "Size L x W x H, ft" label | label "Size L x W x H, ft" (18 letters at 11 type, ~5.6) | 18 | 101 | 96 (the box) | the label is wider than its box (not clipped: the column is as wide as the label); the box beside it is the narrower |
| 6.6 | Left panel, New item, "Kind" (`panels.rs:1701`) | like equipment, fixture or furnishing | 38 | 232 / 251 | 208 | cut at both |
| 6.7 | Right panel, cost line, "Cost type" / "Priced by" (`panels.rs:3156`) | like labor at 40 SF/hr / like {first figure's name} | 22 / varies | 134-145 | 266 | fits; "Priced by" depends on the first figure's name |
| 6.8 | Duct, "System" | like Supply Air | 15 | 91 / 99 | 156 | fits |
| 6.9 | Wall "Thickness", Door/Window "Width", "Height", "Sill height", Floor "Thickness", Roof "Pitch", "Eave height", Duct/Pipe "Size", "Height AFF" | like 6 in / 9 ft / 6:12 / 3/4 in / ... | 7-14 | 43-92 | 82 | fit (longest: Pipe "like 3/4 in", 11 letters = 67 / 73) |
| 6.10 | Door, "Height" default shown typed | 6' 8" | 5 | ~32 | 82 | fits |
| 6.11 | Length / Dimension fields (110, room 96) | typed "41' 3 1/2\"" (10) ... "123' 11 15/16\"" (14) | 10-14 | 64-90 | 96 | fits, the longest dimension with sixteenths takes 90 of 96 |
| 6.12 | "Boxes" (250) | like B18 SB36 B24 | 17 | 104 / 112 | 236 | fits; a run of ten boxes typed (about 40 letters) passes 236 |
| 6.13 | System fields (170), typed | "Domestic Cold Water" (19) | 19 | 116 / 125 | 156 | fits; a longer system name than 25 letters would be cut |

Rows in table 6: 13 (4 or 5 cut: 6.1, 6.2, 6.3 (at 6.6), 6.4, 6.6).
The "like" prefix (5 letters, 30 to 33 units) is the largest part of every cut: the
example is 11 to 12 letters and the field holds 13.

Seats: the first-time estimator reads a cut example as the value he is meant to type
(he sees "like 2 x 1.5 x" and not the "3"); the plumber with a Fixture to place needs
the third dimension, which is the cut one. (mine) a field 8 letters wider or "like" dropped would hold every example here but 6.6 (the New item "Kind").
