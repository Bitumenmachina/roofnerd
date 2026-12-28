# Judgment, not ruled: subcontractor (plumber, then electrician)

Commit a0682a8. `cargo build -p buildos` (the offline build failed; built online).
Command line only. Sample: `buildos sixteen h.json`. All names and figures made up.
Worst first. Each was run; 1 to 4 were reproduced a second time.
In the commands, `S` is `--status Assumed --source Pat`.

## Findings

### 1. What the sub adds is left off the whole bid request, and nothing says so
Wrong quantity, silent loss. Plumber and electrician.

    buildos sixteen h.json; buildos me "Pat Pipe" "Plumber"; buildos copy h.json pat.json --for "Pat Pipe"
    buildos place pat.json "first floor" fixture "hose bibb" --at "0,10" --offset "2 ft" --system "Cold water" --status Known --source Pat
    buildos take h.json pat.json --all
    buildos export subcontractor h.json all.csv                    # 216 rows: no hose bibb, no note
    buildos export subcontractor h.json p.csv --system Plumbing    # row "hose bibb", "1 drawn with no price of ours"
    buildos export page h.json all.html --for subcontractor        # no hose bibb

The same with added pipe (`run ... --system "Cold water"`, 5 LF and 12 LF) and, on an
electrician's copy, a smoke alarm and 19 LF of cable: on the `--division` request, not
on the plain one. (A receptacle made with `copy` brings its line with it and is on
both.) Right: the plain request carries them too, or says it does not.

### 2. A device placed without a system is on no bid request at all
Silent loss. Electrician and plumber.

    buildos place pat.json "first floor" fixture "floor drain" --at "30,10" --offset "0 ft" S
    (electrician) buildos place eli.json "first floor" fixture "receptacle" --at "8,1" --offset "1 ft" S
    buildos take ...; export subcontractor with: nothing, --division 15 or 16, --system Power

`compare` files the receptacle under "In no division". Neither the receptacle nor the
floor drain is on any of the requests. The estimate says "nothing is priced on 4 things
that could be (2 fixtures, 2 cables)" while the Division 16 request says "3 drawn with
no price of ours": the fourth is the receptacle. The placing command does not ask for a
system or warn ("no line item, so no price" only).

### 3. Awarding a bid changes no figure anywhere, and does not say so
Wrong money / misleading. Every trade (and the builder).

    buildos export subcontractor h.json pl.csv --system Plumbing    # type 18500 beside Total
    buildos import bid h.json pl.csv --from "Test Pipe Co"
    buildos award h.json bid-0293 --status Known --source signed
    buildos estimate h.json                                          # 15 Mechanical ~$27,031.74, PRICE ~$468,909.98, as before

The estimate still carries ~$9,453.94 for that plumbing against an awarded $18,500.00:
$9,046.06 short before overhead and profit. `estimate`, `export pm` (CSV) and the
project manager's page do not mention the award (searched for the company and the
figure); only `bids` has it. Declining moves nothing either. Two bids can be Awarded on
the same system (one line: "also awarded on system Plumbing"), $24,065.20 awarded.

### 4. A fixture moved 2 ft comes off its pipes, and nobody is told
A change not said. Plumber.

    buildos move pat.json "lavatory 1" --by "2 ft east" S
    -> "fixture-0153 moved 2 ft east" / "no wall meets it: nothing followed it"
    buildos compare h.json pat.json      # position changed; not a word about pipe
    buildos takeoff pat.json             # Waste: "1 network; 3 open ends ... open: lavatory 1: its Waste connection"

Cold water goes from 1 open end to 3, hot from 0 to 2, waste from 1 to 3: the lavatory's
three connections and the pipes that fed them. The bid request shows the same LF
as before, so the pipe to reach the new place is not counted. A plumber reads "no wall
meets it" as nothing to do. Right: say the supply and waste stayed behind, on the move,
in `compare` and on the request.

### 5. The electrician is asked to bid 2 receptacles; the job's rooms say 50
Wrong quantity, silent. Electrician.

`show h.json` gives each room "~ receptacles": 10, 4, 3, 3, 5 on each floor = 50.
`export subcontractor h.json e.csv --division 16` asks for 2 receptacles and 2 lights,
and the estimate prices 2. Nothing on the request or the page says 48 are not in it.
No boxes, switches, or smoke alarms are listed or said to be missing.

### 6. Tees and wyes are missing from the plumber's fittings, unsaid
Quantity silently dropped. Plumber (and HVAC).

`takeoff h.json`: "places where a run meets another along its length with no fitting":
cold 6, hot 3, sanitary/vent 4 (supply air 10). The bid request lists elbows only and
does not mention these (`grep -c "no fitting"` on it: 0). The "By size" summary also
totals pipe and duct but no fittings; 29 plumbing elbows must be counted row by row.

### 7. A pipe or conduit resized leaves its old elbow on the request
Wrong quantity (size). Plumber, electrician.

    buildos size pat.json "cold main to the baths, piece 1 of 2" "1 in" S
    -> "elbow 1 is on it, and keeps the size it was made: check it"
    buildos take h.json pat.json --all; export subcontractor ... --system Plumbing
    -> row 169: 1" pipe; row 170: 3/4" elbow

Same with 2" to 3" service conduit and its 2" elbow. The warning is shown only to
whoever typed `size`: `compare`, `take` and the request do not repeat it.

### 8. The estimate workbook and the PM's export drop added work without a word
Silent loss. Builder, reading a sub's change.
After taking two added pipes, `estimate`, `proposal` and the owner's page say
"Leaves out: 2 pipes, not priced". `export estimate` (CSV, XLSX) and `export pm`
(CSV, XLSX) have 432 rows, no pipe 1 or pipe 2, and no such note (searched for
"leaves", "not priced", "pipe 1"; only a clash row names pipe 1).

### 9. A raised mounting height can only go in as a field measurement
Reads as Known when it is a proposal. Plumber, electrician.
`set ... "height above its level"` is refused: "is a measurement: measure ...".
`measure` then says "height above its level is 32 in, measured". A sub proposing a
higher receptacle or lavatory has measured nothing. (On the bid request it shows
"Assumed", while the command said "measured".) `measure` also refuses 48 in as "over
twice the 1.2 ft the job has; there is no price yet. Measure it again".

### 10. A sub cannot say what pipe or cable it is
Every row reads "material not said" / "gauge, conductors and kind not said".
`material pat.json "Copper type L" LF` is accepted (it lands "In no division" on the
builder's price list), then `set pat.json "cold riser" made_of "Copper type L" --line
"Piping, installed"` is refused: "only a Material line is made of a material". All the
sample's pipe lines are Subcontract. The refusal says nothing to do instead. The
material the sub added goes to the builder on `take` anyway.

### 11. Words
- Plumber, electrician: "his bid", "his Total", "his sheet", "a row of his own": a
  company (or a person nobody asked) is "he". Say the company's name or "their".
- `award two.json "Other Plumbing" ...` -> 'Nothing in this job is called "Other
  Plumbing". Closest: Other Plumbing, system Plumbing (bid-0294)'. The closest is the
  very name typed. `award` wants the bid-number and does not say so.
- "Set and connected" is the only scope for a fixture; no rough-in, no trim-out. The
  column "Where" holds the thing's name and "Size" holds what it is ("Lavatory").
- Added work is "pipe 1", "cable 1". An added smoke alarm is Scope "Fixture", Size blank.
- `compare` repeats "job cost with it $394,705.37, without $394,705.37" under every
  change, the same figure both ways, for added work that simply has no price.
- "conduit 3 in round, type" is listed as added work "In no division".
- Clashes are named well, but carry "[pipe-0246]" and "(18.5, 22, 8.4)" first.
  Several floor penetrations give no hole size ("1 hole, at": the elbows of water
  closet 2 and tub 2).

## What held
- No money of the builder's on the request (CSV, XLSX: one visible sheet, no hidden
  columns), the page, or the copy (unit costs, overhead, profit are empty; no other
  company's bid is in the file; `bids` on the copy says none). `vif` on the copy shows
  no dollars.
- Plumbing quantities agree with the takeoff by hand: 1/2" 11.60 + 8.80 = 20.4 LF;
  3/4" 35.32 + 31.80 = 67.12; 1" 22.7; 2" 23.8 + vent 12.1 = 35.9; 3" 16.7; 4" 8.5;
  1 1/2" 5.8; refrigerant 34.5; fixtures 8 (2 WC, 2 lav, 2 tub, sink, water heater).
- Cable 48.65 + 40.6 + 35.95 = 125.2 LF first floor, 48.05 second; conduit 9.55.
- Bids: lump sum, by line (5,565.20 worked by hand), a row left out, a changed
  quantity, an added row, exclusion, include and alternate were all read and said
  beside the estimate, with "not like for like". A second sending replaces the first
  and says so. Sorted rows and semicolons read right; a deleted row is named; "20 LF",
  "18.5k", "TBD", -5 and a blank sheet are refused with what to write instead.
- `take` moved only what was changed (compared the two job files key by key). A
  builder's and a sub's change to the same pipe is held "both changed, left for you to
  settle". A removed soil stack is said, with its LF and dollars. Each change is signed.
- The two hard clashes of duct against soil stack and vent read as real ones, and the
  cold main at the return grille and water service against sink waste are worth a look.
  The sample has no beam, so pipe against beam was not tried.

## Not run
The window (by the brief). No HVAC judgment beyond what shared Division 15 showed.
No scan, IFC or plan verbs. `--with price|hours|costs` copies. The pages were read as
text (scripts not run, 3D not seen). `take --only`, `--but`, `--use-copy`. XLSX filled
in and brought back (the bids were CSV).
