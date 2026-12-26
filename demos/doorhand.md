# A door has a hand (contract 485D, DECISIONS.md call 485)

Run: `demos/doorhand.sh`. A made-up plan drawn from an empty job on the command line. Every name, size and price is made up.
Every hand below was worked on paper from the two rules of `record/research/survey-door-hand-1225.md` before the program gave one.

## The two rules

- **Hardware's**, from the outside. Hinges on your left: left; on your right: right. It swings away from you: LH, RH. It swings
  toward you: LHR, RHR (reverse). The outside of a door in an outside wall is outdoors; of any other door it is the side the door
  does not open into, which is its push side, so an inside door is only ever LH or RH.
- **The yard's**, back to the hinges. Stand in the opening with your back to the hinge jamb. It opens to your left: left hand; to
  your right: right hand. The outside does not come into it.

The model keeps two facts and no word: `hinge` (`first` or `second`: the jamb nearer the wall line's first or second end) and
`swing` (`left` or `right` of the wall's line, going first to second).

## The plan

                          outdoors (left of the wall's line)
      (0,20) first  o--D1----D2--+--D3------D4--o (30,20) second      "Street wall", drawn west to east
                    |            |              |
                    |        D8  |              |                     "Hall partition", drawn (15,0) first
                    |        D7  |              |                      to (15,20) second: left is WEST
                    |        D6  |              |
                    |        D5  |              |
              (0,0) o------------+--------------o (30,0)

The four outside walls run clockwise, (0,0) (0,20) (30,20) (30,0), so each has outdoors on its left. All 6 in, 9 ft. The outside
doors are 3 ft wide with their centers 4, 11, 18 and 26 ft along; the inside doors 2 ft 6 in, 3, 8, 13 and 17 ft along.

## The hands on paper

**The street wall.** Outdoors is north, the left of the line. Stand outside looking south: east, the second end, is on your left.

| Door | hinge | swing | hinges from outside | swings | hardware | back to the hinges | yard |
|---|---|---|---|---|---|---|---|
| D1 | first | left | right | out | **RHR** | face east, opens north, my left | **left hand** |
| D2 | first | right | right | in | **RH** | face east, opens south, my right | **right hand** |
| D3 | second | left | left | out | **LHR** | face west, opens north, my right | **right hand** |
| D4 | second | right | left | in | **LH** | face west, opens south, my left | **left hand** |

D1 and D3 swing out: hardware and the yard give them opposite hands, as the survey says. D2 and D4 swing in and the two agree.

**The hall partition.** Its line runs north; its left is west. The push side is the side the door does not open into.

| Door | hinge | swing | push side, and the way you look | hinges from it | hardware | back to the hinges | yard |
|---|---|---|---|---|---|---|---|
| D5 | first (south) | left (west) | east, looking west: south is my left | left | **LH** | face north, opens west, my left | **left hand** |
| D6 | first (south) | right (east) | west, looking east: south is my right | right | **RH** | face north, opens east, my right | **right hand** |
| D7 | second (north) | left (west) | east, looking west: north is my right | right | **RH** | face south, opens west, my right | **right hand** |
| D8 | second (north) | right (east) | west, looking east: north is my left | left | **LH** | face south, opens east, my left | **left hand** |

A hand is printed with its two facts: `RHR (hardware), left hand (yard), hinges right from outside, swings out`; an inside door's
`LH (hardware), left hand (yard), hinges left from the push side, swings away`.

## The points

1. The eight doors: `show` gives each the hand above. A facts' row says it as a person sees it, and as the model holds it:
   `hinge  right from outside (the wall's first end)`, `swing  out (left of the wall's line)`.
2. D9, in the east wall, with neither said: `hand not said`, Unknown, in `show` (one flagged value). On the list to verify with
   what is priced on it: a door at $400.00 and its hardware at $60.00, **$460.00**. The yard's row names it.
3. D9's `hinge` alone is set: the hand is still not said, and the reason names the swing. Then `swing`. Hinge Known and swing
   Assumed: the hand is Assumed. The swing set Known: the hand is Known, and the door is off the list (its type and its place are
   Known). East wall, (30,20) first to (30,0) second, left is east, outdoors. Hinge first (north), swing right (west, in): from
   outside, looking west, north is my right: **RH**; back to the hinges I face south and it opens west, my right: **right hand**.
4. An opening and a window refuse `--hinge` and `--swing`, and `set` of either, and nothing is made; a word that is neither end or
   neither side is refused in words.
5. The yard's row of prehung units names each door with its hand, or `hand not said`; the finish carpenter's request (Division 8)
   has it on the door's own row; the architect's page has it on the door's row. No quantity, unit or price of any changes: the
   yard's quantities are the same with no hand said.
6. The BIM file. A door the way buildingSMART defines one (below); IfcOpenShell finds no fault and gives each door the operation
   and the direction worked on paper; read back into an empty job each door has its two facts. A door of another program that is a
   pair, slides or folds comes in with its hand not said, and is named with what the file said of it. A door with one fact of the
   two is written with no operation, and that is reported.
7. A job saved with no `hinge` and no `swing` (the sample house) reads and is written back byte for byte, and both samples'
   checksums stand.

8. A door that has no hand (call 485 point 5). Six doors in the south wall, each of a type of its own with an `operation`: `pair`,
   `sliding`, `pocket`, `bypass`, `bifold`, `overhead`. Each one's row says "a pair of doors", "a sliding door", "a pocket door",
   "a bypass door", "a bifold door", "an overhead door"; none is asked its hand on the list; `--hinge` and `--swing` are refused
   in words; the yard's row says how it opens. `--operation swing` writes no `operation` in the saved job. Going from `swing` to
   another with doors already handed is **refused**, naming them; `set <door> hinge none` takes a fact off, and then it goes.
   The BIM file carries all six out and in, as below; a revolving door from another program is reported by its name.

9. A door nobody buys is not asked its hand (the lead's ruling on 485D; contract 485D2). Three doors in one wall, none handed, each
   with one line on it: one new ($100.00), one existing to remain ($200.00), one to demolish ($300.00), all Known. On paper the list
   has one question, the new door's, and $100.00 rides on it. All three rows still say "hand not said". One fact Assumed on the
   existing door asks nothing either; marked new again, it is asked.

## Left and right in a BIM file

buildingSMART, IFC4 ADD2 TC1, `IfcDoorTypeOperationEnum`:
https://standards.buildingsmart.org/IFC/RELEASE/IFC4/ADD2_TC1/HTML/schema/ifcsharedbldgelements/lexical/ifcdoortypeoperationenum.htm

> SINGLE_SWING_LEFT: "Door with one panel that opens (swings) to the left. The hinges are on the left side as viewed in the
> direction of the positive y-axis."

and `IfcDoor`, "Opening directions":
https://standards.buildingsmart.org/IFC/RELEASE/IFC4/ADD2_TC1/HTML/schema/ifcsharedbldgelements/lexical/ifcdoor.htm

> "The door panel (for swinging doors) opens always into the direction of the positive Y axis of the local placement."

So the door's own y points to the side it opens into, and the viewer looks that way: he is on the push side. Its x is then to his
right. IFC2x3's page (`ifcdoorstyleoperationenum`) and IFC4x3's say the same of the hinges.

| hinge | swing | the door's y | its x | the hinges, looking along y | operation |
|---|---|---|---|---|---|
| first | left | left of the wall | first to second | left | SINGLE_SWING_LEFT |
| second | left | left of the wall | first to second | right | SINGLE_SWING_RIGHT |
| first | right | right of the wall | second to first | right | SINGLE_SWING_RIGHT |
| second | right | right of the wall | second to first | left | SINGLE_SWING_LEFT |

The page's own figure checks the first rule: it calls SINGLE_SWING_LEFT "LEFT HAND (LH) in US" where the door opens into the inside,
and "RIGHT HAND REVERSE (RHR) in US" where it opens to the outside. D1 is that second door: RHR, and SINGLE_SWING_LEFT above. D4 is
the first: LH, and SINGLE_SWING_LEFT.

## How a door opens in a BIM file (point 8)

From the same page of `IfcDoorTypeOperationEnum`:

> DOUBLE_DOOR_SINGLE_SWING: "Door with two panels, one opens (swings) to the left the other opens (swings) to the right."
> SLIDING_TO_LEFT: "Door with one panel that is sliding to the left."
> DOUBLE_DOOR_SLIDING: "Door with two panels, one is sliding to the left the other is sliding to the right."
> FOLDING_TO_LEFT: "Door with one panel that is folding to the left."
> ROLLINGUP: "Door that opens by rolling up."
> USERDEFINED: "User defined operation type"

and of `IfcDoor`, UserDefinedOperationType: "Designator for the user defined operation type, shall only be provided, if the value of
OperationType is set to USERDEFINED."

| ours | written | read back from | what is lost |
|---|---|---|---|
| pair | DOUBLE_DOOR_SINGLE_SWING | that; the pairs that open opposite ways or both ways | how the two leaves open, where they are not a plain pair: reported |
| sliding | USERDEFINED, "sliding" | that; SLIDING_TO_LEFT, SLIDING_TO_RIGHT | the side it slides to: reported |
| pocket | USERDEFINED, "pocket" | that | nothing |
| bypass | DOUBLE_DOOR_SLIDING | that | whether the two pass each other or part in the middle: another program's is reported |
| bifold | USERDEFINED, "bifold" | that; FOLDING_TO_LEFT, FOLDING_TO_RIGHT, DOUBLE_DOOR_FOLDING | the side it folds to: reported |
| overhead | ROLLINGUP | that | nothing |

A single sliding or folding door has a side in buildingSMART's list and none here, and `hinge` is a swinging door's: so the side is
not made up on the way out (USERDEFINED with the word) and is said to be lost on the way in. A revolving door, one that swings both
ways, one beside a fixed panel and one that lifts are not on our list: each is reported by name, and its type says nothing.
