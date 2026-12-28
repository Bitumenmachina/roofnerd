# Judgment: the money path from an empty job, the builder's seat

Seat: a general contractor's veteran estimator, takeoffs by hand and in a
spreadsheet, no software background. Command line only.

- Commit judged: b3975d5. Built with `cargo build -p buildos` (the
  `--offline` form failed to resolve on this machine). LibreOffice and
  openpyxl were used to recalculate the workbooks.
- Every name and number here is made up.
- In the commands, `B` is the built program, `S` is
  `--status Assumed --source p`. Numbers like `level-0002` are what the
  job hands out in that order.

## Findings, worst first

### 1. A line typed by hand is in no price (wrong money)

    B new m.json m
    B line m.json job-0001 "Permit" 1 --division 1
    B set m.json job-0001 unit_cost 1500 --line Permit S
    B set m.json job-0001 overhead 10 S
    B set m.json job-0001 profit 10 S
    B estimate m.json

Said by the estimate: `Permit 1.00 EA ~$1,500.00/EA` with no amount;
`Job cost none   no line with a cost type comes to a figure`;
`PRICE Unknown`. Right: $1,500 cost, $1,815.00 price.

`--cost-type` is shown as optional. Without it `line` says only "with no
price yet", and `set unit_cost` says "figures worked out again": neither
says the line will not be counted. On a job with other lines the price
just comes out short. On the cottage below, a $150 flashing line typed
with `--division 7` left the price at the figure it had. It is named far
down, under "left out". An estimator who types an extra and reads PRICE
sends a low bid.

### 2. A thicker slab is priced as 4 in without a word (wrong quantity)

    B new x.json x
    B level x.json M --elevation "0 ft" --height "9 ft" S
    B type x.json wall W --thickness "6 in" S
    B type x.json floor S8 --thickness "8 in" S
    B wall x.json level-0002 W --points "0,0 27,0 27,27 0,27" --closed --face outside --height "9 ft" S
    B floor x.json level-0002 type-0004 --walls S
    B import assemblies x.json starter
    B set x.json S8 priced_as "Slab on grade, 4 in"
    B estimate x.json ; B check x.json

Said: `Concrete, 4 in slab ~9.45 CY`; `job checks out`. By hand: 729 SF
at 8 in is 18.0 CY, 18.9 CY with 5% waste. Half the concrete is missing.

The same happens after the fact. On the cottage,
`B measure v.json type-0007 "floor thickness" "8 in" --source tape`
renames the type "slab 8 in", leaves the line `Concrete, 4 in slab
9.9556 CY` and says `the price is $187,465.44, as it was`. A "Slab on
grade, by its thickness" assembly is in the starter set; nothing points
to it. The builder's own choice of assembly is the cause; the silence is
the finding.

### 3. "No cost impact" and "no dollars" on things that move the price (misleading)

On the cottage (below):

- `B vif h.json` says `2x4 int [type-0004] (type): no cost impact /
  measure: ~wall thickness`. Then
  `B measure v.json type-0004 "wall thickness" "8 in" --source tape`
  says `the price was $187,465.44 and is $186,843.72`. $621.72 rode on
  it (room floors, board and paint are inside the partitions).
- `B export field-sheet h.json fs.csv` shows the roof overhang row riding
  `no dollars`. Reading it back as 2 ft:
  `the price was $183,816.33 and is $184,627.27`, $810.94.

A field man skips what carries no money.

### 4. Lost room quantities are explained with untrue sentences (silent loss / misleading)

(a) A second room in a space that already has one is accepted:

    B new n.json n   (level M; wall type X; four walls closed, 20 by 20, as in 2)
    B room n.json level-0002 A --at "10,10" S
    B room n.json level-0002 B --at "11,11" S
    B takeoff n.json

Nothing is said. B then reads `no clear size, no walls close round it`.
The walls do close round it; A is already there. The rooms total goes to
`no total, 1 of 2 missing`.

(b) On the cottage, `B remove r2.json wall-0012` (the partition between
the great room and the bedrooms) reports the walls, doors and lines that
went and the net job cost. It does not say that Bed 1 and Bed 2 now have
no size. Their priced lines, $15,056.28, leave the total; the great room
grows by about as much, so the net hides it. Both rooms then read "no
walls close round it". `vif` says of them `no cost impact yet: 13 lines
have no price yet`: the materials are priced; it is the quantity that is
gone.

### 5. The floor cannot be named by its type, and the refusal is false (misleading)

    B type y.json floor F --thickness "4 in" S
    B floor y.json level-0002 F --walls S

Said: `buildos: F is not a floor type`. It is one: the line that made it
says `floor type "F"`, and the same command with `type-0003` works. Wall,
door and window types are taken by name.

Level names are refused too. After `B level h.json "First floor" ...`,
`B wall h.json "First floor" ...`, `B room`, and `B show h.json "First
floor"` say `Not in this job: First floor`, while a second `B level`
with that name says there is already one. For a one-word name (`Main`)
it at least says "type level-0002". The builder knows "First floor", not
a number.

### 6. A door's offset is measured from a corner the builder never sees (misleading)

Walls laid with `--face outside` report `32 ft on its outside face`.
`B door h.json wall-0008 3068 --offset "5 ft" ...` then records `center,
along the wall 5 ft` on a wall line that starts at (0.25, 0.25). The
door's center is 5 ft 3 in from the outside corner the builder
dimensioned from. The usage line does not say center or edge, nor from
which end or which line.

### 7. The homeowner's proposal loses two of three doors (silent loss)

Cottage: one door type used for the front door and two partition doors,
priced as "Entry door" (an easy mistake, accepted). `B proposal h.json`
lists `3 windows` and `1 exterior door`. The two doors in the partitions
are nowhere under "What you are buying", though they are in the price
(`takeoff`: `doors 3`).

### 8. The verify list shows one thing twice (untidy, confusing)

`B vif h.json` prints `Main [roof-0024] (roof)` twice, with ~$112,593.03
and ~$59,126.40, and `2x6 ext [type-0003] (type): with floor 1
(~$6,075.09, ...)` twice running. Nothing on the two headings says what
tells them apart.

### 9. The field sheet asks a carpenter to check coordinates (a word)

`B export field-sheet h.json fs.csv`:

- "The job has": `(31.75, 23.75) to (0.25, 23.75) ft` for a wall line,
  `4 points ft` for a roof footprint, `6 in/12` for a pitch.
- On the screen: `0 of the 28 questions on the list to verify are not
  rows, and the sheet says why under its rows:` and then it lists three.
  The sentence cannot be understood.

### 10. An allowance of $0 takes a wall's money out with no warning (misleading)

`B set a0.json wall-0008 allowance 0 --status Assumed --source me`: job
cost $157,799.19 to $129,083.15. It does say the allowance stands
`~$28,716.04 over`. A unit price of 0 draws a `!` warning; an allowance
of 0 draws none.

### 11. Smaller

- `B line ... "Porta john" 9` a second time: `has two cost lines described
  as "Porta john" and "Porta john"`. There is one; it should say so.
- A quantity of -5 is accepted, shows `Unknown`, and until it has a cost
  type the reason given is `the line has no price`. There is no way to
  enter a credit or deduct as a negative quantity.
- Floor and ceiling lines carry `! its quantity: its outline counts on
  wall 1, ..., whose heights are assumed`. A floor's area does not
  depend on wall height, and the note is repeated on every line.
- Re-reading the program's own price CSV prints a page of `how it is
  ordered (...) was not read`.
- A misspelled material in a price list (`Lap sidng`, How sure blank) is
  refused for `how sure it is reads ""`; that the name matches nothing
  is not said.
- `generic` heads the unquoted supplier column: not an estimator's word.
- `estimate.csv` carries the lines only: no overhead, profit or price.
- The cottage warns floor lines and the great room's allowance `may be
  counted twice`; a slab and a hardwood floor are not the same work.

## The cottage used above

`new`; level "First floor" (0 ft, 9 ft); wall types 2x6 (6 in) and 2x4
(4.5 in); door 3068; window 3040; floor slab 4 in; outside walls
`0,0 32,0 32,24 0,24 --closed --face outside`; partitions
`16,0.5 16,23.5` and `16,12 31.5,12`; doors wall-0008 and wall-0012 at
5 ft, wall-0013 at 14 ft; windows wall-0008 at 20 ft, wall-0009 at 10
ft, sill 3 ft (a third window at wall-0009 3'6" was added near the end,
so later proposal output says 3 windows); floor by its walls; rooms
Great (8,12), Bed 1 (24,6), Bed 2 (24,18), Again (24,18); hip roof 6:12,
1 ft overhang, eave 9 ft. Starter assemblies; priced_as per type; a
made-up price for all 65 materials by CSV; overhead 10, profit 8; $55
crews on trades 6, 7, 8, 9.

## What held (checked by hand)

- Quantities: outside walls 112 LF at the outside face, partitions 23 and
  15 ft 6 in, 150.50 LF total; gross 1,354.50 SF; net 964.00 + 306.50;
  inside faces 1,524.125 SF with the T junctions taken out; slab 768 SF
  and 112 LF to the outside face; clear room sizes; base trim net of
  doors; roof 988.34 SF, 120 LF eave, 78 LF hip, 8 LF ridge; drip edge,
  starter, caps, shingles as whole pieces.
- Money: job cost, 10% overhead, 8% on cost and overhead, to the cent at
  every step; labor off and on; a $12/SF room allowance in and out; the
  sixteen divisions add to the job cost.
- Workbook: recalculated in LibreOffice it gives $187,465.44 (cottage)
  and $422,152.46 (`sixteen --assembled`); a changed price and a filled
  blank carry through to the price.
- CSV: price list out and back unchanged (130 rows); assemblies out, in
  to a new job and out again identical (298 rows); `$1,046.50`, `1,2`,
  `abc`, a negative, a wrong unit and a doubled row were each handled
  and named. The database workbook back into the same job left the price
  as it was.
- The field sheet: `9` and `108` with no unit refused, `90 ft` held for
  `--anyway`, good readings moved the price and were named.
- What is left out is named at the recap, the price, the workbook and the
  proposal (finding 1 is named there too, but never at entry).
- `sixteen`: five hard clashes; recap and divisions add; 10% and 8%
  right.

## Not run

The window; `check.sh`, `committed.sh`, `window-run.sh`; no demo script.
Not tried: drawings and tracing, gable roofs, price sheets in XLSX
coming back, IFC, a second supplier's quotes, `--at` for doors, the owner
PDF beyond its first page, the clash list checked against geometry.
The hand check of walls' framing counts (studs, plates) was not done.
