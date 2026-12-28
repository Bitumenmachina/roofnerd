# Judgment, not ruled: the project manager, many copies out at once (1228d)

**Commit built:** `dd061aa7` (detached). Debug build for most of the walk, release build (`cargo build --release -p buildos`)
for the later repeats. Command line only: the window, `check.sh`, `committed.sh` and `window-run.sh` were not run. No web
search. Every name and figure is made up.

**Seats:** the builder's project manager (PM); and each party as receiver: HVAC contractor, architect, homeowner.

## Setup (all findings but 1 start from this)

    B=target/debug/buildos          # work in an empty folder of your own
    $B sixteen j.json --assembled
    $B builder j.json "Pruitt Homes"
    $B export subcontractor j.json bidreq.csv --division 15     # fill every Unit price with 13.57, save as rival.csv
    $B import bid j.json rival.csv --from "Rival Air (made up)"
    $B set j.json job-0001 overhead 13.7 --status Known --source "my books"
    $B set j.json job-0001 profit 9.3 --status Known --source "my books"
    $B set j.json room-0039 allowance 8.75 --status Known --source "owner contract"
    $B set j.json room-0040 allowance 9.25 --status Known --source "owner contract"
    $B copy j.json hvac.json  --for "Aerotech Mechanical (made up)"
    $B copy j.json arch.json  --for "Marlow Studio (made up)" --with price
    $B copy j.json owner.json --for "Jo Harlan (made up)" --with price

K below is `--status Known --source <word>`. Each party set its own name with `me` (its own `BUILDOS_ME` file).

    # HVAC
    $B move hvac.json duct-0106 --by "1,0" K
    $B size hvac.json duct-0114 "8 in round" K
    $B place hvac.json level-0007 fixture "Ceiling register, 4 x 10" --at "38,26" --offset "8.85 ft" --system "Supply air" K
    $B run hvac.json level-0007 duct type-0105 --points "32,24 38,24 38,26" --height "8.4 ft" --system "Supply air" K
    $B remove hvac.json duct-0108
    $B measure hvac.json duct-0102 "height above its level" "8' 2\"" --source tape
    # architect
    $B move arch.json wall-0015 --by "1,0" K
    $B set arch.json window-0024 type type-0020 K
    $B door arch.json wall-0014 type-0033 --offset "38 ft" --sill "0 ft" K
    # homeowner
    $B apply owner.json room-0043 "Bath, tile floor" --source "my choice" --change
    $B set owner.json room-0040 allowance 12 K
    $B set owner.json window-0026 type type-0020 K

## Findings, worst first

### 1. `take` with the two files the wrong way round writes all the builder's costs and markup into the party's copy
**Money shown to a party it is not for.** Seat: PM (and every party who then gets that file).

    $B new t.json "Swap test"; $B level t.json ground --elevation "0 ft" --height "8 ft" K
    $B type t.json wall "w6" --thickness "6 in" K
    $B wall t.json level-0002 type-0003 --points "0,0 20,0" --height "8 ft" K          # wall-0004
    $B line t.json wall-0004 "Framing" face_area --cost-type material --division 6
    $B set t.json wall-0004 unit_cost 4.37 --line Framing --status Known --source "my price"
    $B set t.json job-0001 overhead 13.7 K; $B set t.json job-0001 profit 9.3 K
    $B copy t.json ts.json --for "Aerotech"          # "it has no hours, no costs, no markup"; grep -c 4.37 ts.json -> 0
    $B take ts.json t.json --all                     # the two names swapped

Said: `TAKEN from a saved copy of "Swap test"` ... `line Framing, unit cost: not priced; in the copy $4.37/SF` ...
`the job's overhead: unknown; in the copy 13.7 %` ... `profit ... 9.3 %`. Then `estimate ts.json`: job cost $699.20
(160 SF × 4.37, right), PRICE $868.92 (× 1.137 × 1.093, right), and `grep -c 4.37 ts.json` -> 2.

No refusal and no question. `ts.json` says in its own heading that it was copied from this job, and the program calls the
builder's ORIGINAL "a saved copy" of it. Right: refuse ("ts.json is the copy sent to Aerotech: put your job first").
Same on the 16-division sample: `take` of a `--assembled`-less copy wrote 432 priced lines, PRICE $468,909.98, into it.
`compare` swapped also goes through, printing the builder's costs as "the copy's changes".

### 2. Putting back a thing the builder had removed brings it back with no price
**Silent loss of money.** Seat: PM.

    cp j.json P.json; $B remove P.json duct-0106          # "$198.00 is out of the job cost"
    $B take P.json hvac.json --all                        # "both changed ... not in the job now"
    $B take P.json hvac.json --use-copy "duct-0106"

Said: `taken branch to living west (duct-0106) ... the copy's side of what both changed` / `the job cost was $350,326.28
and is now $350,326.28 (1 line left out of it)`. The duct had `11 LF × $18.00 = $198.00` of the builder's own price. It
comes back `unit cost: Ductwork, installed unknown ... no price entered`: the party's copy has no prices, and the job's
own line is not restored. Nothing says "it came back without its price". It also comes back under another number
(duct-0426 or -0427), so `show P.json duct-0106`, the number the take just printed, answers `Not in this job`.

### 3. Taking one side of a moved wall leaves the walls broken, and nothing says so
**The job moves something wrongly; misleading.** Seats: PM, architect.

    cp j.json P.json; $B move P.json wall-0015 --by "-1,0" K      # the builder moves it too
    $B take P.json arch.json --all
    $B take P.json arch.json --use-copy "wall-0015: wall line"
    $B show P.json wall-0017 | grep "line on"                     # (13, 22) to (24, 22)
    $B show P.json wall-0015 | grep "line on"                     # x = 15

Said: `taken partition at 14 ... the copy's side of what both changed` / `clashes: none gone, none new`; `check` passes.
The wet wall still starts at x = 13 and now runs 2 ft through the partition into the next room. The first `compare` (no
conflict) says `wet wall, partition at 14, wet wall moved with it`; the conflict rows do not, offer four separate
`--use-copy` names, and taking one alone is allowed without a word. The second-floor partition stays behind too.

### 4. No record of what a thing was before, and nothing at all of a thing removed
**Lost record.** Seat: PM ("who changed this and what did it say?").

After `take`, `show` gives one source on the new value: `height above its level 8' 2" (tape, Sam Ortiz, HVAC, ..., taken
from the copy (Aerotech ...))`. The 8.4 ft it was, and its source "sample plan M-101", are gone. A removed duct
(`take` of `remove hvac.json duct-0108`) leaves no trace: `show A.json duct-0108` -> `Not in this job`; no verb lists what
was taken, from whom, or when. Removed finish lines (office hardwood) the same. The PM page after all three takes does not
contain "Ortiz", "Marlow", "Harlan", "Aerotech", "8' 2" or "changed". The `take` printout is the only record and it is not
kept. Nor does anything say who did the taking.

### 5. A removal is credited to a company only, with no person and no date
Seats: PM. With `me "Sam Ortiz" "HVAC"` set in the copy, every changed or added row of `compare` says `by Aerotech
Mechanical (made up): walked, Sam Ortiz, HVAC, 2026-12-28`; the removal of duct-0108 says `by Aerotech Mechanical (made
up)`, nothing else. The other way about too: a thing the builder removed shows `not in the job now`, with no who or when.

### 6. An allowance both sides changed is not counted as a conflict
**Conflict settled without saying it is one.** Seats: PM, homeowner.

    cp j.json Q.json; $B set Q.json room-0040 allowance 10 K
    $B compare Q.json owner.json

Said: `priced kitchen (room-0040), allowance: 10.00 $/SF; in the copy 12.00 $/SF ... left for you: the job's own price
stands` and `0 both changed`. The builder changed it (9.25 to 10) and the homeowner changed it (9.25 to 12). The row reads
exactly like a price the builder never touched; no "in the job: who". The job's figure wins under `--all`.

### 7. `take --all` adds the party's duct type even when the change that needs it is left as a conflict
**Something in the job nobody chose.** Seat: PM.

    cp j.json P.json; $B size P.json duct-0114 "7 in round" K; $B take P.json hvac.json --all

Said: `taken duct 8 in round (type-0421), type, added` and, in the same list, `both changed branch to office (duct-0114)
... in the copy duct 8 in round: left for you`. duct-0114 stays 7 in; an unused "duct 8 in round" is now a type of the job.

### 8. The same number means two different things to the builder and the party
**Misleading; a phone call goes wrong.** Seats: PM, HVAC.
After `take`, the job renumbers what it added. HVAC's copy: `fixture-0422` register, `duct-0423` (6 ft), `duct-0424`
(2 ft). Job after `take hvac --all`: `fixture-0421`, `duct-0422` (6 ft), `duct-0423` (2 ft). So "duct-0423" is the 6 ft
piece to Sam and the 2 ft piece to the PM, and the bid request sent out next says `No. 422` / `No. 423`. Take the copies in
another order (owner, arch, hvac) and the numbers come out different again. Within ONE `compare` report on a job where the
builder had resized duct-0114: `(duct-0114), type: duct 7 in round (type-0421); in the copy duct 8 in round (type-0423)`
and, lower, `added duct 8 in round (type-0421)`: one number, two things. What held: a second send-back from the same
party landed on the right pieces.

### 9. The homeowner's copy does not hold the homeowner's own allowance
Seat: homeowner. Sent `--with price`. `show owner.json room-0039` -> `? allowance unknown`; `estimate owner.json` ->
`living room's allowance stands, with no figure ... kept by the builder`, and every line `no price`. `proposal owner.json`
and the owner page say `$8.75/SF ... $5,378.79` and `$4,902.30 over`. One file, two answers; and when the homeowner picks
tile or changes the allowance in the file, nothing can say over or under.

### 10. Nothing in a party's copy is that party's first
Seat: HVAC (and every party). `estimate hvac.json`: 1,647 lines; line 5 is `Building permit`, the first `Ductwork` is line
1186. `estimate` has no `--division`; the copy `--for "Aerotech Mechanical"` differs from the architect's only in its name
and whether the price is in it. (`export page --for subcontractor --division 15` exists, but it is a page to read.)

### 11. A developer's note reaches the PM in `compare`
Seats: PM, homeowner. The homeowner's tile row: `by Jo Harlan (made up): 10 % for cuts: a tile maker's guidance read from
a search extract, not opened; the tile and its layout decide`. It is also given as if it were who made the change. Likewise
`by ...: the source as the job has it, sample plan M-101; moved (...), taken from the copy (...)`, which no PM can parse.

### 12. A ceiling register is called a "plumbing or light fixture" to the homeowner
Seat: homeowner, HVAC. Proposal and owner page after the takes: `Leaves out: 1 plumbing or light fixture, 2 ducts, not
priced`. It is the HVAC register.

### 13. A room cannot be renamed, and the refusals do not say so
Seat: architect. `set arch.json room-0043 name "Study" K` -> `room-0043 has 13 cost lines; say which one with --line`;
with `--line "Lay the flooring"` -> `"Study" is not a number`; `rename arch.json office "Study"` -> `"office" is not an
item of the job`. So the "architect renames a room" case was NOT tested.

### 14. Comparing is slow, and swapped it looks hung
Seat: PM. One `compare` of a party's copy: 52 s debug, 10 s release. `take --all`: about a minute in debug. Swapped
(`compare hvac.json j.json`): no output after 7 minutes of release time (18 minutes of debug CPU); on the smaller sample
it finished in 2 min 30 s. Nothing is printed while it works.

### 15. Small
- `take --use-copy` of a wall says of the architect's door `added: as you said`; the user said nothing about the door, and
  the earlier true reason (`the new door overlaps door-0422`) is gone.
- The clash list names pairs that cannot be told apart: `16 x 8 supply duct and 16 x 8 supply duct`, and twice over
  `16 x 8 supply duct and 6 in supply duct: first floor, kitchen`.
- The homeowner's "tile in the office" adds `Toilet and bath accessories` to an office (the assembly's line), and the
  proposal then says they have no price on office.

## What held

- Making a copy changes not one byte of the job. No copy held the rival's bid (13.57, $6,689.69), a yard's name or price,
  a unit cost, a rate, overhead or profit (searched as text). `export prices` / `export page --for pm` from the HVAC copy
  gave no money.
- `compare` changed no file. Taking the three copies a second time took nothing. An untouched old copy, after the
  builder's later changes, said 0 changes and took nothing (nothing of the builder's was undone).
- Duct size, move and height, both changed: `both changed`, left for me, `--use-copy` words given. Two parties changing the
  same window differently: `both changed`, the first taken names who it came from, in either order. One removed and another
  moved (duct-0108): said both ways round. The architect's door over the builder's door: `cannot be taken`.
- With a name set, the builder's side of a conflict says `in the job: site, Dana Pruitt, Project manager, 2026-12-28`.
- The job file compared before and after `take` (part by part): only what was named moved, but for finding 7. (East wall
  money moved too: both widened windows are in it.)
- Arithmetic after all takes: cost types add to the job cost $349,983.19; + 13.7 % $47,947.70; + 9.3 % $37,007.57 = price
  $434,938.46; the PM CSV's 808 amounts add to $349,983.19; the owner page's parts add to $434,938.46; kitchen 168.38 SF ×
  9.25 = $1,557.50; living over 3,930.67 × 1.137 × 1.093 = $4,884.80.
- `take --only "duct-0423"` took that and said the rest was left.

## Not run

The window; the database workbook round trip; hand-editing a copy and sending it back; `--with hours` / `--with costs`
copies; a room rename (finding 13); xlsx lenses were written but only the CSVs were read; the supplier lens was spot-read,
not added up line by line.

## Against `judgment-subcontractor-1228c.md` (read after the walk above was written)

- **Its 1** (a raised receptacle comes off its circuit unsaid): no receptacle tried, so not met as such; but my HVAC duct
  `measure` warned "no longer meets ..." on the act, and its row in `compare` and `take` said nothing of open ends.
- **Its 2** (an unpriced receptacle counted "drawn and priced"): not met; I copied none.
- **Its 5** ("job cost with it ..., without ..." reads backwards on a removal): the same wording is in my removal rows; I
  read past it without flagging it.
- **Its 9** (different number in the sub's copy and the builder's file): met, finding 8.
