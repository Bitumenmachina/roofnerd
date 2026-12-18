# Whole job frames what is built

Call 349, from the trial on a real sheet: a room was traced in one part of a
large sheet, "Whole job" was pressed, and the view went back to the whole
page with the room a small thing on it. "Whole job" is the building. A sheet
alone is the whole job only while nothing is built on it.

`demos/wholejobw.sh` drives the window from an empty job, on the made-up
vector sheet (`demos/plans/made-up-plan.pdf`: a page of 792 by 612 points, an
outline of 540 by 360 points, a dimension line that says 30 ft).

## The figures, by hand

The scale is set from the sheet's own dimension line as 30 ft: 540 points
are 30 ft, 18 points a foot. The page is then 792 / 18 = **44 ft** by
612 / 18 = **34 ft** on plan.

The view stands back 1.6 times the size of what it frames
(`scene.rs`: the square root of width squared, depth squared and height
squared, times 1.6).

- **The sheet alone.** 44 by 34, flat: the square root of 1,936 + 1,156 =
  3,092 is 55.61. Times 1.6: **88.97**.
- **A room of 10 ft by 8 ft, walls 6 in thick and 8 ft high**, traced from
  the outline's south-west corner: 10 ft east, 8 ft north, 10 ft west, shut
  on the first corner. By the lines traced it is 10 by 8 by 8: the square
  root of 100 + 64 + 64 = 228 is 15.10, times 1.6 is **24.16**. By the
  walls' outside faces, if the model's reach takes them, it is 10.5 by 8.5
  by 8: the square root of 110.25 + 72.25 + 64 = 246.5 is 15.70, times 1.6
  is **25.12**. Either is right; the script says which it read.

## The lines

- j1. The sheet is brought in and its scale set. Nothing is built.
  "Whole job" is pressed. The window says "The whole job, in view." and the
  view, at rest, stands back between **87 and 91** (88.97): the sheet.
- j2. The room is traced (four walls in the saved job, 10, 8, 10 and 8 ft,
  each Assumed). The view is slid and dived somewhere else, so that the
  check does not pass on a view that never moved.
- j3. "Whole job" is pressed. The window says "The whole job, in view." and
  the view, at rest, stands back between **23 and 27** (24.16 or 25.12):
  the room, not the page. **Red on the programs of before: 88.97.**
- j4. The room is in the window: the place of each of its four corners and
  of its middle, asked of the program (`place_dot`), is a dot of the model
  window that no panel covers.
- j5. The wheel still backs out to the whole sheet: from j3, the wheel is
  turned back until the view stops going, and it stands back at least 87.
  (What the view can back out to is not made smaller by this piece.)
- j6. A job with no sheet is as it was: the sample house opened from its
  file, "Whole job" pressed after the view is moved, stands back at what it
  stood back at when it opened (to within 0.5), read off the view's first
  line at rest and its line after the press.
- j7. One picture after j3, read by a person: the room fills a good part of
  what the glass leaves free, and the sheet runs off the window.
