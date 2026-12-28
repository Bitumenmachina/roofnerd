# Judgment: the builder's seat, the money path from an empty job

Commit built: `dd061aa7`. Seat: a general contractor's estimator, thirty
years of takeoffs, no software background. Command line only.

Setup: `cargo build -p buildos` (the first try with `--offline` failed
to resolve a crate); `B=target/debug/buildos`; work in a `mktemp -d`
folder. LibreOffice and openpyxl were used to recalculate the workbook.
All names and prices are made up.

The house: an L, outside walls 0,0 34,0 34,18 22,18 22,28 0,28 drawn to
the outside face, 9 ft, two partitions, 3 doors, 4 windows, a slab by
its walls, rooms, a 6:12 hip roof with a 1 ft overhang.

## The base job the findings start from ("base.sh a.json")

    S='--status Known --source taped'; J=a.json
    $B new $J "Pine Lot"
    $B level $J Main --elevation "0 ft" --height "9 ft" $S
    $B type $J wall "Ext 2x6" --thickness '6 in' $S
    $B type $J wall "Int 2x4" --thickness '4 1/2 in' $S
    $B wall $J Main "Ext 2x6" --points "0,0 34,0 34,18 22,18 22,28 0,28" --closed --face outside --height "9 ft" $S
    $B wall $J Main "Int 2x4" --points "14,0 14,28" --height "9 ft" $S
    $B wall $J Main "Int 2x4" --points "14,14 34,14" --height "9 ft" $S
    $B type $J door "2868" --width "2 ft 8 in" --height "6 ft 8 in" $S
    $B type $J floor "Slab 4in" --thickness "4 in" $S
    $B floor $J Main "Slab 4in" --walls $S
    $B room $J Main Living --at 7,8 $S
    $B room $J Main Kitchen --at 24,7 $S
    $B room $J Main "Bed 1" --at 18,20 $S
    $B roof $J "Main roof" --points "0,0 34,0 34,18 22,18 22,28 0,28" --pitch 6:12 --eave-height "9 ft" --overhang "1 ft" $S
    $B import assemblies $J starter
    $B set $J "Ext 2x6" priced_as "Exterior wall, 2x6, lap siding"
    $B set $J "Int 2x4" priced_as "Interior partition, 2x4"
    $B set $J rooms priced_as "Room, hardwood floor"
    $B set $J roofs priced_as "Asphalt shingle roof, whole roof"
    $B set $J job overhead 10 $S; $B set $J job profit 8 $S
    $B export prices $J p.csv   # filled with made-up figures, then:
    $B import prices $J q.csv

With my prices this reads: job cost ~$38,425.93, PRICE ~$45,650.00.
The dollar figures below move with the prices; what happens does not.

## Findings (numbered as met; ranked at the end)

### 1. A second roof over the same walls is taken and priced (wrong money)

    $B roof a.json R2 --points "0,0 34,0 34,18 22,18 22,28 0,28" --pitch 6:12 --eave-height "9 ft" $S

Same corners as "Main roof", the overhang left off (the mistake of
someone who draws the roof again to "fix" the overhang). Said: "roof-0153
"R2" solved from its footprint". No warning. PRICE goes $45,650.00 to
$50,264.29 (+$4,614.29); on my fuller job $96,362.01 to $105,860.14.
`check`: "job checks out". The takeoff lists two roofs over one house.
The same happens with the same overhang and the eave at "9 ft 1 in"
(+$12,920.90 on the fuller job). Only the very same outline at the very
same eave height is refused ("a second roof there would be counted
twice"). Right: the second roof lies over the first; refuse it, or say
loudly that the roof is counted twice, as walls and floors are.

### 2. Moving an outside wall leaves the partition that teed into it short, and two rooms become one without a word (wrong quantity, silent)

    $B move a.json wall-0006 --by "4,0" $S

wall-0006 is the east wall; partition wall-0012 (14,14 to 34,14) ends on
it. Said: "wall 1 followed", "wall 3 followed", floor and roof followed.
Nothing about the partition or the rooms. The partition stays at x=34
with the wall now at 38: a gap of about 3 ft 6 in. Takeoff: "Kitchen: no
clear size, not a rectangle", "Bed 1: no clear size, another room has
its space". In the estimate Kitchen now carries both rooms' floor and
ceiling (485.11 SF of hardwood where it had 269.95) and every Bed 1
quantity is Unknown and out of the cost (117 lines to 111). `check`:
"job checks out". `remove` of a wall says exactly this ("Bed 1 has no
size now... out of the job cost"); `move` says none of it. Right: the
teed partition follows its wall, or the move says it was left short and
names the rooms and the dollars.

### 3. A count typed by hand reads Known, and cannot be marked Assumed (breaks "flag, never fabricate")

    $B new k.json k
    $B line k.json job "Survey stakes" 4 --cost-type material
    $B set k.json job unit_cost '$100' --line "Survey stakes" $S
    $B export estimate k.json k.csv      # the job,Survey stakes,Material,4,EA,100,400.00,Known,...
    $B vif k.json                        # "nothing. Every value that can be measured is Known..."

No `--status` and no source was ever given for the 4. The same line with
"4 EA" is refused without them ("--status: Known or Assumed?"), and a
bare "4" with them is refused too: "--status and --source go with a
measure typed on the line, like "60 SF"; "4" is a formula or a count".
So a guessed count (stakes, loads, days of rental) can only ever read
Known. Right: a count I guessed is Assumed and says who guessed it.

### 4. A door goes in where a partition tees into the wall (wrong quantity, untidy)

    $B door a.json wall-0011 2868 --offset "14 ft" --sill "0 ft" $S

Partition wall-0012 starts at (14,14), the middle of that door. Taken
without a word; `check`: "job checks out"; `clashes`: 0. A wall cannot
end in a doorway. An overlapping door IS refused, so I expected this to
be. (`clashes` does say wall against wall is never tested.)

### 5. A room outside the house is taken (misleading)

    $B room a.json Main Yard --at 30,25 $S

(30,25) is outside the L. Said: "room "Yard", priced as "Room, hardwood
floor"". Thirteen more lines join the left-out count; the room total
reads "no total"; the homeowner's page prints "Outside no size yet"
under Hardwood flooring. Takeoff does say "no walls close round it", but
the verb should have said it when I did it. Seats: builder, homeowner.

### 6. The field says the unit is different; the price of the old unit stays and nothing says so (misleading money)

    $B sixteen s.json
    $B export field-sheet s.json sf.csv
    # in row "95 what it is" put As found: Air handler, horizontal
    $B import field-sheet s.json sf.csv

Said: "what it is is Air handler, horizontal, found on site (it was Air
handler, vertical, Assumed...)", "the price is $468,909.98, as it was".
The line stays at $4,300.00, the vertical unit's money, the question
leaves the VIF list, and `show` reads "what it is Air handler,
horizontal (measured...)". Right: "the price is still the one for the
old unit; price the new one".

### 7. "Hand" of a door is said to have the whole door's money riding on it (misleading)

`vif` on my job: "door 1 ... ~$2,505.01, 5 lines ... check: ?hand"; on
`sixteen`, "front door $2,705.00 check: ?hand". The list is sorted by
these dollars, so left or right hand ranks above clashes (the hard
clashes are $334.55 and under). The hand of a prehung door does not put
its whole price in doubt. Sorting is by dollars as promised; the dollars
do not make sense to me.

### 8. Soffit is eave length times overhang, not the soffit's area (small quantity)

Outline of eaves 960 SF less walls' 832 SF = 128 SF. The six eave lines
add to 132 SF of soffit (36+20+12+10+24+30). Outside corners are counted
twice and the inside corner not at all. 4 SF here.

### 9. Words and small things

- A comma refused says "write a point (9.05)" whatever figure I typed
  ("96,50", "$3,85"). I would read 9.05 as my number. Say mine.
- `measure a.json wall-0005 plan length ...`: "wall 1 has no entered
  value called "plan length"" is a program's way of talking.
- Bringing the same filled field sheet in again says "1 value was
  measured" though nothing changed.
- `set ... unit_cost` on a typed line says nothing of what the job cost
  did; a material price set does.

### 10. Hours cannot be typed over a labor line's hours (wrong money if the plain number is meant as hours)

    $B estimate a.json          # wall 1: Frame and sheathe the wall  ~20.4 hr  $62.00/hr  ~$1,264.80
    $B set a.json "wall 1" quantity 24 --line "Frame and sheathe the wall" $S

The line prints in hours. I type 24, meaning 24 hours. Said: "quantity =
24 SF", "the price was $96,362.01 and is $94,977.27"; the line is ~1.6 hr,
~$99.20. `"24 hr"` is refused: "orders in hr, which is what the line
already comes out in", which I cannot act on. The unit and the price
change are said, so it is not silent. Right: take "24 hr" as the hours, or
say "this line is worked out from SF; to fix its hours, ...". Seen once on
this job (the job with my fuller prices).

## Ranked, worst first

1. Finding 1, second roof counted (wrong money).
2. Finding 2, moved wall leaves the partition short (wrong quantity, silent).
3. Finding 6, field says a different unit, old price stays (misleading money).
4. Finding 3, a typed count reads Known (breaks a fixed rule).
5. Finding 10, hours typed over a labor line (money).
6. Finding 4, door where a partition tees in (quantity).
7. Finding 7, a door's hand carries the whole door (misleading order).
8. Finding 5, room outside the house.
9. Findings 8 and 9 (small).

Findings 1, 2, 4 and 5 were run a second time on a fresh job from the base
commands; 3 on a fresh job of its own; 6 on two fresh sample jobs; 7 seen
on two jobs. No helper agent was used.

## The earlier findings, tried again

`judgment-builder-1228b.md` (commit `a0682a87`), by its own steps, on
`dd061aa7`.

1. **A taped outside length moving the wall: held (mended).** `measure
   m1.json "wall 1" "wall line" "36 ft"` -> "36' 0" on its outside face,
   measured... the price is $3,240.00, as it was"; walls 64.00 LF. Closed
   house: 36 ft accepted, nothing moved; "35 ft 6 in" now refused as 6 in
   short. The field sheet shows "36 ft on its outside face".
2. **A plain number takes the line's money out: held (mended).** `set ...
   quantity 500 --line "Lap siding"` -> "quantity = 500 SF", "the price was
   $3,611.52 and is $4,163.28"; the line 550.00 SF, $1,567.50. See my
   finding 10 for where the line's printed unit is not the typed one.
3. **The price list's round trip strips Known: held (mended).** `import
   prices m3.json k.csv --status Assumed --source roundtrip` leaves "Lap
   siding,SF,2.85,,Known,yard quote 114"; the files are identical.
4. **The field sheet's opening place: held (mended).** "Measure its center,
   from the outside corner at its west end", job has "34 ft"; `measure ...
   "33 ft 9 in"` is taken and said from that corner.
5. **A jamb inside the cross wall: held (mended)** for the wall at the end:
   "its jamb is 3 in inside wall 2; its center can be 33 ft 9 in along the
   wall at most". A partition teeing into the middle of a door is still
   taken (my finding 4; the lead has it as 533Z point 33 in the words "a
   partition that ends on a wall's side does not hold a door off", so I
   saw it and go on).
6. **False "a wall is missing": held (mended).** `floor m4.json L1 S
   --walls` says no wall is missing. The NOTE under it is clearer.
7. **Partitions listed as outside face: held (mended).** After `remove
   m4.json "wall 2"` the partitions read "one face".
8. **"the job": held (mended).** `line m4.json "the job" x "1 EA"` is taken.
9. **LS, hr, sheet, roll: held (mended).** `1 LS`, `8 hr`, `2 sheets`,
   `3 rolls`, `10 lb`, `1 month` are all taken. (A line with no cost type is
   "in no price until it has a cost type", said.)
10. **"generic" and the left-out wall (filed, 533Z 28): changed.** With no
    yard named it now says "no supplier has quoted a material of this job".
11. **The workbook's Price cell (filed): still so.** "as written: Assumed";
    the lines left out are lower on the tab. Seen, go on.
12. **A verify row's dollars cannot be opened: changed.** `vif <file> --row
    1` lists the lines under the row. The roof row still carries $42,092.59
    over 127 lines on my house for an eave height.
13. **Words (filed): mostly changed.** "9 lines with a quantity of 0"; "only
    a Labor line is switched off"; `set ... quantity 5000` on a labor line
    is taken as SF. Still: "Downspouts... a figure it is worked out from is
    not known"; the field sheet's example for an EA line reads "like 72
    SF"; a bare `2` for that line is refused. Seen, go on.

## What held

- Walls: each said at its outside face and center line; 124 LF outside
  plus 48 LF partitions = 172 LF; gross 1,116 + 432 = 1,548 SF; openings
  80 SF and 35.56 SF come off right. Floor by its walls 832 SF, 124 LF.
  Roof 960 x 1.118 = 1,073.31 SF; eave 132, ridge 18, hip 87, valley 15.
- Refusals: a number with no unit, a door past the wall's end, a window
  through the plate, overlapping openings, a wall over a wall, a floor
  over a floor, a crossed outline, a negative quantity, a measurement
  twice or half the drawn (with the price it would make).
- Money: job cost $77,392.94, overhead $7,739.29, profit $6,810.58,
  price $91,942.81 by hand and in the recap. The workbook's formulas
  recalculate (LibreOffice) to the same, with no error cells; the sixteen
  divisions add to the job cost; line amounts are quantity x price.
- The price and the workbook both say how many lines they leave out. So
  does the homeowner's page and PDF; its parts add to its price.
- Allowance: $12 x 359.44 SF = $4,313.25, and the job cost moves by
  exactly the lines taken out. Labor off and on by line. Remove a wall:
  it says the dollars and the rooms.
- Field: a wall height measured 9 ft to 8 ft made it Known and moved the
  price $14,224.98 to $13,758.18 (checked: $385.78 of cost x 1.21).
- Round trips: price list out, in, out: same file; semicolons and a BOM
  read; a figure 100 times the old is held; "my database" out and in
  gives the same price; rate marked Assumed stays Assumed.

## Not run

The window; `tools/check.sh` and the demonstrations; IFC, gltf, BCF,
DXF, plan set; supplier quotes, bids, awards, copies and merge; drawings
and scans; footings, beams, runs and fittings of my own (only the sample
house's).
