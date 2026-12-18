# Judgment of the manual's trade pictures (sections 12 to 17, cabinets card), 2026-12-08

Pictures read cold, from named seats; commands tried read-only with the frozen program on
`house2.json` and `price.json`. Findings first, then each seat. "Piece" = the manual's section
or the choice of picture; "program" = what the window or a command shows.

## Findings

**M1. trades-structure.jpg, the framer (and the engineer). Piece (caption) and program.**
The caption says "studs, joists, rafters, the beam on its two posts, each sized". Only three
labels carry a size: "LVL 3 1/2 x 11 7/8", two "6x6 post". No stud, joist or rafter shows a size
or spacing (2x6 at 16 in), and the one "joists: direction not said" tag sits mid-floor with no
telling which of the two floors it is. Sure.

**M2. trades-structure.jpg, the framer and the engineer. Program (picture choice).**
The beam and the two posts, the very things the section is about, cannot be found: the posts are
two hairline dark strokes, and the LVL label floats in the middle of the frame with no beam
visibly under it. At this distance a 24 LF LVL on two 6x6 posts is lost in the studs. Sure.

**M3. trades-foundation.jpg, the engineer. Program.**
"Pad 36 x 36" has no unit and no thickness; the model holds 18 in thick, 0.5 CY, but the pad has
no concrete cost line (`show pad-0298` gives volume only). The section says a selected footing,
wall or pad shows "its cost lines (the concrete by the CY)": for a pad there are none. Likewise
"foundation wall, 8 in concrete" does not give the wall's height (4 ft in the job). Sure.

**M4. trades-foundation.jpg vs caption, the engineer and the mason. Piece.**
The caption says the beam stands on "two 6x6 posts, each on a pad footing", but one pad is on the
picture (one "Pad 36 x 36" label); the second is not to be found. Likely hidden behind the wall;
either way the reader is told two. Likely.

**M5. trades-foundation.jpg / model (`show`), the engineer. Program.**
In the job the post's base is 0 ft above the floor (Assumed) while the pad's top is "1 ft below the
floor": a post that ends a foot above its pad. The picture does not show post or gap. A doubt.

**M6. section 12, command line, the engineer and the builder. Piece.**
"`plumbline show` gives each one's concrete" is true only with a thing named by its code
(`show job.json footing-0285`). Written as is it prints 4,794 lines; `show job "footing 1"` (the
label's words) answers "footing 1 is not in the job". Footings are in LF (136.00 LF, 10.07 CY) by
`takeoff` as promised, but `takeoff` lists no pad, no post and no beam: section 13's beam, and
section 12's pad, are in no takeoff line. Sure.

**M7. trades-electrical.jpg, the electrician. Program.**
Thirteen tags on the picture against 18 pieces in `takeoff` (Power 10, Lighting 8): five lighting
and five power "size not known" tags plus two "2 in power". He cannot tie tags to runs, and the
panelboard "200 A", meter socket, receptacles and lights that `takeoff` counts are not on the
picture or tagged at all: "his work" is the cable only. The strokes are hairline, and Power and
Lighting differ only as dark and pale violet. Sure.

**M8. section 14 text and takeoff, the electrician. Piece.**
`takeoff` says the cable is "0.4 in round, 8 pieces 89.25 LF" (Assumed) while every cable on the
picture reads "size not known". (The tag is a known choice; but the two places now disagree and a
reader who tries the command sees a size the picture says is unknown. Also 0.4 in is a jacket
diameter, not a wire size; he reads AWG.) A doubt.

**M9. trades-plumbing.jpg, the plumber. Program.**
`takeoff` gives hot water 1/2 in (8 pieces) and "size unknown" (3 pieces, 9.40 LF) and cold water
1/2 in (11 pieces); the picture shows one hot-water tag ("3/4 in hot water") and no 1/2 in
anywhere, and nothing reads "size not known" on hot water. He would take hot water to be one
sized run. The fixtures (lavatory, water closet, tub, sink) are grey blobs, untagged, and hide
the pipes behind them; underground drain and service (z below 0) are not on the picture.
Likely.

**M10. trades-plumbing.jpg, the plumber. Piece (picture choice).**
Layers list gives "Cold water 69.62 LF / Hot water 50.00 LF / Sanitary 54.80 LF / Vent 12.10 LF",
good and true to `takeoff`. But the vent "2 in vent" is a single green stroke from the roof
down and is the only one found; the text says nothing of fittings, and `takeoff` reports 6 to 10
places per system "where a run meets another ... with no fitting", which he would want to know
before trusting a priced rough-in. Likely.

**M11. roof-planes.jpg, the roofer. Program (picture) and piece.**
Two of four planes are labelled ("Plane 4 97 SF 8:12", "Plane 1 184 SF 8:12"); the other two are
hidden. No square (SQ) anywhere on the picture, though a roofer buys by the square; the text
promises SF and SQ only from `takeoff`, and `takeoff price.json` gives ONE total ("roof planes 4
562.47 SF, 5.62 SQ") and not each plane, so the text's "the roof's planes in SF and SQ" is not
what it gives. Plane numbers run 4 and 1 on neighbouring faces. Sure.

**M12. roof-planes.jpg, the roofer and the architect. Program.**
Eave green, hip orange, ridge purple, the manual says "in their own colours" and there is no key,
and no LF on the picture (88 / 56.28 / 8 in `takeoff`). The roof is flat grey with no covering,
so he cannot tell what he is looking at is shingle or metal (the outside picture shows standing
seam). Pitch "8:12" carries no sign of Known or Assumed; he must open the panel to learn it. Likely.

**M13. trades-outside.jpg, the finish carpenter. Program (trim command).**
`trim --pieces` calls the casing "Exterior casing, 5/4 x 4 cedar" and the corner boards
"5/4 x 6 cedar" but draws both at "3 1/2 in wide, 3/4 in thick ... the line names no size". The
names do name a size: a 5/4 x 6 corner board is 5 1/2 in wide and 1 in thick, not 3 1/2 x 3/4
(the fascia line is read, "1x8" gives 7 1/4 x 3/4). The picture's casing and corner boards are
thus thinner than the line he priced. Sure for the numbers.

**M14. trades-outside.jpg, the finish carpenter and the architect. Program.**
Sizes switch is off so no trim piece reads its width or length; the manual says to open a
panel. Stone meets lap siding at 3 ft with no water table, cap or belt board, and the corner
boards stop and start at the floor line (7 LF and 9 LF pieces); the windows have no sill and the
door no sidelight or hardware. He would not trust the picture as a trim schedule. The text says
"each is drawn from what the estimate prices on it" but the window muntin grid is drawn and nothing
prices a grid. Likely.

**M15. trades-outside.jpg, the homeowner. Piece and program.**
It looks like his house: the orange-brown cedar and grey-blue roof are a stand-in and nothing says
colours are not chosen; he would take them as the quote. The price strip reads "$468,050.22" with
"3 not priced" in small type beside it. One door only is visible while the text speaks of "the
windows and doors". Likely.

**M16. trades-foundation.jpg, the mason. Program.**
His work (stone veneer, "Stone veneer wainscot, 3 ft") is on the outside picture but unlabelled,
no LF, no height; on the foundation picture concrete walls and footings show a size but no wall
height (4 ft in the job) and no CY on the picture. A doubt.

**M17. cabinets.jpg, the finish carpenter (card only). Piece.**
The card is whole, not clipped, and readable: code table, appliances, key, countertop toggle,
the instruction. But the instruction says "type another start in Starts at. Then type the
boxes": no "Starts at" field and no box to type the codes in is visible on the card, so he
cannot see where to type. The message above reads "wall 6", a model word not a builder's. The
message also covers the lower-left corner of the plan. "Countertop" over its switch is small.
Sure for the missing fields (maybe not drawn until a wall is clicked: then the picture does not
show the card as the text describes it).

**M18. all trade pictures, the builder. Program.**
The strip says "3 not priced 3 lines unpriced / 89 to verify, $27,058.62 riding" on each trade
picture, and the trade pictures never say what that trade's own dollars are, nor how much of the
price is the foundation or the electric. He gets sizes but no money per trade on the picture; the
Layers list gives LF only. A doubt.

## Seats

**Engineer.** Serves him: footing "24 in x 12 in", wall "8 in concrete", beam size, "6x6 post"; `show` of a wall
says what it carries and stands on and that it is not an engineer's finding. Does not: no pad
thickness, no wall height, one pad of two, post and pad do not meet in the job, the beam is
invisible, no stud or joist sizes (M1 to M6).

**Mason.** Serves him: footing and wall labels and the 136 LF, 10.07 CY of footing in `takeoff`.
Does not: no height or CY on the picture, the stone has no label (M16).

**Framer.** Serves him: a real frame of studs, headers, joists, rafters, true to a frame, and
"joists: direction not said" is honest. Does not: no stud/joist/rafter sizes though the caption
says each is sized; beam and posts cannot be found (M1, M2).

**Electrician.** Serves him: runs alone, Power and Lighting LF in the list, "2 in power".
Does not: devices and panel not shown or tagged, tags do not tie to runs, "size not known" while
`takeoff` gives 0.4 in (M7, M8).

**Plumber.** Serves him: tag words are his ("3 in waste stack", "2 in vent"), systems in LF match.
Does not: unknown-size hot pipes are not shown as unknown, 1/2 in not shown, fixtures untagged,
open ends not shown (M9, M10).

**Roofer.** Serves him: plane area and 8:12 in his form, areas true by hand (184, 97; 562.47
SF). Does not: no SQ on the picture, `takeoff` gives no per-plane figure, no colour key, no
covering (M11, M12).

**Finish carpenter.** Serves him: the casing, corner boards and fascia are drawn and
`trim --pieces` lists each piece with its length. Does not: sizes drawn are not the sizes named
(M13), no water table or sill (M14), the cabinets card has no field to type in and says "wall 6"
(M17).

**Builder.** Serves him: every number he tried on the command line matched its picture except where noted;
LF per system. Does not: no money per trade on a picture, `show` without a code prints a book
(M6, M18).

**Architect.** Serves him: the outside picture reads as built; roof is a true hip. Does not: no
band, sill, water table or a rake to judge; roof covering absent from the roof picture (M12, M14).

**Homeowner.** Serves him: the outside picture, plain words. Does not: colours look chosen, the
price is easy to read as firm (M15).
