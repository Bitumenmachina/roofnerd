# An opening with no leaf (contract 461A2)

An opening in a wall with no door or window in it: a cased opening, a pass-through, an archway.
It is held as a door is held (the wall, where along it, width, height, sill), and is never
counted or priced as a door or a window. `demos/casedopening.sh`. Everything is made up.

## The words
"Cased opening" where casing is priced on it (a line that is on and names `casing_length`, or
says casing), "Opening" where not. `record/research/survey-words-*.md` has neither word (read
for this: no survey lists an opening with no door); "cased opening" is the trade's own.

## Figures, by hand
Level at 0 ft, walls 20 ft long and 9 ft tall: face 20 x 9 = 180.00 SF.

* Wall A: an opening 5 ft wide and 80 in tall, sill 0, centered 10 ft along.
  5 x 80/12 = 33.333 SF; net 180 - 33.333 = **146.67 SF**.
* Wall B: a door the same size in the same place: net **146.67 SF**. Framed the same:
  header jack to jack, 5 ft + 2 x 1.5 in = **5.25 LF**; studs A = studs B.
* Casing on A, one face, to the floor: width + 2 x height = 5 + 13.333 = **18.33 LF**.
* Wall C: a pass-through 3 ft by 2 ft, sill 42 in: 6 SF; net **174.00 SF**. Cased all round
  (its sill is off the floor, as a window's is): 2 x (3 + 2) = **10.00 LF**.
* Counts: **doors 1, windows 0**, cased openings 1, openings 1; then C is cased: cased openings 2.
* BIM file out: one door, three holes, one of them filled. Back in: the same two openings and
  the same net areas (146.67, 146.67, 174.00).
