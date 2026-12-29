# SPEC: the world data model

What D1 built, as amended by the owner's ruling on units (DECISIONS.md call 16), and
what D3 added to the cost line (sections 4 and 5.4). Later deliverables add components
and views; they do not change these rules.

## 1. The job is one world

A job is a single entity-component world (`bevy_ecs`). Every building element is an
entity. An element is whatever an estimator would point at and name: a roof plane, an
eave, a hip, a parapet. What an element *is* comes from the components it carries. A hip
has a run and names the planes it sits between. A parapet has a run and a height. Either
can carry a condition, a cost code with lines, and a schedule code.

Nothing is stored twice. A quantity is not typed into the sheet and again into the model;
it is worked out from the geometry on the element and read from there by every view.

## 2. Every value says how sure it is and where it came from

| Status | Meaning | Carries a value | Flag |
|---|---|---|---|
| Known | Read off a plan, measured, or typed from a quote | yes | none |
| Assumed | A working figure chosen because the real one is not in hand | yes | `~` |
| Unknown | Nobody has it | **no** | `?` |

Rules. The same checks (`check.rs`) run when a job is loaded and when a value is set.

1. Every entered value has a non-empty `source`.
2. Unknown carries no value. Known and Assumed carry one.
3. Every entered value carries its unit, and keeps the unit it was entered in (section
   2.1). It is converted only inside arithmetic. A unit this program does not know is
   refused by name; so is a length with no unit. Neither is ever read as feet.
4. A derived value takes the **worst** status among its inputs. An Assumed pitch makes an
   Assumed area. An Unknown height leaves the wall area with no number at all.
5. A derived value shows its `formula` and lists its `inputs` (`path#component`).
6. **A quantity never disappears.** Every element of a geometric kind lists every one of
   its quantities. If an input is missing, the quantity is there as Unknown with the
   reason ("no pitch entered").
7. When inputs do not fit together, the derived value is Unknown and its `note` gives the
   figures. See 5.3.
8. Arithmetic that overflows gives Unknown, not infinity. A figure that is not zero but
   would be written as 0.0000 is Unknown with the reason, not shown as zero.

**What counts as a value.** Dimensions, pitches, heights, stretch-outs, the other values
a line's formula names (a spacing, a number of sides), waste, order factors, outlines,
line ends, assigned conditions, cost codes, unit costs and schedule codes carry a status
and a source. A number written into a formula (`* 2`) is part of the formula, which is on
the line to be read.
References and labels do not: the planes a line names, an element's name, a cost line's
description and the measure it is priced by. Those are checked for sense instead.

### 2.1 Units

US measurements, entered the way the drawing or the tape gives them. An estimator converts
nothing; the program converts only inside arithmetic, and says where it did.

| Unit in the file | What it is | `value` in the file | Typed as | Shown as |
|---|---|---|---|---|
| `ft` | decimal feet | a number | `25.5 ft`, `25.5'`, `25.5 feet` | `25.5 ft` |
| `in` | inches | a number | `306 in`, `306"`, `19 1/2 in`, `19-1/2"`, `26"13/32` | `306 in`, `19 1/2 in` |
| `ft-in` | feet and inches | `[feet, inches]` | `25' 6 1/2"`, `25'-6 1/2"`, `25 ft 6 in`, `25' 6`, `2'2"13/32` | `25' 6 1/2"` |
| `in/12` | pitch: inches of rise for 12 of run | a number | `6`, `6:12`, `6/12`, `6 in/12`, `1/4:12`, `1/4 in/ft` | `6 in/12` |

* **A single dimension** (a parapet height, an eave height, a stretch-out) takes `ft`, `in`
  or `ft-in`. **Plan coordinates** (outline points, the eave line, line ends) are plain
  numbers and take `ft` or `in`. **A pitch** takes `in/12` only.
* **Held as entered.** `30 in` is saved as the number 30 with the unit `in`, with its
  status and source, and shown as `30 in`. Nothing rewrites it as 2.5 ft. Changing the
  unit a value is written in changes that value in the file and the figures derived from
  it (their formula, and their number if the length itself changed), and nothing else.
* **Exact to the sixty-fourth.** Fractions are halves down to sixty-fourths, which a
  64-bit number holds exactly. `25' 6 1/2"` is `[25, 6.5]`, and it is the same number of
  feet, to the last bit, as `306.5 in`. Any other fraction (`1/3`) is refused; write it as
  a decimal.
* **As a laser types it.** A laser in keyboard mode types its display where the cursor is:
  the fraction after the inch mark and no spaces (`2'2"13/32`, `26"13/32`, `23.46ft`).
  That is read; the inches before the mark are then a whole number. What a laser can
  also be set to send is refused, and the refusal says how to set it: a figure with no
  unit, a comma for the decimal mark, meters (section 5.14; DECISIONS.md call 49).
* **Feet and inches.** The feet are a whole number, the inches are less than 12, and a
  length below zero carries the minus on both. `25' 14"` and `25.5' 6"` are refused.
  In `25'-6"` the dash is a separator, not a minus.
* **Converted only for arithmetic.** Every tolerance and limit in this document is in
  feet and is applied after conversion. A derived value's `formula` shows the conversion:
  `plan_length × height ÷ 12` for a height in inches, `plan_length × height` for one in
  feet (section 5).
* **Refused by name, never read as feet:** a unit this program does not know (`cubits`,
  `yd`); a length with no unit, typed (`30`) or in the file; metric, which is called
  metric in the refusal (`mm`, `cm`, `m` and their spellings; PROPOSALS.md item 5); a
  pitch in degrees or percent, or on a run other than 12 (PROPOSALS.md item 6); a number
  written with an exponent or a thousands comma at the keyboard.
* **In the file a unit is spelled exactly** `ft`, `in`, `ft-in` or `in/12`; `FT` or
  `" ft"` is refused. At the keyboard capitals do not matter: `25 FT` is 25 ft.
* **A bare fraction is not a pitch.** `3/4` is a rise of 3/4 in 12 to one estimator and
  3 in 4 to another, so it is refused; `3/4:12` is read. Only `a/12` is read without more,
  as a in 12.
* **A minus goes in front of the whole length** (`-2' 6"`). `0' -6"` is refused, not read
  as 6 in. The dash in `25'-6"` or `25' - 6"` is a separator.
* A number too small for a 64-bit number to hold (it would be stored as zero) is refused.
* A pitch typed as a bare number is rise in 12. A pitch has one unit, so there is nothing
  else it could be read as.
* Marks and fractions pasted from a drawing are read: ′ ″ ’ ” and ½ ¼ ¾ ⅛ ⅜ ⅝ ⅞. Two
  apostrophes are an inch mark (`6''`). A pitch is also read as `1/4"/ft`, `1/4":12` and
  `6 in./12`.

## 3. The saved job

The saved job is the world written out as JSON in IFC5's entity-and-component layout.
IFC5 is the pattern only; no IFC5 schema is imported and the file is not claimed to be
valid IFCX.

```
{
  "header":  { "id", "ifcxVersion": "ifcx_alpha", "dataVersion", "author", "timestamp" },
  "imports": [],
  "schemas": { "pl::pitch": { "value": { "dataType": "Object" } }, ... },
  "shapes": [ { "name": "wall-hung closet", "blocks": [ { "made": "porcelain", "round": false, "across": ["-width / 2", "width / 2"], "back": ["0", "0.25 * depth"], "up": ["0.4 * height", "height"] } ] } ],
  "data": [
    { "path": "plane-0017",
      "children":   { "<name>": "<path>" },
      "attributes": { "pl::class": "RoofPlane", "pl::pitch": { ... }, ... } }
  ]
}
```

* **`shapes`** (call 198), where there are any: the shapes of its own the job carries, which an
  item names in its `form` (`pl::item`). A shape is a name and its blocks in the order they are
  drawn; a block is a box, or with `round` an upright round that fills its box, `made` of one of
  `timber`, `worktop`, `porcelain`, `fabric`, `steel`, `enamel` (every screen and table says the
  first two lumber and countertop), between six figures: `across`
  from and to (from the middle of the thing), `back` from and to (from its back, the side that
  goes to a wall, toward the front), `up` from and to (from its foot). Each figure is a formula
  in `width`, `depth` and `height` of the item, in feet, read by the reader a cost line's quantity
  is read by, and comes out as a length (`0` is the one number that stands without a unit; every other fixed
  size is written with its unit: `4 in`, `100 mm`, and a bare `4` is refused). A block may carry `when`, "There when": two formulas
  with `>`, `>=`, `<` or `<=` between them (`width >= 30 in`), both lengths or both plain numbers, the block there at the
  sizes where it holds; the comparison is read in the shape and nowhere else (a cost line's quantity cannot be one). A shape is
  worked at three sizes when it is brought in or read from a file (0.4 x 0.3 x 0.5, 3 x 1.75 x 2.875 and 6.5 x 3 x 2.6 ft) and
  refused, naming the block and the size, if a block that is there reaches outside the box of the item's sizes by more than 1e-8 ft. A shape is a drawing: nothing is priced by it, a clash tests the
  item's box, and a block carries no Known or Assumed (the item's sizes do). The shapes
  the program draws (twenty-seven today) are in the program (`library/shapes.csv`, each as rows) and are not saved; the file carries only shapes of the job's own. A job
  saved before has no `shapes` and reads as it did. An item that names a shape that is neither the
  job's nor the program's is refused on the way in, naming the shape.
* **`cabinetRules`** (call 215), where there are any: the cabinet rules of its own the job carries,
  the ones it brought in or changed (the eight the program ships with, `library/cabinet-rules.csv`, are in the
  program and are not saved; a job that never touched them has no `cabinetRules` and is saved as it always was). A rule
  is one family of boxes by the capital `code` letters (`B`, `SB`, `W`): what it `is` (`base`, `wall_box`, `tall_box`,
  `filler`), how its number `reads` (`width`: one to three digits, the width in inches; `width_then_height`: four digits,
  two and two), its `width`, `depth` and `height` (a length like `24 in`, left out where the number gives it: the width
  always, the height where the number reads the height), `hung` (how far up its foot hangs, like `54 in`; left out, it
  stands on the floor, and a wall box is the one that hangs), `drawn_as` (a shape's name, or `box`), the `stocked` widths
  in inches, the `stocked_heights` in inches (for a rule that reads the height from the number; left out, no height is flagged; call 226), `status` (always `Assumed`) and `source`. A job has one rule to a code; a job carries at most 200. A rule is
  worked for the next code asked for, and a box already made keeps its sizes.
* **One entry per element.** A path appears once. A file with a repeated path is refused.
* **Paths are permanent.** A new element's path is its kind and the job's next number
  (`plane-0017`). Renaming an element changes its name under its parent, never its path.
* **The tree** is carried by `children`: each parent lists its children by name. The first
  entry is the job. It alone has no parent, it alone is of kind Job and carries `pl::job`,
  and every other element leads back up to it. A loop of children is refused.
* **Entries are in the order elements were added.**
* **Saving is repeatable.** The same world writes the same bytes. Nothing is stamped at
  save time; `timestamp` is when the job was started. So a diff between two saves shows
  what was edited and what followed from it, and nothing else.
* **Readable.** One key per line; a point or a row of points stays on one line.
* **Numbers come back as the same numbers.** A coordinate read from a file is written back
  exactly. (A file written by another tool may still differ in spacing or in how a number
  is spelled, `40` against `40.0`; `buildos check` reports that as a difference.)
* **Numbers are 64-bit.** Each entered length is in the unit it carries (section 2.1).
  Derived lengths and areas are in LF, SF and SQ.

### The builder

`header.builder` is the name a price or a request of the job is given under (call 505), written only when one was said. It is
set by `buildos builder <file> "<name>"` (`none` takes it away) and from the job's menu, and is said on the homeowner's page, the
proposal, a bid request and the PM's sheet; with none said none of them has a place for it. A copy sent to a party carries it.
A program from before it keeps it, as it keeps any header value it does not know.

### A copy sent to another party

One optional value of the header, `copiedFrom`, is written by `buildos copy <job> <file> --for
"<party>"` and by nothing else (contract 379C). A job without it reads and saves exactly as before,
and a program that does not know it keeps it.

```
"copiedFrom": { "job", "started", "title", "made", "for",
                "asItWas": { "<path>": "<marks>" },
                "priceSent"?: { "price", "by"?, "on", "sure", "parts": [ { "name", "amount" } ],
                                "waiting"?, "untyped"?, "noPrice"?, "atOldPrice"?, "allowances"?, "against"?, "assumed",
                                "toCheck", "toCheckNoDollars", "riding"? },
                "through"?: { "for", "made" } }
```

`through` (contract 544T) is on a copy made from a copy, and on no other: the `for` and `made` of the copy it was made from. By it a
copy is taken into the job it was made from, or into the copy it was made from, and into nothing else: with the two files the wrong
way round, or with two parties' copies of one job, `take` and `compare` refuse and write nothing.

`priceSent` (contract 533E) is on a copy sent `--with price` or `--with costs`, and on no other: the
builder's price as a figure, whose it is, the day it went, how sure it was, and what the homeowner's
page says of money with it (the parts, the allowances and how far what was chosen is over each, the
dollars still to check). Where it is there it **is** the job's price, in the estimate, on every page
and in every file written out; the copy's own lines work out none. A copy without it opens as before. `untyped`
(call 537) is how many items of work, by part, have a priced line that is in no part of the price for
want of a cost type; it is left out when there is none, and the copy's page says it as the builder's does.
`noPrice` and `atOldPrice` (contract 538I), each left out when there is none, are what the page names beside
the price: what has no price, by name and on what, with how many items of work it is; and what is at the
price of what it replaced. No cost is in either.

`job` and `started` are the job's own `id` and `timestamp`, `made` when the copy was made and `for`
the party. `asItWas` has each thing of the job as it stood then: a run of marks, 20 characters to a
value (8 say which value, 12 what it was). They tell a value changed in the copy from one changed in
the job since. No price or size is written in them, but they are not a lock: a price taken out of a
copy by hand could be found again by trying prices against its mark. It is about a seventh more file. With `asItWas` a thing is known by its path; a saved job without `copiedFrom` is
compared by name and kind, and `compare` says so.

**What a copy carries** (contract 499Y, call 506; `copyback/sent.rs`). A copy is the takeoff: every
thing and every line, with sizes and quantities. The builder's unit costs, labor rates and allowances
go only with `--with costs`, and with them the hours, overhead, profit and the price; `--with price`
sends `priceSent` and none of those but the allowances it names, each with the source "sent by the builder" (contract 544T); the builder's hours and production rates (the rate of every line
in hours, and a supervision line's own days) go only with `--with hours` or `--with costs`.
Another party's price (a bid, a yard's quote, a cost whose source names another yard) is never in a
copy, by any word, and neither is an earlier estimate; the party's own prices are. A name of another
party in a source reads "another party". What went and what did not is said when the copy is made,
with how many of each, and one mark more in `asItWas`, `(sent with)`, says it in the copy ("no hours", "price alone", "unpriced" for hours, "price" for costs;
"costs", of a copy made before contract 533E, has no markup and no price), so that a
price the copy never held is not read as a price taken out. A price a party types on a line that has
the builder's own unit cost is listed when the copy comes back and is taken only by name
(`--use-copy`). The window's copy is the takeoff alone.

**What was taken, and who took a thing out** (contract 544T; `copyback/taken.rs`). Two optional lists of the header, each absent
until there is something in it, so a job that has taken nothing and removed nothing under a name saves as before; neither goes in a copy.

```
"taken":   [ { "on", "by"?, "copy", "made"?,
               "rows": [ { "thing", "number"?, "line"?, "did", "what"?, "was"?, "wasSource"?, "is"?, "isSource"?, "cost"? } ] } ]
"removed": [ { "thing", "number", "line"?, "by", "on", "cost"? } ]
```

`taken` has one entry for each `take` that took something, the oldest first: the day, who took it (`buildos me`), whose copy and the
day it was made. A row is one value of one thing: `number` is what the job calls the thing, `did` is "changed", "both changed",
"added", "removed", "put back" or "moved with it", `was` and `is` are in the screen's words with their sources, and `cost` is what a
thing removed had in the job cost. `buildos taken <job>` prints it, the newest first, and the PM's page has it under "Taken from copies".

`removed` has a thing, or one `line` of it, taken out by `remove` or `remove-line` on a machine where a name is kept: who, the day,
and what it had in the job cost. A thing that is gone has no source to say so in. `compare` and `take` read it on both sides, and a
thing put back says from it what it was at.

### Nothing is dropped quietly

| Where an unknown key is | What happens |
|---|---|
| Top level of the file, the header, a `schemas` entry, a data entry, IFC5's `inherits` | Kept and written back unchanged |
| An attribute whose key this program does not know | Kept and written back unchanged |
| An attribute that is a mistyping of one of this program's: under its prefix however the prefix and colons are spelled (`pl::Pitch`, `PL::pitch`, `pl;;pitch`, ` pl::pitch`, `pl::pich`), or with a prefix one letter off and one of its names exactly (`pI::pitch`). Another program's key that merely resembles one (`ex::cost`) is kept | **Refused**, naming the key and the one it resembles |
| A field inside one of this program's own components (`pl::pitch`, a cost line, ...) | **Refused**, naming the field |
| The same key twice in one object, anywhere in the file | **Refused**, naming the key |

The fourth row is deliberate. A cost line with an extra `extended_total` is a price with no
status and no source; it is refused, not carried.

### Loading checks the file

A file is refused if:

* *Values:* a value breaks the rules in section 2; a condition or schedule code is blank
  text; a number is not finite.
* *Units:* a length in a unit this program does not know, in metric, or with no unit; a
  number that does not suit its unit (a `[feet, inches]` pair marked `ft`, a single number
  marked `ft-in`, feet that are not whole, inches of 12 or more, feet and inches of
  opposite signs); plan coordinates in `ft-in`; a pitch not in `in/12`; a unit cost not in
  `$/` and the unit its line comes out in; a job whose `length_unit` is not `ft`.
* *Kinds:* a component sits on a kind that cannot carry it (an outline on a hip, a height
  on anything but a parapet, a recipe on anything but a Condition); a Condition with no
  recipe.
* *Outlines:* fewer than three points; a repeated point; crossing or touching edges; no
  area; a coordinate beyond 1,000,000 ft.
* *Eaves:* an eave line with no length; one that does not lie along one edge of its
  outline, or is too short to tell which edge; one with part of the outline on its low
  side (the eave is the plane's lowest edge); an eave height beyond 1,000,000 ft.
* *Pitches and heights:* a pitch negative or above 240 in 12; a parapet height negative or
  beyond 1,000,000 ft.
* *Lines:* two ends at the same point; a blank plane path; a parapet that names a plane.
* *Cost:* a code lacking a scheme or a code; a line with no description, or one that
  starts or ends with a space or holds a character nobody can see (a zero-width space, a
  tab); two lines on one element whose descriptions differ only in
  capitals or spacing; a quantity formula that cannot be read, names something the
  element does not have and the line does not carry, adds a length to an area, comes out
  as a volume or as one over a length, divides by a zero, or is a factor (`slope_factor`)
  standing alone; a stretch-out of zero or less, or beyond 1,000,000 ft; a stretch-out or
  any other value on the line that the formula does not use; a value named like a measure,
  or not in lower-case letters, digits and underscores; waste outside 0 to 1000 percent; an
  order unit that is blank or the unit the line already comes out in; an order factor of
  zero or less, or not in the line's unit per order unit or the other way up; a unit cost
  in the wrong unit, negative, or beyond 1e9.
* *Recipes:* one that names no kind to apply to, or a Job, Roof or Condition, or a kind
  twice; one with no lines; one whose lines do not pass every check above on every kind it
  applies to.
* *Structure:* the same key twice in an object; an unknown field inside one of this
  program's components; an attribute under `pl::` that is not one of them; no elements; a blank or repeated path; a blank child name; a
  child that points at nothing; an element with two parents; a tree that does not lead
  back to one job, first in the file; a `next_id` not higher than every path number in use.

An eave height may be negative: it is a level relative to the job's datum.

Measures and line quantities in the file are **never trusted**. They are recomputed from
the geometry on every load, the recomputed figures are the ones used, and any element
whose stored figures do not match is reported by `show`, `check` and `set`.

## 4. Components

| Key in the file | On | Holds | Unit |
|---|---|---|---|
| `pl::class` | every element | The kind: Job, Roof, RoofPlane, LowSlopeArea, Eave, Rake, Ridge, Hip, Valley, Headwall, PitchBreak, Parapet, Condition; and for the rest of the building (section 5.6) Storey, Wall, Door, Window, Floor, Room, System, Duct, Pipe, Conduit, Cable, Fitting, Equipment, Fixture, Type | |
| `pl::job` | the job | Title, the unit derived lengths are worked out in (`ft`), the next path number | |
| `pl::priced_as` | the job | What every one of a kind that has no type is priced as (call 363), kind by kind: each key a kind as `pl::class` writes it (Room, Roof, RoofPlane, LowSlopeArea, Eave, Rake, Ridge, Hip, Valley, Headwall, PitchBreak, Parapet), each value the name of an assembly of the job that goes on it; each one drawn takes it, Known, sourced "every <kind>: priced as <assembly>". A wall, a strip footing, a floor, a door and a window are priced by their type, never here. Written only where something is said, and the file's schema entry for it with it: a job that says nothing saves as it always did. A job saved before has none. Refused: on anything but the job; empty; a kind that has a type or takes no assembly; an assembly's name empty or with a space before or after it. | |
| `pl::footprint` | a Roof | The outline the roof stands on (`points`), its `eave_height` (the height of the eave's edge), its `overhang` and its `height_above_plate` where said (5.5), and how each edge rises (`edges`, edge i from point i to the next): a pitch, or `"gable"` for an edge that stands upright. The roof is solved from these (section 5.5). | `points`: `ft` or `in`. `eave_height`: `ft`, `in` or `ft-in`. An edge: `in/12`, or none for a gable |
| `pl::solve` | a Roof with a footprint | What the last solve came to: `not_solved`, with the reason, when the footprint cannot be solved; `notes` on how the planes meet. Worked out, never typed. | |
| `pl::solved` | planes and lines the solver made | `from`: the roof it was solved from. `edge`: for a plane, the footprint edge it rises from, counted from 1. | |
| `pl::outline` | areas | `points`: the footprint traced on the plan, either way round. `eave`: the low edge the pitch rises from, as its own line along one edge of the outline (an edge traced in pieces is one edge when every corner inside it is within 0.01 ft of the one line from its start to its end), with no part of the outline on its other side. The slope is measured from that edge's line. `eave_height`. | `points`, `eave`: `ft` or `in`. `eave_height`: `ft`, `in` or `ft-in` |
| `pl::pitch` | areas | Rise in inches per 12 inches of run | `in/12` |
| `pl::work` | any thing that is built | What the work does to it (call 148): `status`, one of `New`, `Existing`, `Demolish`, `Temporary` (IFC's `PEnum_ElementStatus`). Left out, the thing is new. A wall to demolish bounds no room, joins no wall and is left out of the clash test. | none |
| `pl::hidden` | a Wall | What is said of a wall the work opens (call 160): `bearing` (`bearing` or `not bearing`) and `in_the_wall` (words: what runs inside it), each a value with its status and source. Left out, nothing was said. Written only where something is said, and the file's schema entry for it with it: a job that says nothing of a wall saves as it always did. | |
| `pl::taper` | a LowSlopeArea | Its roof drains and its tapered insulation (call 139). `drains`: each drain's place on the plan, inside the area's outline. `at_drain`: how thick the insulation is at a drain. The slope it makes is the area's `pl::pitch`, over a deck taken as level. The layout (NRCA's four-way, by `crates/roofing`) and its figures (`drains`, `thinnest`, `thickest`, `average_thickness`, `board_feet`, `valley_length`) are worked out, never typed. | `drains`: `ft` or `in`. `at_drain`: `in`, `ft` or `ft-in` |
| `pl::run` | lines | `ends`: the two ends on the plan. `planes`: paths of the planes the line lies on. | `ft` or `in` |
| `pl::height` | parapets | Height | `ft`, `in` or `ft-in` |
| `pl::condition` | any | The assigned condition, by name | none |
| `pl::cost` | any | `code` (scheme, code, title) and `lines`. Each line is described below. | see below |
| `pl::schedule` | any | `wbs`: the work breakdown code | none |
| `pl::recipe` | a Condition | `applies_to`: the kinds of element the condition goes on. `cost`: the cost code and lines an element gets when it is applied. | as `pl::cost` |
| `pl::measure` | any with geometry | Derived quantities by name. Never typed. | |
| `pl::line_quantities` | any with cost lines | What each cost line works out to, by the line's description: `quantity`; `with_waste` and `order` when the line has them; `extension`, what it comes to in dollars; and for a line made of the element's material, `quotes`: what it comes to at each supplier's price. Never typed. | |
| `pl::allowance` | an element with one figure it is bought by, or a thing placed | `rate`: a design-phase price for the whole element (section 5.7). `carry`: `allowance` or `lines`, which of the two is the element's price: the estimator's choice (call 462). A job saved before it has none, and is read once as it was priced: `lines` where every line that is on has a figure, `allowance` otherwise. | `$/SF`, `$/LF`, `$/CY`, or `$/EA` on a thing placed |
| `pl::priced` | any with an allowance or cost lines | What the element comes to both ways, by name: `allowance`, `detail`, `detail_rate`, `difference`, `difference_percent`. Never typed. | |
| `pl::material` | an element that is built | What it is made of: the name of a Material element of the job. | none |
| `pl::supply` | a Material, or an item (call 196: an item is its own entry in the price list, holding what a material holds, and no material is made for it) | How it is bought and what it costs. `order`, as a cost line's: the unit it is bought by and the factor (`1.25 lb/SF`, `30 SF/sheet`). `price`: the generic price. `quotes`: the same from suppliers, by the supplier's name. Three more, each left out when it is empty, so a job without them saves as it did (call 533, contract 533D): `price_by_size`, the job's price for each size where a material goes by size, by the size as a yard's sheet writes it (`9'-0" wall`); what a line comes to is the sum over its sizes, and an average is shown and never held; `quotes_by_size`, a supplier's the same way, by the supplier's name; `held`, the suppliers whose quote is held as far from what it was compared with, and which that was. A job saved before call 533 with an average carried opens as it was and says so once. | `$/` + the unit it is bought by |
| `pl::markup` | the job | `overhead` and `profit`. Neither has a default. | `%` |
| `pl::crew_rates` | the job | Call 464. Each trade's rate by the trade's name: what one hour of one of its workers costs, a value with how sure it is and where it came from, Unknown with no figure where none is known. A division's own trade is named as the division is ("6 Wood and Plastics"), any other as the estimator names it ("Painter"); one trade is there once, however it is typed. Absent on a job with no rate entered, and on every job saved before: such a job is priced as it was. | `$/hr` |
| `pl::mounting` | the job | Contract 493H. The job's own mounting heights, by what a thing is drawn as: `by`, whether it is measured to the thing's `top` or its `center`, and `up`, how far that is above its level's floor, a value with how sure it is and where it came from, Unknown with no figure where none is known. Only rows that differ from the starter's (`library/mounting-heights.csv`) are here, and the starter's stand for the rest: absent on a job where nobody changed a height, and on every job saved before. | `up`: `ft`, `in` or `ft-in` |
| `pl::level` | a Storey | `elevation`: how high its floor is above the job's datum. `height`: how far up to the next floor. `computation_height`, when it is not the usual 4 ft: how far above its floor its rooms find the walls that bound them. | each `ft`, `in` or `ft-in` |
| `pl::wall_type` | a Type | `thickness`. `layers`, when it is built up: each a `function` (structure, substrate, thermal, membrane, finish), a `material` and a `thickness`, from the exterior in. They add up to the thickness. `footing: true` where the type was made for strip footings (its thickness is their width, and only footings are drawn on it; call 87); left out for a wall's type. `priced_as`, where it is said (call 363): the name of an assembly of the job that goes on what is drawn of the type; each one drawn takes it, Known, sourced "the type <name>: priced as <assembly>"; left out, nothing is said and nothing drawn of it is priced by it. A job saved before has none. | each `ft`, `in` or `ft-in` |
| `pl::floor_edge` | a Floor laid by its walls (call 460) | Which line of its walls it is measured to: `outside face` or `center lines`, with how sure that is and where it came from. Written to a file only where a person said it; not said, it is `pl::floor`'s `by_walls` line. | |
| `pl::joists_span` | a Floor (call 165) | Which way its joists run: `the short way` (square to the floor's longest edge) or `the long way`, with how sure that is and where it came from. Written to a file only where one is said; not said, the short way is taken, Assumed, and every joist figure rests on it. Figures, only where a priced line names the joists ("Floor joists, 2x10 at 16 in": a lumber size and a spacing, by `finish::members_named`): `joists` (EA), `joist_length` (LF), `joist_longest` (ft), `rim_length` (LF). A roof plane, where a line of it or of its roof names the rafters ("Rafters, 2x8 at 24 in"), has `rafters` (EA), `rafter_length` (LF, on the slope) and `rafter_longest` (ft), and the roof the sums. The layout is `building::members::members_across`: a member 1 1/2 in thick, an edge member 3/4 in inside each edge that runs with the members, marks at each multiple of the spacing from the first side, a piece under 6 in left out and said; blocking, hangers and doubled members are not counted. |
| `pl::joists_bear` | a Floor (call 428) | What its joists bear on between their ends: the names of walls and beams of the job, parted by commas, with how sure that is and where it came from. Written to a file only where one is said; not said, each joist is one piece from edge to edge. Each joist is cut where the line of a thing named crosses it (the line taken 6 in past each end; no cut that leaves a piece under 4 ft: that piece joins the shorter of its neighbours, call 431), and each piece is a joist: `joists` counts pieces, `joist_longest` is the longest piece, `joist_length` their sum, to the bearing's line (the lap over a bearing is not in them, and they say so). The count, the sum and the longest are as sure as the least sure of the boundary, the way the joists run, the bearing as said and the line of each thing named; said Unknown, or naming a thing that is not in the job, that no joist crosses, that does not reach the floor (its top over the floor's level, or under it by more than the floor's thickness), that is said not bearing, that comes down or is temporary, they say which and are Assumed at best; they are no surer than the elevations and heights reach rests on (call 434). A thing that does not reach, or is said not bearing, does not cut. The band (`rim_length`) does not turn on the bearing. A thing is named by its path or by what it is called and is held by its path. Refused: a wall of the floor's own level, a thing that does not reach the floor, a wall said not bearing. Nothing is sized. `carries` on a wall a floor names says so (`the joists of floor 1 [floor-…] bear on it, as that floor says`). |
| `pl::floor_type` | a Type | `thickness`, and `layers` from the top down, as a wall type's. `priced_as`, as a wall type's. | each `ft`, `in` or `ft-in` |
| `pl::opening_type` | a Type | `category`: Door, Window or Opening. `width`, `height`. `priced_as`, as a wall type's. `operation`, a Door's type only (call 485): how its doors open, `swing`, `pair`, `sliding`, `pocket`, `bypass`, `bifold` or `overhead`, with its status and source; left out, they swing, and `set` to `swing` leaves it out. Which leaf of a pair is the active one is not kept. | each `ft`, `in` or `ft-in` |
| (not saved) what a wall carries and stands on (call 176) | a Wall | Two figures of a wall, `carries` and `stands on`, worked each time they are asked for from the plan lines of what is drawn on the level above and the level below (`carries::all`, `carries::of`) and **never written to the file**: a job saved before opens and saves the same, and asking changes nothing. **Carries**: each wall of the level above whose line lies over this wall's (its centre line within this wall's thickness, and within 1 degree of its direction) with the length they share; each eave of a roof plane over it the same way and within 2 ft of the wall's top (a rake is not listed); and the joists of the floor above where the wall crosses the floor's inside: "the joists of the floor above cross it", nothing where they run alongside it, and "which way the joists of the floor above run is not said" where `pl::joists_span` is not said. **Stands on**: each wall of the level below under it, each footing of its own level, each beam whose top is within 1 ft of its base, with the shared length, and "nothing found under it for N LF" for the rest ("(no footing)" on the lowest level; on an upper level, the floor alone, said plainly). A wall of the level below marked to demolish is listed and not counted. Each figure is as sure as the worst of the positions it was worked from, and names those that are not Known. Wherever shown it carries "worked from what is drawn above and below this line; it is not an engineer's finding". It sizes nothing. Speaks up in `check` and on the field list for a wall the work opens (to demolish, or cut for a new opening) with something standing on it, answered by a beam under it (not by anything for a wall that is cut, whose header carries it), and for a wall said not bearing with a wall or an eave on it; counts the walls whose bearing is not said with something on them (`carries::unsaid`); asks a header's size for each opening cut in a wall said bearing or not said, and says its drawn depth is a rule of thumb (`carries::headers_asked`, `framing::HEADER_DEPTH_IS`). | |
| `pl::segment_type` | a Type | `category`: Duct, Pipe, Conduit, Cable, or (call 164) Beam, Post or PadFooting. `round` and `width` (the diameter), or `width` and `depth`. `weight_per_foot`, a beam type's only and left out where there is none: what a foot of it weighs, typed (`18 lb/ft`), with how sure it is and where it came from; nothing sizes a beam. | each `ft`, `in` or `ft-in` |
| `pl::wall` | a Wall, under a Storey | `type`: the path of a Type with a `pl::wall_type`. `line`: its location line on the plan, first end to second; its exterior side is to the left of that. `location`, when the line is not its center line: `core-center`, `exterior-finish`, `interior-finish`, `exterior-core`, `interior-core`. `top_level` (the path of the Storey its top is held to) with `top_offset` if any, or `height`: one or the other. `base_offset`, when it does not stand on its level's floor. `room_bounding: false` and `join: false` when it does not bound rooms or join its neighbours. `face`, only where its ends were typed on a face (call 466 point 2): `face` (a value: `outside face` or `inside face`, with how sure and its source) and `side` (`left` or `right`, the side of the center line that face lies on, walking from the first end). When its thickness changes the center line moves and the face stays; a wall without it was typed by its center line. | `line`: `ft` or `in`. The others: `ft`, `in` or `ft-in` |
| `pl::opening` | a Door, Window or Opening, under its Wall | `type`: the path of a Type with a `pl::opening_type` of its kind. `offset`: how far its **center** is along the wall's line from the line's first end. `sill`: how high its bottom is above the wall's base. A Door's alone (call 485): `hinge`, `first` or `second`, the end of the wall's line the jamb its hinges are on is nearer; `swing`, `left` or `right`, the side of that line it opens to, going first end to second. Each is a value with its status and source, written to a file only where one is said; on a Window or an Opening, or on a door whose type's `operation` is not `swing`, either is refused. One made another type and given no price with it is still at the price of what it was: its `type`'s source then begins `in place of "<the type it was>": `, and the source of a price of its own, in $/EA, `the price of "<the type it was>": ` (`Known as the price of ...` where it was Known, and it is Assumed while it says so); both come off when it is put back (contract 538I). | `offset`, `sill`: `ft`, `in` or `ft-in`. `hinge`, `swing`: none |
| (not saved) a door's hand (call 485) | a Door | One row, `hand`, worked from `hinge` and `swing` each time it is asked for (`building::hand`) and **never written to the file**: hardware's hand (LH, RH, LHR, RHR, said from outdoors for a door in an outside wall and from the side it does not open into for any other), the yard's hand (back to the hinges), and the two facts in words. An outside wall is one with outdoors on one side of it where the door is, by the outline its level's walls close. No surer than the less sure of the two; Assumed, with a note, where which side is outdoors is not told. With either fact not said it reads "hand not said", Unknown, and is a question on the verify list with what is priced on the door riding on it, but on a door marked `Existing` or `Demolish` (`pl::work`), which nobody buys: that one's row says it and nothing is asked (485D2). A door whose type does not swing has no hand and is not asked one: its row is `opens` ("a pocket door"), as sure as its type's `operation`. | none |

**An opening with no leaf** (contract 461A2): `pl::class` `Opening`, an opening in a wall with no door or window in it (a
cased opening, a pass-through, an archway). It is held as a door is held, by `pl::opening` under its wall and a type with
`category` Opening, and is cut from the wall's face and framed as a door's or a window's opening is (header, jacks, kings;
a rough sill where its foot is off the floor). It is never counted, scheduled or priced as a door or a window, and no
starter assembly goes on it. It is shown as a "cased opening" where casing is priced on it (a line that is on, in the work,
and names `casing_length` or says casing) and as an "opening" where not. A job with none saves as it always did.
| `pl::floor` | a Floor, under a Storey | `type`: the path of a Type with a `pl::floor_type`. `boundary` on the plan. `offset`, when its top is not at its level's floor level. `by_walls`, only on a floor laid by its walls (call 466 point 3), which is what says it follows them: `line` (a value: `outside face` or `center lines`; Assumed where it was guessed from a word or from its level, Known where its type says slab or a person said it), `laid` (how sure whoever laid it was), `at` (the point it was laid at, where one was given) and `open` (a point in each closed space left open, kept while the space is filled in). The boundary is no surer than `laid`, the line and the walls. A floor without it is by its corners, whatever its source says. | `boundary`: `ft` or `in` |
| `pl::room_line` | a Room line, under a Storey (call 152) | `line`: its two ends on the plan. It bounds the rooms of its level as a wall of no thickness would, and is not built: no figures, no cost line, no assembly, no allowance, no work mark; never counted as a wall; not clash-tested; not written to the BIM file. A room measured to it is no surer than it. | `line`: `ft` or `in` |
| `pl::room` | a Room, under a Storey | `point`: a point inside it. `number`: what the plan calls it. Its boundary is not stored: it is found from the walls. | `point`: `ft` or `in` |
| `pl::segment` | a Duct, Pipe, Conduit or Cable, under a Storey | One straight piece. `type`: the path of a Type with a `pl::segment_type` of its kind. `line`: its two ends on the plan. `offset`: how high it is above its level's floor at the first end; `end_offset` at the second, when it is not level. `justify`, when its heights are those of its `top` or `bottom` and not its center. | `line`: `ft` or `in`. The others: `ft`, `in` or `ft-in` |
| `pl::segment` (beam) | a Beam, under a Storey (call 164) | Held as a run by `pl::segment`: its two ends on the plan, `offset` the height of its **top** above its level's floor (its `justify` is `top`), a type of the category Beam. Refused: too short; its ends one over the other (a beam runs along, and what stands is a post); sloped more than 75 degrees. Figures: `length` (LF), `width`, `depth` (ft), `weight` (LB, only where its type gives a weight per foot), `section_area` (SF) and `volume` (CY) for the BIM file. It joins no fitting and is on no system. |
| `pl::column` | a Post or a Pad footing, under a Storey (call 164) | BIMCraft's `Column`: `type` (a `pl::segment_type` of the category Post or PadFooting), `at` on the plan, `base_offset` above its level's floor (below it, negative), `height` (a pad footing: its thickness). A pad footing is a post laid flat: its top is its base and its thickness. Written to a file only where a job has one. Figures: a post's `height` (LF), `width`, `depth`, `section_area`, `volume`; a pad footing's `width`, `length`, `thickness`, `plan_area` (SF), `form_area` (SF, 2 x (width + length) x thickness) and `volume` (CY). |
| `pl::placed` | Equipment, a Fixture or a Fitting, under a Storey | `what` it is. `at`: the middle of its base on the plan. `offset`: how high that is above its level's floor (an item placed with no height said takes its mounting height, as sure as its row says, where the table of mounting heights has a row for what it is drawn as, else 0 ft; the height is the thing's own from then, and does not move when the table changes). `angle`, when it is turned: degrees counter-clockwise from east. `size`: along its own x, along its own y, tall. | `at`, `size`: `ft` or `in`. `offset`: `ft`, `in` or `ft-in`. `angle`: `deg` |
| `pl::fitting` | a Fitting | `kind`: bend, tee, cross, transition or coupling. `cut`, only when it cut a run (call 484): a list of pairs of paths, `[kept, made]`, the piece that kept the run's path and the piece the cut made, one pair for each run cut. A job saved before has none and is written back the same; a program from before it refuses a job that has one, naming `cut`. A path in it that is no longer in the job is allowed, and is said when the fitting comes off. Refused: a pair of one path, or a blank one. | |
| `pl::connectors` | Equipment, a Fixture or a Fitting | A list. Each: `name`; `kind` (pipe, duct, conduit, power); for a pipe, `domain` (cold, hot, waste, vent, storm, gas); `flow` (in, out) when it is not both; `at`, in the thing's own axes (x along its angle, y to its left, z up from its base); `size`; `facing` (call 211), only where one is said: back, front, left, right, up or down, in the thing's own axes; `of_item` (call 211), only on a connection a thing placed from an item was given: the name of the item's row it was made from (what the thing follows when the item's rows or sizes change; a connection a run or a model made has none). | `at`: `ft` or `in` |
| `pl::system` | a System | `discipline` (Mechanical, Electrical, Plumbing) and `classification`: Supply Air, Return Air, Exhaust Air, Refrigerant, Domestic Cold Water, Domestic Hot Water, Sanitary, Vent, Power, Lighting. | |
| `pl::drawing` | a Drawing, under a Storey | One page of a plan file laid under the tracing (section 5.11). `file`: where the file is, from the folder the job is in. `page`, counted from 1. `bytes` and `checksum`: the file's length and fingerprint when the drawing was made from it. `size`: the page's width and height in its own units (a PDF's points, a picture's dots, a CAD drawing's own unit). `layers_off`, only when some are: the layers of a CAD drawing (DXF) switched off on this sheet, by the file's own names; a job saved before this key was kept reads as it did, and a drawing with every layer on does not write it. `marks`, only when the page of a PDF has marks (call 227): each measured mark as drawn, kept with the sheet, in the page's order: `kind` (length, run of lengths, area, count, note), `label`, `name` (its own name in the file), `points` and `places` on the page (its units, from the lower-left corner), `says` (the figure the mark itself says, in LF, SF or EA: Assumed, never Known, its source naming the mark, the page and the file), `worked` (what its points work out to at the scale it carries) and `unread` (why it is not read); a drawing with none writes as it did. `scale`, when it has one: `from` and `to`, two places on the page, and the `distance` between them. `at`: where the page's lower-left corner is on the plan. | `distance`: `ft`, `in` or `ft-in`; `at`: `ft` or `in` |
| `pl::prior` | a Prior, under the job | An estimate made before, brought in to be set against this one (section 5.12). `lines`: each a `description` and, as far as the estimate gave them, a `quantity`, a `unit`, a `unit_cost`, an `amount`, a `class` and a `code`, as written, and `in_price`, whether that estimate says the line was in its price (none where it does not say). `markups`: its own sheet's overhead, profit, contingency and the like, each written as a line is, and none of its lines (written only where it has one). Nothing of it is in the job's price. | none |
| `pl::bid` | a Bid, under the job | A subcontractor's bid read from the bid request (call 440). `from`; `scope`, one of `{"division": 9}`, `{"system": "<name>"}`, `{"class": "Subcontract"}`; `status` (Submitted, Declined or Awarded); `decided`, named only once it is Awarded or Declined (call 499), the `status` (Known or Assumed) and `source` of that; `carried` (call 538, true or absent): the bid is Awarded and its total stands in the price for our lines its request covered; absent, no figure of the bid is in the price; `total`, in dollars, with its status and source, or no figure where he priced rows and none like for like; `rows`, one for each row of the request: `on` (the thing) and `line`, the request's `quantity` and `unit`, and what he wrote, `amount`, with `unit_price` beside it where he gave one (converted to the request's `unit` where he priced by another measure of the same thing, SF, SY and SQ, LF and FT, EA and each; `said` then keeps his `Unit`, `Unit price` as typed, the unit he typed in the price's own cell included: `10.80/SY`) (a row with neither is one he did not price or his sheet no longer has; an `amount` of 0 is a row at no charge; `excluded`, named only when true, is a row he left out of his bid; `said`, on a row that was on his sheet, what it said in the row's other cells by the request's heading, `Where`, `Scope`, `How sure`, `Note`, `Work`, `Division` and `System` (empty where he emptied one, no entry for a column his sheet does not have); `out`, `struck through`, `hidden` or `in white text`, a row the workbook shows so, which has no price); `own`, named only when there are any, rows of his own, each his `words` and `amount` (under zero for a deduct; one whose words begin Alternate, Alt, or Add or Deduct with a number is an alternate, outside his bid, and the rest are in `total` where he gives no Total of his own (call 542); `(1.20)` in a price cell of a row of the request is a deduct row in that row's words, and the row is not priced); `sums`, named only when there are any (call 499), a sum of his own that is not the sum of his rows, its `words`, its `amount` and what the `rows` it stands under come to (one that agrees is his arithmetic and is not kept); `words`, what stood above his sheet's headings, each `at` (rows from the headings) and `words`; `unread`, named only when there are any, what else of his sheet is neither the request's own nor a cell he was asked to fill, in his words with where it stands, words he struck through part of, a Unit price or Amount column hidden in the workbook (read as it stands), a second total that differs from his Total (both are said, and the bid is taken at the Total), every row with words on any other tab of his workbook (call 454, call 481; rows of a tab or heading for exclusions, qualifications, clarifications or notes are in `excludes` instead), another tab's bid request by its total, and each text box, picture, comment, chart or drawing in the workbook by its kind and tab (call 468); `lump`, named only when true, one Total with nothing written in any row's price cells and no row of his own; `whole`, named only when true, is a bid of one Total for the whole request, as the reading saw it; `includes`, `excludes`, in his words; `by`, who made it out, kept whole (what follows the name is always said, and marks the bid where anything follows the name but a company's ending, Inc., LLC, Co., Corp, Ltd., and Sons: call 499); `dated`, `good_until`, each a date as he wrote it, or not there; `sheet`, the file's name without its folders. One name has one bid on one scope. Nothing of it is in the job's price. `said` and `words` are set against the job as it is each time the bid is listed or shown (call 468), so a change to the job after the bid came in is said as one made before. A bid saved before them has neither: it reads as it was read and is said to have been compared once. An `amount` given to the whole dollar may differ from `unit_price` times `quantity` by no more than $0.50. A price partly struck through refuses the sheet. "LS 260" written as a Unit price is his Amount for the row. Under a heading of his own for the Amount (Total, Extended, Price), his figure for a row is taken where it is not `quantity` times `unit_price`, and both are said. A job with no bid does not name the key. | none |
| `pl::item` | a Type, under the job | A thing that can be placed any number of times. `category`: Equipment, Fixture or Furnishing. `maker`, `model`, `width`, `depth`, `height` and, where it has one, `weight`: each a value with how sure it is and where it came from (read off a maker's sheet it is Assumed and names the sheet's line; from an item library it is as the library says). `sheet`: the maker's sheet it was made from, where it was. `division`, where it is said: which of the sixteen divisions' item it is. `form`, where it is said: what one of it is drawn as, a form by its name or `box`; not said, its name says. `priced_as`, where it is said (call 196): the name of an assembly the job has that goes on the item's kind; each one placed from the item takes that assembly, its line made of the element's material being made of the item, priced from the price list under the item's own name (its `pl::supply`); not said, nothing placed from it is priced, and the estimate says so. A job saved before has none. | A form that is not one the program draws; a size of nothing or less; a category that is none of the three; `priced_as` empty or with a space before or after it |
| `pl::item_connections` | a Type that carries `pl::item` | Where the item connects (call 211): a list, one for each place a pipe, a duct, a conduit or power meets it. Each: `name` (one of its own on the item, whatever the capitals); `kind` (pipe, duct, conduit, power); `carries` (cold, hot, waste, vent, storm, gas), only on a pipe; `flow` (in, out) when it is not both; `across`, `back`, `up`: each a formula in the item's `width`, `depth` and `height` that is a length (`-4 in`, `height - 12 in`; a plain 0 stands without a unit), across from the middle (a plus is to the right looking at the front), back from the back (the side that goes to a wall), up from the foot, the same three a block of a shape is written in and turned into the thing's own axes by the same function; `faces` (back, front, left, right, up, down), left out where nobody says which way it faces (call 214, round 3: a maker's connection point whose placement gives no axis; the key is absent, and a job written before reads and is written back the same; the table's Faces cell is then empty, and a thing placed from the item takes a connection with no `facing`); `place`: Assumed, and `place_from`, where it is from; `size`, where said, a value with how sure it is (Assumed) and where from. Written only on an item that has rows: a job whose items have none is written as it always was, and its schema names no `pl::item_connections`. A thing placed from the item takes each as a connection in `pl::connectors`, Assumed, saying the item and the row. | A row with a name another has, or none; `carries` on anything but a pipe; a place that is Known or Unknown or that does not say where it is from; a figure that is not a length of width, depth and height; a place off the item's box at the item's own sizes; a size of nothing or Known; more than 64 rows; the key on anything but a Type |
| `pl::in_system` | a run, Equipment, a Fixture or a Fitting | The system it belongs to, by the system's path. It has to be a System in the job. | none |
| `pl::measured_on` | anything with an entered value | Only on a thing with a value measured on site (call 462). By the value's name as the screen has it: `value`, what it read as shown; `source`, on whose word; `on`, the day, `2026-12-20`. The day is said of the value only while the value is Known and still reads that way on that word: entered again, the old day is not said. | none |

A file saved before the building model was re-based on BIMCraft's shapes (DECISIONS.md
call 29) does not load: its `pl::route` and `pl::size` are not keys this program knows,
and its walls and openings lack a type. No job had been saved with them but the samples.

### 4.1 A cost line

A line is worked in steps that each stay visible: formula, then quantity, then waste, then
order units.

| Field | Holds | Unit |
|---|---|---|
| `description` | What the line is. No two alike on one element, ignoring capitals and spacing. | |
| `quantity` | The line's formula, as the estimator writes it. | |
| `stretch_out` | Optional. The width of the flat sheet the profile is bent from, as the detail gives it. | `ft`, `in` or `ft-in` |
| `inputs` | Optional. Any other values the formula names, by name: a `spacing`, a number of `sides`; or a measure typed outright (call 159), named `measured` when the quantity was typed as "60 SF": a number with one of `LF`, `SF`, `SQ`, `CY`, `EA`, worked in a formula as a length, an area (a square is 100 SF), a volume (a cubic yard is 27 CF) or a count. | a length, one of `LF` `SF` `SQ` `CY` `EA`, or none for a plain number |
| `waste` | Optional. Percent added to the quantity. | `%` |
| `order` | Optional. `unit`: what is bought, one word (`sheet`, `lb`). `factor`: the conversion. `round_up`: buy whole ones. Typed as `30 SF/sheet` or `1.25 lb/SF`, with `whole` or `exact` after it to say which; unsaid, a package (the divide form) is whole and a weight is exact. | `factor`: `SF/sheet` (divide) or `lb/SF` (multiply) |
| `unit_cost` | The price. Absent on a line made of the element's material or of a named one (`made_of`). | `$/` + the order unit, or the unit the quantity comes out in |
| `class` | Optional. Which row of the recap the line lands in: `Material`, `Labor`, `Fabrication`, `Supervision`, `Subcontract` or `General`. | |
| `off` | Optional, on a Labor line: switched off. It stays on the sheet and is out of every total. | |
| `of_material` | Optional. The line is made of the element's material: it is ordered and priced as that material is, and carries no `order` or `unit_cost` of its own. Its class is Material. | |
| `made_of` | Optional (call 384). The name of the job's material the line is made of: it is ordered and priced as that material is, as a line made of the element's material is, and carries no `order` or `unit_cost` of its own; its waste, quantity and stretch-out are its own. Its class is Material. Never with `of_material`. A price or an `order` set on the line makes them the line's own (it first takes the material's) and clears `made_of`; `made_of` set again drops them (call 385). Absent on a job saved before. | |
| `crew` | Optional (call 464). The trade whose crew does the line, where that is not its division's own. Only on a Labor line in hours. Absent on a job saved before. | |

**The formula.** Names, numbers, `+ - * /` (or `×`, `÷`) and brackets; `min(a, b)` and `max(a, b)`,
the lesser and the greater of two or more figures of one kind (call 198); and a fixed size written
with its unit, `4 in`, `100 mm`, `3 ft`, `20 LF`, `100 SF` (`in`, `ft`, `mm`, `cm`, `m` are lengths, worked in
feet, the conversion written in the worked formula; `LF` a length and `SF` an area as they stand).
`min` and `max` are the lesser and the greater only with a bracket straight after; alone they are
names. A figure with no value (Unknown) leaves `min` and `max` with none, never zero. A name is one of:
the element's measures (`plan_length`, `true_length`, `face_area`, `plan_area`,
`surface_area`, `slope_factor`); a parapet's `height`; `stretch_out`; a name in `inputs`.
`squares` can stand alone as a quantity and cannot be mixed into a formula.

* **Units are carried through it.** Every length is brought to feet, whatever it was
  entered in. Length × length is an area; length ÷ length is a count. The unit the line
  comes out in follows from the formula: a count (EA), a length (LF) or an area (SF).
  Nobody types `/ 12`.
* **A count is whole.** A formula that comes out as a count is rounded up to the next
  whole number, and the worked formula says so; so is a count with waste added. A count
  that comes out below zero is refused before it is rounded, so it is never rounded up to
  nothing, and one above zero but too small to tell from zero (under a billionth) is
  refused as that.
* **A formula is something read on a line.** It holds at most 200 names, numbers, signs
  and brackets. A formula made only of a factor and plain numbers (`slope_factor * 1`) is
  a factor, not a quantity, and is refused.
* **Status is carried through it.** The result is as good as its worst operand. An Unknown
  operand leaves no result at all, never a zero.
* **Stretch-out belongs to the line, not to the material.** The same copper is 12 in at an
  eave and 36 in in a valley. A recipe cannot carry one: a recipe line with a stretch-out
  filled in is refused.

**A condition as a recipe.** A Condition is an element of the job. Applying it to an
element of a kind it is for gives that element the condition's name, its cost code, and a
copy of its lines. The copies are then edited on the element. What the recipe leaves blank
is Unknown on the element until someone enters it. Anything else a recipe states (a number
of sides, a waste, a price) is copied with the recipe's status and source, and `show`
lists it where the recipe is read. Applying the same recipe twice is refused (its lines
would be there twice), and so is applying a recipe to an element that already has another
condition's name: an element is one condition.

How many planes a line names: a hip, valley or pitch break, two; an eave, rake or headwall, one; a
ridge, one or two; a parapet, none.

An entered value is written `{ "value", "unit", "status", "source" }`.
A derived value is written `{ "value", "unit", "status", "formula", "inputs", "note" }`.

## 5. Derived quantities

Derived figures are written to four decimal places.

### 5.1 Areas (RoofPlane, LowSlopeArea)

| Measure | Formula | Inputs |
|---|---|---|
| `plan_area` (SF) | area of the outline on the plan (÷ 144 if it was entered in inches) | outline |
| `slope_factor` | √(1 + (pitch ÷ 12)²) | pitch |
| `surface_area` (SF) | plan_area × slope_factor | outline, pitch |
| `squares` (SQ) | surface_area ÷ 100 | outline, pitch |

### 5.2 Lines

| Measure | On | Formula | Inputs |
|---|---|---|---|
| `plan_length` (LF) | every line | length of the line on the plan (÷ 12 if it was entered in inches) | run |
| `true_length` (LF) | eave, rake, ridge, hip, valley, headwall | √(plan_length² + rise²) | run, and the outline and pitch of each plane named |
| `face_area` (SF) | parapet | plan_length × height, the height in feet: `height` as entered in `ft`, `height ÷ 12` in `in`, `height (feet + inches ÷ 12)` in `ft-in` | run, height |

The formula saved beside each figure is the one that was used, conversion included.
Figures are worked from unrounded inputs and written to four decimals, so multiplying the
rounded figures in the file can differ from the figure shown in its last place. A `true_length` that leans on
anything entered in inches ends "lengths not entered in feet are converted to feet first
(inches ÷ 12)".

The height of a plane above a plan point is its eave height plus pitch ÷ 12 × the point's
distance from the plane's eave line (the line of the outline edge the eave lies along),
measured square to it. A line's rise is the
difference between the heights of its two ends. Its status is the worst among its own
ends and every entered value on each plane it names (outline, eave line, eave height,
pitch).

### 5.3 A line has to fit its planes

`true_length` is Unknown, with a note saying why, when:

* the line names the wrong number of planes for its kind, the same plane twice, a plane
  that is not in the job, or an element that is not a plane;
* a named plane lacks its outline or its pitch;
* the line does not run along the outline of a plane it names: the outline edges within
  0.01 ft of the line are laid along it and have to cover it end to end. What is not
  covered is added up, and the total has to stay within 0.01 ft: a line that crosses a
  notch, or a hundred hairline notches, or cuts across the plane, fails;
* the planes put either end more than 0.01 ft (about 1/8 in) apart in height;
* the line's kind and its slope disagree: an eave, ridge or headwall that is not level on
  its plane, or a rake, hip or valley that is level on a plane with enough pitch to lift
  it more than 0.1 ft over its length;
* another line on one of its planes fails the test just above on that plane. That line
  is evidence the plane's eave is entered on the wrong edge, and a rake can climb under
  both readings of a plane, so every line on that plane loses its length until the eave is
  settled. The test is made on every plane a line names, before the planes are compared
  with each other, and nothing about the line is decided until every plane it names has
  been looked at, so the evidence counts even when the line is refused for something else
  (another plane it names is missing, lacks a pitch, or is not where the line runs), and
  counts against each plane it shows wrong.

Example: steepen one plane of a hip roof while the hips stay where they were traced, and
those hips and the ridge are flagged with both heights. The roof as drawn no longer closes.

### 5.4 Line quantities

Each step is saved with the formula that was worked, its unit and its status.

| Step | Formula as saved | Unit |
|---|---|---|
| `quantity` | The line's formula with each conversion written in: `plan_length × stretch_out ÷ 12`, `plan_length × sides ÷ (spacing ÷ 12), rounded up to a whole number`, `plan_length × (height ÷ 12 + turn_out ÷ 12)` | EA, LF or SF by the formula; a measure standing alone keeps its own |
| `with_waste` | `quantity × (1 + waste ÷ 100)` | the quantity's |
| `order` | `with_waste ÷ factor, rounded up to a whole sheet`, or `with_waste × factor` (from `quantity` when the line has no waste) | the order unit |

Each step is worked from the step before as the file shows it (four decimals), and the
quantity from the element's measures as the file shows them, so a line can be followed by
hand from the page: 20 LF × 19 1/2 in ÷ 12 = 32.5 SF; plus 10 percent, 35.75 SF; at 30 SF
to the sheet, 2 sheets; or at 1.25 lb to the SF, 44.6875 lb. Rounding up allows for the
crumbs binary arithmetic leaves, so 60 SF at 30 to the sheet is 2 sheets, not 3.

A step whose input is Unknown has no number. A formula that comes out below zero has no
number, with the reason.

### 5.5 A roof solved from its footprint

A Roof that carries a `pl::footprint` is solved: each sloping edge moves in at 12 ÷ pitch
for every foot of height, a gable edge stays where it is, and where the moving edges meet
is where the slopes meet (a weighted straight skeleton; `skeleton.rs`, ported from
BIMCraft). That gives one plane to each sloping edge. The planes give the lines, read off
them the way `buildos lines` reads them (DECISIONS.md call 17): eaves, rakes, ridges,
hips, valleys.
Planes and lines are written into the job as elements under the roof, each marked
`pl::solved`, and from there they are ordinary elements: derived, checked, priced and
saved like any other.

* **Solving again keeps what it can, and goes by where things are.** A plane stays with
  the edge its eave lies along: same path, same condition, same cost lines. If a point is
  added to the footprint and the edges after it take new numbers, the plane keeps its
  slope and takes the new number, and the solve says so. An edge moved square to itself
  lies along nothing it did before and keeps its plane by its number. A line is known by
  its kind and the edges of its planes (`hip 1-2`, `ridge 1-3`); a line on one plane also
  says which footprint edge it stands over (`rake 1 at 4`), so a plane's two rakes are
  told apart by where they are. What no longer exists is removed and reported.
* **What is solved is never trusted from the file.** Every roof with a footprint is solved
  again on load. Planes and lines that no longer match the footprint are put right and
  reported, as stale measures are. If the footprint cannot be solved (an edge with no
  pitch), the planes and lines of an earlier solve lose their geometry and show Unknown,
  and the roof shows `not solved` with the reason.
* **A change of pitch is a line.** Where two slopes of different pitch meet and both fall
  the same way, the line between them is a `PitchBreak`. It has a length like any line and
  no rule about being level or climbing.
* **A wall between two planes.** Where two planes share an edge on plan at different
  heights (a gable beside a lower roof), each has an edge of its own there with its own
  line, and the roof carries a note saying so.
* **Only what the solver made is replaced.** Elements under the roof without `pl::solved`
  are left alone.
* **Overhang and height above plate** (call 505). Two values of the footprint, each with its status and source, absent
  where none was said and written only when held. `overhang` is how far past its walls' outside faces the eave line is; a job from before it says it in the outline's source ("overhang 1 ft from ..."), which is still read, and where
  both are there the value is the figure (`building::overhang_of`; what reaches how far is `building::eave_reach`).
  `height_above_plate` is plumb from the top outside edge of the plate to the rafter's top edge; none said reads as 0 ft,
  Assumed (`building::plate_of`). Typing a height above plate moves nothing. Typing an overhang over one that was said moves the
  eave line with it (call 511): each side goes out, or in, by the change, and the eave's height drops, or rises, by the change
  times the pitch, so that the roof's plane stays where it is at the walls: 1 ft to 1 ft 6 in at 6:12 takes an eave of 9 ft to
  8 ft 9 in. Where none was said before, the eave line stays and it says so. Refused where the sides rise at more than one
  pitch, one eave height not being able to drop by each, and where a side would close up.
* **Where a roof meets its walls** (`building::eaves_off`): where its plane, at a wall's outside face, stands at the wall's
  top plus the height above plate, within a tape's 1/4 in. The eave's edge is lower than that by the overhang times the
  pitch of its side: at 6:12 and 1 ft out, 9 ft walls are met by an eave at 8 ft 6 in. 5.15 has the sentence.
* **Status.** A solved plane's outline takes the worst status among the footprint's
  points and every edge's rise; its pitch takes its own edge's; its eave height the
  footprint's.
* **Coordinates** are written to a millionth of a foot.
* **Refused:** a footprint on anything but a Roof; an outline that is not a simple loop;
  a number of rises other than the number of points; an edge under 0.02 ft long (about
  1/4 in); a point more than nothing and up to 0.01 ft off the straight line between its
  neighbours (it would get a hip of its own); a pitch under 0.01 or above 240 in 12; every
  edge a gable; gables that fence in part of the roof; a slope that closes round a hole
  (courtyards) or comes back to touch itself at a point (not solved yet); a move of an
  edge that would take it past the other side of the footprint.
* **Edits** (`set <roof> edge:<n>`, `set <roof> move:<n>`, `set <roof> eave_height`, and
  the 3D window): the footprint is changed and the roof solved again; if the changed
  footprint is refused or cannot be solved, the job is put back exactly as it was.

### 5.6 The rest of the building

Worked out in `building.rs`, under the same three rules as the roof (section 5). The
shapes are BIMCraft's, ported (`building/model.rs` and beside it; `PORTMAP.md`).

**Types.** A Type is an element directly under the job. It carries one of the four type
components, and a wall, floor, door, window or run names its type by path. A size is
entered once. A type that is not known, or is not in the job, leaves what depends on it
with no figure and the reason; nothing falls back to a number.

**Heights.** A wall's base is its level's elevation plus its `base_offset`. Its top is its
`top_level`'s elevation plus its `top_offset`, or its base plus its `height`. A run's and
a placed thing's heights are above the level they are under.

| Kind | Quantity | How |
|---|---|---|
| Wall | `plan_length` LF | length of its line on the plan |
| Wall | `height` ft | its `height`, or from its base up to its top level. Refused when the top is not above the base, or an elevation it needs is not known. |
| Wall | `face_area` SF | `plan_length × height`: one face, with nothing taken out |
| Wall | `opening_area` SF | the `opening_area` of each door and window under it, added up. A wall with none has 0, and that zero is Known. It is as sure as the openings' sizes; where each one is does not come into it. |
| Wall | `net_area` SF | `face_area − opening_area`. Refused, with the reason, when an opening starts before the wall does, runs past its end, stands taller than it, or lies over another, when an opening has no area, or when where an opening is in the wall is not known. It is as sure as where each opening is as well as its size. The gross face still stands. |
| Wall | `outside_length`, `inside_length` LF; `outside_area`, `inside_area`, `outside_net_area`, `inside_net_area`, `both_faces_net_area` SF; `outside_net_length` LF | the wall measured on its faces (call 464): the outside face to the outside corner, each inside face to the inside corner less the thickness of a wall that comes into it; a wall that butts the outside face from out of doors takes nothing from it, so it reads the same between its own two ends; an opening comes off the face it is in. Which side is out of doors is by what the level's walls enclose; on a wall that encloses nothing it is the side its `face` says, else the side away from the turn its chain of walls makes (what the chain and a line joining its free ends close is indoors: call 515), else, for one wall or a run that does not turn, the left of the way it was drawn; it is Assumed, and the figure says which (call 483 point 4). A line or an assembly put on an outside wall from call 511 on names the outside figures (`outside_length` for `plan_length`, `outside_area` for `face_area`, `outside_net_area` for `net_area`, `outside_net_length` for `net_length`), with three that go on as written: a line of Division 3, whose concrete, forms and bars are taken on the wall's center line (call 521: the outside dimensions count each corner twice; a line typed and then put in Division 3 goes back to what was typed); an assembly that prices both faces, which is a partition's, and a line typed on a wall that is an outside one by the direction it was drawn only (one wall, or a run that does not turn), which may be a partition once the walls round it close. A line a saved job holds keeps the figure it names. The all-in rate shown for an outside wall is over `outside_net_area` (`building::outside_rate`); the `detail_rate` saved in its `pl::priced` stays over `net_area`, so a job from before is written back as it was. |
| Wall | `net_length` LF | `plan_length` less the widths of the doors, and of the windows whose sill is at the wall's floor (call 175): the length of wall that has a face to the floor, which a wainscot or a base is bought by. Given only where a cost line of the wall names it (as the frame's figures are), so a wall that prices nothing on it has no new figure and its saved job is as it was. Refused, with the reason, where an opening has no size or does not fit, and as sure as the wall's line and its openings. |
| Wall | `gable_area` SF | what a wall under a rake, or under the high edge of a shed roof, rises to the roof above its top: taken to the corners of the wall's outside face (call 483 point 4). Given only where a line of the wall names it. |
| Wall | `outside_corners` EA | how many of its two ends are outside corners of the ring of walls it is in, a corner that points out of the house (call 185): a corner is where two walls of one level end at one point (within half their thicknesses added, and 0.05 ft); the ring is followed round wall to wall, and a corner is outside where it turns the way the ring goes round. A straight join (within 1 degree), a tee and a free end are no corner. Where the walls do not close round it by their ends they are read parted where one ends on another's side or crosses it (call 542): a wall run on past a corner takes that corner off the two walls at it and no other. A ring still not closed, or three walls ending at one point, leaves it with no figure and the reason; a ring wholly inside another (a closet) points out of that closet and has none. A corner is counted on both its walls. As sure as the lines of the walls in its ring. Given only where a cost line of the wall names it (as `net_length` is). |
| Wall | `corner_board_length` LF | a board up each outside corner, one on each wall's face (call 185), each as tall as the wall is at that corner: the wall's `height` where an eave is over it or it has no roof; the height of its top line at that end where it rises to the roof under a rake or a shed roof's high edge (call 204). Refused, saying why, where the roof over it cannot be worked. As sure as what it rests on: a board under an Assumed roof is Assumed. Given with `outside_corners`. |
| Wall | `corner_board_length_above_<entry>` LF | for each outside corner, that corner's board less the height the line enters under the name `<entry>` (a wainscot the board stands on), never less than nothing, added up (call 194). The pieces laid for a line priced by it start at the entered height. |
| Door, Window, Opening | `width`, `height` ft | its type's |
| Door, Window, Opening | `opening_area` SF | `width × height` |
| Door, Window, Opening | `casing_length` LF | a window's: `2 × (width + height)`, its head, two legs and the sill's apron; a door's: `width + 2 × height`, its head and two legs (call 185). An opening with no leaf is a door's where its sill is at the floor and a window's where it is off it, and is refused where its sill is not known (contract 461A2). Given only where a cost line of it names it. |
| Eave, Rake | `overhang` ft | how far the roof's edge lies outside the outside face of the wall under it, on the plan (call 185): the edge's distance from the wall's line, less the distance from that line to the wall's face on the edge's side. The wall under an edge is found as a roof is found over a wall (call 180, A2: along the edge within the wall's thickness, or outside its outside face by no more than the roof's reach, 4 ft or the overhang its outline says it was drawn with where that is more (call 499), with no other wall between); of several, the one sharing most of the edge's length, then the highest. As sure as the edge and the wall's line and thickness. No figure, with the reason, where no wall is found under the edge or the edge lies inside the wall's outside face. Given only where a cost line of the eave or rake names it. |
| Floor | `plan_area` SF | area of its boundary on the plan |
| Room | `floor_area` SF | the floor inside the faces of the walls round its point, less any island of walls standing in it |
| Room | `gross_area` SF | the same to those walls' center lines |
| Room | `perimeter` LF | the distance round the room at the faces of its walls, an island's faces included |
| Duct, Pipe, Conduit, Cable | `true_length` LF | the length of its line on the plan when it is level; through its rise, `√(plan² + rise²)`, when its two ends are at different heights. A riser is its rise. |
| Duct | `surface_area` SF | `true_length ×` the distance round it: `π × diameter`, or `2 × (width + depth)`, its type's. Refused when its type or its size is not known. |

**What the saved job gains (call 185).** Nothing for a job saved before, and nothing for any job in which no cost line names `overhang`, `outside_corners`, `corner_board_length` or `casing_length`: each of the four is held in the element's `pl::measure` only on an element that has such a line, so a job saved before opens with no figure reported stale and saves the same bytes. A job with such a line has the figure under its `pl::measure`, in the form of any other figure (`value`, `unit`, `status`, `formula`, `inputs`, and a `note` where it is not worked); no new key and no new component. A rake was already an element of its own (`rake`, a line on one plane, with a `plan_length` and a `true_length`), made as an eave is when a roof is solved, so no job gains a rake.

**Rooms.** A level's rooms are found among the walls that bound rooms and stand at the
level's computation height (4 ft above its floor unless the level says otherwise),
whatever level those walls are under. A room is the smallest loop round its point. Where
walls meet they are joined as BIMCraft joins them: end to end at any angle, or one ending
on another; their center lines run on to meet, so a room closes whatever line of a wall
was drawn. A room has no figure, and says why, when no loop closes round its point, when
its point is inside a wall, or when a room added before it has the space. A wall under
the room's own level that cannot be placed (no height, no type, no thickness) leaves
every room of that level with no figure: whether it closes a room off is not known. One
under another level makes the figure Assumed, and the figure's note says what is assumed.
A figure is no surer than the walls it is measured to, and names them. A bounding wall is
joined to every wall it meets, bounding or not: a partition that ends on a low wall stops
at that wall's face. A Wall element with nothing entered on it counts as a wall that
cannot be placed. Where a wall's base or top rests on anything less than Known, each room
of the level is worked out again with that wall gone and with it standing full height,
and a room that comes out differently either way is no surer than that wall's heights and
says which wall. A room whose point is inside a wall has no figure at all.

**Runs and fittings.** A run of duct or pipe that turns corners is one element for each
straight piece and a Fitting at each corner. Length is measured through fittings, center
to center. A run with no size keeps its length. It has no surface, and on a takeoff it is
on a line of its own, "size unknown". It is never left out and never given a size.

**The network** (`building::network::network`, ported from BIMCraft's `network.rs`) is
worked out when asked and never stored. The ends of runs and the connectors of placed
things that are within 0.01 ft of each other are one node; only points of one kind of run
join. An end on another run's length is a node that splits that run without splitting
the element. A fitting's connectors are joined through it; a fixture's and equipment's are
not. It gives the nodes, the edges, the groups of what is joined, the open ends, and
warnings: two systems in one network, two pipe domains in one, a run met along its length
with no fitting, and, where a drain drops, a pipe leaving the drop narrower than one
coming down to it (a drain that narrows on the level is not looked for). It never refuses a job. What cannot be
placed is listed in `left_out` with why.

`building::takeoff` gives each system's runs by kind and size, with the length of each
line as a sum that says what it could not include (a sum over nothing has no figure; it
is not a Known zero); its fittings counted by kind and by what each is said to be; its
equipment and fixtures counted by what each is said to be; and how it is `joined`: how
many separate networks its runs fall into, each open end by name and place, each place a
run meets another along its length with no fitting, and the other warnings, each said on
the systems of the runs it is about. Runs are grouped by their size as a size, said in
inches, whatever unit each was entered in, and listed smallest first with "size unknown"
last. A line is no surer than that its runs are on the system: an Assumed membership
makes the line Assumed. After the systems come two groups, each only when it has
something in it: "On no system" (no `pl::in_system` at all, which is Known) and "System
not known" (a `pl::in_system` that is Unknown), flagged Unknown. Nothing is off the
takeoff for want of a system. A level has to be directly under the job, and each wall,
floor and room counts on its nearest level only. `building::storey_totals` gives each
level's walls, floors and rooms.
`building::placements` gives every element's shape in feet, in space, for a window to
draw, and beside it the list of elements that have no shape and why. A window has to say
the second list: an element that cannot be drawn does not just go missing. A door or
window that cannot be cut in its wall (it has no size, it runs past the wall's end, it
stands taller than the wall) is on that list too.

Not modelled yet: curved walls; openings in a floor; a wall's top following a roof;
room heights and volumes; families; structure; stairs; sizing and code checks. (Clashes
are section 5.10.)
PROPOSALS.md has each.

**One wall, one length and one area** (call 505; `building::wall_read`). Wherever a wall is read as a wall (the takeoff's rows and
their totals, its tag on the model, its panel, alternates side by side) an outside wall is its outside face, corner to corner
(`outside_length`, `outside_area`, `outside_net_area`), and a partition is its length and one face (`plan_length`, `face_area`,
`net_area`), and the row says which. An outside wall has one whole side out of doors and none of the other; one out of doors
along part of a side is read as a partition is. `plan_length`, `face_area` and `net_area` stay on every wall for what is framed
between corners, and a line's formula still reads them: both say "on its center line" where they are shown.

**A room's clear size** (`building::clear_sizes`) is its width (the side nearer left to right on the plan) and depth between its walls'
faces, where its outline is a rectangle to a tape's 1/4 in and nothing stands free in it; any other room has none and says so. It
is as sure as the floor area, is worked out each time it is asked for, and is not in the saved job.

### 5.7 Money

Every amount of money is worked out in the world crate (`lines.rs`, `view.rs`) and is
written to the cent. A total is the sum of the amounts as they are shown. Half a cent
rounds up, as on paper. An amount above zero and under half a cent, or over $10 trillion,
is refused. Nothing is $0.00 unless it comes to nothing: a line with no price, no
quantity or no class has no figure and is named by every total that leaves it out; a
line whose quantity is 0 comes to $0.00 and says that is why.

**A line's extension** is what it is priced in (its order quantity, else its quantity
with waste, else its quantity) times its unit cost. It is as sure as the worst of: the
quantity, the price, the order factor, the waste, and whether the element is the
condition its lines came from (an Assumed condition makes assumed money; a condition
that is not known leaves no figure).

**How sure a line is, wherever it is printed** (call 482, `sure::line_sure`, and nothing else decides it): the
worst of its quantity's, its price's and its thing's. A thing is the worst of where it is and what size it is; a
door's, a window's and an opening's size is its type's. The estimate, its CSV and workbook, the lenses and the pages
read this one rule. A sheet that shows no price of ours (the supplier's, the bid request) is told the worst of the
quantity's and the thing's. A total takes the worst of what is in it, and is Assumed at worst while it has a figure.
The dollars a total says rest on something assumed are those of its marked lines. The mark is
worked out each time and is not in the job file; it moves no dollar and no quantity.
A line whose quantity is 0 comes to nothing whatever its price: it waits for none, is not among the lines left out for
want of one, and the recap counts such lines once ("4 lines with a quantity of 0").
A bid kept in the job is not made unlike by a mark or by what is to verify: those are the program's own words on a
request, and change with the job. A word of the sub's own in either cell is, and so are his rows, quantities and units.
Where the job is less sure of a row now than his sheet says, that is one line under the bid.

**An allowance** is a rate on the one figure a thing of its kind is bought by: a roof's
or a roof plane's surface area, a wall's net area, a floor's area, a room's floor area, the length
of a parapet, a roof line or a run; on a thing placed (a fixture, a furnishing, a piece
of equipment) it is dollars each, `$/EA` (call 480). **An element's detail** is its lines' extensions
added up, when every one of them has a figure, and none otherwise; lines switched off
are not in it. The detail over the same figure is the rate it rolls up to, and the
difference from the allowance is given in dollars and as a percentage of the allowance.
An allowance is its element's price until the estimator says its lines carry it (call
462, which changed call 452): the allowance is in the job cost, the element's lines are
shown with what each comes to and are in no total, and the estimate names the element,
the allowance, how many lines are still to price, how many have no cost type, what is
priced so far and the difference. No line added, priced, switched or removed changes
which carries. **On a room** the allowance stands in for the lines worked from the room's own
size (`floor_area`, `gross_area`, `perimeter`, `wall_area`, `wall_run`, `base_run`), and a
line with a quantity of its own (one set of cabinets, a count, a typed length, `receptacles`)
is in the price beside it, whichever carries the room; the difference is of the lines under
the allowance, which `pl::priced` holds as `under_allowance` where they are not all of them
(call 539; the rule is `lines::under_allowance`). `set <thing> carry lines` is refused while a line that is on would be in
no total (no figure, or no cost type), and names it; `carry allowance` goes back;
`allowance off` takes the allowance off. Carried by its lines, the element is named with
its allowance and the difference, and a line added after with no price is left out of the
job cost by name, as any line is. The rule is `view::PricedElement::allowance_stands`,
and nothing else decides it. An allowance is for new work: on an element existing to
remain or to demolish (a roof's planes and edges are what their roof is) one that stands is
in no total, nor are the lines under it, and it is named with its dollars among what is
left out (`allowance_in_the_price`, `Estimate::allowances_out`; call 480).
A roof's allowance stands for the whole roof, its edges with it; a roof's line buys the
planes where it is worked from the roof's area, and the edges of a kind where it is worked
from their length, and what neither buys is still said to be unpriced (call 462). What is
in the price twice is said and nothing is taken off: a roof and what is on it, a room at an
allowance over a floor at one. Lines worked from the same length or area in different words
are named and left to the estimator (`Pricing::counted_twice_said`, `view/twice.rs`). So
are the same work on a floor and on a room over it, an allowance on either beside whatever
the other is priced at, and a plane's allowance beside any other line of its roof, each "if
they are the same work" (call 480). It is said in the reply of the step that makes it, on
the estimate, the price, the CSV, the workbook and the project manager's sheet, and to the
builder, not on the page, when an owner's page is written. A second roof on one outline at
one eave height is refused; two that were in a job already are read as they are.
`view::pricing` adds these up for the job: each total says how much of itself rests on
something assumed and names what it leaves out, and the like-for-like comparison is over
the elements that have both figures and no others.

**Classes.** A line with a class lands in that row of the recap and in no other. In-house
work (Labor, Fabrication, Supervision) is a line in hours: its order unit is `hr`, its
order factor is the production rate (`25 SF/hr`, or `0.25 hr/LF`) and its unit cost is
dollars an hour. No other line is in hours, and a Subcontract line is refused a
production rate. The estimate sheet has three money columns: Material; Labor (with
Fabrication and Supervision); General (Subcontract and General conditions). General
conditions are cost lines on the job element itself.

**A crew's rate** (call 464) prices the Labor lines of its trade. A line's trade is the one it names (`crew`), else its
division's; Fabrication and Supervision are not a crew's. A Labor line with no price of its own is worked at its crew's
rate, as Assumed or Known as that rate is, and says whose it is; a price on the line stands over it, and says so; where
neither has a figure the line has none. The production rates the starter brings are by one worker's hour (the guides'
man-hours turned over), so a crew's rate is an hour of one worker, not of the crew. `import prices` takes a row by the hour
that names a trade as that crew's rate; one that names no trade is refused, as a material is not bought by the hour. The
table is written out and brought back by itself (`export crew-rates`, `import crew-rates`: Trade, Rate, How sure, Where
from, a row for each of the sixteen divisions' trades and for every other the job holds) and as the tab `Crew rates` of the
database workbook, after Prices, where the job has a rate or a line that names a trade. In a table of assemblies a line's
trade is said beside its cost type: `Labor, Painter`.

**Mounting heights** (contract 493H) are where a thing hangs that is placed with no height said: a row for what it is
drawn as, "top 6 ft up" or "center 1 ft 6 in up". The job's own rows are read first (`pl::mounting`), then the starter's. The
table is the last tab, `Mounting heights`, of every database workbook (Drawn as, Hangs, How sure, Where from), and is changed
by bringing that tab back; a row set back to the starter's is no longer the job's own.

**A material** is an element. A line made of its element's material takes the material's
order factor and price, and is extended again at each supplier's quote. Naming another
material on the element reprices those lines and no others. A material the job does not
have, or one priced in a unit the line does not come out in, leaves the line with no
figure and the reason.

**The recap** (`view::estimate`): each class's total and, for in-house work, its hours;
the job cost, their sum; overhead, a percentage of the job cost; profit, a percentage of
the job cost and the overhead together; the price, the three added. With overhead or
profit not entered there is no price. A supplier's total is over the lines it has quoted
and names the rest.

### 5.8 Drawing and editing

`editing.rs` holds the verbs a window or a command line uses to build a job without
editing its file: `level`, `wall_type`, `opening_type`, `segment_type`, `system`,
`walls`, `opening`, `room`, `runs`, `place`, `move_by` and `remove`. The command line has
one command for each (`buildos new`, `level`, `type`, `system`, `wall`, `door`,
`window`, `room`, `run`, `place`, `move`, `remove`), and the window's tools call the same
verbs (`crates/app/src/tools.rs`). The rules, each ported from BIMCraft's `commands.rs`
(PORTMAP.md has the lines):

* **Every value a verb writes has a status and a source**, given by whoever calls it.
  The command line refuses a verb without `--status` and `--source`. The window writes
  Assumed, "set in the 3D view; not yet confirmed against a drawing".
* **Nothing is given a value nobody entered.** A wall has no default height, an opening
  no default sill or place, a run no default height above the floor.
* **A verb is all of its change or none of it.** Three walls of which the second cannot
  be drawn leave the job as it was.
* **A wall is one element for each pair of points**; `--closed` joins the last to the
  first. **An opening is placed by its center along its wall**, from a distance or from
  a point on the plan; a point past either end of the wall is refused.
* **A wall moved takes its doors and windows; a wall removed takes them too.** What is
  moved is no surer than the move. An element with elements under it is not removed.
* **A wall moved takes with it the ends of the walls that meet it** (call 170), unless
  moved alone (`move --alone`): an end at one of its ends goes with that end; an end on
  it, between its ends, goes by the part of the move square to it; an end of it that
  butts into a wall that stays slides along that wall to where the new line meets it
  (pushed along its own length with both ends held, it does not move and is refused);
  doors and windows keep their place in the house, and a move that would leave one
  outside its wall is refused, naming it. Each wall changed is no surer than the move
  and says it was moved; the reply says which followed and by how much, what stands
  against the wall and was not moved, and which walls marked existing were moved. A
  footing, a run or a thing set in place is moved as it always was. No saved job changes.
* **A room is a point**; its boundary is found from the walls round it (section 5.6).

`editing/history.rs` (ported from BIMCraft's `engine.rs`) keeps the job's saved text
before each step, up to 200 steps, so a step back is the job exactly as it was. The
history is the window's, for the time it is open; it is not saved in the job.

`editing/snap.rs` (ported from BIMCraft's `snap.rs`) finds where a pointer on the plan
means: within reach, the nearest of an end, a crossing or a middle (the end when two are
as near); else the foot of the perpendicular from the last point onto a line near the
pointer; else a guide through the last point every 15 degrees, when the pointer is within
4 degrees of one; else the nearest point on a wall's line; else the nearest inch.

Not there: a verb for a floor; arcs; a run that changes height along its length; moving
one end of a wall; moving or removing several things at once.

### 5.9 Fittings and connections

`editing/join.rs` (DECISIONS.md call 39). Three verbs, each all of its change or none:

* **`fitting`** (`buildos fitting <file> <level> --at "x,y"`): a fitting where runs'
  ends meet. Its kind is worked out from what meets: two ends at an angle, a bend; two
  in line of one size, a coupling; two in line of two sizes, a transition; three, a tee;
  four, a cross. A run that passes through the point is cut there first. The fitting has
  a connector for each run, takes the runs' system, and is as sure as the least sure of
  them, and no surer than its level's floor height. Its box is the size of its largest
  run and is turned to lie along the first run it joins. The cut a fitting makes moves no
  run (call 472 point 7): each piece keeps, for its line, the status and the source the run
  had, and what is Assumed is the fitting. (A `split` asked for is no surer than whoever
  asked.) The fitting records what it cut (`pl::fitting` `cut`, call 484), and a run cut
  again keeps the record on the piece that holds the end. A cut piece's length is no surer
  than the fitting's place, and says "cut at <the fitting>"; the list to verify asks it
  once, under the fitting. **Taking the fitting off** (`remove`) joins each pair: the kept
  piece takes the made piece's far end, with the run's status and source, and the made
  piece goes. A pair is left as two pieces, and said why, where they no longer meet end to
  end in line, are no longer one size, type and system, carry different cost lines (or a
  typed quantity, which a cut would have refused), are no longer priced or marked the
  same, or one is gone. A tee or cross with no record says the job does not say the pieces
  were one run. Refused: one end, five or more,
  two ends that leave the joint the same way (they lie one over the other), runs of two
  systems, a fixture's connector at the joint, cable, a joint that already has its
  fitting, a kind asked for that is not the kind the joint takes. `--all` does every joint that has none and lists what it
  passed over; it does not put a coupling between two runs of one size in line.
* **`split`** (`buildos split <file> <run> --at "x,y"`): a run cut in two at a point on
  its line. The first piece keeps the path; the second is new and carries what the first
  carries; a run somebody named keeps its name on the second piece ("<name>, cut at
  <number>"). A run that climbs is as high at the cut as its line is there. Refused: a
  point off the run or at its end, an upright run, a run with a cost line whose quantity
  names no measure (a typed number, however it is written: `4`, `2 * 2`).
* **`connect`** (`buildos connect <file> <thing> <run>`): a fixture or a piece of
  equipment given a connector where the run's end is, in the thing's own axes, of the
  run's kind and size. Refused: a run neither of whose ends is in the thing's box, both
  of whose ends are, a thing with no size, a connector already there, a thing on a
  system a run of that kind does not go on (a duct to a lavatory on the cold water).

After these the takeoff's "joined" line (section 5.6) says how many networks a system
is in, how many ends are open, and where a run still meets another with no fitting.

### 5.10 Clashes

`building/clash.rs` (DECISIONS.md call 40); `buildos clashes <file> [--clearance "2 in"]`;
the sheet's Clashes tab. Worked out from the job each time and never stored.

* **What is tested** is every element `building::placements` gives a shape: a wall as
  its face less every hole in it (`geom::face_less_holes`: what one opening cuts,
  another over it does not fill), a floor as its outline cut into slabs,
  a run as a cylinder or a box, a fixture, equipment and a fitting as boxes.
* **In the same space** (a hard clash): two solids in each other by more than the fit
  tolerance, 0.01 ft. Reported with how far one would have to move to clear the other,
  where that can be worked out, and where.
* **Through a wall or a floor**: a run or a fitting in a wall or a floor. Listed apart,
  with no depth: a hole to cut.
* **Across a floor's joists** (call 462, E): a run in a floor whose lines name its joists,
  crossing them, goes through each: a hole in each, counted. The joists are those the
  count and the drawing lay (`frames::floor_joists`), hung from the floor's top; the way
  they run not said, the short way is taken, Assumed. The hole is said against the
  residential code's limits for a sawn joist (IRC R502.8.1). A run along them is laid in
  the floor, no hole, and says so where it lies on a joist.
* **In a door's way** (call 462, E): a fixture, equipment or a furnishing in a door's
  opening, or in front of it within the door's own width of the wall's face, on either
  side (no hand is held, call 118), floor to head. Listed apart; as sure as the thing
  and the door's wall.
* **Set against** (call 175): not a clash on any sheet, and no question to verify.
* **Closer than a clearance** (a clearance clash): only when one is asked for, up to
  10 ft. Reported with how far apart.
* **Never tested:** walls and floors against each other, wall against wall, floor
  against floor; what fills a door or a window; the roof's planes.
* **A built-in appliance in the cabinet that houses it is not a clash** (contract 490D1b): a wall oven in its oven cabinet, a sink
  or a cooktop in the top of a base cabinet (`forms::housed_in`; a base of drawers houses no sink). The two are not tested against
  each other, and each is tested against everything else.
* **A joint is not a clash, and what is joined is still tested away from its joint**
  (call 44). Where two runs meet, or a run meets its fitting or the thing it is
  connected to, each run is left out for a little way either side of the joint: between
  two runs, the sum of their half-widths over the sine of the angle they meet at (for
  anything under fifteen degrees, what fifteen degrees gives); into a fixture, equipment
  or a fitting, as deep as the joint is in it plus the run's half-width. What is left of the
  two is tested like anything else. A stub shorter than that is not seen.
* **Not tested, and listed with why:** anything with no shape.
* **A clash takes the worse status of its two shapes.** A shape is no surer than the
  floor height of its level; a wall is also no surer than its base offset, and is
  Assumed at best while it has an opening that could not be cut in it.
* **How deep.** Two round runs side by side, one in the other, or crossing well inside
  both lengths: the sum of their radii less the distance between their center lines.
  Against a wall or a floor, which is several solids: the least way out that clears
  every piece, straight out through the face among them. Otherwise the library's
  measure between the two solids.
* **Where.** The middle of where the boxes round the two things overlap, if that place
  is inside both; otherwise a place the measure of depth found in both.

The solid geometry is `parry3d-f64`'s. Its measure of how deep two solids are in each
other answers zero when one is dead center in the other, so the yes or no is its
overlap test and the depth is asked for separately (call 40).

### 5.11 Plans under the tracing

`plans.rs` in the world crate, `crates/plans` (DECISIONS.md call 43); `buildos drawing`,
`calibrate`, `lineup`, `drawings`, and `--on <drawing>` on the drawing verbs; in the
window, the left panel's Drawings to trace.

* **A Drawing is one page of a plan file**, an element under the level it is a plan of.
  The file stays where it is, beside the job; the job keeps its path, its length and a
  fingerprint, and says so when the file is no longer the one the drawing was made from.
  The picture is never in the job.
* **A plan file is a PDF, a PNG or a JPEG.** A page is read to a picture no more than
  4,096 dots on its long side (a bigger picture is shown smaller and keeps its own size
  in dots) and, for a PDF, to the straight lines drawn on it: strokes, and the edges of
  filled shapes. What the page could not give is listed: curves (known by their ends
  only), words (drawn, not read), pictures inside the page, a scan or a picture (nothing
  to snap to), lines under a point long, lines in white, dashed lines (kept whole),
  lines cut or hidden by a mask, a mask that is not a square, lines wholly under a
  white square filled over them (not kept), a white shape over lines that is not a
  square (the lines kept), lines drawn off the page (not kept) or running off it (cut
  at its edge), a file that does not end as a PDF does. A page with no size of its own and a file with no pages are refused.
* **A CAD drawing (DXF) is a plan file too** (call 221; `crates/plans/src/dxf.rs`, written
  from Autodesk's published DXF reference; no crate is linked for it). Its page is what is
  drawn, from the lower-left corner of the drawing's extents, in the drawing's own unit.
  LINE, LWPOLYLINE, POLYLINE (flat), ARC, CIRCLE, ELLIPSE and SPLINE come in as straight
  lines (a curve as short straight pieces turning 10 degrees at most, so none leaves its
  curve by more than 0.4 per cent of its radius, and the count is said); TEXT, MTEXT and
  ATTRIB as words; INSERT with its BLOCK, scaled, turned and in rows and columns (a block's
  layer 0 takes the insert's layer); a DIMENSION as its figure only (its lines and arrows
  are not brought in, and say so). A drawing facing down mirrors x; a drawing on any other
  tilted plane, on a sheet layout (paper space), a hatch, a picture, a 3D solid and every
  other kind this program does not draw are counted by kind and not brought in. Both forms
  of the file are read, the text form and the binary form from AutoCAD R14 on.
* **A CAD drawing says its own unit** ($INSUNITS, Autodesk's table: inches, feet,
  millimeters, centimeters, meters, yards and their survey forms and the rest), and the
  sheet is then at true size with its scale Assumed and sourced to the file's own unit. A
  drawing that says none has none: nothing is guessed, and one dimension gives it. Each
  layer is a switch (`layers_off`); the file's own frozen and off layers come in off. The
  walls finder reads the layers that are on.
* **The plan of a level goes out as a CAD drawing** (`buildos export dxf`): inches at
  true size, R12 form (LINE, ARC, CIRCLE, TEXT) that every CAD program reads. Layers, with
  where each name comes from: A-WALL, A-DOOR, A-GLAZ, A-AREA-IDEN, A-FURN, P-FIXT and
  M-HVAC are the AIA CAD Layer Guidelines' (National CAD Standard); E-POWR is the nearest
  published name for conduit and cable; EQUIPMENT and PIPES are plain names (no published
  name was found), and the reply says so. Walls are their drawn faces, joined, cut at
  doors and windows; things are outlines with their names; a run is its centerline. What
  is not written (a wall marked to demolish, a riser, a floor, a roof, a footing, a beam,
  a post) is said.
* **A DWG, a Revit file and a SketchUp file are refused by name**, known by how they begin
  or by their name, with what to save them as.
* **Its scale is one dimension**: two places on the page, both on it and at least one
  unit of it apart, and the distance between them. A place on the page is then a place
  on the plan: `at` plus the page place times the feet to a unit. Lining up moves `at`
  so a place on the page is a place on the plan, and the drawing keeps the two places
  (`lined_up`).
* **A scale set again, or a second line-up, moves nothing that was traced** (calls 46
  and 50). What was traced before is what the verb gives back, is kept on the drawing
  (`earlier`: the scale and the corner the sheet had, and the paths), and is said by
  `drawings`, by a flagged row among the drawing's own values, by `takeoff` and in the
  window, until each thing is gone or the drawing is back at that scale and in that
  place. A drawing that was lined up stays lined up when its scale changes: its corner
  moves so the place it was lined up by does not.
* **Nothing is traced over a drawing with no scale.** In the window, a level with such
  a drawing under it draws nothing until the scale is set.
* **A drawing is traced over on its own level.** In the window what is drawn takes its
  source from the drawing the pick is on; off every sheet it is drawn in the window.
* **What is traced is Assumed** and its source is `traced from <name> (<file>, page
  <n>)`, the file by its name and never by its folder: only the job itself keeps where the
  file lies, a party's copy does not, and a source saved before call 538 is said without
  the folder wherever it is read (`plans::without_folder`). A status or a source cannot be given with `--on`. The scale's distance is as
  sure as whoever gave it says; read off the drawing in the window, it is Assumed.
* **Snapping.** A calibrated PDF's own lines are places to pick in the window: their
  ends, their middles, their crossings and along them, as a wall's line is.

### 5.12 Tables brought in and written out

`tables.rs` in the world crate, `crates/sheets` (DECISIONS.md call 45); `buildos export
<prices|assemblies>`, `import <prices|assemblies|prior>`, `compare`.

* **A table is rows of cells as text.** `buildos-sheets` reads them out of a CSV file
  or one sheet of an XLSX workbook, and lists what the file held that is not in the
  rows: a workbook's other sheets, and which of them are hidden; how many cells held a
  formula (each read as what it last worked out to), an error, a date (read as the
  words "a date or a time", never as a figure) or a percentage (read as shown, `9.05%`,
  never as the fraction kept); merged cells, and how cells were shown; a CSV file that
  was not UTF-8, or whose cells were parted by semicolons or tabs. With no sheet named,
  a workbook's first sheet on show is read. Each row comes with its number in the file.
  An empty file and one saved as UTF-16 are refused for what they are. CSV written by
  this program and read back is the same rows, but that a cell a spreadsheet would run
  as a formula is written with an apostrophe before it and read back without.
* **A comma in a figure parts thousands or the figure is not read** (`9,05` and
  `1.204,50` are refused by row): `units::commas_part_thousands`, the rule a typed
  price is read by.
* **A price list** is, for each material, its own price and how it is ordered, then
  each supplier's price: `Material, Bought by, Price, Supplier, How sure, Where from,
  Ordered at, Whole ones only, Ordered at: how sure, Ordered at: where from`. Written
  out and brought into a job with none of it (`--add`), it gives the same price list,
  value for value, and the same CSV.
* **Somebody else's price list is read by its headings**, found within its first 25
  rows: what is priced (Material, Description, Product, Name; Item where none of those
  is there, since beside a description "Item" is a part number), by what (Bought by,
  Unit, UOM, U/M, Per, Sold by), the price (Price, Unit price, Cost, Unit cost, Each,
  Net price), whose (Supplier, Vendor). A list with no column for one of the first three
  is refused whole. How sure its prices are and where they came from is each row's own
  word where the row has both (How sure, Where from: call 538); what whoever brings it in
  says (`--status`, `--source`) is for the rows that do not, and a row with one of the two
  is no surer than either. A price typed over the job's own with the job's old words left
  beside it is no row of that word, and takes the one given. A list with neither is refused. A material is matched by its name (section 4's one
  name); its unit has to be the one the job buys it by (`lbs` and `lb.` are `lb`). A
  thing priced twice in one list at two prices: the first is taken, the second is not
  used. A supplier's row cannot say how the material is ordered; that part is noted as
  not read.
* **Every row is accounted for**: set, the same as the job already has, or not used
  with why (no such material, the wrong unit, a price that is not a figure, no price),
  by its number in the file. Every column not used and every row above the headings is
  named, and anything else the reader has to know is a note.
* **An assembly library** is the job's conditions, one row for each line a condition
  puts on what it goes on, every value with how sure and where from. Only a table this
  program wrote is read. An assembly the job already has by that name is left as it is:
  counted as the same if it is, listed if it differs. Rows of one name that disagree on
  what the assembly goes on or on its cost code are refused, all of them.
* **An item library** is the job's items, one row for each: its name, its trade (one
  of the sixteen divisions), its kind, what it is drawn as, and its width, depth,
  height, maker, model and weight, every value with how sure and where from in its
  own two columns. Written out and brought back in it gives the same items, value for
  value. A table written by hand is read too: it needs Item, Kind, Width, Depth and
  Height, and may say how sure and where from once for the row. A row whose item the
  job has, by name, changes that item to what the row says and says what changed; a
  row it does not have adds one; a row that cannot be read is not used and says why.
  A value that is empty with nothing said of it is Unknown. `library/items.csv` is
  the one the program ships with. After the weight come four columns (call 196):
  `Priced as` (the name of an assembly that goes on the item's kind, or nothing) and
  `Unit cost` with `Unit cost: how sure` and `Unit cost: where from`, the price list's
  own price for the item's line, which brought in is set in the price list (a price has
  one home, and the message says how many were set). A table without those columns is
  read as it was: an item keeps what it is priced as and the price list is not
  touched; a table with `Priced as` and an empty cell says priced as nothing.
* **A shape table** (call 198) is the shapes of the job's items, one row for each block, in the
  order it is drawn: `Shape`, `Made of`, `Form` (`box` or `round`), `Across from`, `Across to`,
  `Back from`, `Back to`, `Up from`, `Up to`, `There when`. Written out (`export shapes`) it holds the shapes the
  job's items are drawn as: the job's own, else the program's starter rows. Brought in (`import
  shapes`, before the items that name them) a shape the job has by name is changed, one that is the
  starter's own is the same and carries nothing, one that is new is carried by the job. A shape that
  cannot be worked (a figure that is no length, a name that is not width, depth or height, a
  material that is none of the six) is not used, and each of its rows says which block and which
  figure. Written out, brought into a second job and written again it is the same to the byte.
  `library/shapes.csv` is the one the program ships with.
* **A table of cabinet rules** (call 215) is one row a rule, headed `Code`, `What it is`, `Number reads`, `Width`,
  `Depth`, `Height`, `Stands`, `Drawn as`, `Stocked widths`, `How sure`, `Where from`, `Stocked heights` (last, from call 226: a table without it reads as before and flags no height; a wall box or a tall box whose height is not one of them is made and flagged, as a width is): `B,base,the width,from the number,24 in,
  34 1/2 in,on the floor,base cabinet,"12, 15, 18, 21, 24, 27, 30, 33, 36 in",Assumed,...`. `What it is` is a base, a wall box,
  a tall box or a filler; `Number reads` is the width, or the width then the height; a width or a height that the number gives
  says `from the number`; `Stands` is `on the floor` or `hung 54 in up`. Written out (`export cabinet-rules`) it holds the rules in
  force: the program's, with the job's own changes in their places, then the job's own others. Brought in (`import
  cabinet-rules`) a rule for letters the job has is changed, one that says what is in force is the same and carries nothing, a
  rule changed back to the program's own is taken out of the job, one that is new is carried by the job; a row that cannot be
  used (a code that is not letters, a wall box that stands on the floor, a rule that is not Assumed, a width given where the
  number gives it) is named with why and the others still come in. `starter` keeps what the job holds. It is the tab `Cabinet
  codes` of the database workbook, after Items. Written out, brought into a second job and written again it is the same to the byte.
* **The database workbook changed and brought back** (call 223; call 461 point 3). Unchanged, it comes back to the byte.
  A price typed over with the old "where from" left beside it is the estimator's own: its source is `the database workbook`,
  never a supplier's list that says another figure, and it is as sure as the row says, Assumed where the row does not say
  or still says Unknown. Other words typed beside it are kept. A supplier's own row stays the supplier's. A price left
  empty refuses that row alone; no price is written Unknown, and a supplier's quote does not take its place. An assembly
  the tab writes otherwise is changed under its own name: each row changed is said with before and after, each added or
  taken out by name, the rest counted. What is priced with it follows: a line that still reads as the assembly wrote it
  (every field, how sure and where from among them) takes what it writes now; what was entered on the thing stays and is
  named; a line whose unit changes keeps its quantity and its price together; a thing marked existing or to demolish is
  left. An assembly that would no longer go on what is priced with it is refused, and with it the workbook. A row the job
  has and the tab does not is said and left; a material's row renamed is a new material beside the old, with how many
  lines stay on the old. The starter database still writes over nothing (`demos/owndb.md`).
* **A prior estimate** is read by its headings (Description or Item; Quantity; Unit;
  Unit cost, Unit price or Rate; Amount, Total or Extension; Class; Cost code) into a
  Prior element under the job, as sure as whoever brought it says. A quantity may have
  its unit in its cell (`12 CY`), and a credit is `-$500` or `($500.00)`. A row with no figure
  at all, and a row that is a total of rows above it, are listed as not used: a total is
  told by its amount being, to the dollar, the sum of the rows above it back to a heading
  or a total; a row worded like one that is no such sum is kept as a line and said, but
  for one that names no work (TOTAL), which is said not to agree and is never a line. A
  row whose words are a markup on the job (overhead, profit, fee, contingency, tax, bond,
  insurance) is kept apart in `markups`, in no sum of lines. A division's heading gives
  the lines under it their division, and a Division column is read by number or by name
  against the sixteen. Of a workbook, the one sheet that reads as an estimate is read
  (call 543). An amount
  that is not its quantity times its unit cost is kept as written and noted. A line its
  estimate says was not in its price ("In the price", or this program's words for a line
  in no total) is kept, adds nothing, and is counted with what it came to (call 462). It
  is no part of the job's price.
* **`compare`** sets each prior line beside every line of the job called the same (not
  those switched off); prior lines that go by one name are added together first, and
  a difference is flagged as the less sure of its two sides is: the job's quantity where its lines are in one unit, what they
  come to, how sure, and the job less the prior in quantity (where the units agree) and
  in amount. A prior line with no amount is its quantity times its unit cost, and says
  so. Then the job's lines the prior estimate does not name, and the prior's the job
  does not. A line with no figure is "no figure", not zero.

### 5.13 A model brought in

`crates/ifc` (DECISIONS.md call 47); `buildos import ifc <file> <model.ifc> --status
... --source ...`.

* **Read:** an IFC2x3 or IFC4 file, with BIMCraft's STEP reader. Each building level
  (its floor height as the level says it; its height is the way up to the next, and
  the top one's is Unknown). What stands on a level is measured from where the level
  is placed, which is not its stated height when the building is placed at a height. A
  level with the name and floor height of one the job has is that level (another
  trade's model stands on the job's own floors); the same name at another height is
  refused. Each wall whose body is a rectangle pushed straight up: its center line, its
  thickness, its height, its base where that is not its level's floor. Each door and
  window that fills a hole in such a wall: its width and height, its middle along the
  wall, its sill. It is where its body is, its placement and its profile's own position
  together, and where it has no body of one piece that is read, where its hole is
  (`Reader::stands`, call 538); its size is the one said of it, unless its body and its
  hole agree on another. Each hole in such a wall that nothing fills, where it is a rectangle
  square to the wall, lies within its ends and top and over no other: an opening with no
  leaf, under the name the file gives it (contract 461A2; what reaches below the wall's
  foot is cut at the foot). A hole that is not cut (round, a shape not read, past an end
  or over the top, or whose door or window did not come in) is written on its wall's
  line source, "… is not cut here: its net area is over by N SF", and the wall's
  opening and net areas are then Assumed and say it, in `show` and in `takeoff`. A
  wall's "Axis" may be a polyline or a straight indexed polycurve. A recess is not a
  hole. Each slab whose body is an outline pushed straight up or down. Each
  space, as a room at a point inside it. Each duct, pipe, cable tray and cable whose
  body is a circle or a rectangle pushed along its run, level, sloping or upright, on
  the system the file puts it on where that is one of section 4's.
* **Listed and not brought in:** everything else the model names, placed or not, by
  what it is in words (a beam, a stair), how many, and why: nothing here to bring it in as; a body of
  more than one piece; a body that is not a plain pushed shape; a wall not upright or a
  floor not level to an eighth of an inch in eight feet; a floor whose outline has a
  hole; a floor or a run already in that very place.
* **Noted:** a floor the model cuts an opening in comes in whole, flagged Assumed, its
  source saying it is more than the floor; numbers used twice in the file; levels
  placed away from their stated heights; levels shared with the job.
* **Names:** a wall, a floor and a run are called what the model calls them, with the
  number in the file only where two would share a name. A room's point is inside it.
* **Lengths** are turned into feet from the file's unit and kept to a ten-thousandth of
  a foot. The report says the unit.
* **Certainty:** as whoever brings the model in says. Each value's source is that, the
  file's name, and the thing in the file it was read off.
* **All or nothing:** the job is checked whole afterwards; if that fails, or nothing
  but levels could be brought in, the job is as it was.

### 5.14 A measurement taken on site

What is traced starts Assumed. `editing::measure` (the command `measure`, and a click on
a value in the window's right-hand panel) puts what was measured on site on one entered
value, and the value is Known. DECISIONS.md call 49 has why each rule is as it is.

* **The value is named as the screen names it:** `level height`, `sill`, `height above
  its level`, `wall thickness`. `editing::takes` lists the values of an element a
  measurement can be put on, and whether each is one length.
* **A length replaces the value.** Status Known, the source as given. Any entered value
  that is one length takes one: a level's floor and height; a type's thickness, width,
  height, diameter or depth; a wall's height and offsets; an opening's place along its
  wall and its sill; a run's heights; a placed thing's height; a parapet's height; the
  eave height of a roof plane drawn by its own outline (not of one solved from a
  footprint, which is the roof's: refused, and set with `set`).
* **`same` keeps the value and marks it Known.** The source keeps what it said and adds
  "found as drawn" and who looked. It works on any entered value, a line on the plan, a
  position or a choice of type included. A value that is not known is refused: there is
  nothing for it to be the same as.
* **A line or a position is not one length** and a length for it is refused. It is moved
  with the move verb and then marked `same`.
* **A floor, its level's height and the floor above are kept agreeing** (call 51),
  whichever is measured, by a length or by `same`. A level height puts the next floor
  at this floor plus the height. A floor makes the level height below it the way up to
  it, and its own height the way up to the next floor; where its own height is Known,
  the next floor goes where that says. Each value so worked is as sure as the less sure
  of the two it is worked from, is written in the unit it was written in, and says in
  its source which two. Floors further up move by the same amount, keep their status
  and say they moved. A value Known in its own right is never overwritten: within an
  eighth of an inch (`AGREE_FT`) it is left and that is said; further out, the
  measurement is refused and names the three values. A floor Known only because the
  level height below was measured follows that height when it is measured again.
* **What does not follow is said:** walls on the level that stand to their own height
  and now pass through the floor above; that a roof's eave height is its own value; and
  what a run or a placed thing met before the measurement and no longer meets.
* **A run's height can be taken to its underside or its top.** `--to bottom|center|top`
  (in the window, the word before the reading) says which line of its section was shot.
  The run then holds its heights to that line (`justify`), and its center is worked from
  its size, as sure as the size is. Refused on a run whose two ends differ and that
  holds its heights to another line, and on a run whose size is not known.
* **A measurement says who measured.** No source, no measurement. In the window the
  source is "measured on site", or "checked on site" for `same`, and whatever is typed
  after a comma.
* **And on what day** (call 462). The day is kept beside the value (`pl::measured_on`), for
  every value the measurement made Known. The command takes `--on 2026-12-20`; without it, and
  in the window, it is today by Greenwich's calendar. A day that is no day is refused. A
  Known value is shown with who, how and the day: "JM with the laser, measured
  2026-12-20". A job saved before days were kept opens and has none, and a value found on
  site then says "no day kept". A job with no day kept saves the bytes it did before.
* **All or nothing,** as every verb: a refused measurement leaves the job byte for byte
  as it was.
* **In the window** an entry is ended by Enter or by Tab, since a laser sends either,
  and what comes after that key in the same burst is not part of it. Where an entry
  takes more than one thing (a level's name, floor and height; what a tool draws
  with), Tab goes on to the next and ends the entry after the last. Who measured
  follows a comma and a space. A height's entry says which line it is to.
* **A reading typed with nothing picked does nothing.** Character keys closer together
  than an eighth of a second are a burst; with no entry open a burst is not used, and
  that is said once. A single key acts an eighth of a second after it is pressed.

### 5.15 A floor, a room and a roof drawn

`editing::walls_laid` lays walls along points that are on their center lines or on a face of
them, outside or inside (DECISIONS.md call 460 point 6). By a face, each center line is half
the type's thickness off the points, each corner where two walls' center lines meet
(`carry::carried_out`, which the window's Face lays by). The outside of a closed run is the
run's own; an open run says which side of the points its walls are on. The saved wall is what
any wall is, a center line and a type; the line's source ends "points on its outside face", and
the line is no surer than the type's thickness. A thickness changed later moves both faces, not
the line. A run that crosses itself or encloses nothing, a corner under 15 degrees and a stretch
too short for walls so thick are refused.

`editing::floor` puts a floor of a type on a level, by a boundary that is given or by
**the outline its walls enclose** (`building::floor_outline`: the outer outline of the
largest piece they make). Ported from BIMCraft (PORTMAP.md), with every value flagged.

* **A slab on grade by its walls is measured to their outside face**, the walls' whole
  thickness as drawn (DECISIONS.md call 455): its area, its edge, everything bought by
  either and the BIM file's slab are that outline, and its source and its figures say "to
  the outside face of the walls". Where one wall runs on from another of a different
  thickness it steps; at a corner too sharp for the walls to miter it is cut across
  where they end.
* **Which line it is to is a value of the floor**, `outside face` or `center lines` (calls
  460, 466, 470). The words are its type's name, what the type is priced as and
  the assembly the floor itself has. The line the program picks is the outside
  face, slab or framed, on any level (call 488); center lines is what a person sets. The words
  say what the floor is, and how sure its line. Joists, I-joist, truss, beams, framed, wood floor or non-slab say a
  framed floor, whatever else is said. Else slab, SOG, S.O.G.,
  concrete, conc., mat, flatwork, monolithic, on grade, basement floor or garage say a
  slab. Else subfloor, plywood, OSB, framing, crawlspace or a lumber size say framed;
  else the floor is a slab on the job's lowest level where its type is 6 in thick or less, and
  framed where thicker or above it (call 476). A floor taken for a slab, by words or so,
  goes out to the BIM file as BASESLAB. A slab's words are
  the only ones that are not a guess: every other line is Assumed, so is the area, and the
  verify list asks which (`--edge`, or `set <floor> edge … --status Known`, answers;
  `pl::floor_edge`). When the words change the floor is worked again and both areas are
  said, unless a person said the line. A floor an older program took to the center lines by its own pick,
  Assumed, is worked again to the outside face at the job's next change, and both areas are said
  (`editing::follow_their_walls`); one a person set is left.
* **A floor by its walls follows them** (call 460): when a wall of its level is moved, added,
  taken out or replaced, or a wall type is measured, its outline is worked again by the one
  arithmetic that laid it, and the reply gives its area and edge before and now
  (`editing::follow_their_walls`, from the one gate every edit goes through). An edit that
  leaves the walls' outline as it was leaves the floor as it lies. Where the walls no longer
  close round it, or close round another floor of the level too, it keeps its last outline,
  Assumed, and its source and `check` say why. The walls left standing when one is taken out may still
  close round a part of the house: while a wall of that part runs on past it along the
  floor's outline, or what closes it inside the outline is a partition, that part is not the floor
  (call 543), and each line bought by the floor says "on its last outline: its walls do not close"
  in place of the line of the walls (`Floor::last_outline_said`). Its boundary found as drawn on site, or given
  by corners, is by its corners from then on. That it follows is `pl::floor`'s `by_walls`,
  never its source's words. Where its walls come to close two outlines it keeps the one that
  holds the point it was laid at, else the larger, and says the other has no floor; an
  opening is kept by its point and opened again when walls close round it. The verify list asks for its walls, with the
  floor's dollars on each, and not for its boundary.
* A floor by its walls is no surer than the walls its outline runs along, than whoever laid
  it was, or than the line it is to; its source says it is their outline.
* **A wall typed by a face holds that face** (call 466 point 2, `pl::wall`'s `face`): when
  its thickness changes its center line moves half the difference and the walls that meet
  it meet it still; doors and windows stay where they are in the house. A floor by a boundary is as given and as sure as
  whoever gives it says.
* Where the walls do not close, the verb refuses and names the two that come nearest to it.
  `--at` lays the outline a point is in; without it the floor is the largest and the result
  says what was left. Walls that run on past the floor by more than they are thick are said.
* **A closed space with no room in it** is said with its area, and `--open` leaves it out: an
  opening in the floor. The boundary is then one line, out along a cut to the opening, round
  it and back along the same cut; the area is what it goes round, the edge is round the
  floor and round each opening, the cut not counted, and the BIM file writes a profile with
  its openings. On a level with no room drawn yet, only a space clear of the outside walls is
  said. One whose walls stand free is not laid over: it is left open, given a room, or the
  floor is given by its corners.
* A second floor on an outline a floor of that level already has is refused: it would
  be counted twice.
* A room is a point and a name (`editing::room`). Its floor area is the area inside the
  faces of the walls round its point; with no walls round it, it has no figure and says
  why (it is not refused: its walls may be drawn next).
* A roof is drawn by its walls' corners in turn (closed on the first in the window), with
  one pitch on every side, the height of its eaves and an overhang (calls 487 and 490). Its
  footprint is the eave line: a side along a wall, anywhere in the wall's thickness, is that
  wall's outside face and the overhang; a side with no wall under it goes out from the line
  given, and is said. The footprint is solved as 5.5 has it, and a plane is made a gable
  afterwards. The window's overhang opens on 1 ft; the command line's `roof` takes
  `--overhang`, and without it its points are the eave line itself (`building::eave_line`).
  The overhang is a value of the footprint (5.5), and is said in the outline's source too. The outline
  from the window is Assumed; from the command line it is no surer than the walls it is
  worked from.
* **A roof that does not meet its walls says so** (`building::eaves_off`, by the rule of 5.5): "roof 6 in above the walls'
  top: 9 ft 6 in at the outside face, top at 9 ft", with "plus 2 in above plate" after the top where a height above plate
  was said. The wall is the highest at each place under each sloping edge. It is as sure as the least sure of the eave's
  height, the outline, the pitch, the wall, and the height above plate (Assumed while none is said). Where it
  meets some of its walls the others are named. A wall marked to demolish, one under a gable
  and one whose line is outside the footprint are not compared, nor is a roof plane entered
  by its own outline. Nothing is moved.

In the window: Floor is one click on the level; Room a click and a name; Roof its
walls' corners. On the plan of one level the roof over it is drawn in broken lines, as a plan
draws what is overhead.

### 5.16 The verify-in-field list

`vif::vif` reads from the job, and keeps nothing beside it, each question the job still
asks of the building (DECISIONS.md call 54):

* **A thing with a value that can be measured or checked on site and is not Known**
  (`editing::takes` says which values those are), with each such value named as the
  screen names it; a thing's `position` reads "where it is" and its `turned` "which way it
  faces", and a measurement is taken by either word (call 482).
* **A clash that rests on anything not Known.** One that rests only on what is Known is
  a finding: it asks nothing, and is kept beside the questions (below). A run that passes through a
  wall or a floor (a hole to cut) and rests on anything not Known is a question too:
  where the hole goes is still to verify. A thing in a door's way that is not Known
  is a question; a thing set against another is not (call 462, E).
* **A roof that does not meet its walls** (5.5, 5.15), in a row of its own beside the
  roof's. It is as sure as what it is worked from and stays while they do not meet, Known or not. What
  is priced on the roof, its planes and edges, and on the walls it does not meet rides on it.

**The dollars riding on a thing** are the amounts of the estimate's live lines whose
quantity is worked from a figure that rests on that thing (each worked-out figure names
what it rests on), **and whose amount is itself not Known**: a line that has come out
Known rests on nothing still in question. An allowance is a line like any other: it rides on
all its area or length rests on. **And where what the thing is, its type or
its size is itself to be checked, everything priced on the thing rides on that check**,
however sure its quantity (call 59): a price for a 50 gal heater is a price for
nothing if the heater is not that. **The dollars riding on a clash** are the amounts
of the lines on the two things in it; **on a hole to cut, none**: neither thing has to
move. A line that rides on a question and has no figure yet is counted beside the
dollars ("1 line has no price yet"), on the question and at the head of the list, so
"no dollars riding" never covers "what rides has no price". A question nothing rests
on has no dollars, which is not $0.00. The list is largest first, ties in the job's
order, those with no dollars last, clashes before things. The total counts each line
once, and since one line can ride on many rows, the PM's sheet, the verify sheet and the
field sheet say their rows are not to be added up, and give that total.

**Dollars are only on a value that can move a priced figure** (call 462, `riding`). Each
length or place asked is put an inch or so off, the whole job is worked again by `derive`, and a
line whose quantity comes out otherwise rides on it; where that loses the line its figure, an
inch the other way. A line worked from a count by layout (studs, joists, rafters,
receptacles) is asked again with the value 16 to 24 in more and 8 to 12 in less, since an inch
may not show in whole pieces. A line that has no figure at any of them rides: it is not
known not to. The job is then put back as it was. A value that moves nothing is still
listed, with no dollars on it. A question's dollars are those of the lines any of its
values moves, each once. What a thing is, its type and its size are checks, and carry
what they did.

**A clash with all of it Known is a finding.** `Vif::findings` has each, with the dollars of
the lines on its two things, and how much of that rides on a question too. The command, the
PM's sheet, the verify sheet and the field sheet show them after the questions; they are not
in the count of what is left to verify.

One list, three places: `buildos vif`; the sheet's Verify in field tab, where a click
on a row selects the thing in the model window and takes the view to it; and the top
bar, which says how many there are and what rides on them.

### 5.17 The estimate and the building written out

`export::estimate_out` lays the estimate out as sheets of cells; `export::lens_out`
lays out one lens on it; `buildos_sheets::xlsx` writes sheets as a workbook and
`buildos_sheets::csv` as rows of values.

* **In the workbook an amount is a formula** (`=ROUND(D5*F5,2)`: what is priced times
  the price it is extended at, to the cent); each class of the recap is a `SUMIF` over
  the amounts; the job cost their `SUM`; overhead and profit each a percentage in a
  cell of its own and a formula on it; the price their sum. Each formula is written
  with the figure the job has for it, and only where the formula comes to that figure;
  where it would not, the job's figure is written as a figure and the row says so. A
  class with nothing in it says "none", not a formula that comes to 0. What the price
  leaves out is named under it.
* **As values** the estimate is its lines under their headings, so it reads back as an
  estimate made before (`import prior`); set against the job it came from, every line
  agrees. Each line says whether it is in the price; the Amount column has only what is,
  the allowances on rows of their own, and adds up to the job cost. The workbook has the same
  rows, each its quantity at its rate, and reads back the same; an allowance is set against
  the allowance of the thing by that name (call 480).
* **A lens** leaves out what its reader is not shown and says so at its head.
  Supplier: the Material lines by what is bought (a material's name, or the line's own
  description) and its unit, quantities added to four places; no price, no amount. A
  group with a line that has no quantity has no quantity, and says which line. A row that
  comes to 0 is left off this sheet and the bid request, and how many were is said under it.
  Subcontractor, the bid request: the lines classed Subcontract, or every line of the
  division or system it is cut to, with quantities as the trade writes them (two places;
  what is bought whole, whole and up), a `Ref` for each line and a Unit
  price and an Amount to fill; none of our prices, hours or working notes; a row has the mark the estimate's
  line has but for our price; one on a thing on the list to verify says "verify on site" in its Note, and the page's
  head counts those rows and does not then say "All Known". A fixture on more than one system is a
  row to price on one request, the first of its systems in the job's order, and is named on the
  others under "Priced on the request for ..., not here:" (contract 501F, call 506). PM: every
  line with its hours, class and code; the budget by class; the verify-in-field list;
  at cost, no overhead or profit. A line with no class is in no lens but the PM's, and
  each of the other two says so.
* **Every sheet is in the names on the screen** (`names_out`; call 464 part D): a thing
  is said by its name, with its level where more than one level has things of its kind,
  and never by its path. The field sheet's Reference and the bid request's Ref are the
  thing's number and the value or the line (`117 height`; on the bid request `No. 4: Gypsum
  board`, opening with a word so that no spreadsheet reads it as a date or a sum, in letters every
  spreadsheet keeps); one written the earlier ways, or that names the path, still reads back. On the yard's sheet walls are counted in a Note
  and not listed; a row that comes to 0 is not asked for and is named under the list, on
  the bid request too; a window or a door is a row for each size, the size first in its
  Note. Prices come back by size: one price on every size is the material's or the
  lines', as before; two go on each size's lines as their own (`tables/sizes.rs`). The
  field list has a column As drawn, what the job has now for each value to verify.
* **`buildos_ifc::write::export` writes the building as IFC4**, lengths in feet:
  levels; walls as a rectangle on plan pushed up, each door and window in a hole cut
  for it; each opening with no leaf as its `IfcOpeningElement` with nothing filling it,
  under its own name, with `Qto_OpeningElementBaseQuantities`; the
  base quantities (`Qto_WallBaseQuantities`, `Qto_FootingBaseQuantities`,
  `Qto_SlabBaseQuantities`) are of the body beside them, as the standard has it, and the
  figures the estimate is worked from, an outside wall's outside face among them, are in a
  set of the program's own beside them (`BuildOS_Quantities`: call 533, contract 533F); floors as their outline pushed up; rooms as the outline their floor area is
  the area of, up to their ceiling (the underside of the floor over them, or where the
  partitions round them stop; as high as their level is to the next where neither tells),
  a room's `Name` its number and its `LongName` its name, or its name in both; a door's
  and a window's `Tag` the mark the architect's page gives it (call 538); the roof's planes as they lie;
  runs as their section pushed along their run; fittings, fixtures and equipment as
  their boxes; systems with what is on them. Every value entered on a thing goes with
  it in a property set (`BuildOS_Values`), with its status and its source. What the
  work does to a wall, door, window, floor, roof or footing that has a mark is written
  as `Status` in the common property set of its kind (`Pset_WallCommon`, `Pset_DoorCommon`,
  `Pset_WindowCommon`, `Pset_SlabCommon`, `Pset_RoofCommon`, `Pset_FootingCommon`) with
  the standard's own literals (`PEnum_ElementStatus`: NEW, EXISTING, DEMOLISH, TEMPORARY,
  read from the property set templates that come with IfcOpenShell), and a wall said
  bearing or not bearing carries `LoadBearing` (true or false); a thing with no mark and a
  wall whose bearing is not said have neither (call 175). Read back, `Status` is the
  thing's mark and `LoadBearing` the wall's bearing, each Assumed and sourced to the file;
  a wall's, door's or window's type comes back by the name the program wrote (its
  `BuildOS_Values` row `type`), and a room by its name with its number its number. The roof is not read back. This job's own
  model come back with changes is read against the job (`buildos_ifc::revised`): what
  differs is said thing by thing and nothing is changed; `take_revised` (`--take`) makes
  those changes, each Assumed with the file as its source. What is in the job and not in
  the model is named and stays, for the model cannot say whether it was taken out of it or
  put in the job since; `--take-out` takes it out, with its dollars said (call 533). A thing's
  identifier is worked from the job and the thing, so a model written twice is the
  same file. What a model has no place for (cost lines, materials, conditions,
  drawings, estimates made before, types) and what has no shape is counted and said.
  The shapes are those this crate's own reader reads back, and the demonstration reads
  them back; IfcOpenShell, which is no part of the program, validates the file.

### 5.18 The window

DECISIONS.md call 55 has the layout and why. What the model has to do with it:

* Every word on screen passes through one place (`theme::spoken`), which says a path
  as the thing's name, a figure's name as its words, money and units the way a trade
  writes them, and the model's own spelling in US English (a level is a level).
  What is inside quotation marks, and a name shown by itself, is as it was typed.
* A button does what its key does, through the same code.
* What is brought in in the window (call 56) is the command line's verb, Assumed, its
  source the file's name.
* With `BUILDOS_MAP` set, the program writes where each named thing on screen is, for
  the demonstrations (`map.rs`). Nothing else about the program changes.

### 5.19 What a thing is finished with

`finish::dress(job)` is a reading of the estimate, not a value in the job: nothing is
saved for it. For each wall, roof plane, door and window, and for each eave that has
a gutter priced on it, it looks, in order, at the element's live cost lines (a line
switched off is not looked at), then its material, then its assembly, and takes the
first that is a line for a finish. A color word in the same text is its color. A
later one that names a different finish of the same kind, or the same in another
color, is kept as "also priced, not drawn".

**A line names a finish only when the finish is what the line is.** A line is read by
its head: the words before its first comma and before "with", "over", "on", "at",
"for", "from", "to". A head that holds a word for something else is not a finish
(for a cladding: sill, flashing, nails, removal, molding, casing, trim, paint,
countertop, backsplash, interior, ties; for a roofing: underlayment, felt, flashing,
gutter, drip, strip, tear, sheathing, vent, ice; for a window: flashing, tape, trim,
screen, treatment, hardware; for a door: hardware, knob, casing, threshold, opener).
A head that names a finish is that finish, the one named first. A head that names
only the kind of thing (siding, cladding, veneer; roofing, roof; window, unit; door)
is refined by the parts after its commas: "Roofing, standing seam, charcoal".

| on | read | from a head such as |
|---|---|---|
| a wall | cladding | brick; CMU, block, split face; stone, ashlar, limestone; stucco, EIFS; board and batten; T1-11, vertical board; corrugated metal, metal siding; fiber cement panel; shingle, shake; lap siding, clapboard, bevel, Hardie plank; "siding" alone is lap siding |
| a wall | wainscot, and its height | any cladding in a line that also says "wainscot"; the height is the first length in the line that is not a thickness ("36 in", "to 3'-0\"", "42 in high"), or 3 ft and said to be unwritten |
| a roof plane | roofing | standing seam, copper, zinc, metal roofing; 5V crimp, corrugated, metal panels; metal shingles; slate; tile; shakes, cedar shingles; membrane, EPDM, TPO, torch-down, rubber roof; asphalt, shingles, architectural, dimensional |
| a window | how it operates | double-hung, single-hung; casement; slider; awning; hopper; fixed, picture |
| a window, a door | divided lites | "6 over 6", "6 over 1", "6/6" on a hung window, "9 lite"; or divided, muntins, grilles |
| a door | its leaf | panel; glazed, French, half lite, full view; overhead door, garage door; flush |
| an eave | a gutter | gutter, eavestrough |

A wall's outside face is the one that is outdoors: `building::enclosed` gives every
piece the level's walls enclose and every courtyard in them (a loop of walls standing
free inside a piece, with no room in it), and a place is indoors when it is in a
piece and in none of its courtyards. Both faces indoors: a partition, and nothing is
drawn on it; what is priced on it is said to be priced and not drawn. Both faces
outdoors (a garden wall): dressed on both. No piece at all on the level: not known,
and dressed on both. A wainscot as tall as its wall is the whole face, and a cladding
priced with it is said to be priced and not drawn. Where a wall's end corners with
another wall's end, it is drawn past its center line's end to where the two center
lines cross and half the other wall's thickness on.

### 5.20 The plan set on paper (calls 168, 179 and 182)

`plan-set` writes a level's plan as it stands, its demolition plan and its proposed plan as
a PDF of line work. What a sheet carries, and what it does not:

- **Which sheets a thing is on** is its own work mark (a thing with no mark is new): a new
  door in an existing wall is on the proposed plan only; one marked existing is on all three,
  heavy where it stands, light where it stays; one to demolish is dashed on the demolition
  plan and not on the proposed.
- **Each sheet has** its number (the National CAD Standard's form: A for architectural, 1 for
  plans, then its order in the set: A-101, A-102, A-103) and "sheet n of m" in the title box;
  a north arrow (plan north, up the sheet; true north is not in the model, and the notes say
  so); a key of the line types the sheet draws, each as the sheet draws it; and, outside the
  dimension strings on each of the four sides, the overall dimension: from outside face to
  outside face of the outside walls (call 511; a partition is at its line), written as the strings are, with VIF when any length on the sheet is
  not Known.
- **Lettering** is strokes, not text: no font, so no font licence and the same sheet on every
  machine; a reader cannot search it. It is never under 3/32 in (the standard's least
  capital), never over other lettering and never across a box's edge: a title that does not fit
  goes to two lines and is then cut at a word with an ellipsis; a room too small for its name
  and area at that height takes a numbered mark and a row in the room schedule at the side of
  the sheet; a dimension too long for its string is set past its end. `--list` says, page by
  page, the smallest piece, and every piece under the least, over another or out of its box.
- **Cabinets and fixtures set in place** are drawn on the proposed plan (and on a level with
  no mark) as the outlines of their footprints, dashed where they hang above the cut. What a
  sheet does not show (pipes, ducts, wiring, the frame; cabinets and fixtures on the sheets
  that do not draw them) is said in its notes.
- The plan set's name ends `.pdf`; a plan set already there is written over and it says so;
  a file there that is not a PDF is not.
- **Strings that locate** (call 182). On each side of the plan up to three strings, nearest the
  house first: the openings in that outside wall to their centers, from the wall's ends; the
  walls that meet it, to their lines; the overall. Every string is a chain of whole sixteenths of
  an inch from its first station, so its parts add to the string outside it exactly; a string that
  says in one part what the overall says is not drawn twice. A partition that meets no outside
  wall is located by a string inside the plan from the nearest wall parallel to it; a wall with
  openings in it, inside the plan, by a string along it (door 8'-0" from the south wall's line,
  8'-0" to the north wall's); a run of cabinets or fixtures against a wall by its start from the
  wall's first end, its length and what is left. A wall off square is dimensioned along itself
  (its own length, the model's figure) and the angle between walls is lettered at the corner; an
  overall is drawn on a side only where the strings under it are level or plumb and add to it,
  and the notes say where there is none and why. Extension lines run from the corner measured.
  Every figure carries VIF where what fixes it is not Known.
- **Lettering is tested against every line on the sheet** (strings, walls, outlines, room lines,
  the cut walls' fill), not only against other lettering; a name moves within its room to clear
  them; what cannot be cleared is a fault, said by `plan-set` whenever the set is written and
  on the sheet. The ampersand and the accented Latin capitals are lettered; a letter with no
  glyph is lettered as its plain letter where it has one, else as `?`, and `plan-set` and its
  list say how many and which.
- A room with no area is lettered AREA NOT KNOWN and the notes say why in the model's words; a
  room line is drawn (thin, long dashes) and is in the key. The key lists what the sheet draws.
  Sheets are numbered through the whole set (the levels from the lowest up); a date is a day of
  the calendar (2026-11-22 or 11/22/2026) or is refused; a graphic scale (four blocks) is on
  every sheet; the file's title is the job's title.

## 6. Cost code scheme

Which scheme is primary is an open question (QUESTIONS.md Q1). Every code stores its
`scheme` beside it. No total is grouped by code in D1.

## 7. What D1 does not do

* **It does not re-solve the roof.** Ridge, hip and valley positions are entered, not
  worked out from the footprint and pitches. D2 does that with the skeleton (DECISIONS.md
  call 3); until then a pitch change the linework cannot follow is flagged per 5.3.
* **The window** (`crates/app`) shows the roof, the building and the sheet. It changes a
  solved roof's pitches, eaves and conditions, types prices, and draws, moves and
  removes walls, openings, runs, fixtures and equipment on the plan (section 5.8).
  Everything else is still entered through the command line. Both read the same rows (`view::elements`,
  `view::roof_totals`); the window works out no quantity of its own.
* **Money is section 5.7** (D4 and D5). Not there: tax, burden, escalation, general
  liability and bond (PROPOSALS.md item 12); a production rate by the crew-day (13);
  pricing the job at a chosen supplier (14).
* **A recipe's lines are copied, not linked.** Changing a recipe does not change the
  elements it was applied to before.
* **Waste is one percentage on the line.** There is no separate waste for the material
  and for the condition.
* **An order factor is a number** (30 SF to the sheet). A sheet size is not entered as
  3 ft × 10 ft and multiplied out.
* **A material is one price and one order factor.** There is no library of materials
  beyond the job's own Material elements, and an element is made of one.
* **Metric, and pitch in degrees or percent, are refused**, not converted (PROPOSALS.md
  items 5 and 6).
* **Removing a cost line, writing a recipe, and re-entering outlines and line ends are
  done in the file.** (`line` adds a cost line; `set` enters a unit cost, an allowance, a
  material, a material's price and quotes, and the job's overhead and profit; `class` and
  `labor` set a line's class and switch.) `set` edits pitch, height, eave height, condition
  and schedule code on an element, and on a cost line its stretch-out, its formula (with
  the values the formula brings in), its waste, its order conversion, and any value its
  formula names. `apply` gives an element a condition's lines.
* **No conditions library.** Undo is in the window only (section 5.8); the command line has none.
* **Planes are checked against each other only where they share an edge, and only on
  request.** `buildos lines` reports two planes that share an edge and disagree about
  its height, and sets the lines the planes imply against the lines entered (DECISIONS.md
  call 17). Loading a job does not run it, and it changes nothing.
* **Not checked:** outlines that overlap each other or leave gaps; a plane whose eave is
  entered on the edge parallel to the true one (every line still fits and every length is
  right, but its heights run downhill); a plane whose eave is entered on the wrong edge
  when no line entered on it is level where it should climb or climbs where it should be
  level (with only a rake entered, nothing contradicts the eave); two cost lines whose
  descriptions look alike but are spelled with different letters (a Cyrillic о, an ﬂ
  ligature); whether a cost code is a real code in its scheme.
* **A plane with an eave that steps** (around a bay) takes its lowest edge as the eave;
  the stepped-back eave is entered as its own Eave line and comes out level and higher.
* **The 0.01 ft fit tolerance** is tighter than a hand trace of a scanned plan can hold
  (QUESTIONS.md Q9).
* **Paths are counter-based**, so two copies of a job edited apart can mint the same path
  (PROPOSALS.md item 4).
* **`Job::put` is unchecked.** Code that builds a job directly (the sample does) bypasses
  the entry checks; a job built that way is checked when it is next loaded.

## 8. Code layout

| Crate | Depends on | Holds |
|---|---|---|
| `crates/world` (`buildos-world`) | `bevy_ecs`, `serde`, `serde_json`, `parry3d-f64` (solid geometry, for clashes) | The model: values, units, components, checks, plan geometry, derivation, line formulas and the steps a line is worked in, the lines planes imply, the saved file, the sample job, the flat view |
| `crates/plans` (`buildos-plans`) | `hayro` (PDF), `image` (PNG, JPEG) | Reading a plan file's page: its picture, its straight lines, and what it could not give |
| `crates/sheets` (`buildos-sheets`) | `csv`, `calamine` (XLSX read), `rust_xlsxwriter` (XLSX written) | Writing a workbook with its formulas, and CSV; and reading a table out of a CSV file or a workbook's sheet as rows of text, with what was not read; writing CSV |
| `crates/ifc` (`buildos-ifc`) | `buildos-world` | A STEP reader ported from BIMCraft, a model (IFC) brought into a job over it, and the job's building written as an IFC4 model |
| `crates/cli` (`buildos`) | `buildos-world`, `buildos-plans`, `buildos-sheets`, `buildos-ifc` | The command line: the samples, `show`, `check`, `lines`, `takeoff`, `price`, `estimate`, the entry commands (`set`, `apply`, `line`, `class`, `labor`, `material`, `roof`) and the drawing verbs of sections 5.8 and 5.9, `clashes`, the plans of section 5.11 and the tables of 5.12 |
| `crates/app` (`buildos-app`) | `buildos-world`, `buildos-plans`, `buildos-sheets`, `buildos-ifc`, `bevy` | The model window and the sheet window |

The world crate does not depend on any renderer or window, and must not. The engine is
linked by the application crate alone.
