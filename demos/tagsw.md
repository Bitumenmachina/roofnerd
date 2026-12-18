# Two tags (call 279): written before they are built

No script of its own: one line each in two window demonstrations that already
stand where the tags are, and one test of the model.

## A roof plane's tag (`demos/pricew.sh`, its first picture, "as opened")

The house there is a box with a hip roof drawn over 26 ft by 18 ft at 8:12. By hand:
the slope factor is the root of 1 + (8/12)² = 1.20185. Each end is a triangle 18 wide
and 9 deep on plan, 81 SF, 81 x 1.20185 = 97.35: **97 SF**. Each side is what is left,
(468 - 162) / 2 = 153 SF on plan, 153 x 1.20185 = 183.88: **184 SF**. (Together 562,
the roof's area.)

Wanted, exact, on the map as the window opens (the roof is bare, so its tags show):
- a row `model<TAB>Tag Plane 1, 184 SF, 8:12` and a row
  `model<TAB>Tag Plane 4, 97 SF, 8:12` (the two the judge read; the others where
  they are drawn);
- no row whose name is `Tag ` and then a bare number and a space.
In the picture, read as a person: each tag says Plane and its number, then its area,
then its pitch, and the area cannot be read as part of the number.

**Red proof:** on the frozen programs of before (`bin-276`) the map has no such
rows: 0 of 2.

## A cable's tag (`demos/tradesw.sh`, Electrical with Sizes on)

The line that wanted the tag "0.4 in power" wants **"power, size not known"**
(same place, same test of where it stands). **Red proof:** on the programs of
before that line fails ("none").

## The model (`crates/world/tests`, one test)

The sample whole house's placements (`building::placements`): every cable's tag is
"power, size not known" or "lighting, size not known" (the sample has four cable
runs, two power and two lighting, each drawn as four straight pieces: sixteen
pieces, eight of each), and no cable's tag has "in" for a size; a pipe's and a duct's
tags are as they were ("3/4 in cold water", "16 x 8 supply" are still among them).
