# The page any party opens, judged again (cloud judge, 2026-12-25)

Tip 58658701. `tools/quiet.sh cargo build -p buildos`. Jobs: h = `sixteen h.json`; a = `sixteen a.json --assembled`;
s = a made-up studio drawn at the command line (two levels, 5 walls, 2 doors, 3 windows, a cased opening, floors,
rooms, a hip roof, 6 pipes, a duct, cable, fixtures, a water heater, a beam, cabinets; starter assemblies; made-up
prices, "Paint" left unpriced; one allowance; overhead 13.7 %, profit 11.3 %). For each: `export page <job> <f> --for
<party>` (and `--for subcontractor --division 6|7|9|15|16`), `export owner`, `estimate`, `vif`, the party CSVs.
Chromium through Playwright, 1440x900 and 390x844, scripts on and off, network off.

## Worst first

| n | seat | finding | how bad |
|---|------|---------|---------|
| 1 | architect | no length or area of anything; a wall's height twice where its length belongs | very bad |
| 2 | project manager | 86 lines read Known on things that are Assumed or Unknown (the estimate too) | very bad: the fixed rule |
| 3 | supplier, subcontractor, PM | the program's own tags and the builder's working notes on their pages | bad |
| 4 | plumber, HVAC, electrician | things drawn and not priced are not on their page, with no word | bad |
| 5 | supplier | window rows read Known with a window's size Assumed; no sizes (469Y not built) | bad |
| 6 | framer, supplier | rows of 0 LF sent out to quote | middling |
| 7 | framer, roofer, plumber | "All Known" over "11 rows are on things still to verify"; which rows is not said | middling |
| 8 | homeowner | "this price rests on 35 things": 18 of them carry no dollars | middling |
| 9 | architect, builder | "check its position, its turned and its size" | small, plainly wrong |
| 10 | several | smaller things | small |

## Findings

**1. ARCHITECT: no length and no area of anything.** 0 "SF" and 0 "LF" on all three architect pages. A wall reads
`Outside, 6 in, 9 ft, 9 ft`: the height twice, the second where the length belongs (`buildos show studio.json
wall-0013` has plan length 28 LF). The sample's outside walls read `Outside wall, 6 in, 10 ft`. Floors, rooms, roof
planes (`6 in/12` only), pipes, the duct, the beam and cables have no size. A window has one only if its type's name
holds it (`Casement 3040`, `Awning 4020`; the sample's `Window 5 ft × 5 ft`). An architect cannot check a single
dimension against their drawings. Expected: each wall's length and height, each room's and floor's area.
`page.rs` `sizes_of` asks for "plan length" and "plan area"; why they do not arrive I did not trace.

**2. PROJECT MANAGER (and `buildos estimate` behind them): Known on what is not.** `export page h.json --for pm`:
86 lines carry no mark ("No mark: Known") on things the architect's page marks Assumed (81) or Unknown (5).
`Set and connected, heat pump, $7,800.00` is unmarked while the same page's "To verify in the field" says
$7,800.00 rides on the heat pump, and the HVAC man's page and the bid request say that row is Assumed.
`export estimate h.csv` line "heat pump" says Known; `buildos estimate` prints it with no `~`. Call 469 point 1
was applied to the subcontractor's and supplier's sheets, not to these. Jobs a and s: none. A PM would buy from it
as firm.

**3. SUPPLIER, SUBCONTRACTOR, PM: tags and working notes.** `Studio: its outline counts on wall 5 (wall-0017),
whose height is assumed; Bath: its outline counts on wall 2 (wall-0014) and wall 5 (wall-0017), whose heights are
assumed` is printed under joint tape, compound, screws, primer, paint, flooring, base and more: 9 lines of the
studio's supplier text, 22 of the finisher's, on a phone 5 to 6 lines of note to a 3-word row. On sub pages it
starts "its quantity:". The PM page's "Budget by division" is a wall of `leaves out 25 with no figure: wall-0013:
"Frame and sheathe the wall" (the line has no production rate (no production rate entered) and no price (no price
entered)); wall-0014: ...` several screens tall on a phone (34 lines of its text hold a tag such as `job-0001`).
The yard is also told the builder's own business: `floor: joists usually span the short way: say which way these
run`, `4 of its lines have no quantity: eave 1, ...`, `bath: less 6.3 ft behind 2 things set against the walls`.
Expected: the yard sees item, quantity, unit and waste; names people use, never `wall-0017`; the PM a count and
the list behind a fold. No price or markup is in these notes.

**4. PLUMBER, HVAC, ELECTRICIAN: what is drawn and not priced is missing, silently.** Studio: a water closet,
lavatory, shower, water heater, receptacle and ceiling light are drawn; none is on the `--division 15` or `16`
page, in its rows or its 3D. The electrician's page is two cable runs under "All Known". The only words are "212
other lines, in other divisions, are not in this list", which these are not. The homeowner's page does say "5
plumbing or light fixtures are drawn and not priced". A sub would bid the rough-in and no fixtures, and the builder
would not learn it. Expected: "drawn, not in this list: ..." with the things.

**5. SUPPLIER: a firm window of an unmeasured size.** Studio: window 3 (Awning 4020) has width and height Assumed
and is first on the list to verify among windows ($7,236.68 riding). `Window unit 3 EA`, its flashing and its
treatment are unmarked (Known) on the page and in `export supplier` (CSV line 28). No window, door, stud, plate,
sheet, pipe or duct size anywhere a yard or sub reads, no total LF per group, "wall 1" or "south wall" twice with
no level, plumbing and HVAC mixed (call 469 point 7, contract 469Y: not in this tip).

**6. FRAMER, SUPPLIER: 0 LF to quote.** Studio: `Sill, 2x4 | 0 LF | Assumed` on the yard's page; `Headers, two
plies, wall 4, 0 LF` and `Rough sills, 2x6, wall 4, 0 LF` (unmarked: Known) on the framer's. The estimate says
"the line's quantity is 0, so it comes to nothing"; the pages send the row.

**7. FRAMER, ROOFER, PLUMBER: "All Known" and then not.** `--division 6` and `7` on h head "Scope: All Known" and
foot "11 rows" (6 for the roofer) "are on things still to verify on site". No row is marked, none is said to be
which, and what to verify (holes to cut in a north wall, for one) is nowhere on their page. h `--division 16`: 16
rows Assumed, "7 rows are on things still to verify". `--division 15` on s: 6 said, 5 marked.

**8. HOMEOWNER: things with no dollars counted in the dollars.** s: "$71,633.49 of this price rests on 35
things"; 18 of the 35 questions in `buildos vif` say "no dollars yet". (First judgment 10; not mended.) With 107
items unpriced the homeowner also reads "Doors and windows $366.08" for two doors and three windows: the page does
say what it leaves out, under the price.

**9. ARCHITECT, BUILDER: "its turned".** "Still to verify on site", cabinets: `Measure its height above its level;
check its position, its turned and its size.` Also in `export vif`'s wording.

**10. Smaller.**
- Decimals no trade writes, still: `43.6667 LF`, `3.9786 lb`, `13.8125 SF`, `1,120.0644 SF`, `0.4596 pail`
  (ruled to the pass of words).
- HVAC: s's duct is drawn pale grey, not in the key; on h the plumber's page still carries Wiring and Conduit.
- Architect: the 3D draws `Casement 3040` and `Awning 4020` as two-sash double-hung windows (first judgment 11).
- Roofer: the see-through roof reads as grey glass, so their own work is the faintest thing. Framer: no stud or
  joist in the 3D; the studio shows a beam and two doors. Electrician: devices very small. (STATUS has these.)
- PM, empty job: a list of 22 names "Nothing in these: ..." where the others say "Nothing yet".
- Homeowner: no page says who the price is from (no builder's name).
- Homeowner: "1 opening is drawn and not priced" stands under "Yours to decide"; there is nothing to decide.

## The first judgment's findings, one by one (call 469)

| first | now |
|-------|-----|
| 1 sub rows "All Known" | mended on the sub's page and request: no unmarked row on a thing the architect's page marks Assumed or Unknown, h, a, s. The same fault is on the PM's page and the estimate (2 above); the head still says "All Known" over listed rows (7) |
| 2 web page and PDF differ | mended: same words, same order, allowances on both (s, h) |
| 3 sample price reads firm; PM totals | mended: "Not firm yet" on h web and PDF; PM says "Overhead, profit and the price are not on this page"; Allowances row marked |
| 4 yard cannot quote, sizes | open (469Y); window firmness open (5) |
| 5 sub: no sizes, no totals | open (469Y) |
| 6 house does not open on their work | mended: divisions 6, 7, 9, 15, 16 open seen through; framer's and roofer's own work still hard to see |
| 7 markup from an allowance | as ruled: $891.00 price, $750.00 allowance still gives 891/750; the page no longer says "no overhead or profit" |
| 8 verify list on the homeowner's page | mended |
| 9 PDF plotter lettering | mended: Helvetica, can be searched; "Not firm yet" bold; no old producer name |
| 10 homeowner words | mended: "Price", "the roof", "Allowance: Floor, Tile"; open: dollarless things counted (8) |
| 11 3D leaves out listed things | mended: "Not in 3D" on the row and a count; window drawn as double-hung still |
| 12 two "Foundation" switches, covered button | mended ("Foundation level"; at 1000x700 nothing covers the buttons) |
| 13 decimals | open (words pass) |
| 14 PM stops at job cost | mended |
| 15 empty and long | mended but for the PM's empty list; a 300-letter title is cut with "..." at the top and whole below |
| 16 looks | mended: cold, hot, waste, vent told apart, cable violet; scripts-off says so |

## What held

- Figures: the homeowner's parts add to the price on s, and the price is the estimate's on h ($468,050.22), a
  ($425,982.21), s ($106,477.55); h PM cost types add to $393,981.66. The riding figure is vif's cost carried to
  price on h, a, s. I did not compare every row of every page with its CSV (`demos/page.sh` does).
- Hiding: no figure with cents over $2 from s's estimate is in the source or the unpacked 3D of any s page but the
  PM's (the owner's holds its price and allowance only). h and a pages hold a few small numbers (0.86, 1.05, 1.85,
  8.75, 80.75) and no dollar sign; I read them as quantities and did not trace them.
- No request and no error on any page at either width, scripts on or off; nothing runs off the side.
- A row pressed turns the house to the thing and names it (receptacle, north wall, heat pump).

## Not run

The workspace tests, gates, demonstrations, the window, a real phone, a browser other than Chromium. Not every page
was looked at as a picture: pictures read were the homeowner's (h, s; web and PDF), architect s, sub 15 s, sub 6,
7, 9, 16 s, sub 6, 7, 15, 16 h, PM h and s, supplier s at phone width, and four long phone pages in part.
