# Judgment, the homeowner's seat (not ruled)

Commit built: `a0682a8`. Seat: homeowner, no trade, no software.

## Setup

`cargo build -p buildos` (the `--offline` build failed: crates not on the machine), debug
binary `target/debug/buildos`, work in a scratch folder. Every name and price made up.
The page was read three ways: its text, `export owner` as a PDF (pdftotext), and as a
picture in Chromium through Playwright (1280x850; 390x844 for the first one).

    B=target/debug/buildos
    $B sixteen s.json --assembled
    $B export page s.json s_owner.html --for owner
    $B export owner s.json s.pdf                      # price $422,152.46

Below, `K` is `--status Assumed --source made-up`. Numbers are kept from the order found
and listed worst first.

## Findings, worst first

### H7. An allowance on a room swallows everything priced on the room (wrong money)

    cp s.json k.json; $B set k.json room-0040 allowance 8 $K; $B export owner k.json k.pdf

room-0040 is the kitchen; $8/SF is what a person would take for a flooring allowance.
Price $422,152.46 -> $386,840.07. Cabinets, countertops and kitchen appliances leave
"What you are buying" and leave the price. Far down: "Over the allowance, not in this price
yet $35,312.39". By hand: $30,978.77 - 8 x 156.816 = $29,724.24; x 1.10 x 1.08 =
$35,312.39. The page calls it an allowance "for its floor, base and ceiling", and its
"Chosen:" lists Kitchen appliances, Cabinets, Countertops. The head says only "Not firm
yet: some figures in it are assumed". Lower down: "The price covers everything drawn",
which is false. Same on the HTML page.

### H13. A bigger window makes the price go down (wrong money)

    cp s.json t.json
    $B type t.json window "Window 6 ft x 5 ft" --width "6 ft" --height "5 ft" $K
    $B set t.json window-0024 type "Window 6 ft x 5 ft" $K
    $B export owner t.json t.pdf

Price $422,152.46 -> $422,057.87 for a window half as big again. The window keeps the 4 ft
window's unit price; only the siding and board cut out come off ($79.63 of cost, x 1.188 =
$94.59). Whoever made the change is told ("front window is at its old price"). The owner's
page says nothing, and says "The price covers everything drawn". "Still to be checked"
goes from $31,797.57 on 64 things to $40,848.92 on 66 with no reason given. Done again on a
homeowner's copy and sent back: `compare s.json op.json` never says the bigger window is at
the old price ("old price" is nowhere in it), and after `take --all` it is still so.

### H19. The existing 5 ft window cannot be chosen: the refusal is nonsense (dead end)

    $B set t.json window-0024 type "Window 5 ft × 5 ft" $K     # also: type type-0020
    buildos: window-0024 is already "Window" and has every line of it     (exit 1)

The job has that size already (type-0020). `set ... width "5 ft"` refuses and tells you to
do exactly this ("set that window type <name>"). A new type by another name is taken.

### H1. The stone I pay for is not on the house (misleading)

"Outside walls: lap siding; stone veneer wainscot", and every outside wall is charged for it
(south wall $3,562.50 at ~$95.00/LF). The 3D house on the page shows lap siding down to the
ground: no stone on the south or west faces, the two in view. Brick, by contrast, is drawn
(`apply ... "Exterior wall, 2x6, brick veneer" --change`).

### H9 and H8. "Under/Over the allowance, not in this price yet" (wrong reading of money)

Living room at $30/SF: "Under the allowance, not in this price yet $10,832.21" reads as
money still to be added. It is money that would come OFF (432,984.67 - 10,832.21 =
422,152.46). After `set ... carry lines`: "Under the allowance, in this price $10,832.21",
which reads as $10,832.21 being part of the price. At $8/SF (`set h.json room-0039
allowance 8 $K`) the head price is $416,918.38 while what is listed as "Chosen" comes to
$5,234.08 more, and the head does not say so.

### H18. "The price covers everything drawn" after I changed what is drawn (misleading)

On a copy sent `--with price`, a wall moved, a door added, a window made bigger:
`proposal op.json` says "As sent ... 20 things changed since: not in this price" (good) and
lower down still "Included / The price covers everything drawn".

### H17. My copy says nothing has been priced (misleading)

`$B copy s.json o.json --for "Dana Hill"` (the default), then `proposal o.json` or
`export page o.json o.html --for owner`: "Price  no price yet" and "826 items of work have
no price yet: ...". The builder has a price. `estimate o.json` prints hundreds of lines
like `? generic leaves out hip-0081: ... has no price (kept by the builder)`; "generic"
means nothing to me. (The "to send more: --with price" hint is printed to the builder only.)

### H14. A wall moved 2 ft: I cannot tell why the price moved (misleading)

    cp s.json m.json; $B move m.json wall-0011 --by "2,0" $K; $B export owner m.json m.pdf

Price +$5,961.34 ($428,113.80). Nothing on the page says what changed; only part totals
differ (Site work, Concrete, Masonry, Framing, Roofing, Finishes). "Still to be checked on
site" goes from $31,797.57 to $171,317.73. `clashes m.json` has the heat pump 9 in into the
moved east wall; the page says nothing about it.

### H15. What has no price is never named (misleading)

Added front-type door: "It leaves out 2 items of work with no price yet: Framing and
carpentry 1; Doors and windows 1". Brick walls: "8 items ... Masonry", and the big figure
falls from $422,152.46 to $400,311.90 because the brick has no price; a homeowner reads
brick as $21,840 cheaper. The note under the figure is small and names no item.

### H3. 99 things "to be checked", none named (misleading)

"$31,797.57 of this price rests on 64 things" and "35 more to check; no cost is tied to
them". I cannot ask about one, cannot tell whether that money may go up or down, or by
how much.

### H2. A thing in the house tells me nothing (missing)

Clicking the south wall or the front door gives only its name and "Wall, first floor". No
size, material, chosen-or-not or cost. There is no way from a thing to a number or back.

### H5. Nothing asks me to decide by a date (missing)

"Yours to decide" appears only where there is an allowance, with no date and no way to
answer. "17 windows / not chosen yet" and the doors do not say what money is in the price
for them, that I must choose, or by when.

### H20. A price good until a date already past is printed as is (misleading)

`$B export owner s.json sb.pdf --good-until 2020-01-01` -> "Price good until January 1,
2020", no warning to either side. With no date the line is simply left off the page.

### H21. Alternates cannot be given to me (missing)

`options s.json m.json g.json` is a builder's table (division numbers, "~", columns headed
by the same job name three times with the file in brackets). The owner's page has no
alternates, and no verb writes one for the owner. In it, brick shows "-$21,840.56" (see
H15).

### H10. Changing one allowance moves my roof's price (misleading)

Kitchen at $8: "Running the job" $60,172.20 -> $60,209.03, Roofing $43,551.27 ->
$43,577.93, every part moves. Allowances carry no overhead and profit, so these are shared
again. Nothing about the roof changed and the page does not say why.

### H6. What is marked "Assumed" is not what is assumed (misleading)

Only Outside walls and Plumbing carry the mark, while every unit price in the sample is
assumed. Roofing, floors and electrical show no mark and read as firm. The only key is
"Assumed: not yet measured", which is not why a price is assumed.

### H16. The only tile floor is a bathroom's (misleading)

`apply f.json room-0039 "Bath, tile floor" --source made-up --change` (living room) puts
"Toilet and bath accessories" on the living room, unpriced. There is no plain tile floor
for a room.

### H12. No allowance on a door, hardware or the house (a normal choice lost)

`set h.json door-0019 allowance 1500 $K` -> "a door cannot carry an allowance; it has no
area or length a rate could be on"; the job the same. A dollar allowance for a front door
or for hardware is what a homeowner is usually given.

### H4 and H11. Words (a word)

No way to find out what these mean: "standing seam", "wainscot", "veneer", "SF", "water
closet (2)" (a toilet), "lavatory (2)" (a bathroom sink), "air handler", "meter; panel;
receptacle (2)", "Running the job" ($60,172.20, the second largest part, with nothing
under it). "water closet" and "Toilet and bath accessories" name one thing two ways.
"Chosen:" lists "Underlayment paper, Joint compound, Joint tape, Board screws, Primer" as
things I chose.

## What held

- The fifteen "work, by part" figures add to $422,152.46, which is $355,347.19 x 1.10 x 1.08.
- The page and PDF carried the same price as each other; the HTML opened with no errors and
  asked for nothing over the network; it reads on a phone width (first screen only looked at).
- The copy for a party held no builder supplier name (`North Fork` 0) and none of the
  builder's unit figures searched for (2150, 1080, 38000, 9200); the `--for owner` page
  held no supplier, overhead or profit figure searched for.
- What I changed on my copy came back to the builder listed by thing, with my name and as
  Assumed, with the new clashes; `take --all` took it.
- With the brick unpriced the head of the page does say something is left out.
- Allowance arithmetic (8 x 614.72, 30 x 614.72, the over and under) worked by hand, agrees.

## Not run

The window (`buildos-app`), `tools/check.sh`, window demonstrations, any command-line
demonstration (two were read for how verbs are used). `take --only/--but/--use-copy`,
`copy --with hours/costs`, `--with price` page after an allowance beyond its PDF, BCF, IFC.
The HTML's "See through" was not opened; the 3D was looked at from the opening view only,
so stone on the north and east faces is not ruled out (H1). `compare` of the 22-thing copy
took about 1.5 minutes and `take` about 2 in the debug build; not timed in a release build.
Every finding with a command was run once unless it says done again.
