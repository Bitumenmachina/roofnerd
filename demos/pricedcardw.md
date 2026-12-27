# pricedcardw: what a tool draws is priced as its card says (call 378, M2Wb)

Written before it is built. A window demonstration: the real program, a real pointer
and keyboard, from an empty job; pictures read by a person.

    tools/window-run.sh pricedcardw

## The job

A new, empty job in the window, the starter's assemblies brought in from the window
(Import, the starter library), one storey 9 ft high. Every wall here is 20 ft long,
9 ft high, with no opening: its face is 20 x 9 = 180 SF.

## The lines

- **c0, red on the program as it was**: the Wall tool's card has no control named
  "Priced as".
- **c1, the card says what the next one is priced as.** Wall tool, 6 in: the card has
  "Priced as" and beside it "Not priced" (the job has no 6 in wall type).
- **c2, a pick.** "Priced as" opens the assemblies that go on a wall, each with its
  count of line items at its right, and "Not priced". "Exterior wall, 2x6, lap siding"
  picked; a wall drawn 20 ft (its length typed). The window says "Added wall 1, 20' 0"
  long." and "priced as "Exterior wall, 2x6, lap siding", by its type "Exterior wall,
  2x6, lap siding, 6 in"" (the assembly first, then the size: call 381). Saved, `lines` reads lap siding 180.00 SF on it.
  (The job keeps the name with an x, "2x6"; the window letters it "2×6".)
- **c3, the same again.** A second wall drawn with the card as it stands: the job
  still has one 6 in wall type; both walls read 180.00 SF of lap siding.
- **c4, another make-up at the same thickness.** The card set to "Exterior wall, 2x6,
  brick veneer"; a third wall drawn at 6 in. The job has two 6 in wall types; wall 3
  reads brick veneer 180.00 SF and no lap siding; walls 1 and 2 are as they were, line
  for line.
- **c5, not priced.** The card set to "Not priced"; a fourth wall drawn at 6 in. It
  has no assembly; its type is "6 in wall"; the estimate's sentence counts 1 wall.
- **c5b, the wall not priced says so where the walls are listed.** In the sheet's
  list of the level's walls, one row and only one reads "Not priced" (wall 4), with
  the mark of what is not known (call 381, the judge's C4).
- **c6, the pick is kept.** The tool put away and taken up again, 6 in typed, the
  card not touched: it still reads "Not priced", as its sizes are kept (call 380). A
  run of four walls drawn is not priced and is of the type "6 in wall": the job still
  has three 6 in wall types.
- **c6b, a job opened: the card left alone follows the type.** The job saved after
  c3 (one 6 in wall type, lap siding) opened in a new window; the Wall tool, 6 in,
  the card not touched: it reads lap siding, and a wall drawn says "priced as
  "Exterior wall, 2x6, lap siding", by its type "Exterior wall, 2x6, lap siding,
  6 in"". (The program as it was drew it by that type too: `pricedw` w6.)
- **c7, a door, a window, a floor.** Door tool, the card set to "Interior door", a
  door set in wall 1: "priced as "Interior door", by its type ...". The Window tool
  with "Window" and the Floor tool with "Framed floor" the same way, one each.
- **c8, undo.** After c2's wall, Undo: the wall and the type made for it are gone in
  one step; the saved job is the empty job's, byte for byte (its day stamp set aside).
- **c9, the same at the command line.** The saved job's `estimate` is the same, line
  for line (each line's "where from" set aside), as a job drawn at the command line
  with the same four walls and `set <type> priced_as` said for the two types.
- **c10, nothing else moved.** `pricedw`, `draww`, `toolsw`, `tracew`, `firstw` pass
  as they stand.

## In the model, first

`crates/world/tests/call378.rs`: the type of a size **and** a make-up
(`editing::wall_type_priced`, and the same for a door, a window, a floor): found where
the job has one, made and its rule said where it has none; "not priced" finds or
makes the type of that size with no rule; an assembly that does not go on the kind is
refused in the model's words and nothing is made.

## The pictures, and who reads them

The estimator: does the card read as the condition he is tracing (a takeoff is traced
condition by condition), and can he tell two assemblies apart before he picks? The
builder and the framer: are two 6 in walls of different make-up told apart afterwards,
in the estimate and in the list of types? The homeowner: is the card still a card (a
word or two a field), not a form?

## Contract 452B2 (call 452): what moved here (worked by hand; the window not run)

Siding with its 10 % waste: 180 x 1.10 = 198.00 SF on each wall (180.00; a wall alone, no corner, so call 464's face is
its own length). The brick is a subcontract by the SF: 180.00 still. Points moved: c2d, c3.

## Contract 495N (2026-12-26): what the price leaves out is one count (worked by hand before it was built)

The starter's assemblies have no prices, so every line of a wall waits for one, but for a line whose quantity is 0, which comes
to nothing whatever its price. On a wall alone with no opening, three of lap siding's 20 lines come to 0 (headers, rough sills
and corner boards) and two of brick veneer's 19 (headers and rough sills): 17 left on either. The window has said this
number three ways: the price 51, Open items 35 and "5 more unknown".

- **n1** The empty job: no price box.
- **n2** Wall 1 drawn, nothing with a price: the box reads "Not priced" and "17 lines, no price".
- **n3** After c5, three walls with lines: 3 x 17 = 51. The price, Open items and the estimate as it is printed each say "51
  lines, no price", and no other count of them stands on either window.
- **n4** Beside it, wall 4: "1 drawn, no line".
