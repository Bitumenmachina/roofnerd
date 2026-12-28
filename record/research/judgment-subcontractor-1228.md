# Judgment, not ruled: the subcontractor (plumber, then electrician), one shared file

Commit judged: `b3975d5`. Built with `cargo build -p buildos` (`--offline` did not resolve
here). Command line only; the window was not started. Every name and figure is made up.

Set up for every finding below, in a folder of my own:

    B=<repo>/target/debug/buildos
    A="--status Known --source field"      # unquoted on purpose
    $B sixteen j.json

## Findings, worst first

### 1. Pipe the plumber adds is left out of the builder's next bid request, without a word
Seat: plumber (and electrician). Wrong quantity; silent loss.

    $B export subcontractor j.json r1.csv --division 15
    $B run j.json level-0007 pipe "Pipe 3/4 in round" --points "20,22 26,22" --height "1 ft" --system system-0089 $A
    $B export subcontractor j.json r2.csv --division 15
    cmp r1.csv r2.csv      # identical

The takeoff counts the new 6 LF; the request does not, and its "285 other lines, in other
divisions, are not in this list" does not change. Seen twice (also after `compare` / `take`
of a sub's copy: `takeoff` has 63.12 LF of 3/4 in water pipe, the request's "By size" says
57.12; 27.2 LF of 1/2 in against 21.2). `estimate` does say "nothing is priced on 4 things",
and the one-page for the subcontractor does list "Drawn, not in this list: pipe 1". The
fill-in sheet, which is what gets priced, says nothing. In `compare`, 12 LF of added pipe, a
hose bibb and 10 LF of cable read "job cost with it $394,705.37, without $394,705.37", and
`take` reads "the job cost is as it was". Right: the added work is a row with no price of
ours, or at least a count of what is drawn and not listed.

### 2. There is no plumbing-only sheet to fill in
Seat: plumber. Wrong money.

    $B export subcontractor j.json p.csv --division 15                 # 147 lines: plumbing AND HVAC
    $B export subcontractor j.json p.csv --system Plumbing             # refused: no system called "Plumbing"
    $B export page j.json p.html --for subcontractor --system Plumbing # works: 96 lines, "51 other lines under 15 Mechanical"
    $B export subcontractor j.json p.csv --system "Cold water" --system "Hot water"   # "--system is given twice"

The page knows what plumbing is; the sheet does not. One system at a time repeats the same
fixtures (the lavatory is in the Cold water cut and again in the Sanitary cut), so three or
four sheets would price them more than once. A plumber's lump of $14,500 is set against
"the Estimate: ~$27,031.74, 147 lines", ducts and heat pump included. Priced by the row, he
gets "52 rows Not priced". The refusal names nine systems and not the two words the other
verb takes. The electrician's `--division 16` is whole and right.

### 3. No tee is counted, and the bid request does not say so
Seat: plumber. Wrong quantity.
`takeoff j.json` says "places where a run meets another along its length with no fitting":
6 cold, 3 hot, 4 sanitary. The request and the page list 29 elbows and no tee, coupling or
wye, and nothing on either says 13 joints have none. A plumber checking fittings against the
takeoff would take 29 as the fitting count. (I did not run `fitting --all`.)

### 4. A moved fixture leaves its pipes behind, and nobody is told
Seat: plumber. Misleading.

    $B copy j.json d.json --for "Drip Plumbing"
    $B move d.json fixture-0153 --by "2 ft east" $A
    $B compare j.json d.json

`move` says "no wall meets it: nothing followed it". Nothing about the cold, hot and waste
that no longer reach the lavatory. `compare` and `take` show the new position and a new
clash (lavatory and water closet) and no open connection; only `takeoff`'s list of open
ends has it. `measure ... "height above its level"` on the other lavatory does warn ("no
longer meets cold to lavatory 2 ..."). `move` should say the same, and so should `compare`.

### 5. The sub's copy carries the builder's hours and production rates
Seat: builder's money seen by the subcontractor.

    $B sixteen q.json --assembled
    $B copy q.json qc.json --for "Drip Plumbing"     # "it has no costs, no markup, no other party's prices"
    $B export estimate qc.json qc.csv

149 rows in hours, 1,236 hr in all: "its hours are 405.00 SF at 40 SF/hr", source "made-up
price book", framing, siding and the rest, none of it plumbing. The plain sample's copy
also carries "Superintendent, days on site: 480 hr". The bid request promises "None of our
prices or hours are in this list"; the copy gives the hours away. With crew rates a sub can
guess, this is the builder's labor.

### 6. The program names things it will not take by name
Seat: both. Misleading.
`show`, `move`, `size`, `set`: `$B move j.json "lavatory 1" --by "2,0"` says "Not in this job:
lavatory 1". `$B find j.json lavatory` prints 20 names and no numbers. To do anything a
sub has to read all of `show` for `fixture-0153`. Every report, bid sheet and clash uses the
name.

### 7. The same receptacle is priced one way and not another
Seat: electrician. Wrong money.

    $B place j.json level-0007 "Duplex receptacle" --at "20,0.4" --offset "18 in" $A
        # "Duplex receptacle is not in the job"  (two are)
    $B place j.json level-0007 fixture "Duplex receptacle" --at "20,0.4" --offset "18 in" --system system-0093 $A
        # placed, no line, not priced, not in `export subcontractor --division 16`
    $B copy j.json fixture-0271 --by "8 ft west" --source me
        # priced $145, in the request

`items j.json` on the sample lists 0 items.

### 8. The electrician cannot say what wire it is, and two counts disagree
Seat: electrician. Wrong quantity / a word.
`$B size j.json cable-0262 "12/2" $A`: "a size is given to a duct, a pipe or a conduit". The
request says "cable, gauge, conductors and kind not said" for all 173.25 LF, and I found no
verb that says it. The sample has no switch at all. `show` gives each room "~ receptacles"
(10, 4, 3, 3, 5 on a floor) while the job has two receptacles in the house, and the bid
request has two; nothing says which to bid. The takeoff calls wire "Cable 0.4\" round".

### 9. "2 in or less, not a clash" and then clashes under 2 in
Seat: both. Said two ways.
`clashes j.json`: hard clashes include "overlap 5/16 in" (water service, kitchen sink waste),
"1 3/16 in" (tub waste, light cable) and "1 1/4 in" (return grille, cold main); the next
heading is "Within tolerance (2 in or less, not a clash)".

What I would call real: duct through the soil stack, duct through the vent, return grille
on the cold main, the water heater in the door's way. The 5/16 in pipe touch is a nudge on
site. The cable against the tub waste is not a clash an electrician would take: the cable
goes round. A cable meeting the box it feeds is listed too (within tolerance); it is the
termination.

### 10. Bids: award changes nothing and says nothing of it
Seat: builder, seen from the sub's side. Misleading.
Award and decline never move the price (the usage says bids are in none of the figures);
`award` itself does not say "the price is unchanged". Two plumbers can both be Awarded on
Division 15 (one note, "also awarded"). A row the sub adds (two hose bibbs, $500) is shown
and called "not in his bid by the row", so his bid reads $18,936.24 where he wrote work for
$19,436.24.

### 11. A plumbing copy can take a wall out, and the rooms are not named
Seat: plumber / builder. Misleading.
`remove d.json wall-0017`, then `take j.json d.json --all`: the wall goes. `compare` lists
the wall's own three lines and "4 lines left out". Not listed: the utility room's flooring,
ceiling and base lose their quantities ($1,023.37), the bath's tile goes 53.54 SF to 111.29
SF, and both partitions' board and paint change.

### 12. Words and untidiness
- Both: `clashes` and `vif` cannot be asked for one trade or system.
- Both: `[duct-0100]`, `(18.5, 22, 8.4)`, "check: ~size", "?type", "measure: ~connection 1
  size" in `clashes` and `vif`; "1 ft 4.95 in" (no trade writes it); "where it is is".
- Both: the bid sheet's "Size" column holds "Water closet", "Panelboard, 200 A"; its "Scope"
  column says "Set and connected" for every fixture.
- Plumber: "By size" puts cold with hot, waste with vent, and (division 15) refrigerant
  with water pipe.
- `export subcontractor` says "39 rows under its headings" for 25 lines, and "7 rows" for
  an empty job with none.
- `set <job> fixture-0153 height_above_level "30 in"` answers "carries height_above_level,
  which its quantity, "1", does not use". It should say to use `measure`.
- `compare`, both changed: "by Volt Electric: the source as the job has it, ..." does not
  read.
- A new conduit size taken from a copy shows as "added conduit 2 1/2 in round, type, In no
  division".

## What held
- Pipe lengths I checked against their ends: water service 22.7, soil stack 13.1, vent
  12.1, building drain 8.5, cold riser 10. "By size" matches the takeoff on the untouched
  sample, and cable 89.25 + 84.00 = 173.25.
- No price of ours, markup, overhead, crew rate, allowance or other party's bid or quote
  text was found in the bid request, the subcontractor page or the sub's copy (hours are
  the exception, finding 5).
- A bid by the row adds right (36 EA at $450, 178.02 LF at $12, 20 LF at $30: $18,936.24). A changed
  quantity, an exclusion and an alternate are each said. A lump sum is called not like for
  like.
- A unit cost changed in a sub's copy is left alone by `take --all`: "the job's own price
  stands".
- `compare` and `take` credit each change to the sub. Two subs' copies taken one after the
  other did not undo each other. The same thing changed on both sides is left to the builder.
  Taking a copy twice takes nothing.

## Not run
The window. `copy --with costs|price`. `export bcf`, `export ifc`. A bid filled in as XLSX
(`demos/bids.sh` does it). `fitting --all`. `take --only`, `--but`, `--use-copy`. A bid
brought in after the job changed. No demonstration script was run. No web search.
