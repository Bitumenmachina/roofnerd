# What was said is never cut, and a clash says what meets what (`demos/saidw.sh`)

Piece S (call 290, points 5 and 6; calls 293 and 294). Written before the change.

## What a person does, and what he must see

The strip at the foot of the model window is what the program last said, after its
card has gone. Today it holds two lines of 78 letters and drops the rest without a
mark: of fourteen messages the window writes that are longer, what is lost is the
sentence that says what to click next. And a clash's mark on the house says only
"in utility": not what is in what.

After the change:

1. **The strip takes the lines the message needs, to four.** Lines are broken
   between words at 78 letters, as now. Nothing ends in dots.
2. **A message four lines do not hold** shows its first three lines and its fourth
   line is **"The rest is under What was said."** (the whole message is there, as
   now).
3. **Only the first line of a message begins with the capital it is given**: a
   second line that begins "larger." is written "larger." (call 293).
4. **The strip covers nothing and nothing covers it** as it grows: the dock, the
   card of a tool in hand, the Next chip, the view's cluster and the panels keep
   their room, and the strip stays whole inside the window, in each of the four
   windows of `cardw` (1024x696 at x1.50 and x1.30, 720x520, 1600x960).
5. **A clash's mark on the house reads "{one} and {the other}"**, the two things
   by their kind in lower case, as the Clashes tab writes the pair under each row
   ("duct and pipe"); two of a kind are "two pipes". The room is not on the mark
   (call 296): the mark stands at the place, and the room is in the Clashes tab's
   column Where. The dot's colour stays.

## The figures, by hand

### The lines of three messages (78 letters a line, broken between words)

A. No run started (typing cabinet boxes with the Cabinets tool in hand and no run
begun; 159 letters, three lines):

    No run is started yet, so the boxes typed were not set. Click the wall's face   (77)
    where the run starts, on the room's side, then type the boxes, like B18 SB36    (76)
    B24.                                                                            (4)

B. A new item added, named "Base cabinet" (252 letters, four lines):

    Added the item "Base cabinet": its sizes are Assumed, as typed, until they are  (78)
    checked against its maker's sheet. Its trade is not said yet: pick it under     (75)
    Trade, on the right. It is under Items, on the left: click it there, then       (73)
    click where one stands.                                                         (23)

C. The bench opened on "Vanity, 36 in" (its sizes as the starter tool chest has
them; the script reads the message whole from `map.txt.said` and breaks it by the
same rule in Python, then checks the strip's lines against that; with sizes of
"3 ft by 1 ft 9 in by 2 ft 10 in" it is 219 letters and three lines, the last
"follows. Back to the house, or Esc, goes back to where you were.").

### A message of more than four lines

No message the window writes today needs a fifth line at typical values (the
longest, B, is 252 letters of 312). The rule is proven in the window's crate:
`said_in_lines` of 80 times "word " (400 letters) at 78 gives four lines, the
first three of fifteen "word"s each (74 letters), the fourth exactly "The rest is
under What was said."; and in the window by naming a new item with a name of 70
letters (the script types one), which makes B 310 letters or more: the strip's
fourth line is then "The rest is under What was said." and What was said holds
the message whole.

### The strip's height

One line of the strip is 28 units high today (its least height). The script reads
the height of "Last message" from the map with one, three and four lines standing
and checks that it stands 28, 58 and 74 units high (10 and 16 a line, and never
under 28), each to within one dot of the window, and that the strip's top is no
higher than the foot of whatever stands over it (S4).

Measured (the worker of contract 290S, 2026-12-08, on the programs of the change): a line of
the strip is 16 units, not 17; one line is held at the strip's least height, 28 units, two
more than its lettering and padding ask (10 + 16), so one, three and four lines stand 28, 58
and 74 units high at the first step (at x1.50: 28.0, 57.3, 73.3; at x1.30: 28.5, 58.5, 73.8,
the dots rounded). The script counts the lines over one from 26.

### The clash marks of the made-up whole house (`plumbline sixteen`)

Eleven are in the same space (`plumbline clashes`). By kind, as the Clashes tab
writes each pair:

| The two things | The pair on the mark |
|---|---|
| first-floor trunk, west, piece 2 of 3; soil stack | duct and pipe |
| riser to the attic, piece 2 of 2; vent through the roof | duct and pipe |
| Return grille, 20 x 20; cold main to the baths, piece 2 of 2 | fixture and pipe |
| Water heater, 50 gal; water service, piece 4 of 4 | equipment and pipe |
| Water heater, 50 gal; cold main to the baths, piece 1 of 2 | equipment and pipe |
| Water heater, 50 gal; cold to the water heater, piece 1 of 3 | equipment and pipe |
| Water closet (water closet 1); soil stack | fixture and pipe |
| Water closet (water closet 2); soil stack | fixture and pipe |
| water service, piece 4 of 4; waste from the kitchen sink, piece 2 of 3 | two pipes |
| hot main to the baths, piece 3 of 4; hot to lavatory 1, piece 1 of 2 | two pipes |
| waste from tub 2, piece 1 of 3; first-floor lights, piece 2 of 4 | pipe and cable |

So, whatever the rooms: 2 "duct and pipe", 3 "fixture and pipe", 3 "equipment and
pipe", 2 "two pipes", 1 "pipe and cable": eleven clashes. Each has its cross on
the house. A mark is drawn only where it has room (marks are never drawn over
one another: the rule is of before this piece), so fewer than eleven marks
stand at once; each that stands reads its row's pair and nothing else. The
script reads both from the map (the tab's rows and the marks' names).

## The lines the script checks

- **S1** message A stands: the strip's lines are the three above, letter for letter.
- **S2** message B stands: four lines, as above; the last is "click where one stands."
- **S3** message C, on the bench: the tool chest stands open there, and the strip
  stands aside for an open list (call 268), so there is no strip; What was said
  holds C whole, as `map.txt.said` has it. (That nothing on the bench shows what
  was just said is not right: call 296 sends it on.)
- **S4** in each of the four windows, with B standing: the strip is whole inside
  the window; it overlaps no other glass (the map's edges); the dock and the Next
  chip are where they were with a one-line message standing, to within one dot of
  the window (call 296: at x1.30 the dock's row moves one dot as the strip's
  height changes, on the programs of before as well); the strip is 28, 58 and 74
  units high with one, three and four lines, each to within one dot.
- **S5** a name of 70 letters: the fourth line is "The rest is under What was
  said."; What was said (the job's menu) holds the whole message.
- **S6** nothing said ends in "..." or "…" on the strip, in any of the above.
- **S7** the whole house, Clashes on: the Clashes tab has eleven rows, by pair 2,
  3, 3, 2, 1 as the table; every mark that stands on the house reads the pair of
  its row and nothing else (no comma, no room); at least five stand from far and
  seven from near (what stood with the longer words of this piece's first round;
  shorter words take no more room).
- **S8** the made-up roof sample with a run laid over the roof where no room is
  (the script lays two crossing runs above the ridge with `plumbline run`): the
  mark is the pair alone, with no comma and no room.

**Red proof**, on the programs of before (`SCRATCH/281WL/bin`): S1 (two lines, the
third missing), S2, S5, S7 and S8 are red; S3 and S6 are green there too.
