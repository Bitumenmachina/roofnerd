# page: the job as one page any party opens (contract 396P, PROPOSALS 52)

Written before it was built. Every name and figure is made up.

    demos/page.sh

`buildos export page <job> <file.html> --for owner|architect|supplier|subcontractor|pm
[--division N]` writes ONE file: the house in 3D and what that party is given today. It
opens in a browser with nothing installed and asks for nothing from anywhere.

## By hand: the shed

Drawn from an empty job at the command line. Overhead 11 %, profit 9 %.

Wall 1 is 20 ft by 9 ft, its line and its height Assumed: 180 SF. Its assembly has three lines:

    Lap siding    Material      180 SF at $6.13                    1,103.40
    Hang siding   Labor         180 / 40 SF an hour = 4.5 hr
                                at $61.10                            274.95
    Paint         Subcontract   180 SF at $1.37                      246.60
                                Job cost                           1,624.95
                                Overhead  1,624.95 x 0.11            178.74
                                Profit    1,803.69 x 0.09            162.33
                                Price                              1,966.02

Wall 2 is 10 ft by 9 ft, every value Known, and nothing is priced on it.

## The points

- **p1 the yard's page**: one row, `Lap siding`, `180 SF`, Assumed.
- **p2 the subcontractor's page, division 9**: one row, `Paint`, `wall 1`, `180 SF`, Assumed;
  the siding (division 7) is not on it.
- **p3 the PM's page**: Material 1,103.40, Labor 274.95 and 4.5 hr, Subcontract 246.60, Job
  cost 1,624.95; to verify: wall 1, with 1,624.95 riding on it.
- **p4 the architect's page**: wall 1 Assumed, wall 2 Known; to verify: wall 1,
  no dollars.
- **p5 the owner's page**: what `buildos proposal` says of the job (call 469 point 3,
  `demos/proposal.md`): Price $1,966.02, Assumed; that nothing is priced on 1 wall; how many
  things are still to be checked and the dollars of the price on them; no row of the
  builder's list to verify.
- **p6 no figure of the builder's**: none of 6.13, 61.10, 1.37, 1,103.40, 274.95, 246.60,
  4.5, 1,624.95, 178.74, 162.33, 1,803.69 is in the yard's, the subcontractor's, the
  architect's or the owner's file, written with or without the comma or its last zeros;
  nor 1,966.02 in any but the owner's (the PM's sheet is cost only: it is not there
  either). The whole source is searched, and the 3D file carried in it after it is
  unpacked. A search that finds nothing proves nothing until it finds something: the
  same search over the PM's page finds the five that are his (1,103.40, 274.95, 246.60,
  4.5, 1,624.95). The page's own style and viewer, the same letters on every page, are left
  out of the search only where they stand letter for letter as in the repository.
- **p7 a job's words are words**: a job titled `Shed </script><img src=x onerror=alert(1)> & Co`
  reads so on its page, and opens no tag.
- **p8 what is refused**: no `--for`; a party it does not know; `--division` for anybody but
  the subcontractor; a file whose name does not end in .html; a page written over a job.

## The sample whole house (`buildos sixteen`)

- **s1** row for row: the yard's 42 rows (36 before call 464 part D: the 17 windows are 6 sizes
  and the 8 interior doors 2, 36 - 2 + 8), the bid request's 190, the PM's 432 lines, his
  budget and his list to verify, each against that party's CSV written from the same job.
  The owner's price is the estimate's, $468,084.30.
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

By hand, the studio: wall 1 is 20 ft long and 9 ft high, so its row reads "length 20 LF, height 9 ft".
The beam runs (10, 0) to (10, 12): "length 12 LF". The sink (by its name) and the water heater (by its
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
- **7** a subcontractor's page for 15 or 16 lists, under "Drawn, not in this list:", the things of that
  trade with nothing priced on them; with none it says nothing of it.
- **8** the homeowner's page and the printed proposal count the things to check that have dollars, and
  say apart how many have no price yet ("30 items not priced yet"). Openings, footings, beams, posts, ducts, pipes, conduit,
  cables and fittings that are not priced stand under "Not priced yet", not under "Yours to decide".
  **Not done: the firm's name.** The job holds no such field, so there is none to print.
- **9** the PM's page of an empty job says "Nothing yet."
