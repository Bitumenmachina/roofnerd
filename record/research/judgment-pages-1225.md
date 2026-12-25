# The page any party opens and the homeowner's page, from five seats (cloud judge, 2026-12-25)

As it arrived, whole. The judge applied hand-backs 396P and 461H to its own copy on 2df5a7d9 (they are on the branch since, e3ff5396). What is decided is call 469.

```
JUDGMENT: the page any party opens (396P) and the homeowner's page (461H). Part 1 of 1.

SETUP
Commit 2df5a7d9 on claude/hopeful-cannon-kng8eo. 396P.diff applied with git apply --3way (it fell back to direct application, no conflict). 461H.diff conflicted in crates/cli/src/main.rs (2 places), crates/world/src/lib.rs (1) and docs/using.md (1). I kept both rows and used your sentence. In main.rs the two `export` arms share one closing brace, so taking both sides as they stand does not compile: a `}` goes after `return page_out(args);`. `tools/quiet.sh cargo build -p buildos`: built in 4 min 42 s. README: rustup and the C tools were already on the machine, so I ran only its build step, for one package, on this checkout. I did not run the apt or rustup lines, a fresh clone, or the window.
Jobs: h = `sixteen h.json`; h2 = `sixteen h2.json --assembled`; c = my cottage, 24 by 16 ft (4 walls, door, window, floor on an allowance, room, hip roof, pipe, cable, sink; made-up prices; roof, door and room left unpriced); un = the cottage with starter assemblies and no prices; empty; allowance only; c with a 300-character accented title. Nothing is committed or pushed.

FINDINGS, WORST FIRST

1. SUBCONTRACTOR (plumber, HVAC, electrician): the page says "All Known" over work the same job says is not.
`export page h.json h-sub15.html --for subcontractor --division 15`. Under "Scope" it reads "All Known", 148 rows, none marked. The architect's page of the same job marks the things those rows are on: 78 Known, 65 Assumed, 5 Unknown. 62 of the 148 rows are on things in the list to verify. Example: "hot to the kitchen sink, piece 2 of 3, 4.9 LF" is Known here and Unknown for the architect; the first-floor trunk is "Duct 16 in x 8 in, assumed" there and Known here. Division 16: "All Known" on 24 rows, 16 of them not Known for the architect. h2 division 15 is the same (148 Known, 70 not).
On one small job: the kitchen sink in c is Assumed on the supplier's page and on the architect's, Known on the subcontractor's.
Cause as I read it: export.rs gives the bid row the quantity's status alone (`sure(q.status)`); the supplier's row also takes the thing's (`stands`). So the bid request sheet has it too. The page makes it louder, with "All Known" at the head and "No mark: Known" at the foot.
The sub gets no list to verify and is not told one exists. A plumber would bid 148 rows as firm, with a pipe of unknown type and the water heater in the same space as three cold lines (vif has all of it). This breaks "nothing shown as Known when it rests on something that is not".

2. HOMEOWNER: the web page and the PDF do not tell the same story, and the web page leaves out the allowance.
`export page c.json c-owner.html --for owner` shows "Price $9,220.10 Assumed", then "Drawn and not priced: ...". The word allowance is nowhere in the file, though $2,880.00 of the price is one. The PDF of the same job lists it. Also missing from the web page: the parts of the work, "Contract price", "The price covers everything drawn", the dollars still riding, "Price good until". 461H's page has not been joined at `owner()` in page.rs, so the page a homeowner opens on a phone is the poorer of the two. Words differ as well: "Price" and "Contract price"; "4 hips and 1 ridge" and "5 roof ridges"; "Still to verify on site" and "Still to be checked on site".

3. HOMEOWNER: the sample's price reads as firm when it is not.
h-owner shows $468,050.22 with no mark, and the foot says "No mark: Known". Under it are 85 things to verify. The PDF has no "Not firm yet" line either, while its own lower line says "$20,268.02 of this price rests on 85 things". h2's PDF does say "Not firm yet". Two pages for one house, one firm and one not, with about the same dollars unchecked ($20,268.02 and $20,572.14).

4. SUPPLIER: a yard cannot quote from it, because sizes are missing.
h2-supplier (59 rows): "Window unit 17 EA", though the architect's page shows six sizes (four 5x5, four 4x5, four 3x4, two 4x4, two 4x3.5, one 5x4.5). "Interior door, prehung 8 EA" is two widths (2.5 ft and 2.67 ft). No length on "Stud, 2x6 389 EA", "Stud, 2x4 136 EA", "Plate, 2x6 66 piece", "Joist, 2x10 31 EA", "Rafter, 2x8 68 EA"; no size at all on "Header 198.36 LF"; no thickness or sheet size on "Gypsum board 228 sheet", "Wall sheathing 81 sheet", "Subfloor 35 sheet". h-supplier is worse: one row for all 17 windows, and work in place of goods ("Gypsum board, hung and finished 2,253.49 SF", "Ceiling, gypsum board and paint"). Most of this is the supplier sheet as it stands today, but it is what the page sends.
Firmness: in c the window's width and height are both Assumed, and "Casement window 1 EA" is Known with no size. The yard would quote a firm window of a size nobody has measured.

5. SUBCONTRACTOR: no sizes, no totals.
Not one of the 148 rows says a pipe or duct size: "water service, piece 4 of 4, 14.9 LF, Cold water". The drawing knows the size (the architect's page prints duct sizes). Each fold gives "63 places" and no total LF. Plumbing and HVAC are mixed: "Set and connected 21 places" is 13 HVAC and 8 plumbing; "Fitting, installed 41 places" is 11 HVAC, 29 plumbing and 1 on Power. That last is an electrical fitting in the mechanical bid. The plumber adds 63 rows by hand and still cannot price them. Framer (`--division 6`): two "south wall", two "east wall" and so on, 400 SF and 360 SF, with no level; h2 gives stud and plate counts with no length. "Cabinets and countertops" and "Base and trim" sit in the framer's list. Fascia and soffit (8 rows) cannot be clicked, and nothing says why.

6. SUBCONTRACTOR: the house does not open on their work.
Every party's page opens on the same closed house, lap siding and metal roof. A plumber sees no pipe until pressing See through or a row. The list is their own first; the 3D is not. Once a row is pressed it is good: walls go clear, the piece is ringed and named.

7. HOMEOWNER: overhead and profit can be read off a price that is all allowance.
Allowance-only job, overhead 10 %, profit 8 %: `proposal` prints "All of the work $891.00" and, below, "Allowances in this price: Floor 1 $750.00". 891 / 750 = 1.188, the builder's markup exactly. The builder's hand-back says so too; it is still against the page's own promise ("no overhead or profit on it").

8. HOMEOWNER: the list to verify is not for them.
h-owner has 85 rows such as "first-floor trunk, west, elbow 1: Measure its connection 1 size and its connection 2 size", "waste from tub 1, elbow 2: Check its size", "hall partition and branch to living west: One passes through the other: a hole to cut". 24 are holes to cut, 6 are things in the same space, and 49 name an elbow or a tee. A homeowner would read it as 85 mistakes in their house, or as jobs they are asked to do. Nothing on either page says what they must decide. "Casement 3040" stands under a place called "The job".

9. HOMEOWNER: the PDF looks like a plotter drawing.
All capitals in a thin single-stroke letter, small lines in pale grey: "Not firm yet: some figures in it are assumed", the most important sentence, is the faintest on the page. The web page beside it is set in clean type. `pdftotext` on the PDF returns nothing: the figures are line work, so they cannot be searched, copied or read aloud. The Producer field still says "plumbline".

10. HOMEOWNER: words on the PDF.
c is a house with no roof, door or room priced, headed "CONTRACT PRICE $9,220.10"; the roof is only said lower, as "4 roof slopes", "4 roof edges", "5 roof ridges are drawn and not priced". They would ask for "the roof". "Floor 1" as an allowance does not say what it buys. "$8,983.18 of this price rests on 14 things": 5 of the 14 (the roof and its planes) carry no dollars. A price nobody has firmed up is still called Contract price.

11. ARCHITECT: the 3D leaves out things that are on the list, and does not say so.
"hot to the kitchen sink, elbow 1" and "elbow 2" are listed, Unknown, and have no shape in the 3D file. The file's own data records that, along with the plain boxes, roof planes with no thickness and missing window frames; the page shows none of it. The window bars and door panels, which the builder says the viewer draws on, read as design: my "Casement" is shown as a double-hung.

12. ARCHITECT and BUILDER: two switches called "Foundation" in Show, one a trade and one a level. In a window 1000 px wide by 700 high, the open Show panel lies over "See through" and it cannot be clicked.

13. SUPPLIER and SUBCONTRACTOR: decimals no trade writes.
Supplier: "1,120.0644 SF", "2,008.8282 SF", "2,115.9064 SF" (h); "17.8457 lb" of screws, "510.352 lb", "2,053.6852 SF", "0.381 roll worked out" (h2). Subcontractor: "1.6971 LF", "1.0198 LF", "2.0741 CY", "99.285 LF". On the supplier's page 5 distinct figures in h and 4 in h2 have three or more decimals.

14. PROJECT MANAGER: the page stops at "Job cost $393,981.66" and does not say that overhead, profit and the price ($468,050.22) are left off. It is the PM sheet's own content, but he will compare it with the owner's page. The Allowances row carries no status, so by the foot's rule ("No mark: Known") it reads Known; the estimate marks it Assumed, and it is $2,880.00 of c.

15. ALL: empty and long.
The empty job's supplier and subcontractor pages are a heading ("To quote", "Scope") with nothing under it, not even "nothing yet". On a phone a 300-character title runs down over the house. In the PDF, characters it has no letter for become "?" (the command says so when it writes).

16. ALL, the look: plain boxes and one blue for pipe. From outside it hurts nobody; it is quiet, with room, and reads as a house. HOMEOWNER: inside, a tub, a vanity and a water heater are the same grey block, so a room cannot be recognised. PLUMBER: hurt most; cold, hot and waste are one blue, thin cable is red, and a red line reads as hot water. ELECTRICIAN: the meter and panel are blocks, readable once named. FRAMER: there is no framing in the 3D at all. ARCHITECT: no eave thickness and no trim, so the roof edge is not theirs as drawn. SUPPLIER: little harm. Short stray ticks show at wall seams beside openings.

WHAT HELD
- Figures. h PM page: 432 lines add to 393,981.66, the estimate's job cost; h2: 830 lines add to 358,570.88. Cost types and job cost match the estimate in h, h2 and c. By hand on c: wall 1 is 24 x 9 = 216, less door 20 and window 12 = 184 SF; x 2.37 = 436.08. Overhead 7,761.03 x 10 % = 776.10. Profit 8,537.13 x 8 % = 682.97, price 9,220.10. The riding figure: (7,578.63 - 2,880.00) x 6,340.10 / 4,881.03 + 2,880.00 = 8,983.18. All agree.
- Hiding. I searched each page and its unpacked 3D data for every dollar figure with cents that the estimate prints. The owner's holds only the price; the architect's none. The four pages with a hit hold only 1.85, 80.75 or 8.75. 80.75 is a quantity on that page (sheets of sheathing); I did not trace 1.85 and 8.75. Figures without cents were not searched for.
- Network. No http, src=, href=, fetch, socket or import in the eight c pages; opened with the network off, six pages (c owner, architect, division 15; h owner, supplier, division 15) at both sizes drew the house with 0 requests and 0 errors, and nothing ran off the side.
- Size: c 77 to 87 KB, h 498 to 660 KB, h2 up to 848 KB (PM); PDFs 2 to 17 KB.
- Scripts off (h owner and division 15): title, price and every fold are there; the house and its buttons are gone, a blank band stands in their place, and no line says why.
- Every switch, trade and level, changes the picture; drag and wheel work; Whole house comes back to the same picture.
- Refused plainly: division 13 with nothing in it; division 17; `--for plumber`; no `--for`; `--division` for the supplier or architect; writing over the job file. A title with <b>, & and quotes reads as typed.
- Nothing priced: "no price yet" and "no figure yet", never $0.00.
- demos/proposal.sh and demos/page.sh on the merged tree: 72 PASS and exit 0 each. Neither catches findings 1 to 5.

NOT RUN
The workspace tests, the window, the gates, tools/check.sh, a real phone, any browser but Chromium, IFC. I did not compare every row of every page with its CSV myself (page.sh does that). Pictures read: h owner, PM, division 6, 15 and 16; c architect; h2 supplier; un and long-title owner; four PDFs. Not looked at as pictures: the empty job's pages, h2 for the other parties, and c's owner and subcontractor pages.
```
