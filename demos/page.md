# page: the job as one page any party opens (contract 396P, PROPOSALS 52)

Written before it was built. Every name and figure is made up.

    demos/page.sh

`buildos export page <job> <file.html> --for owner|architect|supplier|subcontractor|pm
[--division N]` writes ONE file: the house in 3D and what that party is given today. It
opens in a browser with nothing installed and asks for nothing from anywhere.

## By hand: the shed

Drawn from an empty job at the command line. Overhead 11 %, profit 9 %.

Wall 1 is 20 ft on its center line by 9 ft, 20 ft 3 in at its outside face (it turns the corner with wall 2: calls 511 and 515), its
line and its height Assumed: 182.25 SF. Its assembly has three lines:

    Lap siding    Material      182.25 SF at $6.13                    1,117.19
    Hang siding   Labor         182.25 / 40 SF an hour = 4.56 hr
                                at $61.10                            278.39
    Paint         Subcontract   182.25 SF at $1.37                      249.68
                                Job cost                           1,645.26
                                Overhead  1,645.26 x 0.11            180.98
                                Profit    1,826.24 x 0.09            164.36
                                Price                              1,990.60

Wall 2 is 10 ft by 9 ft, every value Known, and nothing is priced on it.

## The points

- **p1 the yard's page**: one row, `Lap siding`, `182.25 SF`, Assumed.
- **p2 the subcontractor's page, division 9**: one row, `Paint`, `wall 1`, `182.25 SF`, Assumed;
  the siding (division 7) is not on it.
- **p3 the PM's page**: Material 1,117.19, Labor 278.39 and 4.56 hr, Subcontract 249.68, Job
  cost 1,645.26; to verify: wall 1, with 1,645.26 riding on it.
- **p4 the architect's page**: wall 1 Assumed, wall 2 Known; to verify: wall 1,
  no dollars.
- **p5 the owner's page**: what `buildos proposal` says of the job (call 469 point 3,
  `demos/proposal.md`): Price $1,990.60, Assumed; that nothing is priced on 1 wall; how many
  things are still to be checked and the dollars of the price on them; no row of the
  builder's list to verify.
- **p6 no figure of the builder's**: none of 6.13, 61.10, 1.37, 1,117.19, 278.39, 249.68,
  4.56, 1,645.26, 180.98, 164.36, 1,826.24 is in the yard's, the subcontractor's, the
  architect's or the owner's file, written with or without the comma or its last zeros;
  nor 1,990.60 in any but the owner's (the PM's sheet is cost only: it is not there
  either). The whole source is searched, and the 3D file carried in it after it is
  unpacked. A search that finds nothing proves nothing until it finds something: the
  same search over the PM's page finds the five that are his (1,117.19, 278.39, 249.68,
  4.56, 1,645.26). The page's own style and viewer, the same letters on every page, are left
  out of the search only where they stand letter for letter as in the repository.
- **p7 a job's words are words**: a job titled `Shed </script><img src=x onerror=alert(1)> & Co`
  reads so on its page, and opens no tag.
- **p8 what is refused**: no `--for`; a party it does not know; `--division` for anybody but
  the subcontractor; a file whose name does not end in .html; a page written over a job.

## The sample whole house (`buildos sixteen`)

- **s1** row for row: the yard's 42 rows (36 before call 464 part D: the 17 windows are 6 sizes
  and the 8 interior doors 2, 36 - 2 + 8), the bid request's 190, the PM's 432 lines, his
  budget and his list to verify, each against that party's CSV written from the same job.
  The owner's price is the estimate's, $468,909.98.
- **s2** every unit cost, amount, hour, class and division total, overhead, profit and markup
  of the estimate is looked for in the yard's, the subcontractor's, the architect's and
  the owner's file (source and unpacked 3D file). A figure that is also a quantity on that
  party's own sheet is that quantity (a price of 12.00 and 12 EA are the same digits): those
  are left out and how many is said. Every one with cents that is not is found nowhere.
- **s3** no address in any of the five files, no tag that fetches (`src`, `href`, `url(`,
  `@import`, `fetch(`, a socket), and the page forbids itself any request.
- **s4** the 3D file carried is `export gltf`'s, byte for byte.
- **s5** the job is not changed: d0b95578b3c203c7 before and after.

## In a browser (where Chromium with Playwright is on the machine; said where it is not)

- **b1** each page opened from the file at a phone's size (390 by 844) and at a desk's (1440
  by 900): nothing asked for, no error; the house is drawn (more than 200 colours in the
  middle of the picture; a blank square has a handful).
- **b2** a trade switched off (Roof): the switch reads off and the picture differs.
- **b3** a row tapped: the house turns to the thing and its name is said.
- **b4** a drag turns it, a double tap brings it back.
- **b5** where the device cannot draw: one line says so and the rows still read.
- **b6** the siding runs whole past the second floor. Since contract 488F2 that floor ends on the outside face of its
  walls, and in one plane with the siding its edge showed as a pale band across the house; the page draws it 7/16 in
  back. Two strips of the front wall, 80 dots high: red stands at least 60 over blue in each (35 and 42 with the band).

The pictures land in `demos/captured/page/`.

## A party's page opens on that party's work (contract 469P, call 469 point 6)

Written before it was built. The sample house (`buildos sixteen`) and the shed above.

**Colours of the pipe runs.** Cold water blue and hot water red is how coloured plumbing
drawings have them (Designing Buildings "Plumbing drawing"; Hunker "How to read plumbing
blueprints"; Noble Desktop's Revit MEP template lesson). The same lesson draws sanitary
green. No page read gives a vent a colour (Hunker tells it by a dashed line, which the 3D
cannot), so vent is ochre, ours. Refrigerant teal, wiring violet and conduit dark violet are
ours too: none is the red of hot water. The key on the page says which is which.

- **q1** `--for subcontractor --division 15`: the house opens seen through; Plumbing and HVAC
  are on (Electrical too: the sample prices one electrical fitting in division 15). For
  division 16 Plumbing and HVAC start off and Electrical on. The owner's,
  architect's and whole subcontractor's pages open as before: not seen through, every switch on
  but Rooms.
  Divisions 6 and 7 (work on the shell) open seen through too: more than 15 % of the picture
  differs from the closed house, what they have work on is a heavier glass, and no key shows
  where no run is on.
- **q2** in the sample each run whose name starts `cold` or `water service` is Cold water,
  `hot` is Hot water, `waste`, `soil stack` and `building drain` are Waste, `vent` is Vent,
  `refrigerant` is Refrigerant, every cable is Wiring; 63 pipes and 16 cables, none
  unsorted. The colours differ: wiring from hot water by more than 150 on the 0 to 441 scale.
  The key reads those names with those colours and shows when the house is seen through.
  On division 15's page it reads no Wiring and no Conduit (contract 499P).
- **q2b** a pipe is drawn no less than 3 1/2 in across and a cable or conduit 2 in, so a
  1/2 in line reads at the size of the whole house; q1's picture of division 15 counts the
  dots of cold blue, hot red and waste green.
- **q3** a tub, a water closet and a lavatory are drawn by their shapes: more than one block
  each, every block inside the thing's own box in the 3D file (to 0.01 ft).
- **q4** every row whose things are none of them in the 3D file says `Not in 3D`, no other
  row does, and the page says the number of those things once. The count is worked from
  the 3D file by the check.
- **q5** no two switches under Show have one name.
- **q6** at 1000 x 700 with Show open and a thing picked, the middle of every button and
  switch in view is that button: nothing lies over it.
- **q7** the yard's and the subcontractor's pages of a job with nothing drawn say `Nothing yet.`
- **q8** a 300-letter title at 390 wide: nothing runs off the side, the heading ends above 30 %
  of the window, and the whole title is still on the page.
- **q9** with scripts off one line says the 3D needs them, and the old line does not show.
- **q10** with the network off the division 15 page draws, asking for nothing.

## A party's page says its own work, in its own words (contract 482P, call 482 points 5 to 9)

Written before it was built, and run red on the program as it was. Three jobs: the sample house, the
assembled sample, and a made-up studio the script makes (two levels, 20 ft by 12 ft, 9 ft and 8 ft
walls, a door, a window, a cased opening, a floor with an allowance of $6.00/SF, a room, a hip roof
at 6:12, a pipe, a duct, a cable, a beam; a sink, a water heater and a ceiling light drawn and not
priced; one line with no cost type). Each size is read against what `buildos show` says of the thing.

By hand, the studio: wall 1 is 20 ft long on its center line, 20 ft 6 in to the outside corners of its 6 in walls, and 9 ft high, so its row reads
`outside length 20'-6", height 9'-0"` (call 505; `length 20'-0"` before). A partition's row reads its length.
The beam runs (10, 0) to (10, 12): `length 12'-0"`. The sink (by its name) and the water heater (by its
name) are division 15's; the ceiling light is division 16's; the duct, unpriced, is division 15's.

- **5** the architect's page: after the type's name, a wall says its length and height; a footing its
  length and depth; a floor and a room their area; a roof plane its area and pitch; a pipe, duct,
  cable and beam their length; a door, window and opening its width and height; each row with its mark.
- **6** no page for the owner, architect, supplier or a subcontractor holds a path of the job, in its
  source or its 3D file: a thing stands under its number alone ("n17"), and a tap still finds it. A
  subcontractor's row says the level ("wall 5, first floor"). The yard's and a sub's Note says waste,
  work not new and what a whole number was rounded from, and how many lines a quantity leaves out;
  not why it is Assumed or what the builder has yet to enter. A note on the PM's page names a thing as the
  screen does, with its level ("wall 2 on Ground floor"), never by its path. Lines with no cost type are counted,
  not named. What is still to verify on a sub's row ("to verify on site: ...", 482E) stays on it. Every key
  stands for one thing of the job and no two share one. On the PM's page the budget's notes are under a shut fold with a count.
- **7** a subcontractor's page for 15 or 16 has a row for each thing of that
  trade with nothing priced on it, "no price of ours" in its note, as the request has it (contract 538F; a list under
  "Drawn, not in this list:" before it); with none it says nothing of it.
- **8** the homeowner's page and the printed proposal count the things to check that have dollars, and
  say the rest as what they are ("30 more to check; no cost is tied to them": call 499). Openings, footings, beams, posts, ducts, pipes, conduit,
  cables and fittings that are not priced are said in one line under the Price ("Leaves out: 1 door, not priced": contract 533E), not under "Yours to decide".
  **Not done: the firm's name.** The job holds no such field, so there is none to print.
- **9** the PM's page of an empty job says "Nothing yet."

## The plumber's and the architect's page (contract 499P)

Written before it was built, and run red on the program as it was. The jobs: the sample house, and a made-up
cabin the script makes, every figure of it worked here. `demos/page/trades.py` reads the pages and the requests.

The cabin: one level, Main, its floor at 1 ft 6 in, 8 ft high. A wall 30 ft long with four openings, drawn in this order:
a Casement 3 ft by 4 ft at 5 ft, a Casement at 21 ft, a Picture 6 ft by 4 ft at 12 ft, a door 3 ft by 6 ft 8 in at 27 ft.
Windows stand on a sill at 3 ft, the door at 0 ft. Copper, type L, 1/2 in: 10 LF, and a piece from (2, 20) to (3, 20.2).
A 3 in pipe of a type that names no material, 6 LF, sanitary. A 6 in round duct, 10 LF. A 2 in conduit, 4 LF, priced
under division 15 by mistake. Two cables of 8 LF: one of the type "12/2 NM-B", one of the type "Cable 0.4 in round".
A kitchen sink joined to the copper and to the 3 in pipe; a laundry sink on Cold water, joined to nothing.

By hand:

- the short piece is the root of 1 + 0.04 = 1.0198 ft, read `1.02 LF`; on the architect's page 1.0198 ft is 12.24 in, to the
  nearest quarter inch 12 1/4 in: `1'-0 1/4"`.
- piping $10/LF: (10 + 1.0198 + 6) x 10 = $170.20, two sinks at $100: plumbing is $370.20. HVAC is 10 LF at $1: $10.
  Plumbing stands first. The conduit's row is on neither part, and the page says there is 1.
- along the wall the windows stand at 5, 12 and 21 ft: Casement W1, Picture W2, Casement W3. The door is D1.
- a window's head is 3 + 4 = 7 ft: `sill 3'-0"`, `head 7'-0"`; the door's is `head 6'-8"`. Main's floor is at `1'-6"`.

The points:

- **t1** `--system` on the subcontractor's page, as on the bid request, and Plumbing or HVAC by name: a page for Plumbing has no
  duct, no conduit and no air handler. Division 15 with no system is in two parts, Plumbing and HVAC, the one with more of the
  job's dollars first, and nothing electrical is on it. In the sample HVAC has more; in the cabin plumbing.
- **t2** a fixture's row names the systems it is joined to: the kitchen sink `Cold water, Sanitary`; the laundry sink `Unknown`. A
  request or a page for Sanitary has the kitchen sink on it: the page as a row, the request by name under "Priced on the
  request for Cold water, not here:", since a fixture is priced on the first of its systems alone (contract 501F). In the sample a tub is on Cold water, Hot water and Sanitary.
- **t3** a run is written `1/2" pipe, copper, type L`; `3" pipe, material not said`; `6" round duct, material not said`; a cable `12/2 NM-B
  cable`, or `cable, gauge, conductors and kind not said`; an elbow `1/2" elbow`. No length on the page has more than two places.
- **t4** the architect's page: feet and inches to the nearest 1/4 in, areas to a tenth of a SF, and says so; each opening its
  mark, sill and head; each level its elevation; a pipe of no type says `size unknown`. No `6.67 ft`.
- **t5** `window`, `door`, `run` and `wall` take a type by its name in any capitals, and by its tag; of two with one name both
  tags are said.
- **t6** `set <window> width` says in one line the two ways that work, and both work; `set <window> type <name>` changes that
  window alone: W2 made a Casement is 3 ft wide, and the others are as they were.

## The homeowner's page says what is bought (contract 499O, call 499)

A shell 20 ft by 10 ft on its walls' lines, 6 in walls, 9 ft high, with a wall across it at 12 ft. The kitchen is
12 - 0.25 - 0.25 = 11.5 ft by 9.5 ft, 109.25 SF; the pantry 8 - 0.5 = 7.5 ft by 9.5 ft, 71.25 SF. Lap siding, white, on two
of the four outside walls, brick veneer, red, on the third, nothing on the fourth. Two windows with "Window unit, casement,
white" and one with nothing. A front door, "Entry door, six panel, mahogany", and a door in the wall across. Oak flooring in
the kitchen. Every name and price is made up. (`crates/world/tests/call499o.rs` has the job; the script draws it.)

- **o1 what they are buying**, under the price and before the sixteen sums, a line a thing: Outside walls `lap siding,
  white; brick veneer, red; part not chosen yet`; 3 windows `2 casement, white; 1 not chosen yet`; 1 exterior door `panel,
  mahogany`; 1 interior door `flush` (contract 533E); `Oak flooring, 3/4 in`: Kitchen 109 SF; `Floor not chosen yet`: Pantry 71 SF. No
  roof is drawn and none is spoken of. The page and `proposal` say the same.
- **o2 the made-up whole house**: standing seam; cedar lap siding and a stone veneer wainscot; 17 windows, double-hung,
  divided lites, bronze; one exterior door and eight inside; hardwood in eight rooms and tile in two baths, each bath with its level.
- **o3 whose price, and until when**: the job holds no builder's name, so no place is left for one; no date, no "good until".
- **o4 the PM's lines** stand by division in order, what is in none last, and the kinds of cost with nothing in them are said
  apart from the divisions.
