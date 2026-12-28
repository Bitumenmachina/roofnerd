# Judgment, the homeowner's seat, third pass (not ruled)

Commit built: `dd061aa`. Seat: homeowner, no trade, no software.

## Setup

`cargo build -p buildos` (`--offline` failed: crates not on the machine), debug binary,
work in a scratch folder. Every name and price made up. The page was read as text and as
pictures in Chromium (1100x800, 390x780), and as `export owner` PDFs through pdftotext.

    B=target/debug/buildos
    $B sixteen a.json ; $B sixteen b.json --assembled
    $B export page b.json b.html --for owner
    $B export owner b.json b.pdf                # $422,152.46

Below, `K` is `--status Assumed --source made-up`. My own walk was written from what I ran
before the earlier judge's file was opened.

## Findings, worst first

### J1. Another size of window the job already has: the price moves backwards, unsaid (misleading money)

    cp b.json u.json; $B set u.json window-0024 type "Window 5 ft × 5 ft" $K   # was 4 x 5
    cp b.json v.json; $B set v.json window-0021 type "Window 3 ft × 4 ft" $K   # was 5 x 5
    $B export owner u.json u.pdf ; $B export owner v.json v.pdf

A bigger window: $422,152.46 -> $422,113.28 (down $39.18). A smaller one: -> $422,257.35
(up $104.89). Both pages say "The price covers everything drawn" and nothing about the
window. The window unit stays $1,080.00 (every window in the sample is $1,080.00, whatever
its size); only the wall cut out and the trim move.
- 5 x 5: the reply to whoever typed it says "front window is at its old price"; the owner's
  page, `proposal` and, on a copy sent back, `compare` say nothing of it.
- 3 x 4: not even the reply says it.
- A NEW type (`type ... "Window 6 ft x 5 ft"`, then set) is said on the page. So the
  sentence depends on whether the type has an assembly on it, which a homeowner cannot
  see. Call 538I point 1 is worded for a type with no price of its own; this is the other
  road to the same effect.

### J2. Tile in the kitchen takes the cabinets, countertops and appliances out; the page does not say (silent loss)

    cp b.json f.json; $B apply f.json room-0040 "Bath, tile floor" --source made-up --change
    $B export owner f.json f.pdf

$422,152.46 -> $388,139.12. "Kitchen appliances; Cabinets; Countertops" drop out of "What
you are buying". The head says only "Toilet and bath accessories on kitchen have no price
yet ... The price will go up", and "It leaves out 1 item of work". Nothing says the
kitchen has no cabinets in the price; a reader takes tile to be $34,000 cheaper. The
builder's reply does list the six lines that came off. The same after a homeowner's copy
made this change and `take --all` took it: the builder's next page reads $395,019.97 with
no word of the kitchen's cabinets. The sample offers no plain tile floor for a room
(earlier H16), so this is the road a person takes for "tile in the kitchen".

### J3. A copy sent without the price says my allowance has no rate (says a false thing)

    cp b.json al.json; $B set al.json room-0040 allowance '$8/SF' $K
    $B copy al.json o2.json --for "Lee Owner"
    $B export page o2.json o2.html --for owner        # the PDF says the same

"Kitchen: for its floor, base and ceiling, no rate yet on 156.82 SF", beside "not sent".
The builder set $8.00/SF. A homeowner would write back that the allowance was never set.

### J4. An allowance and what I am over it by are on two different footings (cannot be traced)

Same `al.json`, the builder's own page: "Allowance: Kitchen $1,254.53" and "Over the
allowance: $1,459.14 more than the price". A person adds them: my floor and ceiling are
$2,713.67. In the price they are $2,949.53 ($2,482.77 with 10 % and 8 %): the allowance is
shown without overhead and profit, the amount over with them. The page's line "Overhead
and profit are in the price, not in the allowances" does not let me work it. The builder's
reply to `carry lines` on a $30/SF living room says "$9,118.02 under its allowance"; the
owner's page says "$10,832.21 under". One difference, said two ways.

### J5. My changed copy says two things about my kitchen (misleading)

    cp al.json job.json; $B copy job.json op.json --for "Pat Homeowner (made up)" --with price
    cp op.json back.json
    $B type back.json window "Picture window" --width "6 ft" --height "5 ft" $K
    $B set back.json window-0021 type "Picture window" $K
    $B door back.json wall-0012 type-0018 --offset "15 ft" --sill "0 ft" $K
    $B move back.json wall-0011 --by "2,0" $K
    $B apply back.json room-0040 "Bath, tile floor" --source made-up --change
    $B export owner back.json back.pdf

"What you are buying" lists "Tile flooring  kitchen 157 SF", while "Yours to decide" on the same page
says of the kitchen "Chosen: Hardwood flooring, ...". "17 things changed since: not in
this price" is said (good), and not one of the 17 is named, so I cannot check what I sent.

### J6. "west window" does not say which (misleading)

"1 thing is at the price of what it replaced: west window" (window-0021 set to a new 6 x 5
type). Four windows are called "west window" (window-0021 and 0030 on the first floor,
0055 and 0060 on the second). The sentence gives no floor or wall.

### J7. Words (a word)

- "It leaves out 2 items of work with no price yet: Framing and carpentry 1; Doors and
  windows 1": the figures read as part of the names (add a door: `door b.json wall-0012
  type-0018 --offset "15 ft" --sill "0 ft" $K`).
- "Casing and trim at the door on door 1 have no price yet". "door 1" is nowhere else.
- "99 to check" (copy without price) and "35 more to check" name nothing.
- "read from a search extract, not opened" is the source of the tile waste in the sample.
  `show` prints it, and `compare` prints it as "by Pat Homeowner: 10 % for cuts: ...", my
  name on the builder's research note. (Not on the owner's page.)
- `compare` says "boundary: 4 points ft, ...; in the copy 4 points ft": says nothing.

## What I did not count

`take` of the 24-thing copy took 3 min 51 s and `compare` 2 min 41 s on the debug build;
no release build was timed. The earlier judge saw about half that.

## What held

- The parts add to the price on every page tried (422,152.46; 420,693.32; 428,113.80;
  395,019.97).
- Copies, default and `--with price`: no builder's unit cost, overhead or profit figure and
  no yard's name in what I searched (b.html, al.html, op.pdf, the copy files for the
  sample's big figures).
- What I changed on my copy came back thing by thing with my name, as Assumed; my change
  to the allowance rate was "left for you"; my added door's unpriced lines were said.
- A new window size, brick, stucco, an added door: the head of the page says what has no
  price and names it.
- A past "good until" date reads "Price was good until ..." and the builder is told.
- The page asked for no web address; it reads on a phone width (first screen).

## The earlier findings, tried again

| | now | what I typed, what came back |
|---|---|---|
| H7 | held (mended) | kitchen allowance `$8/SF`: $420,693.32; cabinets, tops, appliances stay |
| H13 | changed | a new 6 x 5 type: $422,057.87 and "1 thing is at the price of what it replaced: front window"; an existing size: still unsaid (J1) |
| H19 | held | `type "Window 5 ft × 5 ft"` and `"... 4 ft x 5 ft"` are taken |
| H1 | not held, filed | no stone on the two faces in view |
| H9, H8 | held | "$4,502.39 less than the price"; "$1,459.14 over an allowance: see below" at the head (but J4) |
| H18 | held | changed copy no longer says the price covers everything drawn |
| H17 | held, with J3 | "The price was not sent with this copy"; no "generic" in `estimate` |
| H14 | not held, filed | wall-0011 `--by "2,0"`: $428,113.80, no reason; "to be checked" $31,797.57 -> $171,317.73; no clash mentioned |
| H15 | held | "Brick veneer on 2 walls has no price yet" (wording in J7) |
| H3 | not held, filed | "$31,797.57 rests on 64 things", none named |
| H2 | not held, filed | clicking the front door: name and "Door, first floor" only |
| H5 | not held, filed | no date on anything I am to decide, no way to answer |
| H20 | held | "Price was good until January 1, 2020" |
| H21 | not held, filed | `options` is the builder's table; no page of alternates for an owner |
| H10 | held as ruled | parts still move; one line now says why |
| H6 | not held, filed | "Assumed" on some rows only |
| H16 | not held, filed | only a bathroom's tile floor (and see J2) |
| H12 | not held, filed | door, job: "a door cannot carry an allowance"; no lump-sum allowance |
| H4, H11 | not held, filed | "standing seam", "wainscot", "water closet", "lavatory", "SF", "Running the job" |

## Not run

The window (`buildos-app`), `tools/check.sh`, window demonstrations, command-line
demonstrations. `take --only/--but/--use-copy`, `copy --with hours/costs`, BCF, IFC. A
2 ft wall move was tried outward only. J1, J2 and J3 were each seen twice (two sizes; the
job and a returned copy; two copies). J4 to J6 were run once.
