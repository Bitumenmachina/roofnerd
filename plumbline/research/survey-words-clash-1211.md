# The Clashes tab's words, confirmed at the makers' pages (2026-12-11)

For piece V4e (call 297: a word is confirmed from the makers' own pages, never
from memory). Three searches by the lead; what each page says is as the
search's result gave it, and the page is named.

| The thing | The word | Where it was confirmed |
|---|---|---|
| Two things in the same space | Hard | Autodesk's Navisworks help, "There are four default clash test types": Hard, Hard (Conservative), Clearance, Duplicates. Hard: "geometry of selection A intersects that of selection B by a distance of more than the set tolerance". `help.autodesk.com/cloudhelp/2019/ENU/Navisworks/files/GUID-B13377D4-8AFA-4E95-8435-C6DC4DF26AF4.htm` |
| Two things nearer than a set distance | Clearance | the same page: Clearance "also detects any hard clashes"; its example is room for a pipe's insulation |
| An overlap too small to count | Tolerance ("within tolerance") | the same help: tolerance "controls the severity of the clashes reported and the ability to filter out negligible clashes, which can be assumed to be worked around on site"; for Hard, "a clash with a severity of between zero and the tolerance value will be ignored" |
| A run through a wall or a floor | Penetration; the lined hole is a Sleeve | Procore's support page "Procore Deck Penetration (Sleeves) Submittal Process"; Autodesk's marketplace tools "MEP Sleeve", "Openings Builder" (sleeves or openings for pipes, ducts, trays and conduits); "Sleeve and penetration drawings" (designingbuildings.co.uk) |
| A run inside a slab or a wall along its length | Embedded | the trade's: "conduit embedded in slab", "embedments" (Mike Holt's forum, eng-tips, theconstructor.org); no takeoff program's page was found that names it, and that is said here |

What the program's second table holds was read from the program (`plumbline
clashes` on the sample house): "Set against (stands against it, or is joined
to it, by no more than 2.00 in: not a clash)". That is Navisworks' tolerance,
and the table is named for it: "Within tolerance, not clashes". `VOCABULARY.md`
has "Set against" under Clearance; that was written before the table was read
and is put right with this piece (a clearance is a distance asked for and not
kept; this table is an overlap too small to count).
