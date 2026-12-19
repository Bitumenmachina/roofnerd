# The finish trades in the sample house, from their seats (2026-12-19)

A judge that did not build it (Opus), on the program with contract 410B merged (the
lead's tree before its commit; the sample of `sixteen --assembled`, price $423,742.03).
Seats: the drywall subcontractor, the painter, the insulator, the flooring installer,
the estimator, the homeowner. Ruled in call 414. Its notes are below as it wrote them;
where it says "by my knowledge" no source was opened.

# Judge 410B notes

Setup: `./buildos sixteen j.json --assembled` wrote j.json; `./buildos estimate j.json > est.txt` (2435 lines).

## Recap (est.txt line 1335) matches hand-round7.md exactly
Material ~$123,336.42 354 lines; Labor ~$46,734.56 148 lines ~841.4611 hr; Job cost $356,685.21 709 lines; OH $35,668.52; Profit $31,388.30; Price $423,742.03. HELD.

## Lines checked (est.txt) - held
- east wall wall-0011: board 9 sheet (248*1.1/32=8.525->9), paint 1.24 gal (248/200), Insulate 1.6533 hr x48=79.36, Hang 8.2667x56=462.9352->462.94, Paint 2.48x52=128.96. HELD.
- hall partition wall-0014: board 22 sheet (615.4144*1.1/32=21.155->22), paint 3.0771 gal, hang 20.5138x56=1148.7728->1148.77, paint 6.1541x52=320.0132->320.01 HELD
- partition at 24 wall-0016: 216 SF: 8 sheet (7.425), 1.08 gal, 7.2x56=403.20, 2.16x52=112.32 HELD
- living room-0039: 22 sheet, 3.0736 gal x46=141.3856->141.39, 24.5888x56=1376.97, 7.684x52=399.568->399.57 HELD
- bath room-0041: 2 sheet, 0.2677 gal 12.31, 2.1416x56=119.93, 0.6692x52=34.80, floor 4.4616x56=249.85 HELD
- no old "Ceiling, gypsum board and paint" line left in est.txt (grep) HELD

## Findings (as I go)
B1 INSULATOR (and builder). No ceiling/attic insulation anywhere. `grep -i insul est.txt`: only "Batt insulation" + "Insulate the wall" on the 8 outside walls. The second-floor ceilings (5 rooms, ~1,058 SF) now get board and paint but nothing above them is insulated; roof planes (plane-0073..76) carry sheathing, underlayment, standing seam, rafters only. Also no ceiling joists drawn/priced to hang the 2nd-floor ceiling board on (hip roof, rafters 2x8 at 24 only). Sure. Money: ~1,060 SF attic batts/blown R-38-ish my knowledge ~$1.2-2.0/SF installed => ~$1.3k-2.1k missing, plus ceiling joists.
- All 148 labor lines (est.txt, excluding Superintendent): hours x wage rounded half-up equals the amount on every line (0 mismatches); sum 841.4611 hr, $46,734.56 = recap. HELD.
- Yard sheet q.csv: Gypsum board 241 sheet 26 lines; Paint 33.0479 gal 26 lines; no ceiling row. HELD (= hand).
- First-floor paint by hand: outside walls 1195.99 + partitions 2x 1194.0644 + ceilings 1057.9532 = 3448.0176 SF /200 = 17.2401 gal; the 13 first-floor lines add to 17.2402 (line rounding). HELD.
- Paint labor and gallons rest on the same areas (e.g. south wall 329.99 SF: 1.65 gal and 3.2999 hr). HELD.
- Sources: j.json holds "Assumed" + "made-up price book" on each new rate and wage; `show` marks them ~ but prints no source.

B2 DRYWALL HANGER (and painter). Outside walls are boarded and painted on their full floor-to-floor height while the ceiling is lower. `show j.json wall-0010`: height 10 ft (top level second floor); partition wall-0014 height 9 ft; on the second floor outside walls 9 ft (wall-0045/46) vs partitions 8 ft (wall-0049). The rooms' own "wall area" (show room-00xx) adds to 2,307.8 SF on the first floor and 2,030.07 SF on the second; the walls' boarded areas (net_area outside + 2*net_area partitions) add to 2,390.05 and 2,103.56. Two figures for the same surface disagree by 82.2 + 73.5 = ~155.7 SF (the ~1 ft band above the ceiling on 136 LF of outside wall each floor, less corner overlaps). Moves ~5 sheets, ~5.2 hr hang, ~1.6 hr paint, ~0.8 gal: ~$450. Small money; the point is one surface, two arithmetics. Fairly sure (inferred from heights; the model may intend the ceiling at the wall top, but then partitions are 1 ft short of it).
- Empty job e.json: new, level, type, wall --closed, room, import assemblies starter, apply walls/rooms: every new labor row shows 'no figure ... ? the line has no production rate (no production rate entered) and no price'; recap Labor 'no figure ? 24 lines to price'. No silent $0. HELD.

B3 DRYWALL SUB / PAINTER / FLOOR SUB. The finish trades cannot get their scope as a sub. `export subcontractor j.json s9.csv --division 9` -> "2 rows", "202 other lines, in other divisions, are not in this list": every board, paint, insulation and flooring labor row is cost type Labor (own forces), so the subcontractor lens holds none of it (grep board/paint/hang/insulat/flooring in s.csv = 0). In residential work these four are nearly always subbed (my knowledge). The PM sheet p.csv has them but as hours only: "south wall,Hang and finish the board,Labor,,10.9997,hr,..." -- the 329.99 SF the hours rest on is not on any exported sheet; a hanger quotes by SF of board. The SF appears only in `show`. Sure. Hours: n/a; it is the sub's whole job.

B4 DRYWALL HANGER. Finishing materials are missing: no joint compound, tape, corner bead, screws/adhesive anywhere (grep est.txt). "Hang and finish" is labor only; material is just "Gypsum board". ~7,712 SF of board (241 x 32); at my-knowledge ~$0.10-0.15/SF ~ $770-1,160. Also no jamb returns at the 26 windows/doors on 6 in walls (net area deducts the whole opening). Sure on absence.

B5 DRYWALL HANGER. The job never says WHAT board: one material "Gypsum board" on every wall and ceiling, baths and wet walls included (show room-0041: Ceiling board made of Gypsum board). No 1/2 vs 5/8, no ceiling board (5/8 or sag-resistant 1/2 at 24 in o.c.), no moisture-resistant in the two baths, no cement board behind the two tubs (fixture-0155, -0158) -- the tub walls are boarded and painted as plain wall. No garage and no stair in the model, so type X never arises here. Sure.

B6 PAINTER. No primer anywhere; "two coats" at 200 SF/gal does not say primer + finish or two finish coats. New board takes a PVA prime (my knowledge): if it is prime + two, gallons ~+50% (~16.5 gal, ~$760) and hours ~+40%. Also nothing paints doors, casing, base and trim, window trim, or the outside (lap siding, corner boards, exterior casing): grep finds no such paint line. Sure on absence.

B7 FLOORING INSTALLER. Flooring has no waste: q.csv "Hardwood flooring,1955.8907,SF,7,Known" = the bare floor areas; tile 160.0157 SF = bare areas; board carries 10 % waste, floors 0. My knowledge: hardwood 5-10 %, tile 10-15 %: ~$1,000-1,500 hardwood, ~$100-150 tile. No underlayment/felt, no sleepers or plywood/vapor retarder for hardwood laid over the first-floor SLAB (floor-0009 is slab on grade; living room, kitchen, office hardwood on it), no backer, thinset, grout, no transitions/thresholds. Quantity is shown Known (no ~) though it is a room's area with no waste decision. Sure.

B8 INSULATOR. Beyond B1: no rim-joist insulation, no slab-edge insulation, no sound batts at the bath walls / wet walls or the floor between storeys, no vapor retarder. Sure on absence.

B9 ESTIMATOR. No verb shows where a rate came from. j.json has "status":"Assumed","source":"made-up price book" on each new production rate and wage, but `estimate`, `show`, `lines`, `vif` never print the source (grep "made-up price book" est.txt = 0; show wall-0011 = 0). Only the ~ mark. Probably not new to this change. Sure.

B10 ESTIMATOR (low). Cabinets and countertops are Div 12 Furnishings (p.csv) but "Set the cabinets and tops" is Div 6 Wood and Plastics: the material and its install sit in two divisions. Also tops are usually set by the fabricator in their price (my knowledge): possible double.
B11 (low). Same-unit lines print differently: "Paint, inside face, two coats ~1.24 gal" vs "Ceiling paint, two coats ~3.0736 gal".

B12 HOMEOWNER. room-0039 living room lines read plainly (flooring, base, ceiling board, ceiling paint, hang, paint, lay). But the room's walls -- their board and paint -- are not under the room; they sit under "south wall", "hall partition" etc., which run through several rooms. A homeowner cannot see what the living room's walls cost. `show room-0039` "comes to, detail" leaves them out. Medium.

## Rates (my own knowledge, not a source)
Hang+finish 30 SF/hr (~0.033 hr/SF): within the usual 0.025-0.035 for hang plus level 4 finish; believable, a little slow. Ceilings 25: believable. Paint two coats 100 SF/hr walls: slightly fast with cut-in (I'd say 70-100), 80 ceilings OK. Batts 150 SF/hr: conservative (crews do 200-400). Hardwood 25 SF/hr nail-down prefinished: OK. Tile 12 SF/hr: OK if grout included. Cabinets 16 hr for a whole kitchen as 1 EA: light; no box count.

## hand-round7.md checked: recap moves (-3,907.08 material, +23,584.76 labor, +19,677.68 job cost), OH/profit/price, the trade split (sums to 23,584.76 / 428.4025 hr), line counts (+71 labor, +20-10 material), 78 ceiling sheets: all HELD. One slip in its text: room-0070 is called "hall partition, closet"; the program calls it "hall closet".
