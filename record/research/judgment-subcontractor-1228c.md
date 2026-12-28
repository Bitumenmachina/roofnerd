# Judgment: the subcontractor's seat (plumber, then electrician), third pass

Commit judged: `dd061aa7`. Seat: a plumber and an electrician who bid from
drawings and have no software background. Piece: one file every party works on,
from the subcontractor's side.

Setup: `cargo build -p buildos` (the offline build lacked a crate, so it was
built online); `B=$PWD/target/debug/buildos`; work in a scratch folder outside
the repository; `$B sixteen j.json`; `S='--status Known --source x'`;
`$B me "Sparks Electric" Electrician` with HOME in the scratch folder.
Command line only. The window, `tools/check.sh`, `committed.sh` and
`window-run.sh` were not run. No helper agent. The cold walk below was written
before the earlier judge's notes were opened.

## The cold walk: findings, worst first

### 1. A receptacle raised 3 1/2 in comes off its circuit and nobody is told (silent loss; electrician, builder)

    $B copy j.json e.json --for "Sparks Electric"
    $B measure e.json "receptacle, living" "height above its level" "18 in" --source Sparks
    $B takeoff e.json        # under Power
    $B compare j.json e.json

`measure` says only "receptacle, living: height above its level is 18 in,
measured (it was 1.2 ft ...)". The takeoff then has "open: living circuit,
piece 4 of 4: its second end at (30, 0.35, 1.4)". `compare` shows the height and
nothing else; `take` says nothing of it either. The same act on a lavatory says
"no longer meets ... they are where they were and did not move with it", and
`compare` carries "connections stayed behind: 3 open ends". Sliding the
receptacle with `move` also says it. The takeoff adds, two lines below the open
end, "living circuit, piece 4 of 4 passes over receptacle, living's Power
connection ...: joined to it, with no fitting": open and joined at once.

### 2. A receptacle with no price is counted "drawn and priced", and left out of the count of unpriced work (wrong count; electrician, builder)

    $B copy e.json "receptacle, kitchen" --by "6 ft west" --source Sparks
    $B compare j.json e.json
    $B take j.json e.json --all
    $B estimate j.json
    $B export subcontractor j.json r.csv --division 16

The new receptacle comes back with no price. The estimate says in one place
"left out: fixture-0293: "Set and connected": the line has no price" and in
another "Receptacles: 3 drawn and priced; the rooms' rule counts 50". Two are
priced. The bid request prints the same "3 drawn and priced", and its row for
the new one does not say "no price of ours" as the other new rows do.

With a new cable, a new switch and the copied receptacle together, `compare`
says "added work with no price: 2 things" and `take` "2 things added have no
price yet". There are three. With the copied receptacle alone, `compare` prints
"Set and connected: 1 EA, not priced" and no "added work with no price" line at
all.

### 3. A bidder's own added rows are not in their bid's total (wrong money; both trades)

Fill a plumbing request by line, delete the water closet row, and add above
Total two rows of your own with no Ref: `trap primer ... 1 EA 250 250` and
`hose bibb ... 2 EA 180`. Then `$B import bid h.json q3.csv --from "Adds Rows"`.

"their bid: $5,405.20, the sum of 94 rows". By hand the sheet comes to
$6,015.20 ($5,405.20 + $250.00 + $360.00). It is said lower down
("$610.00 on 2 rows of their own", "not in their bid by the row"), but the
figure headed "their bid" is $610.00 under what they asked, `award` puts
$5,405.20 in the price, and the $610.00 is nowhere in it.

With a Total it goes wrong the other way. Rows at $5,505.20, one own row
"hose bibb" at $250.00 in the Where column, Total 6000: the reply says "$250.00
on 1 row of their own" and "$494.80 of their Total is on no row". With their own
row counted, $244.80 is on no row. Its line also prints "row 101: hose bibb: :"
with a doubled colon where Scope is blank.

### 4. No place on the sheet says where an alternate goes (untidy; both trades)

The foot of the sheet has Total, Includes, Excludes, Bid by, Date, Good until
and no Alternate. Typed at the foot in the first column, as the other foot
entries are ("Alternate" | "tankless water heater, add 1200"), it comes back as
"1 thing on their sheet not read". Typed in the Where column with a figure under
Amount, it is read and said as "alternate, not in their bid" (printed "add: ,
$1,200.00", a stray colon and comma).

### 5. "the job cost with it ..., without ..." reads backwards on a removal (misleading; builder)

    $B remove w.json "cold to water closet 1"      # in a plumber's copy
    $B compare j.json w.json

"removed cold to water closet 1 ... job cost with it $394,699.67, without
$394,705.37". With the pipe the job cost is $394,705.37; without it,
$394,699.67. "With it" means "with the change". Also, `compare` and `take` do
not say the water closet now has no cold water (the bid request does: "its cold
connection is open").

### 6. The system is refused by the name the takeoff prints (a word; plumber)

`$B run k.json "first floor" pipe "Pipe 1/2 in round" --points "30,3 30,9"
--height "2 ft" --system "Domestic Cold Water" $S` answers "says it belongs to
"Domestic Cold Water", which is not a system in this job". The takeoff heads it
"Cold water  (Domestic Cold Water; ...)" and the usage line offers "Domestic
Cold Water" as a system's kind. The refusal does not list the job's systems.
`--system "Cold water"` works.

### 7. A new cable is "size not known" in one place and "12/2 NM-B" in another; a cable's gauge cannot be set (a word; electrician)

Gauge can only be given by first making a cable type with a made-up round size
(`$B type e.json cable "12/2 NM-B" --round "0.4 in"`). `run` with it, then
`compare`: "cable: power, size not known, 7 ft 8.4 in long". The bid request of
the same job after `take`: "12/2 NM-B cable". An existing run cannot be given a
gauge: `$B size e.json "kitchen circuit, piece 2 of 4" "12/2" $S` answers "a
size is given to a duct, a pipe or a conduit" and does not say what to do
instead. 173.25 LF go out to bid as "gauge, conductors and kind not said".

### 8. A switch placed by a stranger goes out as "Fixture, amperage not said, Unknown" (a word; electrician)

`$B place e.json "first floor" fixture "Switch" --at "20,0.3" --offset "48 in"
--system Power $S`. The request row reads Scope "Fixture", "How sure" Unknown,
though it was placed as Known. `place ... "Duplex receptacle"` (no `fixture`)
answers "Duplex receptacle is not in the job" though the job has two, and does
not say what to type.

### 9. The same thing has a different number in the sub's copy and the builder's file after `take` (misleading; both)

Where the sub placed something, removed it and placed it again (which `place`
itself tells a stranger to do when no system was given), `take` numbers afresh:
the switch is fixture-0294 in the copy and fixture-0293 in the builder's file.
With more added, the copy's fixture-0296 was the switch and the builder's
fixture-0296 the copied receptacle. A phone call by number lands on the wrong
thing.

### 10. Small ones

- A tee is written "3/4" x 1"" ("2 of 3/4" x 1", ..." under Cold water). A
  plumber writes the run first and the largest first.
- Drain and waste elbows read "3" elbow"; the trade says bend. Tees and wyes are
  counted in a sentence under the totals and have no row to price.
- `clashes` lists a 5/16 in overlap of two pipes as a hard clash, above a heading
  "Within tolerance (2 in or less, not a clash)". A tradesman asks which it is.
- `vif` gives a clash as "at (18.5, 22, 8.4)"; `clashes` gives the same one as
  "in the wall of bath, 4' 4" E, 5' 10" N of the SW corner". The field list is
  the one that needs the words.
- Importing an .xlsx bid prints "bold, decimals and color other than white text
  are not read". The decimals were read (a unit price of 10.375 worked to the
  cent); the sentence says otherwise to anyone reading it.
- A note I change on a row is reported as "differs from the job now: ..., Note:
  their sheet ..., the job blank".
- In the copy, `estimate` and `takeoff` start at General Requirements and the
  first floor's walls whatever `me` says my trade is. My work comes first only on
  `export page --system Plumbing` and on the bid request.

## What held

- Plumbing quantities by hand: cold 69.62 LF + hot 50.00 LF by size match the
  request (1/2 in 20.4, 3/4 in 67.12, 1 in 22.7, unknown 9.4); waste and vent
  5.8, 35.9, 16.7, 8.5 LF match. Cable 89.25 + 84.00 = 173.25 LF; conduit 9.55.
  25 electrical lines in the estimate, 25 rows in the request.
- No builder's price, cost, markup or other party's name in the request (by
  system, by division), in the subcontractor's page (text and source), or in a
  copy. A copy of a job with bids carries only the recipient's own.
- Bids: lump sum ($18,500), by line ($5,505.20 = 36 EA x $100 + 190.52 LF x
  $10), a blank row "Not priced", "incl." / "N/C" / 0 as at no charge, "1,250"
  read, an Amount that disagrees with its Unit price refused by row, a changed
  quantity named both ways, a second bid from one name taking the first's place,
  an .xlsx filled and returned.
- Award and decline: job cost +$9,046.06 (= $18,500.00 - $9,453.94), price
  +$10,746.72 (x 1.10 x 1.08), and back to $468,909.98 on decline.
- The plumber's copy, taken back: moved lavatory, raised lavatory, resized
  riser, added pipe, removed pipe; each named, each signed with name, trade and
  day; a comparison of the two job files shows nothing else moved but the next
  number. New clash said before taking.
- Resizing a waste run says which elbows kept their size.
- Hard clashes: the soil stack through the trunk duct, the vent through the attic
  riser, the return grille over the cold main are ones I would call real, said by
  names I know. No pipe through a beam is in the sample.

Run once each only: the .xlsx round trip (8 and 10's workbook sentence), the
alternate in the Where column. Findings 1, 2, 3, 5, 6, 7, 8 and 9 were run a
second time and came back the same.

## The earlier findings, tried again (`judgment-subcontractor-1228b.md`)

Fresh sample `h.json`, `S='--status Assumed --source Pat'`.

1. **Held (mended).** `copy ... --for "Pat Pipe"`, `place` hose bibb and `run`
   pipe in "Cold water", a smoke alarm and cable in "Power", `take --all`,
   `export subcontractor h1.json all.csv` and `export page ... --for
   subcontractor`: hose bibb, pipe 1, smoke alarm and cable 1 are on both;
   "4 drawn with no price of ours".
2. **Held.** `place` floor drain and receptacle with no system: the reply now
   says "in no system, so on no trade's request" and what to type. The plain
   request has "In no trade: 2 things drawn in no system"; `--division` and
   `--system` say "2 things placed in no system are not in this list".
3. **Held.** $18,500.00 bid, `award`: "in the price: $18,500.00 in place of our
   ~$9,453.94"; price ~$468,909.98 to ~$479,656.70; `estimate`, `export pm` and
   the PM page name it; `decline` puts it back; a second award on the same
   system is refused ("decline it first").
4. **Held.** `move "lavatory 1" --by "2 ft east"`: "its cold, hot and waste
   connections stayed behind: 3 open ends", on the move, in `compare` and on the
   request. (The request's LF does not change, which the open ends say.) The
   same is **not** said for a receptacle's height: finding 1 above.
5. **Held.** "Receptacles: 2 drawn and priced; the rooms' rule counts 50". (The
   word "priced" goes wrong on a copied one: finding 2.)
6. **Held for saying; tees still have no row.** The request has the three
   "places where a run meets another with no fitting drawn" lines and "By size:
   Fitting" lines. Sent on in 533Z.
7. **Held.** `size "cold main to the baths, piece 1 of 2" "1 in"`: `size`,
   `compare`, `take` and the request's elbow row ("keeps the size it was made:
   check it") all say it. The elbow is still 3/4", as ruled.
8. **Changed.** The estimate workbook's Recap and the PM export now say "Leaves
   out: 2 fixtures, 1 pipe, 1 cable, not priced", and the PM export lists them
   to verify. `export estimate h1.json est.csv` still has 432 rows, none of the
   four and no such note: seen, sent to 533Z point 40.
9. **Not held; sent to a later contract** (533Z, subcontractor's 9). `set
   "lavatory 1" "height above its level" "32 in"` still answers "is a
   measurement"; `measure` 48 in on a receptacle is still refused as over twice.
10. **Not held; sent to a later contract.** `set "cold riser" made_of "Copper
    type L" --line "Piping, installed"` with `--status`: "leave --status and
    --source off". The sample's pipe lines are still Subcontract.
11. **Partly held; the rest sent on.** No "his" or "he" on the request. `award`
    by the name now answers with the refusal for that bid, not "Nothing in this
    job is called". The columns and "Set and connected" are as they were
    (533Z).
