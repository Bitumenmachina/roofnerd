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

- **s1** row for row: the yard's 36 rows, the bid request's 190, the PM's 432 lines, his
  budget and his list to verify, each against that party's CSV written from the same job.
  The owner's price is the estimate's, $468,050.22.
- **s2** every unit cost, amount, hour, class and division total, overhead, profit and markup
  of the estimate is looked for in the yard's, the subcontractor's, the architect's and
  the owner's file (source and unpacked 3D file). A figure that is also a quantity on that
  party's own sheet is that quantity (a price of 12.00 and 12 EA are the same digits): those
  are left out and how many is said. Every one with cents that is not is found nowhere.
- **s3** no address in any of the five files, no tag that fetches (`src`, `href`, `url(`,
  `@import`, `fetch(`, a socket), and the page forbids itself any request.
- **s4** the 3D file carried is `export gltf`'s, byte for byte.
- **s5** the job is not changed: 880d9fd3c364b5f7 before and after.

## In a browser (where Chromium with Playwright is on the machine; said where it is not)

- **b1** each page opened from the file at a phone's size (390 by 844) and at a desk's (1440
  by 900): nothing asked for, no error; the house is drawn (more than 200 colours in the
  middle of the picture; a blank square has a handful).
- **b2** a trade switched off (Roof): the switch reads off and the picture differs.
- **b3** a row tapped: the house turns to the thing and its name is said.
- **b4** a drag turns it, a double tap brings it back.
- **b5** where the device cannot draw: one line says so and the rows still read.

The pictures land in `demos/captured/page/`.
