# outsidewalls: an outside wall is one figure wherever it is said (contract 488F, piece 2a; calls 511 and 515)

Command line, on made-up jobs. Written with its figures before the program was built to it.

    demos/outsidewalls.sh

Walls are 6 in and 9 ft high, laid by their center lines: a corner stands 3 in past the line each way.

## 1. An open run of walls (point 1)

Three walls, 16 ft, 24 ft and 16 ft, an open U. A line between its two free ends closes it: what is inside is indoors.

| Wall | Center line | Outside face, by hand | Face at 9 ft |
|---|---|---|---|
| 1 | 16 ft | 16 + 0.25 (one corner) = 16.25 LF | 146.25 SF |
| 2 | 24 ft | 24 + 2 x 0.25 = 24.50 LF | 220.50 SF |
| 3 | 16 ft | 16.25 LF | 146.25 SF |

- **o1** The same three lengths drawn clockwise and counter-clockwise: 57.00 LF. Before, one way round read 15.75, 23.50 and
  15.75. They are Assumed, and say "away from the turn its walls make".

## 2. What is said of a wall laid (point 2)

- **o2** "wall 1: 16 ft 3 in on its outside face, 16 ft on its center line"; one wall alone, "16 ft on its center line".

## 3. The all-in rate, and a new line (points 3 and 4)

A closed box, 24 ft by 16 ft on its center lines, a 3 ft by 7 ft door (21 SF) in the south wall. The south wall outside is
24.5 ft: 220.50 SF, net 199.50 SF. On its center line it is 24 x 9 - 21 = 195 SF.

- **o3** A line typed `net_area` on it is held as `outside_net_area`, 199.5 SF. At $4.00/SF: $798.00.
- **o4** Its detail comes to $4.00/SF of its outside net area ($798.00 / 199.5; over 195 it was $4.09).

## 4. An overhang typed on a roof already drawn (point 5)

The roof's plane meets the walls' outside corners, 24.5 ft by 16.5 ft, at 6:12, its eave at 8 ft 6 in, 1 ft out.

- **o5** 1 ft to 1 ft 6 in: the eave line goes out 6 in a side, 26.5 x 18.5 to 27.5 x 19.5 ft; the eave drops 6 in x 6/12 = 3 in
  to 8 ft 3 in. At the walls the plane is 8.25 + 1.5 x 0.5 = 9 ft, where it was (8.5 + 1 x 0.5).

## 5. The plan set and the BIM file (point 6)

- **o6** The sheet's south string is 24'-6", the west 16'-6"; the door's center, 4 ft along the center line, is 4'-3" from the
  corner, and 20'-3" is left.
- **o7** The BIM file has the south wall 24.5 ft, 220.5 SF, net 199.5 SF.

## 6. A count and its list; the builder (points 7 and 8)

- **o8** The Assumed and the Unknown counted by `show` are the rows of its list.
- **o9** With a builder said, the materials to quote and the architect's and the supplier's pages name it.

## 7. A wall another butts from outside (point 9)

- **o10** The west wall of the same house is 16.5 LF at its outside face, 148.5 SF. A 6 ft wall, 6 in thick, laid against that face
  from out of doors leaves it 16.5 LF and 148.5 SF: it runs between its own two ends, whatever stands against it (16 LF and
  144 SF before). A wall that comes into an inside face still takes its thickness out of that one.

## 8. Concrete on the center line (point 4, call 521 ruling 2)

- **o11** On that west wall, 16 LF on its center line and 9 ft tall, a line of Division 3 typed `2 * face_area` is 2 x 16 x 9 =
  288 SF of forms; one of Division 6 typed `face_area` is of the outside face, 16.5 x 9 = 148.5 SF. By the outside dimensions
  the forms would be 297 SF, each corner counted twice.
