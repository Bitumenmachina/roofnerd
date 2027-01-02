# Index of DECISIONS.md

Written by `tools/index.sh`; not edited by hand. Every heading of `DECISIONS.md` and the line it
starts on. A call with "as built" in its heading is the record of what was made.
In the calls, `plumbline/` is the folder the program stood in until call 395: it is the root now, with its documents in `docs/` and this record in `record/`.

| Line | Heading |
|---:|---|
| 16 | What the starting landscape had wrong or missing |
| 34 | Every candidate, rated |
| 76 | Calls |
| 78 | 1. The world: build on `bevy_ecs` 0.20.1, on its own |
| 87 | 2. The 3D window: build on Bevy 0.20. Proven on a virtual display (see call 23). |
| 108 | 3. Roof from a footprint: borrow BIMCraft's weighted straight skeleton |
| 130 | 4. BIMCraft as a whole: borrow from, do not build on |
| 139 | 5. Saved job: write. IFC5 is the pattern only. |
| 145 | 6. IFC parsing and IFC4 export: write the export; link no parser |
| 151 | 7. Solid geometry kernel: none |
| 160 | 8. Constraint solver: not used |
| 165 | 9. Spreadsheet: build on `rust_xlsxwriter` for XLSX out; IronCalc is the formula-engine candidate |
| 183 | 10. Plans and images to trace: build on `hayro` for PDF, `image` for images |
| 188 | 11. Takeoff and estimating projects: reference only or not used |
| 196 | 12. Capture: no call until the owner rules on D7 |
| 200 | 13. This project's own license: MIT OR Apache-2.0 |
| 204 | 14. Platform exceptions to "Rust by default" |
| 210 | 15. Model calls made in D1 (ours to make; recorded so they can be overruled) |
| 238 | 16. Units: held as entered, converted only for arithmetic (owner ruling, 2026-11-10) |
| 287 | 17. A roof's lines are read off its planes: write (D2 groundwork) |
| 306 | 18. Low-slope solvers already exist in the owner's earlier program: borrow candidate |
| 332 | 19. Calls made fixing what the third judgment found |
| 355 | 20. Calls made fixing what the fourth judgment found |
| 374 | 21. Model calls made in D3 (ours to make; recorded so they can be overruled) |
| 415 | 22. Calls made fixing what the fifth judgment found |
| 430 | 23. Decisions made on the way to the 3D prototype (the owner handed them over) |
| 472 | 24. Calls made fixing what the sixth judgment found |
| 499 | 25. The windows drawn again (owner, 2026-11-11: the prototype "looks cheap and tacky") |
| 554 | 26. The whole building, not the roof alone (owner, 2026-11-11) |
| 624 | 27. Calls made fixing what the eighth judgment found |
| 647 | 28. What was already on the machine and was not read (owner's question, 2026-11-11) |
| 706 | 29. The building model re-based on BIMCraft: what each thing becomes (2026-11-11) |
| 860 | 30. Model calls made in D4, macro to micro (ours to make; recorded so they can be overruled) |
| 904 | 31. Calls made fixing what the ninth judgment found (2026-11-11) |
| 945 | Call 32. D5: the estimate sheet, the recap, materials and suppliers (2026-11-11) |
| 996 | Call 33. The tenth judgment: what was decided in fixing it (2026-11-11) |
| 1024 | Call 34. Drawing and editing: the undo history (2026-11-11) |
| 1041 | Call 35. Drawing and editing: the verbs (2026-11-11) |
| 1069 | Call 36. Drawing and editing: snapping (2026-11-11) |
| 1090 | Call 37. The eleventh judgment: what was decided in fixing it (2026-11-11) |
| 1122 | Call 38. Drawing and editing: the tools in the window (2026-11-11) |
| 1164 | Call 39. Fittings, connections and a run cut in two (2026-11-11) |
| 1209 | Call 40. Clash detection (2026-11-11) |
| 1247 | Call 41. The twelfth judgment: what was decided in fixing it (2026-11-11) |
| 1300 | Call 42. Patrick's rulings of 2026-11-11, as he gave them, and how they were folded in |
| 1383 | Call 43. Plans under the tracing: what is built on, and the plan set (2026-11-11) |
| 1437 | Call 44. The thirteenth judgment: what was decided in fixing it (2026-11-11) |
| 1511 | Call 45. Tables brought in: what is built on, and what each table is (2026-11-11) |
| 1556 | Call 46. The fourteenth judgment: what was decided in fixing it (2026-11-11) |
| 1618 | Call 47. A model brought in: what is read, and what is listed instead (2026-11-11) |
| 1659 | Call 48. The language pass: one place where every word on screen is said (2026-11-11) |
| 1689 | Call 49. Field entry: what a laser types, and what a measurement does to the job (2026-11-11) |
| 1765 | Call 50. The fifteenth judgment, part A: what was decided in fixing it (2026-11-11) |
| 1860 | Call 51. The sixteenth judgment: what was decided in fixing it (2026-11-12) |
| 1921 | Call 52. The fifteenth judgment, part B: the words on screen (2026-11-12) |
| 2002 | Call 53. Floors, rooms and roofs drawn in the window: what is ported and what each tool does (2026-11-12) |
| 2035 | Call 54. The verify-in-field list: what a question is and what rides on it (2026-11-12, before it is built) |
| 2068 | Call 55. The screen, redrawn: what building games get right, and what is taken from them (2026-11-12) |
| 2182 | Call 56. Bringing in from the window, and a new job from the window (2026-11-12) |
| 2212 | Call 57. Patrick, 2026-11-12: the words are mine to choose; the focus is all sixteen divisions; the house is dressed |
| 2294 | Call 58. The house is dressed in what the estimate prices (2026-11-12) |
| 2347 | Call 59. What the seventeenth judgment changed, and why (2026-11-12) |
| 2418 | Call 60. Assemblies: a starter library, picked from a list, and one word for it (2026-11-12) |
| 2456 | Call 61. A figure is named by its words; a run cut in two is one length (2026-11-12) |
| 2483 | Call 62. Patrick, 2026-11-12 (later): the window is to feel like Google Earth and look like glass with depth |
| 2551 | Call 63. What the window is rebuilt from: two surveys, and the numbers taken (2026-11-12) |
| 2609 | Call 64. A tool picked shows the sizes it will place, every time (2026-11-12) |
| 2636 | Call 65. A fixture or a piece of furniture is written to the BIM file as the sort IFC names (2026-11-12) |
| 2669 | Call 66. From judge 19's notes: how sure a clash is shows on its mark; one count; places and prompts reworded (2026-11-12) |
| 2711 | Call 67. After judge 19's report: nothing is lost or left out without a word, and what the first pictures showed (2026-11-12) |
| 2751 | Call 68. The house is lit by a sun and by its sky (2026-11-12) |
| 2792 | Call 69. Patrick, 2026-11-12 (night): one snapshot of each of seven trades |
| 2823 | Call 70. A strip footing is a kind of its own, held as a wall is (2026-11-12) |
| 2864 | Call 71. A wall whose framing is priced can be drawn as its frame (2026-11-12) |
| 2901 | Call 72. The finish can be taken off the walls, and what keeps the water out is seen (2026-11-12) |
| 2928 | Call 73. The base in a room is drawn where it is priced (2026-11-12) |
| 2952 | Call 74. The made-up whole house has its foundation drawn, and priced by what is drawn (2026-11-12) |
| 2980 | Call 75. Patrick, 2026-11-13: each of the sixteen divisions will have its own AI harness |
| 3014 | Call 76. Patrick, 2026-11-13: the two rulings on harnesses stand, and the repository is to be left clean for the next run |
| 3036 | Call 77. Walls whose heights are equally sure are said in one sentence (2026-11-13) |
| 3048 | Call 78. Where a run's height is taken to, and what the sixteen leave out, said plainly (2026-11-13) |
| 3067 | Call 79. A detail of one line that cannot be extended says "its one line" (2026-11-13) |
| 3077 | Call 80. A drawing's scale is always said as a scale (2026-11-13) |
| 3089 | Call 81. On plan a room carries its name and its floor area (2026-11-13) |
| 3102 | Call 82. Hours on a labor line with no price are said beside the recap's hours (2026-11-16) |
| 3114 | Call 83. Dollars ride on a measurement only where the quantity is in question (2026-11-16) |
| 3128 | Call 84. A coverage on a price list buys whole ones by the same rule as one typed (2026-11-16) |
| 3142 | Call 85. One value entered on a line, standing alone, is what was entered (2026-11-16) |
| 3156 | Call 86. The first wall of a new job: what is offered is real, an example says it is one, and a number typed is never a tool (2026-11-16) |
| 3183 | Call 87. A wall type and a footing type are what they were made as (2026-11-16) |
| 3198 | Call 88. The command line says a drawing's scale as the window does (2026-11-16) |
| 3208 | Call 89. Words and figures on the estimate window, from the look judge (2026-11-16) |
| 3233 | Call 90. A cost line is added in the window, and in-house work says how fast it goes (2026-11-16) |
| 3259 | Call 91. A roof drawn from its footprint is measured on site, at the roof or at any plane of it (2026-11-16) |
| 3306 | Call 92. The starter assemblies carry labor, with no production rate and no wage in them (2026-11-16) |
| 3340 | Call 93. The bars are cards with the model between them, and a panel has a shadow on plan (2026-11-16) |
| 3365 | Call 94. Picking a plan: a file, a folder and a page are a builder's words; the page is picked, not typed (2026-11-16) |
| 3392 | Call 95. What the twenty-third judgment found on the money path, and what was decided (2026-11-16) |
| 3438 | Call 96. Over a dressed roof the takeoff's colours wait until they are asked for (2026-11-16) |
| 3462 | Call 97. What the twenty-fourth judge's look and words changed in the window (2026-11-16) |
| 3525 | Call 98. Every panel has a switch; the lists a file is picked from, in a builder's words (2026-11-16) |
| 3551 | Call 99. A plan is not lit; a floor's underside is a ceiling; no grid with the ground off (2026-11-16) |
| 3566 | Call 100. A roof is priced once; a rate can be said in squares; "entered on screen" (2026-11-16) |
| 3592 | Call 101. More of the twenty-fourth judge's marked words (2026-11-16) |
| 3617 | Call 102. A sink, a water heater and an outdoor unit are drawn as what they are (2026-11-16) |
| 3639 | Call 103. A roof change that drops a priced plane says the job cost before and after (2026-11-16) |
| 3656 | Call 104. A price list prices the cost lines named as its items, where they have no price (2026-11-16) |
| 3682 | Call 105. Patrick, 2026-11-16: a workbench for items, by trade, that can be modified like a database (and how it was read) |
| 3735 | Call 106. A step taken back says what the step was; "doors and windows" wants one of each (2026-11-16) |
| 3756 | Call 107. What the twenty-fifth judge found on the item library, as it wrote it (2026-11-16, night) |
| 3809 | Call 108. A supplier's price list prices the job where the job has no price (2026-11-16, night) |
| 3868 | Call 109. What failed the look and the words a third time: a plan is of one level; a door in feet and inches; no "(IFC)" on a button (2026-11-16, night) |
| 3924 | Call 110. From the twenty-sixth judge's notes: a typed length to the cent, a comma in a line's name, a markup's source (2026-11-16, late in the night) |
| 3957 | Call 111. The item library is kept by hand in the window: an item added, renamed, taken out (2026-11-16, late in the night) |
| 3990 | Call 112. A wall typed north is north: what the finer place showed (2026-11-17) |
| 4016 | Call 113. Patrick, 2026-11-17: what comes in and goes out, and other agents bringing a trade's knowledge, prices and specs (and how it was read) |
| 4049 | Call 114. Patrick, 2026-11-17: "Allowances are allowed and noted as such" (QUESTIONS.md Q26, ruled) |
| 4079 | Call 115. Patrick, 2026-11-17: "rebrand to BuildOS" (and how far it was taken today) |
| 4108 | Call 116. Patrick, 2026-11-17: what the lead holds and what is handed off (and a correction) |
| 4129 | Call 117. Looked at as someone who has to work it, at a desk and on site; the estimate read by item (2026-11-17) |
| 4194 | Call 118. The job's money on the Job panel; "not coded" said quietly; a door's swing is not made up (2026-11-17; the rest of call 117's second, fifth and sixth points) |
| 4219 | Call 119. A dimension is written in feet and inches; a quantity keeps its decimals (2026-11-17; call 117's fourth point, and the words judges' "lengths written four ways in one panel") |
| 4241 | Call 120. The estimate by item at the command line; an item's quantity written to the places it needs (2026-11-17) |
| 4257 | Call 121. What the pictures of the full run showed, read by a worker; a drag begins where the button goes down (2026-11-17) |
| 4280 | Call 122. Words and small things from the pictures read (2026-11-17; `research/pictures-read-5be55e3.md` 2, 10, 12, 17, 20, 23, 29) |
| 4309 | Call 123. An allowance is on its own row wherever the job cost is read by division, and its dollars ride on the field list (2026-11-17; the twenty-seventh judge's notes, J27A-5, -10, -11, -15, read while it was still at work) |
| 4335 | Call 124. Seven stops and silences from the veteran judge's notes (2026-11-17; J27A-9, -12, -13, -17, -19, -20, read while it was still at work) |
| 4351 | Call 125. What a line is priced by is changed on the line (2026-11-17; J27A-16) |
| 4366 | Call 126. An allowance that stops being carried is said, to the cent; Undo brings the roof back to the window; an item nobody has set down is not on the field list (2026-11-17; the twenty-seventh judgment, J27A-28, -22, -27) |
| 4385 | Call 127. The far ground fades into the sky without a line (2026-11-17; J27B-1, VISUAL.md C2) |
| 4403 | Call 128. Patrick, 2026-11-17: "It's approved for ply import" (PROPOSALS.md 32, the first piece) |
| 4470 | Call 129. Patrick, 2026-11-18: the program stays in this repository; the scope is every trade and the design professions; a second builder, Opus 5.5, is approved for named work |
| 4524 | Call 130. A formula can come out in cubic yards; a wall and a floor say how thick they are, and a floor its perimeter (2026-11-18; the second builder, for foundation work, call 129) |
| 4557 | Call 131. Each thing in the IFC model carries its base quantities, from the figures the estimate is priced on (2026-11-18; the second builder; the review's IFC finding) |
| 4584 | Call 132. The starter library takes off a foundation: a strip footing, a poured foundation wall, and a foundation drain (2026-11-18; the second builder; call 129's first trade) |
| 4630 | Call 133. A formula works from a figure as it was worked out, not as it is written (2026-11-18; the second builder; found taking off the foundation) |
| 4656 | Call 134. A roof has figures of its own, worked from its planes and lines, so a roof is priced as a roofer prices it: whole (2026-11-18; the second builder; roofing, call 129) |
| 4692 | Call 135. The starter library prices a shingle roof whole: an assembly that goes on the roof (2026-11-18; the second builder; the roofers' judgment of the review) |
| 4736 | Call 136. A roof priced whole and plane by plane is said to be counted twice (2026-11-18; the second builder; the judge of the whole roof) |
| 4751 | Call 137. A wall's frame is counted, and the starter walls buy their lumber by the piece and the foot (2026-11-18; the second builder; the framer's judgment of the review) |
| 4807 | Call 138. roofnerd's core comes across whole, as a crate, its tests with it (2026-11-19; the second builder; call 129's "learned specifics … ported from roof nerd", step 1 of `research/roofnerd-port.md`) |
| 4828 | Call 139. A low-slope area holds its drains, and its tapered insulation is laid out by roofnerd's solver into figures a line can price (2026-11-19; the second builder; step 1 of `research/roofnerd-port.md`) |
| 4900 | Call 140. A taper's layout does not depend on the order its drains are typed in; what it rests on is said where a person reads it (2026-11-19; the second builder; the judge of call 139) |
| 4943 | Call 141. A roof priced whole dresses its planes (2026-11-19; the second builder; the pictures of the shingle roof's window run) |
| 4953 | Call 142. What a taper rests on is said where its money is; the field list asks about the drains; a roof is laid out the same however it is traced (2026-11-19; the second builder; the second judge of the taper) |
| 4987 | Call 143. A partition's board and paint are bought for both its faces, and gypsum board carries its waste (2026-11-19; the second builder; Division 9, from the review) |
| 5011 | Call 144. A room has the area of its walls' board, as a drywall estimator takes it off (2026-11-19; the second builder; Division 9) |
| 5031 | Call 145. A slab on grade is bought by its own thickness (2026-11-19; the second builder; Division 3) |
| 5058 | Call 146. A room's wall area takes in what stands inside it; it is refused where an opening does not fit; board priced by the room and by its walls is said to be counted twice (2026-11-19; the second builder; the judge of calls 143 to 145) |
| 5082 | Call 147. A room has the fewest receptacles its walls need, by NEC 210.52(A) (2026-11-19; the second builder; Division 16) |
| 5107 | Call 148. Existing to remain, to demolish, new: a renovation job (2026-11-21; Patrick's go-ahead on PROPOSALS.md 33: "you own codebase", asked for his own renovation) |
| 5153 | Call 149. The renovation mark in the window: seen, and made with three buttons (2026-11-21; Patrick: "run until we have a working prototype"; call 148's "not yet") |
| 5177 | Call 150. A door or window to demolish is filled in; the mark's edges, from its judge (2026-11-21; the judge of calls 147 and 148) |
| 5205 | Call 151. The tool chest (2026-11-22; Patrick's word) |
| 5218 | Call 152. A room line parts two rooms where no wall stands (2026-11-22; plan step A2; the design and MEP reviews: an open kitchen read "floor area unknown") |
| 5247 | Call 153. The room line drawn in the window; the scan sheet made fit to trace (2026-11-22; plan steps A1 and A2, their window halves) |
| 5267 | Call 154. Two layouts side by side (2026-11-22; plan step A3; the design review's "biggest single gain") |
| 5291 | Call 155. A kitchen set from the tool chest: cabinet boxes by code, in a run along a wall, with its countertop (2026-11-22; plan step A4; call 151; the design and finishes reviews) |
| 5341 | Call 156. The kitchen run and the layouts in the window (2026-11-22; plan steps A3 and A4, their window halves) |
| 5363 | Call 157. A room's run of wall; the kitchen and layouts set right, from their judge (2026-11-22; the judge of calls 152, 154, 155) |
| 5418 | Call 158. Every count and list says what is built, what stays and what comes down, and whose it is (2026-11-22; plan step B5; the GC, MEP and finishes reviews) |
| 5443 | Call 159. Work on part of a thing, typed as a measure; taking a partition down as a scope (2026-11-22; plan step B6; the finishes and GC reviews: "a typed patch of 60 SF is refused"; "this is the whole renovation job") |
| 5479 | Call 161. The five new things done from the screen alone (2026-11-22; the judge of the window's pieces: a scan file "no", a second layout "no", cabinets and a room line "partly") |
| 5522 | Call 163. The scan's message in the window, in the words a builder reads (2026-11-22; the lead's reading of the scan pictures retaken for call 161) |
| 5545 | Call 160. What a wall the work opens may be hiding, asked in the field (2026-11-22; plan step B7; the GC, MEP and structure reviews: "the remodel's money is in what is behind the wall"; "a run through a demolished wall is silent everywhere") |
| 5599 | Call 162. A kitchen's base, its lump lines and its countertop set right (2026-11-22; the judge of call 157: J-C-C, J-C-D, J-C-G) |
| 5644 | Call 164. A beam, its posts and their pad footings (2026-11-22; plan step C8, its first half; `research/structure-port-survey.md`; `research/renovation-structure.md`) |
| 5715 | Call 165. Joists and rafters counted (2026-11-22; plan step C8, its second half; JLC's Lumber field guide: "joists = floor width / spacing + 1"; `research/renovation-structure.md`) |
| 5761 | Call 160, as built: an opening that is taken out and filled in does not open the wall (2026-11-22; the lead, reading the worker's diff) |
| 5772 | Call 166. One cost line taken off a thing (2026-11-22; found accepting call 162: the estimate says "take the line off" and nothing could) |
| 5784 | Call 167. What the judge of calls 159 to 166 found, set right (2026-11-22; `research/judgment-calls-159-166.md`) |
| 5832 | Call 168. A plan set on paper: the plan as it stands, the demolition plan and the proposed plan (2026-11-22; plan step D10; `research/sheets-port-survey.md`; the design and GC reviews) |
| 5886 | Call 169. The window, from what its second judge met (2026-11-22; `research/judgment-call161-window.md`: three of the five things done from the screen, two partly) and the window's half of calls 159 to 167 |
| 5944 | Call 170. A wall moved, and the walls that meet it follow (2026-11-22; the window's second judge: "no way to make the addition longer but to draw it again"; Patrick's job: rooms whose footprints change) |
| 5980 | Call 171. The window's half of calls 164, 168 and 170, and the counts three ways (2026-11-22) |
| 6016 | Call 172. What the program is for, in Patrick's words, and the order of work turned to it (2026-11-22) |
| 6070 | Call 173. Walls, openings and rooms found in a scan (2026-11-22; call 172's first) |
| 6122 | Call 174. Patrick, 2026-11-22: the builder runs on its own; a sweep by everyone who looks at the building (and what is no longer said to him) |
| 6161 | Call 175. What the sweep found wrong in dollars, and what is decided (2026-11-22) |
| 6216 | Call 176. What a wall carries and what it stands on (2026-11-22; the sweep's worst finding) |
| 6260 | Call 177. A trade's view of the building: one switch, the frame drawn, sizes on the work (2026-11-22; the sweep, asked by seven of nine; Patrick: "a 3d view of a building is needed for everyone" and "the toggle on MEPs as a see through") |
| 6328 | Call 178. What the pictures of call 169 showed: the window made clean (2026-11-22; a reader's notes on every retaken picture, `research/pictures-read-call169.md`, and the lead's own reading) |
| 6397 | Call 175, as built (2026-11-22) |
| 6437 | Call 179. What three judges found in calls 164 to 175, and what is decided (2026-11-22) |
| 6567 | Call 180. What the second judge found in the load path, the moved wall and the figures, and what is decided (2026-11-23) |
| 6640 | Call 181. Walls found on a drawn plan (2026-11-23; call 172's second) |
| 6698 | Call 182. What the second judge found on the plan set, and what is decided (2026-11-23) |
| 6744 | Call 183. What the second judge found in the scan's walls, and what is decided (2026-11-23) |
| 6794 | Call 184. The plan for "hyper realistic" (2026-11-23; Patrick: "What is your plan for hyper realistic ?") |
| 6846 | Call 185. The outside trim priced: fascia, soffit, gutters, corner boards, casing (2026-11-23; call 184 step 1's model half; the envelope reviewer of the sweep: "drawn but not priced") |
| 6881 | Call 183, as built (2026-11-23) |
| 6899 | Call 186. What the first judge found in the walls of a drawn plan, and what is decided (2026-11-23) |
| 6949 | Call 185, as built (2026-11-23) |
| 6960 | Call 186, as built, and two of its rules narrowed (2026-11-23) |
| 6983 | Call 187. The window first: what the lead changes after Patrick asked whether there is progress (2026-11-23) |
| 7027 | Call 188. What real files showed, and what is fixed first (2026-11-23) |
| 7069 | Call 188, as built, and call 189: the scan's finder goes to the published method (2026-11-23) |
| 7251 | Call 191. What the judge of the sheet's scale, two drawings and the trim pieces found, and what is decided (2026-11-23) |
| 7401 | Call 192. A wall under a rake rises to the roof: the gable (2026-11-24) |
| 7451 | Call 193. What the judge who drove the window found, and what is decided (2026-11-24) |
| 7607 | Call 194. The sample whole house prices its outside trim (2026-11-24) |
| 7675 | Call 195. Patrick, 2026-11-24: the bench for items, asked a third time, is taken up (and how it was read) |
| 7766 | Call 196. The bench, step B, designed: how an item carries its cost (2026-11-24; the lead's design, not built) |
| 7812 | Call 197. What the second judge who drove the window found, and what is decided (2026-11-24) |
| 7899 | Call 198. The bench, step C, designed: an item's shape as data (2026-11-24; the lead's design, not built) |
| 7945 | Call 199. An assembly changed for another writes the quantities of the one it becomes (2026-11-24) |
| 7971 | Call 200. A model brought in whole, as built, and what its worker held for a ruling (2026-11-24) |
| 8025 | Call 201. An item carries its cost, as built; the rulings on what its worker held; and a check that had never stopped anything (2026-11-24) |
| 8083 | Call 202. The file says what is connected, as built; an item's size as typed is the model's (2026-11-24) |
| 8132 | Call 203. An item's shape as data, as built; what a block may say; what stays the window's (2026-11-24) |
| 8172 | Call 204. A corner board is as tall as its wall is at that corner; and three things a model still leaves out (2026-11-24) |
| 8234 | Call 205. A shape changed by hand: the model's changes, and what the bench will show (2026-11-24; the lead's design, not built) |
| 8294 | Call 206. What the judge of the item's cost, the shapes, a model out and back and the corner boards found, and what is decided (2026-11-25) |
| 8397 | Call 207. A price is typed where it is seen: the price list in the window, and the model's change for it (2026-11-25; the lead's design, not built) |
| 8459 | Call 208. Four things left with two readings, brought to one (2026-11-25) |
| 8500 | Call 209. What the third judge who drove the window found, and what is decided (2026-11-25) |
| 8595 | Call 210. Another trade's model into a job that has a building: only its runs and equipment (2026-11-25; the lead's design; the model's side built, see "as built" below) |
| 8626 | Call 210, the model's side, as built; bringing a model in whole stands as it is (2026-11-25) |
| 8664 | Call 211. Where an item connects: the bench, step D (2026-11-25; the lead's design, not built) |
| 8741 | Call 212. A shape's refusal in a builder's words (2026-11-25; wording only) |
| 8762 | Call 211, the model's side, as built, and what was ruled on the way; call 212 as built (2026-11-25) |
| 8825 | Call 213. The command line judged a second time on 2026-11-25: twenty-two findings ruled on |
| 8911 | Call 214. A maker's model brought in as an item: the bench, step E (2026-11-25; the lead's design, not built) |
| 8969 | Call 215. A cabinet by rule: the bench, step F (2026-11-25; the lead's design, not built) |
| 9018 | Call 213, as built, and what was ruled on the way (2026-11-25) |
| 9066 | Call 216. Patrick, 2026-11-25: stop and review everything against the tools of the trade, the shop, games and the best-made software; clean code that runs on other machines; remote now, a field app later |
| 9134 | Call 216, the gate put right (2026-11-25) |
| 9151 | Call 217. Patrick, 2026-11-25, on the review: the lead makes the calls; two windows stay; no more talk of another machine; what the review was for; run to the finish without him |
| 9210 | Call 218. How the window moves: the wheel from the whole lot to a hinge, tilts, pans and flights (2026-11-25; the lead's design, not built) |
| 9271 | Call 219. How tools feel: the thing shown before the click, sizes at the pointer, a door moved, a copy, one search (2026-11-25; the lead's design, not built) |
| 9329 | Call 220. Patrick, 2026-11-25: the main thing to remember (any common file in and out; they own their database; full depth without overwhelming; clean code, clean screens) |
| 9393 | Call 221. A CAD drawing in and out: DXF (2026-11-25; the lead's design, not built) |
| 9432 | Call 222. Two windows on any screen, work never lost, three ways to stand in front of a job, a plan in the second window (2026-11-25; the lead's design, not built) |
| 9495 | Call 223. "They own their database": every table written out as one workbook and brought back whole (2026-11-25; the lead's design, not built) |
| 9526 | Call 214, as built, and two rulings made on the way (2026-11-25) |
| 9576 | Call 221, as built: a CAD drawing in and out (2026-11-26) |
| 9628 | Call 218, as built: how the window moves (2026-11-26) |
| 9685 | Call 222, part A, as built: any screen, and work never lost (2026-11-26) |
| 9729 | Call 224. What part A turned up, ruled; and part C is built before part B (2026-11-26; the lead's) |
| 9765 | Call 219, the model's side, as built: a change tried and taken back, an opening moved, copies, find (2026-11-26) |
| 9814 | Call 223, as built: the database written out as one workbook and brought back whole (2026-11-26) |
| 9852 | Call 225. What the cabinet rules move, ruled before any expectation moves (2026-11-26; the lead's) |
| 9898 | Call 226. Loose ends at the command line: a try made quick, lengths said as a builder says them, the database's reply, a cabinet rule taken away, heights flagged (2026-11-26; the lead's design, not built) |
| 9927 | Call 215, as built: a cabinet by rule (2026-11-26) |
| 9966 | Call 227. The marks on a marked-up PDF read as quantities; a TIFF taken in as a plan (2026-11-26; the lead's design, not built) |
| 10017 | Call 228. Clashes handed over as an issue list another program opens: BCF (2026-11-26; the lead's design, not built) |
| 10056 | Call 226, as built: loose ends at the command line (2026-11-26) |
| 10089 | Call 229. The house written out as glTF, to be looked at anywhere (2026-11-26; the lead's design, not built) |
| 10119 | Call 230. A scanner's own files taken in: LAS and E57 (2026-11-26; the lead's design, not built) |
| 10143 | Call 231. What reading the marks turned up, ruled (2026-11-26; the lead's) |
| 10179 | Call 227, as built: marks on a PDF read as quantities; a TIFF as a plan (2026-11-26) |
| 10208 | Call 232. Size tags after call 218: three rulings from two tags that went missing (2026-11-26; the lead's) |
| 10248 | Call 228, as built: clashes handed over as an issue list, BCF 2.1 (2026-11-26) |
| 10282 | Call 233. What a house has that the tool chest draws as a plain box: starter shapes and items for appliances and small devices (2026-11-26; the lead's design, not built) |
| 10320 | Call 229, as built: the house written out as glTF (2026-11-26) |
| 10352 | Call 234. The field's measurements brought back by file: a sheet to fill, and the loop closed without retyping (2026-11-26; the lead's design, not built) |
| 10397 | Call 230, as built: a scanner's own files taken in, LAS, LAZ and E57 (2026-11-26) |
| 10430 | Call 222, part C, as built; calls 224 and 232 as built; the north arrow's double-click (2026-11-26) |
| 10462 | Call 235. Patrick, 2026-11-26: "Do you own the codebase ?"; and call 233's held work ruled and taken up |
| 10511 | Call 234, as built: the field's measurements brought back by file; and call 236, what is ruled on it (2026-11-26) |
| 10556 | Call 233, as built: starter shapes and items for appliances and small devices (2026-11-26) |
| 10587 | Call 237. Patrick, 2026-11-26: the repo is not acceptable as it is; clean it, then run; one manual in place of piling pictures |
| 10659 | Call 238. How the records are kept from 2026-11-26 (the lead; call 237, step 4) |
| 10709 | Call 239. Patrick, 2026-11-26: the window is still busy and its tools cramped; design review goes on the list and is run |
| 10769 | Call 240. The design judgment ruled: the numbers for quiet and room, and the window laid out again in two parts (2026-11-26) |
| 10847 | Call 241. Two window demonstrations failed in the full run on their own stale expectations; each is put right, with its reason (2026-11-27) |
| 10885 | Call 242. Part B of the layout, and every kind of file through one list: what a file is, where the reading lives, how a moved control is still found (2026-11-27; the lead's design, not built) |
| 10969 | Call 243. The estimate window at three depths: sixteen divisions, their items, an item's places (part C of the new layout; 2026-11-28) |
| 11031 | Call 244. The three tools that share the machine give way to each other (2026-11-28) |
| 11059 | Call 245. Call 237 step 7, as built: eight long files cut, accepted (2026-11-28) |
| 11102 | Call 246. The name BuildOS through the code: what changes, what never does, how it is proved (call 237 step 8; 2026-11-28; the lead's design, not built) |
| 11175 | Call 247. What a file is said to be: call 242's rule put right from the readers' own answers (2026-11-28; rulings for contract 242M, before its script expects them) |
| 11225 | Call 248. Part A of the new layout came back part done: what was found, and what is ruled before it goes on (2026-11-28) |
| 11295 | Call 249. A window run of many gives way between two of its demonstrations (2026-11-28) |
| 11317 | Call 250 (2026-11-28): a place on the house in a demonstration is a place in the model, not a dot of the window; part A's moved lines ruled |
| 11366 | Call 251 (2026-11-28): Patrick's ruling: the name is BuildOS, and nothing waits on him |
| 11381 | Call 242, as built (242M): what a file is, and the reading and writing of every kind, in one crate (2026-11-28) |
| 11435 | Call 252 (2026-11-28): part A's runs on its own framing: what is the program's, what is an ink, and what is a dot |
| 11473 | Call 253 (2026-11-28): the commit check can be run where the disk is short |
| 11489 | Call 254 (2026-11-28): part A, second round: the tools do not move for a selection; a basis is not written where the rows above it are the basis |
| 11531 | Call 255 (2026-11-29): what goes by itself changes only itself; a card's inks are the window's; the places worker's scripts are laid under part A |
| 11579 | Call 256 (2026-11-29): a turn of the view is asked of the program; the layout work is committed as it stands, not accepted, so that it is kept |
| 11638 | Call 257 (2026-11-29): part A's pictures judged by another model; what part A still owes, and what goes to part B1 |
| 11699 | Call 258 (2026-11-30): part A's last mends as handed back; part B1 issued on them |
| 11739 | Call 259 (2026-11-30): four tests of the Job panel and the standing Details panel, now that part B1 takes those panels away |
| 11766 | Call 260 (2026-12-04): the work stops here, to be carried on from a fresh copy of the branch |
| 11798 | Call 261 (2026-12-04): the repository put in order before it is taken down: the READMEs, CLAUDE.md, and how a commit is made |
| 11847 | Call 262 (2026-12-05): the work goes on here; parts A and B1 are accepted together, on the head; git's open points ruled |
| 11876 | Call 263 (2026-12-05): the quiet check measures each box exactly and has no allowance; the causes of `draww` and `cabinetsw` |
| 11923 | Call 264 (2026-12-05): the look judge on part B1's layout: fifty-five points, ruled |
| 12056 | Call 265 (2026-12-05): what floats is measured over a thing that is selected and drawn |
| 12087 | Call 266 (2026-12-05): the panel switches that went with the new layout; a thing's panel stands aside for a move |
| 12126 | Call 267 (2026-12-05): the look judge's second read: 104 points, ruled |
| 12190 | Call 268 (2026-12-05): what the older window demonstrations met on the new layout, ruled |
| 12243 | Call 269 (2026-12-06): the rest of the older window demonstrations on the new layout, ruled |
| 12275 | Call 270 (2026-12-06): piece 4b read; what "offered" means to `benchw` |
| 12298 | Call 271 (2026-12-06): the runner's call 269 round read; `trimw` and `renow` |
| 12320 | Call 272 (2026-12-06): Q38 settled "as written": the dock's box is a whole dot under the figure |
| 12336 | Call 273 (2026-12-06): back from the bench, the sheet that stood open stands again |
| 12354 | Call 274 (2026-12-06): the layout's pictures judged; what the lead rules |
| 12398 | Call 275 (2026-12-06): parts A and B1 of the layout are accepted, with what is owed named |
| 12455 | Call 276 (2026-12-07): the layout code the window no longer uses comes out, with the tests that stated it |
| 12503 | Call 277 (2026-12-07): window calls take the lock in the order they came; the way to Bearing |
| 12529 | Call 278 (2026-12-07): the dock at larger lettering: the view's cluster folds first |
| 12578 | Call 279 (2026-12-07): a roof plane's tag says "Plane", and a cable's tag does not read its jacket |
| 12609 | Call 280 (2026-12-07): an open list of tools stands nearest; the mend's file list widened |
| 12640 | Call 281 (2026-12-07): the wording pass, cut in two, and the words decided |
| 12690 | Call 282 (2026-12-07): the dock at larger lettering is accepted; its judge's findings ruled |
| 12767 | Call 283 (2026-12-07): lettering no larger than the window has room for; the tool's card on a line of its own |
| 12838 | Call 284 (2026-12-07): the two tags are accepted; their judge's findings ruled |
| 12886 | Call 285 (2026-12-07): lettering no larger than the window has room for is accepted (call 283, piece L) |
| 12939 | Call 286 (2026-12-07): Patrick: the work stays in the cloud; the record and the manual kept current; pictures read from each user's seat |
| 12975 | Call 287 (2026-12-07): the manual's pictures read from five seats; what is ruled on it |
| 13044 | Call 288 (2026-12-07): the card of the tool in hand: Door's card at the large window is as wide as its parts ask (K7 restated before the lead's run) |
| 13072 | Call 289 (2026-12-07): the card of the tool in hand on a line of its own is accepted (call 283, piece C) |
| 13149 | Call 290 (2026-12-07): the words the survey found: what "none" and "no figure" mean, a message is never cut, and where each group goes |
| 13230 | Call 291 (2026-12-08): the manual shows each trade its own work: piece M accepted, and what its judge found in the program |
| 13293 | Call 292 (2026-12-08): the wording pass, two stops ruled: "Opened." stays; the recap's Price cell says "needs both" |
| 13331 | Call 293: the lettering message stays on one line (2026-12-08) |
| 13344 | Call 294: the wording pass, piece W1, is accepted (2026-12-08) |
| 13487 | Call 295: the manual's pictures are of the accepted programs; what each seat found, and where it goes (2026-12-08) |
| 13543 | Call 296: piece S, first round not accepted; five stops ruled; the mark is the pair alone (2026-12-08) |
| 13592 | Call 297: Patrick, 2026-12-08: the screens are wordy and read like a machine wrote them; the words are to be construction's, confirmed against existing construction software for each trade |
| 13641 | Call 298: piece S is accepted: what was said is never cut; a clash's mark says what meets what (2026-12-08) |
| 13714 | Call 299: the vocabulary: one thing, one word, the trade's (2026-12-08) |
| 13791 | Call 300: Patrick, 2026-12-08: local-only is client data on the machine; it was never about using other tools |
| 13824 | Call 301: Patrick, 2026-12-08: use what is needed, code and all; think from what people need and how the program fits that |
| 13890 | Call 302: piece F0 is read: what makers hand out is Revit and DWG, not STEP; `truck` is not used to read STEP (2026-12-09) |
| 13937 | Call 303: Patrick, 2026-12-09: the work goes in gates, one at a time, each waiting for his go-ahead |
| 13955 | Call 304: Patrick, 2026-12-11: no gates; run everything |
| 13968 | Call 305: a cabinet box typed by hand is never a key of the window (2026-12-11) |
| 14021 | Call 306: the first vocabulary slice is judged; what it changed is accepted, and the rest is sent on by name (2026-12-11) |
| 14102 | Call 307: the trial on makers' own files is read; OBJ and STEP become items first, DWG after (2026-12-11) |
| 14168 | Call 308: V1b is accepted: Import's first three buttons are Drawing, Sample assemblies, Sample catalog (2026-12-11) |
| 14244 | Call 309: the Clashes tab's words; "Set against" was not a clearance (2026-12-11) |
| 14275 | Call 310: the OBJ and STEP import is judged and sent back; a file stated in inches was read as millimetres (2026-12-11) |
| 14327 | Call 311: four pieces of words are read and checkpointed; what moved in their checks (2026-12-11) |
| 14375 | Call 312: the import's fixes are judged a second time; two more ways a size could be wrong without a word (2026-12-11) |
| 14432 | Call 313: the four pieces of words are read from seven seats; seven things in them are put right (2026-12-11) |
| 14496 | Call 314: the import's nine fixes held; a line the OBJ reader does not know was dropped without a word (2026-12-11) |
| 14533 | Call 316: the import's five fixes held; a mark that does not show is not a line (2026-12-11) |
| 14578 | Call 315: the seven word fixes read again; two lines more; the four pieces of words (2026-12-11) |
| 14662 | Call 317: an OBJ or a STEP file imported as an item is accepted (2026-12-11) |
| 14718 | Call 318: each alternate's price stands in the compare (2026-12-11) |
| 14873 | Call 319: piece T is designed: posts, beams and pad footings in the takeoff; "5/4 x 6" read (2026-12-11) |
| 14906 | Call 320: a maker's DWG model as an item is designed; what its trial showed (2026-12-11) |
| 14998 | Call 321: the Estimate tab's words come back with one line red; what is ruled (2026-12-12) |
| 15043 | Call 322: a DWG as an item comes back built; the lead's run, and what is ruled (2026-12-12) |
| 15097 | Call 323: the DWG mend comes back; a block on a layer that is off, and a body none of which is shown (2026-12-12) |
| 15156 | Call 324: piece T comes back built; its five points ruled (2026-12-12) |
| 15193 | Call 325: the DWG piece is judged cold; three wrong sizes, and what is ruled (2026-12-12) |
| 15249 | Call 326: piece T is judged cold; no wrong money, and how a size is read (2026-12-12) |
| 15288 | Call 327: the DWG reader's words, ruled sentence by sentence (2026-12-12) |
| 15390 | Call 328: "3 x 6" is named as a size not drawn; one expectation moves (2026-12-12) |
| 15413 | Call 329: the reasons under the Recap are cut to a line; an older job opens as it did (2026-12-12) |
| 15465 | Call 330: the takeoff's mend is judged a second time; four points more, as a piece of their own (2026-12-12) |
| 15509 | Call 331: the DWG piece is judged a second time; a smaller third mend, and the OBJ road keeps its numbers whole (2026-12-12) |
| 15571 | Call 332: the Estimate tab's words are read from eight seats; the piece stands, and what the seats found is the next small piece (2026-12-12) |
| 15616 | Call 333: the sizes a trim line's words name are judged; pieces T and T2 stand; three writings more are a later piece (2026-12-12) |
| 15656 | Call 334: a file named .dwg that is not one, on the plan's road (2026-12-12) |
| 15670 | Call 335: the DWG mend is judged a third time; its points hold, and the OBJ road's mend gave a wrong size of its own (2026-12-12) |
| 15710 | Call 336: the release candidate's path first; the two side lanes close at the round they are in (2026-12-12) |
| 15734 | Call 337: T3 is judged; a count before a 5/4 size took the size away, and the mend is one condition (2026-12-12) |
| 15767 | Call 338: V4d, piece T and piece T2 are accepted (2026-12-12) |
| 15822 | Call 339: T3 is closed at this round; three writings are kept as they are (2026-12-12) |
| 15870 | Call 340: the DWG and OBJ reader's fourth mend is judged; it stands, and lane F closes here until the tag (2026-12-12) |
| 15898 | Call 341: the Estimate tab's second wording piece (contract 299V4f) is read by the lead as handed back (2026-12-12) |
| 15948 | Call 342: T3 and the DWG and OBJ reader are accepted on 61b1024; the work stops here on Patrick's word (2026-12-12) |
| 15977 | Call 343: the work goes on; a real plan set is a reference for testing and nothing of it is public; the client-data gate runs whole on every clone (2026-12-14) |
| 16019 | Call 344: the real plan set at the command line: the sheet is read and scaled; three outside walls are not found, and the finder's answer moves with the box (2026-12-14) |
| 16048 | Call 345: the Estimate tab's seats mend is read from nine seats; one word blocks and is mended by the lead (2026-12-14) |
| 16090 | Call 346: why the wall finder missed the room's walls; the mend is two parts on a made-up sheet (2026-12-14) |
| 16134 | Call 347: the Estimate tab's second wording piece (V4f) and its mend are accepted on 3dad164 (2026-12-14) |
| 16175 | Call 348: the Clashes tab's words (V4e) are read at hand-back; two mends by the lead before its runs (2026-12-15) |
| 16216 | Call 349: the window's path holds on a real vector sheet; what its trial found, and what is mended before the tag (2026-12-15) |
| 16271 | Call 350: the Clashes tab is read from nine seats; nothing blocks, three points are mended by the lead (2026-12-15) |
| 16323 | Call 351: the finder's part 1 holds on the reference sheet; part 2 as built does not, and comes back as a second pass that only adds (2026-12-15) |
| 16360 | Call 352: V4e, the Clashes tab in the trade's words, is accepted on fda102c (2026-12-15) |
| 16406 | Call 353: the finder's second pass is in the tree as a checkpoint (2026-12-15) |
| 16458 | Call 354: "Whole job" frames what is built where a sheet is laid, in the tree as a checkpoint (2026-12-15) |
| 16508 | Call 355: the reference set is taken through the whole program, every trade (2026-12-15) |
| 16549 | Call 356: the window's lock names its holder, and a dead holder's lock is nobody's (2026-12-15) |
| 16586 | Call 357: what the whole-set trial found, and the order it is mended in (2026-12-15) |
| 16678 | Call 358: walls are read from a sheet the way they are drawn; the finder is put first (2026-12-15) |
| 16742 | Call 359: walls read from solid bands, as built; in the tree as a checkpoint (2026-12-15) |
| 16811 | Call 360: the finder's second pass, the Whole job mend and walls from solid bands are accepted (2026-12-15) |
| 16836 | Call 361: four small mends of the trial, decided before they are built; the fifth goes to the words (2026-12-15) |
| 16884 | Call 362: the four small mends, as built; in the tree as a checkpoint (2026-12-15) |
| 16928 | Call 363: a thing is priced as its type or its kind is; decided before it is built (2026-12-15) |
| 16997 | Call 364: the four small mends are accepted (2026-12-15) |
| 17009 | Call 365: priced as its type or its kind, as built; point 10 of call 363 withdrawn; a checkpoint (2026-12-15) |
| 17061 | Call 366: M3 is cut into five pieces; the first is one road for a sheet's found walls (2026-12-15) |
| 17099 | Call 367: the pricing rule's judgment, ruled; M2 is not accepted until its mends are (2026-12-15) |
| 17144 | Call 368: the pricing rule's mends as built; a rule for roofs leaves a low-slope roof (2026-12-15) |
| 17201 | Call 369: a thing priced as its type or its kind is, accepted (2026-12-15) |
| 17224 | Call 370: one road for a sheet's found walls, as built (2026-12-15) |
| 17265 | Call 371: the road's demonstration runs from the repository alone (2026-12-15) |
| 17294 | Call 372: two demonstrations held the day they were written (2026-12-16) |
| 17313 | Call 373: one road for a sheet's found walls, accepted (2026-12-16) |
| 17334 | Call 374: the pricing rule in the window, cut in two; the first is the estimate's unpriced line (2026-12-16) |
| 17374 | Call 375: "Priced as" in the estimate, as built (2026-12-16) |
| 17425 | Call 376: the judge of "Priced as", ruled (2026-12-16) |
| 17499 | Call 377: M2Wa is accepted, "Priced as" in the estimate (2026-12-16) |
| 17538 | Call 378: what a tool draws is priced as its card says (M2Wb) (2026-12-16) |
| 17574 | Call 379: Patrick, 2026-12-16: one file every party works on; what follows the bid is in; his input is not waited for |
| 17643 | Call 380: M2Wb handed back; the card's pick is kept as its sizes are (2026-12-16) |
| 17687 | Call 381: the judge of the card's "Priced as", ruled (2026-12-16) |
| 17746 | Call 382. A demonstration that pipes a long text into `head` could stop without a word (2026-12-17) |
| 17780 | Call 383. M2Wb is accepted: what a tool draws is priced as its card says (2026-12-17; calls 378, 380, 381; `research/judgment-pricedcardw-1217.md`) |
| 17823 | Call 384. M5a: a line says what it is made of, and the price list prices it (2026-12-17; call 357; `research/survey-pricebook-1216.md`; `demos/madeof.md`) |
| 17872 | Call 385. M5a after its first hand-back: a price typed on a line is the line's own; which lines name a material (2026-12-17; call 384) |
| 17954 | Call 386. The judge of M5a's money: 14 findings ruled (2026-12-17; `research/judgment-madeof-1217.md`) |
| 18033 | Call 387. The second judge of M5a, on the mends: four findings ruled (2026-12-17; `research/judgment-madeof-mends-1217.md`) |
| 18134 | Call 388. M5a is accepted: a line says what it is made of, and the price list prices it (2026-12-17; calls 384 to 387) |
| 18187 | Call 389. M5b is issued: the yard's sheet goes out and comes back (2026-12-17; call 386's M1, M2, M8, M9, M14) |
| 18300 | Call 390. The judge of M5b ruled: nine findings, no wrong money (2026-12-17) |
| 18367 | Call 391. M5b is accepted: the yard's sheet goes out and comes back (2026-12-17) |
| 18414 | Call 392. A price typed on a line prices its material, where the material has none (2026-12-17; issued) |
| 18533 | Call 393. The judge of call 392 ruled: eight findings, no wrong money (2026-12-17) |
| 18629 | Call 394. A price typed on a line prices its material: accepted (2026-12-17) |
| 18682 | Call 395. Patrick's ruling of 2026-12-18: a demo first, shown plainly; then the repository and the name; ready to show to five parties |
| 18732 | Call 396: the walk of call 395, what the five seats found, and the order from it (2026-12-18) |
| 18809 | Call 397: the program at the root, the record in one folder: contract 395N's N2, as built (2026-12-18) |
| 18854 | Call 398: the README is a stranger's; the list of demonstrations has its own page (2026-12-18) |
| 18871 | Call 399: the sample whole house is made the way a job is made; contract 399D (2026-12-18) |
| 18890 | Call 400: a new job starts with the assemblies in, and what is drawn is priced as drawn (2026-12-18) |
| 18927 | Call 401: the rename is ready and waits for the name (contract 396N1, as handed back) (2026-12-18) |
| 18957 | Call 402: contract 399D is not accepted at its first hand-back; what its judge found and where each goes (2026-12-19) |
| 19003 | Call 403: Patrick's ruling of 2026-12-19: the name is BuildOS, this is the repository, and it is time to finish |
| 19030 | Call 404: the five other branches: Patrick said delete; this session's access cannot (2026-12-19) |
| 19049 | Call 405: the crates and the commands are named buildos: call 401's run, as built (2026-12-19) |
| 19097 | Call 406: the card that says "Priced as" is whole in every window; contract 406C (2026-12-19) |
| 19122 | Call 407: what three trades must find in the sample house (the survey of 2026-12-19, ruled) (2026-12-19) |
| 19158 | Call 408: a roll or a gallon is not rounded up on each line (contract 402L, round 2) (2026-12-19) |
| 19182 | Call 409: the words inside written files take the name BuildOS, once, before the sample house is switched (2026-12-19) |
| 19207 | Call 410: the sample from five seats; contracts 402L and 399D; the paint row's source is corrected (2026-12-19) |
| 19330 | Call 411: the estimate stays exact and the yard's sheet buys whole, once; contract 411A (2026-12-19) |
| 19368 | Call 412: the tool card is whole in every window (contract 406C, run and judged) (2026-12-19) |
| 19401 | Call 413: the unit price, judged from the yard's counter; what is widened (contract 410Y2) (2026-12-19) |
| 19439 | Call 414: the finish trades' labor and the ceilings, judged from their seats (contract 410B) (2026-12-19) |
| 19509 | Call 415: the price-list mend is in (contract 410Y2); the whole check is run with no build beside it (2026-12-19) |
| 19555 | Call 416: the price-list mend, judged; what a rule cannot catch is shown as where the money moved (contract 410Y3) (2026-12-19) |
| 19611 | Call 417: accepted on 3f6820a2: 399D, 402L, 406C, 410B, 410Y and 410Y2 (2026-12-19) |
| 19649 | Call 418: the yard's sheet that buys whole, judged; what the estimate says of it (contracts 411B, 411C) (2026-12-19) |
| 19709 | Call 419: the yard's sheet's notes (411C), judged; a row that leaves a line out is not Known (2026-12-19) |
| 19771 | Call 420: 410C merged (the roof's wood, waste, what a finisher buys); the ice barrier is the roofer's row, bought one way (2026-12-19) |
| 19838 | Call 421: 410C judged from five seats; the ceiling under the roof is next, and a joist too long to buy is a question (contract 410D) (2026-12-19) |
| 19896 | Call 422: accepted on ad0bab44: 411A, 411C and 410C (2026-12-19) |
| 19928 | Call 423: 411B merged (the recap says what buying whole adds; a line says its waste); sheets are rounded once on the job (contract 411D) (2026-12-19) |
| 19994 | Call 424: 411B judged; the figure says a line with no quantity, stands under the price with its materials, and waste is "includes" (2026-12-19) |
| 20065 | Call 425: 410Y3 merged and judged; a price that lands far off will be held, not taken (contract 410Y4) (2026-12-20) |
| 20151 | Call 426: 411B and 410Y3 accepted; two stale expectations moved (2026-12-20) |
| 20195 | Call 427: contract 410Y5 written; a count is one unit on both sides (2026-12-20) |
| 20220 | Call 428: a floor says what its joists bear on (2026-12-20) |
| 20285 | Call 429: 411D came back on two stops; both ruled (2026-12-20) |
| 20332 | Call 430: `pricew` counts the starter as it is: 45 assemblies, the brick wall's 19 lines (2026-12-20) |
| 20350 | Call 431: the bearing was judged; one claim broke; what is mended and what waits (2026-12-20) |
| 20449 | Call 432: 411D carried onto the branch as built; board screws stay by the pound (2026-12-20) |
| 20495 | Call 433: 411D was judged; its claims held; what its judge found past them (2026-12-20) |
| 20566 | Call 434: the bearing's mends were judged; one claim broke again, narrower; round two (2026-12-20) |
| 20626 | Call 435: the bearing's round two was judged; what is mended, and the bearing is made no larger (2026-12-20) |
| 20692 | Call 436: 410Y4 carried onto the branch as built; what it moved past its list; the words of a low price (2026-12-20) |
| 20744 | Call 437: 410Y4 and the bearing's four mends were judged; a cost was read for the price; what is mended (2026-12-20) |
| 20816 | Call 438: the mends of call 437 were judged; two more headings; the price list is made no larger here (2026-12-20) |
| 20866 | Call 439: the whole check on the three parts; four demonstrations held sheets rounded on the line (2026-12-20) |
| 20931 | Call 440: a subcontractor is sent a bid request and his bid stands beside the estimate (2026-12-20) |
| 21004 | Call 441: contract 410D comes back in part; the work is narrowed to the demo (2026-12-20) |
| 21039 | Call 442: contract 400A's first return, and what is ruled on it (2026-12-21) |
| 21075 | Call 443: stopped at Patrick's word; contract 400A as it stands (2026-12-21) |
| 21105 | Call 444: the work goes gate by gate; two rulings on contract 400A (2026-12-21) |
| 21131 | Call 445: gate 1, contract 400A judged (2026-12-21) |
| 21165 | Call 446: gate 2 begins; the judge's three findings run down (2026-12-21) |
| 21192 | Call 447: gate 2: one commit checked whole; what is accepted on it (2026-12-22) |
| 21226 | Call 448: gate 3: contract 440S1 as it came back, and what is ruled (2026-12-22) |
| 21271 | Call 449: gate 3: the judge of contract 440S1 broke it; what is ruled (2026-12-22) |
| 21316 | Call 450: gate 3: the mends of call 449 as they came back; two rulings (2026-12-22) |
| 21345 | Call 451: gate 3: the second judge of the bid; what is ruled (2026-12-22) |
| 21390 | Call 452: Patrick: no gates; the review of 378cd42e, and what is so of it (2026-12-24) |
| 21498 | Call 453: the bid's three rulings as built (contract 440S1c) (2026-12-24) |
| 21529 | Call 454: the bid's third judge; one rule in place of a list (2026-12-24) |
| 21574 | Call 455: Patrick: a slab is always to the outside of the wall; the name is not asked again; the glaring first (2026-12-24) |
| 21612 | Call 456: the four price mends as built (contract 452A); what follows them (2026-12-24) |
| 21661 | Call 457: the slab to the outside of the walls and Face over a drawn plan, as built (contract 452C) (2026-12-25) |
| 21707 | Call 459: as many agents as the work can take (Patrick, 2026-12-25) |
| 21742 | Call 460: the slab judge's findings ruled; a floor by its walls stays by its walls (2026-12-25) |
| 21794 | Call 461: the files judge's findings ruled (2026-12-25) |
| 21840 | Call 458: every sum takes a line by whether it counts (contract 452A2), as built (2026-12-25) |
| 21867 | Call 462: three judges on the price and the loop, ruled (2026-12-25) |
| 21978 | Call 464: a first takeoff, cold, in the window: what the estimator found, ruled (2026-12-25) |
| 22035 | Call 465: every word on every screen, judged; the list for the one pass of words (2026-12-25) |
| 22081 | Call 466: the floor by its walls and the wall by its face, judged again (2026-12-25) |
| 22148 | Call 463: the first eight hand-backs from cloud builders, as built (2026-12-25) |
| 22226 | Call 468: the bid judged a fourth time; what is still through, ruled by kind (2026-12-25) |
| 22281 | Call 469: the two pages from five seats (2026-12-25) |
| 22331 | Call 470: a floor that says neither, on the lowest level, is taken as a slab (2026-12-25) |
| 22353 | Call 467: where the second nine hand-backs meet, ruled (2026-12-25) |
| 22402 | Call 471: the Opus allowance for the week ran out; the work goes on with Sonnet (2026-12-25) |
| 22418 | Call 472: window group 3's pictures, read by seat, ruled (2026-12-25) |
| 22485 | Call 473: window group 4's pictures, read by seat, ruled (2026-12-25) |
| 22543 | Call 474: the second nine hand-backs, as built and as ruled (2026-12-25) |
| 22628 | Call 475: the window run of 452E, and 472H as built, ruled (2026-12-25) |
| 22694 | Call 476: a floor's thickness is evidence; the floor hand-back ruled; Opus back (2026-12-25) |
| 22756 | Call 477: the verify list after the nine: 84 questions, and findings print after them (2026-12-25) |
| 22786 | Call 478: `movew` compares the screen's word with the screen's word (2026-12-25) |
| 22800 | Call 479: joined-3 as built, and what its builders left to rule (2026-12-25) |
| 22857 | Call 480: allowances and the roof judged together, ruled (2026-12-25) |
| 22916 | Call 481: a bid comes back, the fifth judgment, ruled (2026-12-25) |
| 22958 | Call 482: the pages judged again from ten seats, ruled (2026-12-25) |
| 23013 | Call 483: forms are priced once; how 464X, 464L and 464F are joined (2026-12-25) |
| 23059 | Call 484: a cut run is recorded, and comes back when its fitting goes (2026-12-25) |
| 23095 | Call 485: a door has a hand, and an opening with no door is drawn as one (2026-12-25) |
| 23152 | Call 486: joined-4, the second fixtures and 480A as built; the whole check on dc6cd915 (2026-12-25) |
| 23213 | Call 487: six window runs read by other eyes; an outside wall is drawn by its outside face (2026-12-25) |
| 23300 | Call 488: a floor by its walls goes to their outside face, framed or slab (2026-12-25) |
| 23328 | Call 489: a rate typed on one plane goes to the planes that had the same (2026-12-25) |
| 23362 | Call 490: the three runners' reading of the window, ruled (2026-12-25) |
| 23461 | Call 491: eleven checkpoints as built, and four rulings on work in hand (2026-12-26) |
| 23522 | Call 492: 490T as built; the clash piece and the five tabs read (2026-12-26) |
| 23568 | Call 493: thirteen pieces as built on one tip; what the lead joined and ruled (2026-12-26) |
| 23659 | Call 494: the clash piece, the house piece and the port map as built; BIMCraft has fixtures (2026-12-26) |
| 23748 | Call 495: the window read by eight runners on clean clones; what is decided (2026-12-26) |
| 23880 | Call 496: six hand-backs joined; a roof off its walls stays on the list; the whole check (2026-12-26) |
| 23974 | Call 497: mounting heights are the builder's table, as built (2026-12-26) |
| 24033 | Call 498: out of the window and into it, everything the command line has (2026-12-26) |
| 24066 | Call 499: three judgments read and ruled; two window checks mended; the ceiling light ported (2026-12-26) |
| 24182 | Call 500: three more joined; the name in a string; the whole check runs each program's own tests (2026-12-26) |
| 24274 | Call 501: six more joined, four of them the judges' findings mended (2026-12-26) |
| 24373 | Call 502: a bid back and a copy back joined; the six of call 499 are all in (2026-12-26) |
| 24434 | Call 503: three window pieces joined: the next step, the estimate's boxes, everything out and in (2026-12-26) |
| 24528 | Call 504: a picked thing shows its figures, joined (2026-12-26) |
| 24571 | Call 505: the samples' one move, and what the saved job gains for it (2026-12-26) |
| 24645 | Call 506: the bid request a subcontractor is sent and what a copy carries, joined (2026-12-26) |
| 24751 | Call 507: drawn as it is priced, a door says its size, two scripts mended, joined (2026-12-26) |
| 24823 | Call 508: what nine runners read in the window on 904c4cf6, ruled (2026-12-26) |
| 24900 | Call 509: a wall's size on the drawing, joined (2026-12-27) |
| 24970 | Call 510: a legend, the command line's words, one count of what the price leaves out, joined (2026-12-27) |
| 25073 | Call 511: one wall, one length and one area: 488F piece 1 joined (2026-12-27) |
| 25166 | Call 512: nothing new is issued until what is in is accepted (2026-12-27) |
| 25201 | Call 513: the window demonstrations go to runners again (2026-12-27) |
| 25225 | Call 514: the window at a small size, joined; 490S goes back to its builder (2026-12-27) |
| 25272 | Call 515: the window runs on 9293dad7 ruled; the last drawing piece joined; one mend piece issued (2026-12-27) |
| 25369 | Call 516: a door nobody has said the hand of has no pull; how call 515's run ended (2026-12-27) |
| 25413 | Call 517: 490S joined; the ten mended window demonstrations run again; the navigation check measured the wrong thing (2026-12-27) |
| 25472 | Call 518: a room's size on the drawing is written as a dimension is; how the 490S join's run ended (2026-12-27) |
| 25509 | Call 519: fifteen window demonstrations on the 490S join; a fold over nothing; a check that could not fail (2026-12-27) |
| 25548 | Call 520: seventeen of the 490S join's window runs; two waits by the clock that should be waits on frames (2026-12-27) |
| 25601 | Call 521: piece 2a's three questions; a foundation wall's concrete is by its center line (2026-12-27) |
| 25634 | Call 522: piece 2a joined: an outside wall's lines read its outside face; what it moved (2026-12-27) |
| 25697 | Call 523: the sample's framed floor goes to the outside face with its slab (2026-12-27) |
| 25717 | Call 524: a tool that draws lets go of what was picked; boxesw's last line follows it (2026-12-27) |
| 25743 | Call 525: the crew demonstration's hand figures follow the outside face (2026-12-27) |
| 25773 | Call 526: quantityw reads a long refusal as the window now says it (2026-12-27) |
| 25793 | Call 527: pricew's framing hours follow the outside face (2026-12-28) |
| 25809 | Call 528: shapebenchw reads a long refusal as the window says it; the line is owed its point (2026-12-28) |
| 25836 | Call 529: round d of the window read, on 635f00ce (2026-12-28) |
| 25895 | Call 530: 518W joined: a thing is placed (2026-12-28) |
| 25933 | Call 531: piece 2 of 488F joined: every floor to the outside of its walls; the sample's drawing mistakes mended (2026-12-28) |
| 26012 | Call 532: a floor is drawn a sheet back from its edge (488F2b, 2026-12-28) |
| 26047 | Call 533: the five judges broke b3975d51; it is not accepted; seven mends go out (2026-12-28) |
| 26108 | Call 534: four of the mends joined: typed lines, the dollars riding, the BIM file (2026-12-28) |
| 26159 | Call 535: round e of the window read ruled: 72 of 74, and both failures were the checks (2026-12-28) |
| 26198 | Call 536: the wall past its corner and a yard's prices joined (2026-12-28) |
| 26269 | Call 537: what each party is sent, and a thing by its name, joined (2026-12-28) |
| 26342 | Call 538: the second acceptance pass is not an acceptance; the judges' new findings ruled (2026-12-28) |
| 26434 | Call 539: the homeowner's judgment of the second pass ruled (2026-12-28) |
| 26483 | Call 540: `moneyw` reads the roof's row by the head it has now (2026-12-28) |
| 26507 | Call 541: the nine mends of calls 538 and 539 joined, and what each left to rule (2026-12-28) |
| 26713 | Call 542: the third acceptance pass, at the judges: not accepted; nine mends (2026-12-28) |
| 26859 | Call 543: the third pass, the second wave of judges: nine more mends (2026-12-28) |
| 26952 | Call 544: the project manager's judge; a join that undid a correction; two rulings for a builder (2026-12-28) |
| 27027 | Call 545: the whole check on dd061aa7; window rounds 28f and 28g ruled; the kit clicked where a control had been (2026-12-28) |
| 27108 | Call 546: stopped at Patrick's word; join A staged and not committed; the rulings the hand-backs asked for (2026-12-28) |
| 27166 | Call 547: the seventeen mends joined as one tree; no more rounds of judges (2026-12-29) |
| 27229 | Call 548: the five-party demonstration passes; the model window says the price to the cent (2026-12-29) |
| 27275 | Call 549: three figures in the window read as the core holds them (2026-12-29) |
| 27306 | Call 550: every dollar the estimate marks in doubt is on a row of the list (2026-12-29) |
| 27352 | Call 551: a reading is not changed by the next reading (2026-12-29) |
| 27374 | Call 552: two window checks brought to what was decided (2026-12-29) |
| 27387 | Call 553: `show` marks a line's money as `estimate` does (2026-12-29) |
| 27404 | Call 554: 057b7b0d is accepted; it is not the release candidate (2026-12-30) |
| 27440 | Call 555: the pass of words, confirmed at the trades' own pages; piece 1 is the window's words (2026-12-30) |
| 27525 | Call 556: words, piece 2: the estimate window (2026-12-30) |
| 27569 | Call 557: words, piece 3: the headings of the files (2026-12-30) |
| 27601 | Call 558: words, piece 3b: the sample says Drywall (2026-12-30) |
| 27655 | Call 559: words, piece 4a: a clash in one set of words (2026-12-31) |
| 27685 | Call 560: words, piece 4b: the command line's replies (2026-12-31) |
| 27715 | Call 561: words, piece 3c: the written VIF list and the field sheet (2026-12-31) |
| 27749 | Call 562: the pass of words is accepted as built, on 4271db78 (2027-01-01) |
| 27770 | Call 563: section G's five lines read again; "line item" in every sentence (2027-01-01) |
| 27802 | Call 564: a door's hand carries what is ordered by it (2027-01-01) |
| 27857 | Call 565: a total says its Assumed and its Unknown dollars apart (2027-01-01) |
| 27899 | Call 566: every row of the field list says where |
| 27952 | Call 567: a row that names no one is not taken; a figure that does not read is not a note |
| 28000 | Call 568: a reading makes Known the thing it was read on |
| 28047 | Call 569: a clash that still stands after a reading is said |
| 28077 | Call 570: an award's line says what is on the bidder's own rows; the last pairs of 543M and 542E's gap are held by tests |
| 28115 | Call 571: the window holds a unit cost far from the one it replaces |
| 28156 | Call 572: the window's VIF list says where each thing is, whole |
| 28170 | Call 573: "same" on a run's size checks that run alone; the window says what a reading did to the clashes |
| 28211 | Call 574: a message that sets an allowance says its unit and what it comes to |
| 28224 | Call 575: the Takeoff lists the roof and the runs; a countertop is counted apart; an assembly on a roof says its total |
