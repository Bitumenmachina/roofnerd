# Pictures read a place at a time (calls 490 and 492; contract 490T2)

A check that counts strong dots, or takes one mean over the whole window, does not see white trim on light siding, nor
one piece gone from a large picture. `demos/places.py` reads two pictures at places the program gives (`place_box`,
`demos/window.sh`): the mean difference over all the dots of each place, of 255. Six window demonstrations use it, each
beside the check it had, which stands as it was.

**The limit is 3 of 255**, trimw's (`demos/trimw.md`), and **9** in benchw. Two pictures of the same thing are to be at
or under it; a thing there in one and not in the other is to be over it, which is the proof that the reading sees it.

| Demonstration | Pictures | Places | Wanted |
| --- | --- | --- | --- |
| trimw | 02, 03; 11, 13 | 4 corner boards | seen |
| trimw | 03, 10; 11, 12 | the same | same |
| trimw | 12, 14 (house 2, its Trim switch off) | the window's casing, 4 | seen, and 14 the same as 11 |
| pricew | 01, 04 | 3 of the south wall's face | seen: lap siding |
| pricew | 01, 03 | the same | same: picked, nothing on it |
| dressw | 02, 02-bare (Finishes off) | 2 of the east wall | seen: lap siding |
| benchw | 01, 08 (Trim off) | 6 pieces of trim | seen, over 9 |
| benchw | 01, 05 | the same | same, 9 at most |
| shapebenchw | a 04, b 02 | each half of the vanity's front | seen: the panel |
| shapebenchw | a 01, a 04; a 04, c 01 | the front, a side, the top | same |
| gableendw | 08, 08a (Trim off) | casing at the door and the window, 8 | seen |
| gableendw | 08, before-08 (GABLE_BEFORE_BIN only) | the same | same |

## The places by hand, in feet

- **trimw, corner boards** (24 by 16 ft on center lines, walls 6 in: outside faces at -0.25; a board 3 1/2 in = 0.2917
  wide, 3/4 in thick, its face at -0.3125, read at -0.33). South face, west end: -0.25 to 0.0417; the slope of the view
  leans the foot of a box across its top, so -0.2 to 0.15 is asked, which is 4 dots of board. West face at each end and
  south face at the east end (23.9583 to 24.25) the same way. All from 0.5 to 7.5 ft up, under the eave's shade.
- **trimw house 2 and gableendw**: casing at the door and the window, the eight places of `demos/trimw.md`. gableendw's
  house has the same walls, door and window.
- **pricew**: the south wall between the door (4.5 to 7.5 ft) and the window (16.5 to 19.5 ft): 9.4 to 14.5 ft by 2.35 to
  4.4 ft up (the place it had), 8.5 to 11 by 1 to 3, and 13 to 16 by 5 to 7.
- **dressw**: the east wall's face at 24.25; its window is 8 ft along, 3 ft wide: 6.5 to 9.5. South of it 1 to 6, north
  of it 10 to 15, each 2 to 7 ft up.
- **benchw** (40 by 28 ft, two floors): west leg of the casing at the ground floor's west window (5 - 0.2917 = 4.7083 to
  5) and east window (29.7083 to 30), 3 to 7 ft up; under the window over the door (17.5 to 22.5, 12.2083 to 12.5 up);
  the 5 1/2 in corner boards at each end of the south wall, 11 ft up and over; the 7 1/4 in fascia of the south eave
  (18.0208 to 18.625, under an eave at 18.625 since call 511: 18 ft 7 1/2 in less 7 1/4 in) from 5 to 8 ft.
- **shapebenchw** (36 by 21 by 34 1/2 in, its middle at 20, 14): the front at 14 - 0.875 = 13.125, from 18.5 to 21.5. The
  panel is 2 in in from each side, 18.667 to 21.333, and 4 in to 28 1/2 in up, 0.333 to 2.375. Its west half is read
  from 18.8 to 19.85 and its east half from 20.15 to 21.2, 0.7 to 2.1 up.

## Why benchw's limit is 9

That house's trim is pale on cedar, not white on white. The renderer's own movement, two pictures of the one house from
one place, reads 0.75 to 4.43 there, and the trim put off reads 18.32 to 93.71. 9 is twice the one and half the other.

## What was so before

Each old check passed on a picture that was wrong, made wrong on purpose (the tip was right):

| Old check | The wrong picture | It read | The new reading there |
| --- | --- | --- | --- |
| trimw, house 2's corners (80 dots over 24) | the southeast corner board on it | 43 dots | 5.28, wanted 3 at most |
| pricew, "lap siding" | the wall bare | pale, as wanted | 0.14 to 0.54, wanted over 3 |
| dressw, the east wall | the wall bare | pale, as wanted | 0.00, wanted over 3 |
| benchw (mean under 3) | one window's casing off | 0.98 | 54.78, wanted 9 at most |
| shapebenchw (mean under 2 and 2.5) | the panel's east half left on | 1.33 and 1.84 | 21.38 and 21.48, wanted 3 at most |
| gableendw (400 dots over 12) | the casing's east leg at the window off | 326 dots, greatest 32 (48 allowed) | 6.77, wanted 3 at most |

gableendw's count passes with either half of the door's head casing off too (224 and 228 dots). It does fail on a leg of
the door's casing or the window's west leg (476 to 726 dots): the longer pieces it saw, the shorter it did not.

**With GABLE_BEFORE_BIN unset**, gableendw proves that the gables are closed and sided, what the panels read, and that
the hip-roofed house has its casing at both openings. It does not prove that the hip-roofed house is as it was: nothing
earlier is looked at, and it says so.
