# Judgment: one file, every party (a party's page, and a copy coming back)

A cloud judge at the command line, 2026-12-26. Commit built: `11250c6` (`cargo build -p buildos`).
Pieces read: `demos/page.md`, `demos/copyback.md`, calls 469, 470, 474, 482, contract 482P.
Seats: homeowner, architect, builder, supplier, subcontractor (plumber). Every name and figure is made up.

Setup, in a folder outside the repository (`B` is the program, `BUILDOS_ME` a scratch file per party):

    B sixteen house.json --assembled
    B export page house.json <p>.html --for owner|architect|pm|supplier
    B export page house.json plumber.html --for subcontractor --division 15
    B copy house.json <p>.json --for "<party>"      # then changes, then: B compare / B take

Pages were opened in Chromium at 1440x900 and 390x844; text was read with the folds opened, and the desk pictures of
the five pages and the phone picture of the homeowner's were looked at.

## Findings, worst first

### 1. A material substituted can come back without being said at all
Seats: builder (takes it), homeowner and supplier (make it). **Silent change.**

    B copy house.json h4.json --for "Pat Owner"
    B set h4.json wall-0017 made_of "Tile flooring" --line "Gypsum board, both sides"
    B compare house.json h4.json

The only row is `wet wall (wall-0017), order factor: Gypsum board, both sides: 32 SF/sheet, Known; in the copy
nothing`. The word "Tile" is nowhere in the output. Its "job cost with it $356,128.94" holds the tile's price, and
`take --all` makes the gypsum line tile (read back with `show`). The builder approves an "order factor" and gets tile
in place of board on a wall. Reproduced three times. (On a line with no ordering figure, or a lap siding line, the
"made of" row does appear.)

### 2. A line taken off, or added, is never said as taken off or added
Seats: builder. **Misleading; the count says the opposite.**

    B remove-line h.json wall-0010 "Lap siding"          # in a copy
    B compare house.json h.json

Says `changed south wall (wall-0010), wainscot: Lap siding: 3 ft, Assumed; in the copy nothing` and
`0 added, 0 removed, 1 changed`. $1,088.54 of siding is leaving the job and no word says a line is gone. Other lines
read as `unit cost: ... in the copy nothing` (Sauna, $9,200.00), `made of: Headers, two plies ... nothing`,
`order factor: Paint ... nothing`, and `waste: Weather barrier: 10 % ... nothing`: whichever value the line happened
to carry. An added line reads `changed ... measured: Owner wants a niche: nothing; in the copy 1 EA`.
The same for a homeowner's finish: `B apply h.json wall-0010 "Exterior wall, 2x6, brick veneer" --change --source
"owner picks brick"` takes off four lines ($5,100.42 by the verb's own words) and adds two; `compare` shows an
"assembly" row and seven rows of "wainscot" and "unit cost", `0 added, 0 removed, 8 changed`, and never names Brick
veneer as added except through "unit cost: Brick veneer: nothing; in the copy unknown".
The arithmetic held: `take --all` gave $351,028.52, the copy's own figure less the tile line.

### 3. Who made the change is not said, or a wrong source is said under "in the copy"
Seats: builder. **Misleading.** The piece is asked to say who.
- A removed line carries no name at all (finding 2's rows; the plumber's three removed pieces of pipe).
- A substitution says `in the copy: the 3 ft in the name of the stone line` (the wainscot's old source) where the
  supplier or homeowner made it: `set ... made_of` on `Lap siding`, two different copies. The gypsum one says `in the
  copy: cuts at openings, corners and ends: the estimator's allowance; no standard sets it`. Neither name is there.
- The copy knows whom it was made for (the heading says it), and no row uses it.

### 4. Where both changed a line, the second change can be left out of the list
Seats: builder, subcontractor. **Silent loss.**

    B copy m.json A.json --for Owner;  B copy m.json P.json --for Sub
    B remove-line A.json wall-0010 "Lap siding"
    B set P.json wall-0010 waste 15% --line "Lap siding" --status Known --source sider
    B take m.json A.json --all;  B compare m.json P.json

One row: `both changed south wall (wall-0010), wainscot: Lap siding: nothing; in the copy 3 ft`. The sub's 15 %
waste is not listed anywhere, and nothing says the line is gone from the job. In the other order (waste taken first)
the one row is again "wainscot", and nothing says the owner took the line off. Nothing was silently applied: both
were left. Ran each order once.

### 5. The homeowner is told 35 items are not priced, under "The price covers everything drawn"
Seats: homeowner. **Misleading, on the figure that matters most.**
`export page --for owner` and `B proposal house.json` both read:

    Included                      The price covers everything drawn
    Still to be checked on site   $32,078.53 of this price rests on 67 things
                                  35 items not priced yet

The 35 are not items and are not unpriced: they are the 35 questions of `vif`'s 102 that have no dollars on them
(`owner.rs`: `to_check_no_dollars = questions.len() - with_dollars`): a duct's size, where a hole goes. By hand
102 - 67 = 35. A homeowner reads that 35 things will be billed on top. (Call 482 point 8 asked for "30 items not
priced yet"; the words are what was ruled, and they read wrong beside "covers everything".)

### 6. An architect's or a plumber's change comes back without its clashes, its sizes or that it is unpriced
Seats: builder, architect, plumber. **Silent loss of money and of the program's main point.**
Plumber's copy: lavatory moved 1 ft, soil stack moved 6 in, the cold run to the lavatory (two pieces, one elbow)
removed and redrawn with `run`.
- The two new pieces take no cost line. `compare` says `added pipe 1 (pipe-0420)`, `job cost with it $354,993.83`;
  all taken, $354,937.78: the $56.05 of the old run left and nothing says the new run is not priced. "pipe 1",
  "pipe 2" have no size, length, level or system in the list.
- `B clashes` goes from 11 to 12: two confirmed ones (both water closets against the soil stack) go, the stack now
  runs into the cold main and the second floor cold header, and the new pipe runs into the hot water branch.
  `compare` and `take` say nothing of clashes.
- The waste pipes on the soil stack and the lavatory's supplies did not move with them; `move` says only
  `no wall meets it: nothing followed it`.
Architect's copy: window replaced by a 3'-0" one of a new type. `added window 1 (window-0421), window` with no wall,
width or height, and `goes only with the copy's other changes` (a sentence that says nothing). The old window's
$1,740.20 leaves the job cost and the new one carries nothing; only the homeowner's proposal afterwards says
"1 window is drawn and not priced".

### 7. The yard's sheet cannot be sent back with a price for each stud length
Seats: supplier. **A price silently not kept (it is said, but the sheet cannot carry it).**
`export supplier` writes three rows `Stud, 2x6`, one each for 8'-0", 9'-0" and 10'-0" walls, and asks the yard to
quote every row. Fill them 7.50, 9.10, 10.40 and `import prices s.json studs.csv --supplier "Cedar Yard (made up)"
--status Known --source quote`:

    row 9: Stud, 2x6: rows 9, 10 and 11 of this list give it three prices ... none was used

Studs are priced by length everywhere, which is why the rows are apart. The six `Window unit` rows are the same:
one material, six sizes, one price. And a price on `Window unit, 4'-0" x 5'-0"` is not used because the line holds
the builder's own figure ($1,080.00): the yard's quote is then kept nowhere, so it cannot be compared.

### 8. A copy for any party holds all of the builder's costs, markup, price and the other yards' quotes
Seats: supplier, plumber, homeowner, architect (and the builder, whose it is). **Theirs to see it is not.**

    B copy house.json yard.json --for "Cedar Yard (made up)"
    B estimate yard.json     # overhead 10 %, profit 8 %, PRICE ~$421,732.67, every unit cost
    B price yard.json list   # three other yards' prices, line by line

`copy` says nothing of this: `wrote yard.json: a copy for ...`. The pages are careful about it (none of the five
has a cost where it should not, to the eye); the file that comes back is the opposite. If the whole job is meant to
travel, the verb that sends it should say what goes with it.

### 9. The yard's header row says two different amounts
Seats: supplier. **A quantity said two ways.** Page and CSV: `Header, size not said, 8 ft ... 198.36 LF ...
52 pieces`. 52 pieces at 8 ft is 416 LF. 198.36 LF is the sum of the sixteen header lines (added by hand from the
estimate: 198.36), so the 52 are cuts of up to 8 ft. A yard cannot tell whether to send 52 eight-footers or 25.

### 10. A plumber's page is an HVAC page first, with an electrician's part in it
Seats: subcontractor (plumber). **Does not find own work first.**
- `--division 15` opens on "15 Mechanical: HVAC": eight folds of equipment, duct, fitting and register before
  "Plumbing". There is no way to ask for plumbing alone.
- `service entrance, elbow 1` (conduit, "Power") is on it, under a heading of its own, "15 Mechanical".
- Every fixture row says `Cold water`, the lavatory, tub and kitchen sink too.
- Elbows are `water service, elbow 1` with no size (the architect's page does say `1/2 in elbow`).
- No pipe material, no height of a run or rough-in height, nothing measured from a wall.
- `1.0198 LF`; `Piping, installed, Pipe 1/2 in round` (a plumber writes `1/2" pipe`, and says copper or PEX).

### 11. An architect cannot change one window's size, and the refusals do not say how
Seats: architect. **Refusals that lead nowhere.**
- `set arch.json window-0024 width "3 ft"` -> `window-0024 has 6 cost lines; say which one with --line`. A width is
  not on a line. With `--line "Window unit"`: `"width" already means something on a line; give the input another
  name`.
- `set arch.json window-0024 type "..." ` -> the same `--line` answer.
- `set arch.json type-0023 width "3 ft"` -> `"width" is not a field that can be set on type-0023`.
- `measure arch.json type-0023 width "3 ft"` works, and is a field reading: it changes all four windows of the type
  and marks them measured.
- `type arch.json window "W35" --width "3 ft" --height "5 ft" ...` then `window arch.json wall-0011 "W35" ...` ->
  `its type is "W35", which is not a door or window type in this job`. It is one; the verb takes `type-0420` only.
  The same with `"Window 4 ft × 5 ft"`, a type of the sample.

### 12. The architect's page: names that do not tell things apart, figures no drawing writes
Seats: architect.
- First floor has two `east window` (5 x 5 and 4 x 4) and two `west window` (5 x 5 and 4 x 3'-6"). No mark, no sill
  or head height, no level elevations.
- `6.67 ft`, `2.67 ft` for 6'-8", 2'-8" (call 482 owes this); `614.7188 SF`, `1.6971 LF`, `1,408.7228 SF`.
- Pipes of unknown size read `length 0.8 LF` and `Unknown`: it does not say that the size is what is unknown.
- `compare` names both halves `wet wall (wall-0017)` and `wet wall (wall-0052)` with no level.

### 13. The yard's CSV carries the builder's working notes; a head reads Known over rows to verify
Seats: supplier. The page drops them, the sheet the yard is sent to fill does not (482 point 6 names pages and
sheets): `floor: joists usually span the short way: say which way these run`, `bath: less 6.3 ft behind 2 things set
against the walls`, `4 walls: a count is whole`. `Entry door ... hand not said; 1 of 1 to verify on site` is marked
`Known`, as are both interior door rows (`4 of 4 to verify`). Board screws `17.4251 lb`, `Bar, #4 510.352 lb`
(a yard sells sticks), `2053.6852 SF`; no species or grade of lumber, no window operation or glazing, no name or
way to reply to on page or sheet.

### 14. The homeowner cannot see what they are buying or choose anything
Seats: homeowner. A price and sixteen sums. No roofing, siding, window or floor finish is named, no room, no
builder's name, no "good until" unless a date is typed. The page offers no choice; the only way to "pick another
finish" is `apply ... --change` or `made_of` at a command line on a copy of the whole job (finding 8).

### 15. Smaller words and order
- **Builder:** the PM page's "Every line" runs 1, 2, 13, 14, 3, 6, 7, 4, 9, 8, 12, 11, 10, 15, 16. Not by division.
  `Nothing in these: Fabrication, 5 Metals.` mixes a kind of cost with a division.
- **Builder:** in `compare`, a markup row reads `job cost with it $354,993.83, without $354,993.83` for overhead
  10 to 12 % and for profit 8 to 12 %: the thing a markup changes, the price, is not said row by row.
- **Builder:** `set ... profit` answers `no measure changed`.
- **Anyone:** `copy house.json x.json` with `--for` forgotten answers `--by is required, like "6 ft north"`.
- **Builder:** `take --only "lavatory 1"` on a both-changed thing says `nothing to take` and `left for you`; no verb
  takes the copy's side, and nothing says to make the change again by hand.
- **Builder:** a party has no page of their own: the builder's seat is the PM's page, which by ruling has no price.

## What held

- **The price by hand:** 354,993.83 x 1.10 = 390,493.21; x 1.08 = 421,732.67. The homeowner's sixteen parts add to
  it to the cent. The PM's five costs and fifteen divisions each add to 354,993.83.
- **The builder's copy:** lap siding 4.35 to 6.00 moves the job cost by 3,440.31, which is 1.65 x 2,085.04 SF.
  Overhead 12 % and profit 12 % on 358,479.64 give 449,676.86, as said.
- **The plumber's 1/2 in and 3/4 in runs** on the first floor add by hand to 11.0 LF in 10 places and 54.52 LF in 11.
- **Two parties, one thing:** a lavatory moved two ways, one price set two ways, and a wall removed against a wall
  moved were each `both changed` and left. Nothing was settled silently in any run.
- **Nothing else moved:** an untouched copy compares as `0 ... 419 things unchanged`; after `take --all` a second
  `compare` of the same copy has nothing to take; `check` passes; `copy` leaves the job's bytes as they were.
- **A yard's prices** brought in from its filled sheet leave the job cost alone and are sourced with the name.
- No program tag such as `wall-0017` found by a plain search of the owner's, architect's, supplier's or plumber's
  file (the packed 3D inside was not unpacked here). The supplier's page is a clear list otherwise.

## Not run

The window; `tools/check.sh`, `tools/committed.sh`, any `demos/` script; the workbook (`.xlsx`) forms; `take --but`;
the BIM file; a copy opened and saved by another program; the subcontractor's bid sheet coming back (`import bid`);
phone pictures of the architect's, supplier's, plumber's and PM's pages (taken, not looked at); unpacking the 3D
inside a page to search it; the `page.md` demonstration's other jobs (the shed, the studio).
