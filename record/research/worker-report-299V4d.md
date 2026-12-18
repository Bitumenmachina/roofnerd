# Worker's report: contract 299V4d (the Estimate tab's words)

Handed back 2026-12-12, after a restart of the machine cut its last window run.
Written down here by the lead from the worker's own text (the worker's report
file was not written). Not accepted: one line of its demonstration is red
(d13a), ruled on in call 321.

## Where it stood

- `cargo test -p plumbline-app`: 139 passed (the lead ran it again on the same
  tree: 139 passed). The three gates pass.
- The retired-words line is in `tools/words-retired.txt` and was seen red once,
  on a file made for that and then taken out.
- `vocab4w` on the worker's programs: FAIL on both runs, on d13a only; a1 to
  a7b, d1 to d9, d-u and d13b passed.
- Not run by the worker: moneyw, pricew, renow, fixes197w, shapebenchw, roofw.

## The red line, d13a

At the opening size the Recap's Material row of job u reads "1 line item not
priced" with its "1 " cut at the left of its cell (118 wide; the words before,
"1 line to price", fitted). The words are the contract's; the cell's width is
not the worker's to change. Point 13 itself holds: "$378.00 of it Assumed"
shows whole in the Recap and the Budget at the opening size and at the
smallest sheet window (job u: 180 SF at $2.10 = $378.00, priced by hand; the
sample house has no such figure).

## Seen red on the programs of before

d1, d2, d3, d5 red on the old words. d6 to d9, d-u, d13a and d13b were red in
that run only because the session stopped (the old button sat in a shut row
and the script's fallback did not yet open it); with the fallback mended the
red run was not made again, so **d6 to d9 are not yet seen red on the old
words**.

## What the worker decided, for the lead to rule on

1. The retired-words line fires through the whole window crate (about 70
   places, some 30 outside the estimate window: "Add cost line", "Cost lines",
   messages). The contract says the gate must pass, so those words changed
   too, the word and nothing more; five window scripts that read them follow.
2. d9: a new, empty job offers no Estimate tab, so d9 is read on job u after
   two undos with the tab still open. The standard's d9 says "a new, empty
   job".
3. Quotes: the sample house has no line item made of a material, so its
   title and its "Item" column were not seen in the window.
4. Job u's line item is added by hand with no division.
5. The Budget tab's "left out: ..." became "Excluded: ..." (not listed in the
   contract; d5 forbids "left out" on the Budget's map).

## Words changed (was, is)

Estimate window (`sheet.rs`): "The recap" to "Recap"; "The estimate, by item"
to "By item"; "The sheet" to "Line items"; "Suppliers, side by side" to
"Quotes"; column "Line" to "Item"; "Column totals" to "Totals"; "no lines" to
"None"; "no figure" and "no quantity" to "Unknown"; "none entered", "not set",
"no division" (the field) to "Not entered"; "no production rate" to "Rate not
entered"; "material not said" to "Material not entered"; "no cost type" to
"Cost type not entered"; "no price" to "Not priced"; "no quote" to "No quote";
"N lines" to "N line items"; "N to price" to "N not priced"; "$X of it rests
on something assumed" to "$X of it Assumed"; "Left out of the job cost:" to
"Excluded from job cost:"; "and N more left out of the job cost, each marked
on its line below" to "and N more excluded, each marked below"; "switched off,
out of every total" to "Off, excluded from every total"; "1 line of the job
cost is in no division" to "1 line item in no division"; "N of 16 with work in
them" to "N of 16 with work"; "In no division: in the job cost, and in none of
the sixteen" to "No division"; "Allowances: carried in the job cost as
allowances, in none of the sixteen" to "Allowances, no division"; "Lines in
the total" to "Line items in total"; "leaves out" to "excludes"; "Nothing in
this job has a cost line or an allowance." to "No line items or allowances in
this job."; field examples "like ..." to "e.g. ...". A percentage never
entered and one not set both read "Not entered".

Model window (`panels.rs`, `main.rs`, `model.rs`, `tools.rs`, `bring.rs`,
`clusters.rs`): "cost line" to "line item" in every button, heading and
message ("Add cost line" to "Add line item", its name on the map too); "no
figure" to "Unknown".

Tests whose words moved, and nothing else about them: in `panels.rs` four
asserts of "no figure" to "Unknown" and three of "Cost lines" to "Line items";
in `tools.rs` two of "1 cost line it already had" to "1 line item it already
had"; two assert messages.

Demonstrations: `moneyw.sh`, `renow.sh` (the button's name); `fixes197w.sh`,
`shapebenchw.sh`, `roofw.sh` (a message's words); `vocab4w.sh` (piece d).
The manual's text and page, and two lines of `README.md`.

## Cut text the worker saw on the sheet

Estimate tab, opening size: "1 line item not priced" (job u). Smallest: none.
Budget tab, opening size: names of a system's runs on the sample house
("branch to bedroom 1, elbow 1" and the like), the model's names. Smallest:
none.

## Seen and not touched

The model's own words still say "cost line" ("5 cost lines went with it",
"came off"), so a message can say "line items added" and another "cost lines
came off": V5's. The model's note "no line with a cost type and no allowance
comes to a figure": V5's. Left as they are, not being on this piece's list:
the model window's "not set" (markup) and "not entered" (Pitch); "In no
division" in the model window's price panel; the model window's "like ..."
hints; the top bar's "1 line not priced"; the roof card's "no total" and
"none"; the Recap's "..., none with a figure".

## Second part: after the ruling of call 321 (handed back 2026-12-12)

Written by the lead from the worker's hand-back.

**What it changed since the checkpoint (1a97bd7).** Two files.

- `crates/app/src/sheet.rs`: the Recap's waiting cell reads "{w} not
  priced"; By division's count cell reads "{w} not priced", "{n} priced,
  {w} not", or "{n} line items". No width moved.
- `demos/vocab4w.sh`: the wheel is turned at the middle of the sheet window
  as the map has it (it was turned at a fixed dot that lies below the
  window at its smallest); a turn is four notches at the opening size and
  two at the smallest (four moved the sheet further than the smallest
  window shows, so rows fell between two maps: the lead read that off its
  maps); session u gains a lavatory given "Bought and set" and Div 7 typed
  on two line items (d10, d11); d9's undo is a loop until the tab says the
  job has no line item; d7 reads "1 not priced" (as ruled); the cut-row
  checks take in the new maps. No other expectation moved.

**Its runs, `vocab4w` each time, alone.**

| run | programs | result |
|---|---|---|
| red3 | of before the piece (f0224a4) | FAIL twice, the same lines: d1, d2, d3, d5 to d11, d13a, d13b red on the old words; a1 to a7b, d4, d-u pass; every step of session u went through |
| g2 | its own | FAIL twice, d11 only (the wheel turned below the smallest window) |
| g3 | its own | FAIL twice, d11 only (four notches at the smallest) |
| g4 | its own, on 2249871 with its two files | **PASS on the first run, every line** |

In g4: d7 Material "1 not priced" and "Unknown", Job cost "Unknown", no
$0.00; d10 "Count of Quotes: 1 line item with material", first column
ITEM; d11 "7 | Thermal and Moisture Protection | 1 priced, 1 not |
$378.00" at both sizes, no cut row; Div 11 "1 not priced | Unknown" at
both sizes; d13a and d13b no cut row with a figure. Its own
`cargo test -p plumbline-app`: 139 passed; the three gates pass.

**Cut rows of the sheet it saw in g4** (none holds a figure): on the
Estimate tab, the formula column of the selected thing's line items
("order × unit cost (the line has no production rate ...)"); on the Budget
tab at the opening size, the model's run names ("branch to bedroom 1,
elbow 1").

**Not right, and not touched (its words, shortened).**

- The Budget at the smallest with two items: its total row is below the
  window and the script does not turn the Budget there; nothing checks
  that row at that size.
- The Recap's Material row, one line item priced and one not: "1 line item
  ... $378.00"; the waiting one is said only under "Excluded from job
  cost".
- Quotes' note begins with a lower-case supplier label ("generic excludes
  Lavatory: ...").
- The selected thing's table says "unknown" in lower case, "production
  rate" and "extension"; its formula column is cut at the side.
- Carried from its first report: the model's "cost lines went with it";
  the price note "no line with a cost type and no allowance comes to a
  figure"; in the model window "not set", "not entered" (Pitch), "In no
  division", the "like ..." hints, "1 line not priced" in the price's
  menu; the roof card's "no total" and "none"; `demos/smallw.sh` does not
  exist.
- It did not run the six smoke demonstrations (the lead does).
