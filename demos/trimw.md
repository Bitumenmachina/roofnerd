# The outside trim drawn, and no trim where none is priced (call 184 step 1; call 193 A; call 490, contract 490T)

`demos/trimw.sh`, in the window, on the house of `demos/trim.sh`: walls 6 in thick on
center lines 24 by 16 ft, 9 ft high, lap siding, a gable roof 6:12 out 1 ft all round, a
3 ft by 6 ft 8 in door centered 6 ft along the south wall and a 3 by 5 ft window,
sill at 2 ft 6 in, centered 18 ft along it. Made at the command line with its trim lines
given, then opened.

Worked by hand. The first six were written before the trim was drawn and are in
`record/STATUS-history.md` ("The outside trim drawn") as well:

- **Opened**: the Trim switch reads 2 fascia + 4 rake fascia + 2 soffits + 4 rake soffits
  + 8 corner boards + 7 pieces of casing (the window's four, the door's three) = **27**.
- **From the street corner**: with the switch off, nine in ten of the dots that differ lie
  near a piece, and the wall's face between them is the same dot for dot.
- **A piece casts a shadow**: noon in June, the corner board under the eave is darker than lower.
- **Only what is priced**: the north eave's fascia line taken off, the switch reads **26**.
- **Trim off** is the house with no trim line priced (below).
- **A click** on a corner board selects its wall; on casing, the window; on a fascia, the eave.
- **Three houses more** (call 193 A): no trim priced; casing by the each at the window
  alone; casing and corner boards by length, 8 + 7 = **15** pieces.

## The job with no trim line priced (call 490, point 2)

The starter's Window and Entry door each carry **two** lines of casing: "Exterior casing",
bought by its length (`casing_length`), and "Casing and trim at the window" (or "at the
door"), bought by the each. Casing by either is drawn (call 193 A). So the job priced with
no trim has both taken off each opening, beside the fascia, soffits and corner boards:

| Taken off | At | Lines |
| --- | --- | --- |
| Fascia, Soffit | 2 eaves | 4 |
| Rake fascia, Rake soffit | 4 rakes | 8 |
| Corner boards | 4 walls | 4 |
| Exterior casing | the window, the door | 2 |
| Casing and trim at the window, at the door | the window, the door | 2 |
| **All** | | **20** |

The script counts the lines that say fascia, soffit, corner board, casing or trim: **20** in
the house, **0** in this job.

## Read as a person sees it

White casing on light siding is mostly under the 24 levels a dot that picture 03 and
picture 10 are compared by, and none of it comes through as a patch of 3 by 3. That
comparison stays as it was. Beside it, the places casing would lie are read whole, each the
mean difference over all its dots. Casing is 3 1/2 in (0.2917 ft) wide at the legs and
4 in (0.3333 ft) of the head is read, on the wall's outside face (3 in, 0.25 ft, south of
the center line, and the casing's face an inch out from that: 0.33 ft):

| Place | Ft east | Ft up |
| --- | --- | --- |
| door, west leg | 6 - 1.5 - 0.2917 = 4.2083 to 4.5 | 0.2 to 6.5 |
| door, east leg | 6 + 1.5 = 7.5 to 7.7917 | 0.2 to 6.5 |
| door, head, two pieces | 4.7 to 5.3 and 6.7 to 7.3 | 6.6667 to 7.0 |
| window, west leg | 18 - 1.5 - 0.2917 = 16.2083 to 16.5 | 2.6 to 7.4 |
| window, east leg | 18 + 1.5 = 19.5 to 19.7917 | 2.6 to 7.4 |
| window, head, two pieces | 16.7 to 17.3 and 18.7 to 19.3 | 2.5 + 5 = 7.5 to 7.8333 |

The dots are asked of the program (`place_box`), once, at picture 03; picture 10 is to be
taken from the same place (the view's own figures, to a hundredth).

The limit is a mean difference of **3** of 255. It was set from the pictures: with casing in
one and not the other the eight places read 6.00 to 17.28.

**The stills are taken when the picture has settled (call 520, 2026-12-27).** The model's
picture is steadied over several frames. Picture 10, of a house just opened, was taken six
seconds on, ten frames of this renderer, and read 2.58 off picture 03 at a door head; three
frames later 2.17, eight later 1.90. Each compared still now waits forty frames and six
seconds (`settle`): the door heads read 1.86 and 1.75, the other six places 0.76 to 1.29,
and casing 6.74 to 14.76. The limit is as it was.

- **02 against 03** (casing there, and not): each of the eight over the limit. This is the
  proof that the reading sees casing.
- **03 against 10** (no casing in either): each of the eight at or under it.
- **The three houses** are read at the same places against house 1, at the same limit:
  house 2 (casing by the each at the window alone) has it at the window's four and not at
  the door's four; house 3 (casing by length) has it at all eight.
