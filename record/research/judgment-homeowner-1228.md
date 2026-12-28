# Judgment, not ruled: the homeowner's side (judgment-homeowner-1228)

Commit built: b3975d51 (`cargo build -p buildos`; with `--offline` the
resolve failed). Seat for every finding: **homeowner**. All figures are from
the made-up sample houses, worked in a folder outside the repository.

## Setup

    B=target/debug/buildos
    $B sixteen h.json ; $B sixteen a.json --assembled
    K='--status Known --source test'

The homeowner's page is `$B export page h.json owner.html --for owner`; the
PDF is `$B export owner h.json owner.pdf`; `$B proposal h.json` prints the
same text. Read as text (`pdftotext -layout`) and, for the HTML, as pictures
(Playwright, 1200 px and a 390 px phone).

## Findings, worst first

### 1. A new floor finish is priced, and the page still says hardwood
    $B set a.json room-0039 made_of "Tile flooring" --line "Hardwood flooring"
    $B export owner a.json a.pdf
Page: "Hardwood flooring  living room 615 SF, kitchen 157 SF, ..." and the
living room is not under "Tile flooring". Price $421,078.94 (was $422,152.46).
`estimate` shows the living room line, still titled "Hardwood flooring",
"made of "Tile flooring"", ~645.4547 SF at ~$6.40. Right: the page lists the
living room under Tile. The homeowner is told they buy one floor and are
priced another. **Wrong on the page.**

### 2. The homeowner's copy shows another price than the builder's page
    $B copy a.json ap.json --for "Pat Owner" --with price
    $B proposal ap.json        # or: export owner ap.json
Builder's file: $422,152.46. Homeowner's copy: **$389,334.51**, "It leaves out
149 items of work with no price yet" ($32,817.95 apart). The copy said "20
costs of yours are another yard's price: not sent, and its sums leave them
out". Two runs, same figure; no supplier quote typed (the sample's own). Right:
a copy sent `--with price` shows the price the builder offered, whatever is
held back under it. **Wrong money.** ("yard" is also a trade word.)

The other two ways are no better. With no `--with` (`$B copy h.json mine.json
--for "Pat Owner"`), `proposal mine.json` says "Price  no price yet / 432 items
of work have no price yet". `--with price` sends every unit cost, the labor
rates and the overhead and profit; there is no way to send the price alone.
(It says so when it writes the copy.)

### 3. Far over an allowance, and the page says nothing
    $B set h.json room-0039 allowance 8 $K
    $B set h.json room-0039 unit_cost 20 --line "Hardwood flooring" $K
    $B export owner h.json o.pdf
Builder's terminal: "living room's allowance of $4,917.75 stands: every line
priced, $15,129.11, $10,211.36 over it". Homeowner's page: price $462,621.18,
"Yours to decide / Allowance: Living room $4,917.75". No word that the choice
made costs $10,211.36 more (about $12,131.10 with markup, 10,211.36 x 1.188).
**Misleading about money.** After `set ... room-0039 carry lines`
the price goes to $474,752.26 and the allowance is gone from the page with no
trace: nothing says what it was, what was chosen, or why the price moved.

The allowance row also says nothing of what it buys: not "$8.00/SF", not the
area, and not that it stands for floor, base AND ceiling (the whole room), so
a person reads it as a flooring allowance. An allowance cannot be put on the
flooring line ("allowance belongs to the element"). No date to decide by,
nothing to choose from.

### 4. A bigger window makes the house cheaper; an added door does too
    $B set h.json window-0028 type "Window 5 ft × 5 ft" $K     # was 4 x 4
Price $468,909.98 -> $468,757.09 (-$152.89). By hand: window unit, flashing
and treatment unchanged at $1,150, $65, $380 (+$0); casing +4 LF x 5.40 =
+21.60; wall -9 SF x (9.50+2.10+1.60+2.40+1.10) = -150.30; net -128.70 of
cost, x1.188 = -152.90. The builder is told "its prices are as they were:
check them against its new size"; the homeowner's page is not.

    $B door h.json wall-0012 "Door 3 ft × 6 ft 8 in" --offset "20 ft" --sill "0 ft" $K
Price $468,909.98 -> **$468,249.45** (-$660.53): the wall is cut out, the door
is not priced. The page says "1 door is drawn and not priced" only far down,
under "Yours to decide" (the homeowner has nothing to decide there). The head
says "Not firm yet: some figures in it are assumed" and nothing about a part
left out. Compare the unpriced copy in finding 2, where the head does say it.
**Money reads as a saving.**

### 5. The page never says what changed
A window resized, a door added, a wall moved 2 ft
(`$B move h.json wall-0012 --by "0,2" $K`: price +$9,660.70, rooms kitchen
157 -> 184 SF and so on): the page shows the new price and new areas only. No
earlier price, no list of changes, nothing that ties a dollar to the change.
The builder's `options` and `compare` have it; no page or file for the
homeowner does. Alternates: none reach the homeowner at all (`options` prints
to the terminal; no page, PDF or workbook of it from the command line).

### 6. Setting one allowance changes every other line of the page
Finding 3, first command: "Elevators and lifts" $45,144.00 -> $45,235.37,
"Electrical" $5,592.02 -> $5,603.34, and so on down the list. Nothing about
the elevator changed. By hand 38,000 x 1.10 x 1.08 = 45,144.00. The
allowance's own overhead and profit are spread over the other parts
("Overhead and profit are in the price, not in the allowances"). A homeowner
who compares two pages sees the elevator go up because of a floor.

### 7. "What you are buying" leaves out most of what is paid for
Listed: roofing, outside walls, windows, ONE exterior door, two floorings.
Not listed: the 8 interior doors (the house has 9), the elevator
($45,144.00), the sauna, cabinets, appliances, plumbing fixtures, heating and
cooling, electrical. The elevator appears only as "Elevators and lifts" and
the sauna as "Saunas, pools and the like" (is there a pool?). "The price
covers everything drawn" is said, though neither is drawn: they are lines on
the job. In `a.json`: "17 windows  not chosen yet" and "1 exterior door  not
chosen yet" beside $32,687.82 of "Doors and windows".

### 8. "Still to be checked on site": $31,799.07 on 60 things, none named
"$31,799.07 of this price rests on 60 things / 30 more to check; no cost is
tied to them." Not one is named, on the page, the PDF or in the 3D. The
homeowner cannot ask about them or see which way the price may go. ("90
items" in `vif` is the builder's list.)

### 9. A thing on the house cannot be traced to a figure
Clicking the front door, a window, a wall or the roof gives its name and level
only ("front door / Door, first floor"; "plane 1 / Roof plane"): no finish, no
amount. The button "In the list" stays hidden for the front door, though the
list has "1 exterior door". "plane 1" means nothing to a homeowner.

### 10. A false "counted twice" warning on the room allowance
Finding 3's first command prints, on `set`, `proposal` and both exports:
"floor's lines ($9,637.99) and living room's allowance ($4,917.75) are over the
same floor ... if they are the same work, take one of the two off". The
floor's lines are "Excavation and gravel base" and "Concrete slab on grade";
the allowance is for finish flooring, base and ceiling. A builder who does as
told takes $9,637.99 of concrete out of this homeowner's house. Not on the
page itself. **Wrong advice.**

### 11. A price date in the past is printed without a word
    $B export owner h.json g.pdf --good-until 2020-01-31
"Price good until January 31, 2020", and it is the last line of the page, not
at its head. With no date the page has no date to hold anyone to. There is no
way to say by when a choice is wanted.

### 12. Words with no way to find out what they mean
On the page: "wainscot", "veneer", "divided lites", "SF", "standing seam",
"lap siding", "Running the job" ($57,083.40, about an eighth of the price, with
nothing under it), and a bare "Assumed" on its own line under "Outside walls"
(reads as a kind of siding) and "Assumed: not yet measured" under the floors
(which floors?). "not chosen yet" does not say by whom or by when.
`proposal mine.json` ends: "there is no job cost: no line with a cost type and
no allowance comes to a figure" (builder's software words on an owner's page
text).

### 13. No way for the homeowner to ask for something
A request with no price ("please add a deck") has nowhere to go:
`$B line back.json job-0001 "Please add a deck" 1 $K` is refused:
"--status and --source go with a measure typed on the line, like "60 SF"; "1"
is a formula or a count". There is no note or question on a thing.

## What held

- The parts under "The work, by part" (with Allowances) add to the price to
  the cent in the two pages added up (finding 3's first and last).
- The copies held back supplier names and quotes (none of the three yard
  names in any copy).
- `compare h.json back.json` named each homeowner change, who and why, left
  the changed cost line "for you: the job's own price stands", and flagged
  the new door/air handler clash. The builder is told.
- A bad date is refused with how to write it; `--for homeowner` is refused
  with the list of names that work.
- The unpriced copy says at its head that it leaves items out.
- The page opens and reads on a phone-width screen; See through and Show work.

## Not run

The window program; `take` (only `compare`); bids; page for other parties;
Save as alternate from the window; an alternate as its own file sent to the
homeowner; the phone page below its first screen.
