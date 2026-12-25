# What stands on the screen (demos/onscreen.py; contract 472S)

A window demonstration that asks only the file of what was said passes while nothing
is on the screen: `demos/itemneww.sh` did, with the tool chest open. `onscreen.py`
reads the map the program writes (`BUILDOS_MAP`), which says what lettering is drawn,
and where each message card, floating thing and picked thing is.

- `onscreen.py MAP "words"`: the words are drawn, on a card or strip, and that card
  lies on no other floating thing.
- `onscreen.py MAP --clear`: no floating thing lies on the picked thing (G14, 0 dots).
- `onscreen.py MAP --off-plan E0 N0 E1 N1 "words"`: on a plan, the card or strip with
  those words lies off the house's box. By hand, from the plan line `plan x0 y0 k`: the box's dots run from
  x0 + E0 k to x0 + E1 k and from y0 - N1 k to y0 - N0 k. `movew`'s house is (-0.25,
  -0.25) to (28.25, 16.25) ft (24 ft moved 4 ft east, 6 in walls), `cabinetsw`'s
  (-0.25, -0.25) to (36.25, 16.25).
