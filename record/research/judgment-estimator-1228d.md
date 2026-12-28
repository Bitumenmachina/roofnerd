# Judgment, not ruled: the estimate sheet and what is written out of it (estimator, with the PM reading)

Commit judged: `dd061aa`, built with `cargo build -p buildos` (the `--offline` build failed for want of a crate, so it fetched).
Command line only. openpyxl 3.1.5 and LibreOffice were on the machine. Every name and figure is made up.

## Setup used below

    B=$PWD/target/debug/buildos ; K='--status Known --source est'
    $B sixteen h.json                 # plain sample
    $B sixteen a.json --assembled     # assembled sample

Small job `j.json` (20 x 10 ft outside, 8 ft walls):

    $B new j.json "Judge cottage"; $B level j.json first --elevation "0 ft" --height "8 ft" $K
    $B type j.json wall Ext --thickness "6 in" $K; $B type j.json floor Slab --thickness "4 in" $K
    $B wall j.json first Ext --points "0,0 20,0 20,10 0,10" --closed --face outside --height "8 ft" $K
    $B floor j.json first Slab --walls $K; $B room j.json first "Living Room" --at "6,5" $K
    $B set j.json job overhead 10 $K; $B set j.json job profit 10 $K
    $B set j.json "wall 2" allowance 50 $K; $B set j.json "Living Room" allowance 30 $K
    $B import assemblies j.json starter
    $B apply j.json "wall 2" "Interior partition, 2x4" --source e
    $B apply j.json "Living Room" "Room, hardwood floor" --source e

## Findings, worst first

### 1. Taking the stud line off a wall also drops the plates, headers and sills out of the price (wrong money)

    $B remove-line a.json wall-0010 "Studs, 2x6 at 16 in"
    $B estimate a.json

Said: `took "Studs, 2x6 at 16 in" off wall-0010: 51 EA, $390.45`, and nothing else.
The job cost fell from $355,347.19 to $354,717.11: **$630.08**, not $390.45. The other $239.63 is
Plates $122.40 + Headers $108.63 + Sills $8.60. Those three lines now read `Unknown` /
"a figure it is worked out from is not known". Price $422,152.46 to $421,403.93.
Done on the small job too (`remove-line j.json "wall 2" "Studs, 2x4 at 16 in"`): Plates, Headers, Sills go Unknown.
I took each of the other lines off one at a time (one thing of each kind on `a.json`): no other line did this.
The wall has not changed, so the plate, header and sill lengths should not. An estimator who takes
the stud line off to type a count of their own loses the other three. `apply ... --change` brought the stud line and the three back.
Seat: estimator, framer. The `?` rows and the recap's "leaves out 3" say it later; the answer to the command does not.

### 2. The same answer gives the wrong stud count (wrong quantity)

Same command: `51 EA, $390.45`. The sheet says `~57.00 EA` at `$6.85`. 51 x 6.85 = 349.35, not 390.45; 57 x 6.85 = 390.45.
The count said is before waste, the dollars after it. Small job: `8 EA, $36.00` against a sheet of 9 at $4.00.
Seat: estimator.

### 3. The allowance and the lines on an outside wall are measured on two different areas (misleading; money on an allowance)

`price j.json` with wall 2 (10 ft outside, 8 ft) detailed:

    priced by its net area: 76.00 SF
    allowance   $3,800.00 at $50.00 per SF
    detail      ~$699.91, which is ~$8.7489 per SF of its outside net area

699.91 / 80 = 8.7489, but the allowance's rate is on 76 SF: like for like it is **$9.21/SF**. The two rates sit
one under the other and are not comparable. An estimator who takes $8.75 to the next wall's allowance is 5 % short.
The allowance itself is center line (9.5 ft x 8 = 76 SF) while the wall's siding and framing lines read the
outside face (80 SF), and `takeoff` prints neither 76 nor a total of the center-line faces (it gives 480 outside, 448 inside; the allowances use 464).
On `a.json`: `set a.json wall-0010 allowance 20` carries 330 SF = $6,600; its lines are worked from 335 SF.
The homeowner's page prints "South wall: $20.00/SF on 330.00 SF".
Seat: estimator, PM, homeowner.

### 4. A crew rate changes nothing on the assembled house, and there is no way to say "use the crew" for a trade (misleading)

    $B crew a.json 9 70 $K

`9 Finishes crew: $70.00/hr ... prices no labor line; 62 at their own rates`. The `crew` table then shows a rate of $70.00
beside `~$21,596.73` for 390.6445 hr, which is $55.28 an hour, not $70. Other trades read `no rate` beside thousands of dollars.
To make one line follow, `set ... unit_cost unknown --line ...`, one line at a time; the reply names no price and does not
say the line will follow a crew. (It does: crew 7 at $60 then priced "Hang the siding" 7.5833 hr = $455.00, correct.)
Seat: estimator.

### 5. A labor line cannot be made a subcontract (the job asked cannot be done)

    $B cost-type a.json wall-0010 subcontract --line "Hang the siding"

`is Subcontract and carries a production rate; a subcontractor's work is a quantity and a price, and in-house work is Labor...`
It does not say what to do, and I found no verb that takes a production rate off a line. The way left is to take the line
off and type a new one. `labor off` is refused on a material line, so a material line can only be removed, not switched off.
Seat: estimator, PM.

### 6. On a labor line, `quantity` is the work, not the hours the sheet shows (misleading)

The sheet shows `Hang the siding ~7.5833 hr`. `set a.json wall-0010 quantity 1 --line "Hang the siding" $K`
answers `quantity = 1 SF` and the line becomes `~0.0333 hr ~$1.80` (was $409.50). An estimator typing hours is out thirtyfold.
The reply does say SF. Seat: estimator.

### 7. A typed formula is replaced with another, without a reason (misleading; money)

    $B set h.json wall-0010 quantity net_area $K --line "Cedar lap siding, installed"
    set wall-0010 quantity = outside_net_area

`show` lists `net area 330 SF` and `outside net area 335 SF`; the line comes to 335. Typed `face_area` (400) is kept as
`outside_area` (405). The reply shows the new words and never says it changed them or why. `line ... net_area` gives 335
and does not even echo the change. I understand this is meant for outside walls; the estimator is not told. Seat: estimator.

### 8. A unit price typed on a line answers with no money (misleading)

    $B set h.json wall-0010 unit_cost "9,500" $K --line "Cedar lap siding, installed"

`set wall-0010 unit cost = 9,500 (Known)` / `figures worked out again on: wall-0010`. The line is now $2,161,250.00 and the
price is up by over $2.5 million. No "price was / is", no warning. `set ... quantity` and `set ... overhead` do say
the price before and after; `set <material> price` says the job cost before and after and holds a far price on import.
A slip of a comma for a point goes through silently here. Seat: estimator.

### 9. The written estimate cannot bring a change back (the round trip the rules promise)

`export estimate h.json h.csv`, two cells changed, saved with a BOM and CRLF: the only way in is `import prior`, which keeps it
"to set against this job; it is no part of this job's price". The notes on the changed amounts are right and clear.
`export database` / `import database` does round-trip prices and assembly waste (held, below), but not a quantity or a
line typed on the job. Seat: estimator who works in the spreadsheet.

### 10. In the workbook, a price blanked reads $0.00 and the recap says nothing; hours do not follow (silent zero)

`export estimate a.json a.xlsx`; clear the unit cost of south wall "Plates, 2x6"; add 10 hr to "Hang the siding"; recalculate in LibreOffice.
The amount cell shows 0.00 (`=ROUND(D*F,2)` on an empty price), the recap's Material falls $122.40 with the same line count and no note.
Recap "Hours, as written" stays 756.0469 (it should be 766.04). The column does say "as written". The money otherwise follows to the cent.

### 11. The sheet does not name the things carried at an allowance (misleading)

With the two allowances and no assemblies, `estimate j.json` shows an empty sheet (`column totals none none none`),
`Allowances $8,930.00  2 things priced by an allowance and no cost line`, and no row or name for wall 2 or Living Room.
`price j.json` names them. Once lines are on them they are named. Seat: estimator, PM.

### 12. A second line for the same thing is priced twice without a word

    $B line a.json wall-0010 "Lap siding again" outside_net_area
    $B cost-type a.json wall-0010 material --line "Lap siding again"
    $B set a.json wall-0010 unit_cost 9 $K --line "Lap siding again"

The price rises $3,581.82 (335 x 9 x 1.10 x 1.08) beside the wall's own "Lap siding". Only an identical name is refused.
It is a hard thing to know by name; written down because it was asked for. Seat: estimator.

### 13. Words and small things

- `remove-line a.json eave-0077 Downspouts`: `with a quantity of 1.00 EA ("downspouts, downspouts = 1 EA", where the assembly
  writes "downspouts, downspouts = not known") entered on it`. Nobody can read that. Estimator.
- `with made of Casing and trim at the door entered on it` (and every line made of a material). Not English. Estimator.
- `$100/LF` as a wall's allowance: refused, "this is priced per SF". There is no per-LF price for a wall at all, and the
  refusal does not say to give it by the SF (LF x height). PM: partitions are very often budgeted by the LF.
- With lines carrying a thing and all of them removed: "none is on: nothing of it is in the price; its allowance of $3,800.00
  is not carried". True and loud, but it does not say `set ... carry allowance` to get the design price back; it does not come back by itself. PM.
- Wall 2 after apply: "11 lines still to price" (set side) and "13 of its 13 lines cannot be extended" (`price`). Two counts.
- Superintendent: the sheet says `480 hr`, the removal says `60 EA`; a PM says 60 days.
- A supplier's stud row is refused, "its row says no size", without saying which column takes the size. Estimator.
- I found no verb to price the job from a chosen yard; side by side is for reading, and ours is retyped. Estimator, PM.
- `estimate` on `a.json` runs 3,000 lines, the supplier section ending in hundreds of `? ... leaves out` rows that bury the
  totals. Estimator.

## What held

- Lines under an allowance are shown and in no total; `carry lines` swaps them in and never adds the two:
  $8,930 to $5,829.91 to $3,361.18 (699.91 + 2,661.27, every line added by hand); price 4,067.03.
  `carry allowance` puts the design price back.
- Recap: cost types and the sixteen divisions add to the job cost to the cent on both samples, the small job, after a
  division move (2,161.25 from 7 to 9), with a job line in no division (said, $800.00), and after an award.
- Waste, pack size (227.5 SF at 30 SF/bundle = 8 bundles, $2,280.00), stretch-out (30 LF x 1.5 ft x 1.10 = 49.50 SF;
  2 ft gives 66.00), crew rate on a line with none of its own: all right by hand. A price does not carry across units.
- Overhead and profit: 0 and 0 give price = job cost; 150 % is questioned; -5, 1500, `$10`, `1,0`, `abc` refused.
  I found no per-division overhead or profit.
- Refused: negative price, quantity or waste; `nan`, `inf`, `1e3`; a number with no unit for a stretch-out; the same
  assembly twice; another assembly without `--change`; a line of the same name (capitals and spacing ignored).
- Three price lists: bad rows refused by row with the reason, a price 74 times ours held, yard totals say how many lines are in them.
- A bid awarded takes the place of our 4 lines ($13,500 for $12,825, price 422,954.36), not on top; awarding twice changes
  nothing; `--beside` puts ours back; CSV and workbook agree.
- Workbooks: 483 and 885 formulas, no error cell, recap equal to the program; overhead and quantities changed follow.
- Supplier studs 389 = the estimate's; subcontractor's scope = the 202 subcontract lines by quantity; neither shows a
  dollar of ours, nor do the supplier, subcontractor and architect pages. PM's budget = $355,347.19. The homeowner page's
  parts add to its price.
- Database out and back: unchanged, 0 set and price the same; changed, the three changes said, a blank price refused with
  what to write, a deleted row said to be left.

## Not run

The window, `tools/check.sh`, the other demonstrations. `options`/alternates, `import prior` beyond one trip, `import bid`
with a Total in place of unit prices, field sheets, IFC, BCF, DXF, `export gltf`. No XLSX price list was brought in (CSV only).

Run twice, on two jobs or two runs: findings 1, 2, 3, 7, 8. The others were seen once.

## The builder's findings (`judgment-builder-1228c.md`), read after the above was written

1. Second roof over the same walls: not met; I drew no second roof.
2. Moved wall leaves the teed partition short: not met; I moved no wall.
3. A typed count reads Known: half met; a count with `--status` was refused in the same words, and I did not follow it up.
4. Door where a partition tees in: not met.
5. Room outside the house: not met.
6. Field says a different unit, old price stays: not met.
7. A door's hand carries the whole door's money: seen (the PM's sheet lists front door $4,518.64, "check: hand", on `a.json`); I did not judge it.
8. Soffit by eave length: not checked.
9. Small things: a typed line's unit price says nothing of the job cost, met (my finding 8, on assembly lines too); the comma wording not met.
10. Hours cannot be typed over a labor line's hours: met (my finding 6).
