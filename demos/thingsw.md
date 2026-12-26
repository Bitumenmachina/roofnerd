# demos/thingsw.sh: a placed thing looks like the thing (contract 472T, call 472 point 2)

A level with one wall along the back of the row, the starter items, and these set down with their fronts to the south (every
size the starter's own, or typed here; all made up):

| thing | middle, ft east, north | size |
| B36, DB18, SB36 | 1.5, 3.75, 6.0 at north 8 | 36, 18, 36 in wide, 24 deep, 34 1/2 high |
| Dishwasher | 8.5, 8 | 24 x 24 x 34 in |
| Countertop | 4.75, 7.9375; 34 1/2 in up | 9 ft 6 in x 25 1/2 in x 1 1/2 in |
| Vanity, 36 in | 12, 8 | 36 x 21 x 34 1/2 in |
| Oven cabinet (typed) | 15, 8 | 30 x 24 x 84 in |
| Wall oven (typed) | 15, 8; 30 in up | 27 x 24 x 29 in |
| Water heater, Air handler | 19, 8; 22, 8 | the starter's |
| Panelboard | 25, 8.8333; no height said: it hangs 3 ft 6 in up | the starter's, 15 x 4 x 30 in |
| Kitchen sink, Heat pump | 29, 8; 33.5, 7.45 | the starter's |
| receptacle (typed) | 27, 8.95; 1 ft up | 3 x 1 3/16 x 4 13/16 in |
| wall, 6 in thick, 9 ft high | north 9.25, from 1 ft west to 39 ft east | its near face at north 9 |

The run is 3 + 1.5 + 3 + 2 = 9.5 ft, 0 to 9.5 east; the fronts stand at north 7 (8 less half of 24 in).
The view is turned to face north and framed on the whole job, and the pictures are:

1. the whole row; 2. close on the cabinet run; 3. close on the vanity and the oven; 4. close on
the water heater, the air handler and the panel (the wheel closes on each from the whole job); 5. the sink and the condenser; 6. the receptacle.

Checked on the pictures, at dots the program's own view gives for the model's places (`place_dot`):
the countertop's top (1 ft east, 34 1/2 + 1 1/2 = 36 in up) is not the colour of the boxes under it:
the oak is redder than it is blue by far more than 40 (of 255), a grey stone by less than 40; and the
saved job is unchanged by looking (each thing's size as set).

## Contract 490D, piece D1: a thing is read as what it is

**The names (point 1).** With the pointer away from every thing no name is written. The pointer on the water heater writes
"Water heater, 50 gal" over it; taken away, the name goes. The water heater picked wears the same name.
Read from the window's map, where every tag is listed as "Tag <its words>".

**The heights (point 2).**
- The oven's foot is 30 in up and it is 29 in high, so it stands from 2.5 ft to 4.917 ft in a cabinet 7 ft high; the
  cabinet is drawn open round it, 1 1/2 in of it each side ((30 - 27) / 2), so the oven's window (14 to 54 hundredths of its
  height: 2.84 to 3.8 ft up) is seen: dark glass at 3.3 ft up, and the cabinet's wood at 1.25 ft up, under it.
- The panelboard is 30 in high and is set down with no height said: it hangs with its top at 6 ft (`library/mounting-heights.csv`,
  Assumed): its foot is 6 - 2.5 = 3.5 ft up. It is 4 in deep, so its back is at
  north 8.8333 + 2/12 = 9, the wall's near face (9.25 less half of 6 in): it hangs on it.
- The receptacle's back is at north 8.95 + 0.05 = 9: the wall's face is behind it in the close picture.
  Looked at alone on the bench (picture 9) the starter's, 4 1/2 in high, has a wall's face 3 ft high behind it, lined each foot.
- The faucet over the sink base stands on the countertop's top, 36 in up, and is 9 in high: 45 in up. It stands behind the bowl,
  8 + 0.23 x 2 + 0.4 x 0.27 x 2 = 8.7 north. (The bowl's back edge is 0.73 of the depth behind the face, so 0.23 of it
  behind the middle: 0.46 ft; the faucet's foot is 0.4 of the way from there to the countertop's back, which is
  7.9375 + 1.0625 = 9.0: 8.46 + 0.4 x 0.54 = 8.676.) At 40 in up there is a dark upright there, and the wall 5 in to its right.

**The roof (point 3).** The sample house priced in all sixteen divisions, and a 6 in exhaust duct put through its north roof. Its
2 in vent stands at 18.5 east, 22 north, to 23.6 ft up. The pointer on each says "2 in vent through roof" and
"6 in exhaust through roof"; the vent wears a boot (a flashing on the slope and a collar round the pipe), the duct a
hood over its end. Neither is on the job: a boot and a hood are drawings, and the saved job is unchanged by looking.

**The oven in its cabinet is no clash (490D1b).** The oven and its cabinet are two things set down, 24 in in each other: made to
be. Of the row, `clashes` says "In the same space: 0" (it said 1 before). A thing in anything but the cabinet that houses it is
a clash as it was (`crates/world/tests/call490d1b.rs`).
