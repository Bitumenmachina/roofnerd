<!-- The third judge of the structural takeoff's mend (piece T2, call 330,
points 11 to 14): a Sonnet agent that did not build it, 2026-12-12, on the
programs of d98592f against those of c9e9435. Its report as handed back,
whole. What is decided about it is call 333. -->

# Judgment: piece T2, the sizes a trim line's words name

JUDGE 3 REPORT, piece T2 (call 330, points 11 to 14)

Method: every answer was worked by hand first. Then I ran lead3 (NEW) against lead5 (OLD). Corner boards used a made-up one-wall job. The `sixteen` house was used for fascia, soffit and casing. Harness and notes are in its scratch folder  (run.sh, b.sh, money3.sh, s.sh, notes.md).

FINDINGS (none moves money)

1. Seat: finish carpenter. Severity: wrong size drawn, quoted as the line's own words (pre-existing, not a regression).
   - Command: `trim --pieces` on a corner-board line reading "2 x 2 x 8", "1 x 2 x 8" or "2 by 2 by 8".
   - Expected: a 2x2 stick, 8 ft long. At worst "names no size" or "names 2x2".
   - Program: `"2 x 2 x 8": 7 1/4 in wide, 1 1/2 in thick (from the line's own words "2x8": 1 1/2 in by 7 1/4 in ...; the line also names 2x2)`. "1 x 2 x 8" gives the same 2x8, naming 1x2. The 2x8 is read from the last two figures.
   - Why it matters now: point 14 makes "by" do the same, so "2 by 2 by 8" went from "names no size" to a 2x8 drawn. The new "also names 2x2" does say the other size, but the drawn size is still wrong.
   - "1 x 3 x 8 ft" correctly gives 1x3, and "1 by 6 by 8" gives 1x6.

2. Seat: finish carpenter and estimator. Severity: wrong size drawn without a word (the same family as the old point 12, writings the rule does not list).
   - Program: these draw 1x6 (3/4 by 5 1/2) and quote it as the line's own words.
     - "1 x 6,5" (comma decimal)
     - "1 x 6 - 1/2" (spaces round the hyphen)
     - "1 x 6 1 / 2" (spaced slash)
     - "1 x 6 / 4"
     - "1 x 6 -1/2" (space, then hyphen, then fraction)
     - "1x6 -3/4 round"
   - Expected: "the line names no size", as "1 x 6-1/2" and "1 x 6 1/2" now say.
   - The rule in contract point 2 does not cover these writings, but the brief listed "6,5", "6 - 1/2" and "6 1 / 2" as ways a figure carries more.

3. Seat: finish carpenter. Severity: a plain, real size lost to the tail rule, honestly worded.
   - Program: all of these give "drawn at 3 1/2 in by 3/4 in: the line names no size". OLD drew 1x6 or 2x4.
     - "1x6 1/2 in reveal"
     - "1x6 3/4 bead"
     - "1x6 3/4 thick"
     - "1x6 1/2 round"
     - "1x6 12/24"
     - "1x6 8/4 stock"
     - "2x4 1/2 pt"
     - "5/4x6 3/4 round over" (OLD drew 1 in by 5 1/2)
     - "Item 3.1x6 fir" (a digit and point before the first figure)
   - Why: the tail rule cannot tell a trailing fraction that belongs to the size from one that belongs to a second feature.
   - It is the conservative failure, and it is written in the contract. A plain 1x6 with a reveal or bead is the commonest writing it hits. "1x6 w/ 1/2 bead", "1x6, 1/2 lap" and "1x6 1-1/2 in reveal" still read as 1x6.
   - A later size loses its "also names" the same way: "1x6 over 1x8 3/4 round" and "1 x 6 over 1 x 8.5" no longer name the 1x8 (OLD did). This is silent, but it is correct by the rule.

4. Seat: finish carpenter. Severity: plain size lost (pre-existing, not new).
   - Program: "1x6's" and "1x6’s" (a plural) both read as feet and give "names no size". "1x6 ’ trim" does the same.
   - OLD: the straight apostrophe gave "names no size" there too. OLD drew 1x6 for the curled ’s, so only the curled form is new. The worker already knew this.
   - What a carpenter is told: "the line names no size", and 3 1/2 by 3/4 is drawn. That is honest, but a plain "1x6's" is lost.

5. Seat: finish carpenter. Severity: misleading quote (pre-existing, same in OLD).
   - Program: "1-1/4 x 6" says `1/4x6 is not a size this draws`. The words never say 1/4x6.
   - Expected: "the line names no size". The first-figure rule only guards against a digit and point before the figure, not a digit and hyphen.
   - "11/4 x 6" says "11/4x6 is not a size this draws", which is fair.

6. Seat: estimator reading the line. Severity: words, low.
   - "2 by 4 ft", "2 by 4 feet", "2 by 4 '" and "2 by 4 ′" all give no size, as point 8 says.
   - "1 by 6 ′" gives no size, and "1 by 6 ”" gives 1x6.
   - "1by6", "1 by6", "1by 6" and "1-by-6" are not read, so they give "names no size". That is honest, and in the spirit of "with spaces round it".

WHAT HELD

Point 11 (every size named):
- "1x6 over 1x2", "1x2 over 1x6" and "1x6 1x2 1x8" draw 1x6 and name 1x2, or 1x2 and 1x8.
- "1x2 over 3x6" draws 3 1/2 by 3/4, says "1x2 is not a size this draws" and names 3x6.
- Order is kept and each size is named once. "1x6 1x8 1x6 1x8" names only 1x8.
- Three and four sizes work: "1x6 over 1x2 over 1x8 over 1x4" names 1x2, 1x8 and 1x4.
- "1x6 and 1 x 6" (different spacing) is not repeated.
- Mixed order "1x2 1x6 1x3 5/4x6" names 1x2 and 5/4x6. "1x2 over 1x3 over 5/4x6" draws 1x3 and names 1x2 and 5/4x6.
- Feet are skipped: "1x6 over 2x4 ft panel", "1x6 over 3 x 4 ft" and "2x4 ft 1x6" name no 2x4. A tailed size is skipped: "1x6 and 1x6.5 and 1x8" names only 1x8.

Point 12 (tails), as ruled:
- No size: "1 x 6.5", "6 1/2", "6-1/2", "6/4", "6 3/4 in", "6.0", "1.2 x 4", "v1.2x4" and "0.2 x 6".
- Still 1x6: "1 x 6.", "1 x 6. Paint.", "1x6 2 coats", "1x6 - 2 pieces", "1x6 1 coat 2/3 done", "1x6 3 coats", "1x6 12 ft", "1x6 2.5 LF", "1x6 8.5 ft", "1x6, 5.5 in", "Rev 1. 1x6" and "1x6 (3/4 x 5-1/2 actual)".
- "1 x 6 1x8" draws 1x6 and names 1x8.

Point 13 (marks):
- ′ and ’ (and ') after a size are feet: "2 x 4 ′", "2x4′", "2x4’ panel" and "2′ x 4" give no size.
- ″ and ” (and ") are inches: "2 x 4 ″", "1 x 6 ”" and "1x6″" are read.
- Doubled marks "1x6’’", "1x6′′" and "1x6''" are inches and read.
- Curled quotes "“1x6”" read as 1x6.
- "1x6 over 2x4’" does not name the 2x4. "2x4’ over 1x6" draws 1x6.

Point 14 ("by"):
- "1 by 6", "1 BY 6", "1 By 6" and "1  by  6" give 1x6.
- "5/4 by 6" gives 1 in by 5 1/2.
- "1 by 6 by 8" gives 1x6.
- "cedar, 1 by 6 over 1 by 8" draws 1x6 and names 1x8.
- No size: "by 6", "1 by", "nearby 6", "1 bypass 6", "stand by 6 boards", "ruby 6" and "1x by 6".
- "Standby 2 by 4" gives 2x4.

Soffit (line `true_length * overhang`):
- "Soffit, 1 by 6 T&G" gives thickness 3/4 from "1x6".
- "Soffit 1x6 over 1x8" gives 3/4 and names 1x8.
- "Soffit, 2 by 4 ft sheet" and "Soffit, 1 x 6.5" give 1/2 in drawn, "names no size". Width is always the 9 in overhang.

Money (point 6):
- On the `sixteen` house I replaced 15 priced lines (4 corner-board lines, 3 fascia, 1 soffit, 3 casing, 4 more) with reworded ones. These were "1 by 6 ′", "1x6 over 1x2, 1 x 6.5", "5/4 by 6 ”", "1.2 x 4 and 2 by 2 by 8", "1 by 8 and 1 x 10’", "5/4x6 3/4 round", "1x6’s", "1 by 4 ″", "1x3 over 5/4 by 6 and 1 x 6-1/2" and “1x4” among them.
- OLD and NEW are identical for `estimate`, `takeoff`, `trim` (summary), `lines`, `check` (apart from the file name), the estimate CSV, the saved job file (cmp), and the database xlsx (unzipped, apart from the created timestamp).
- `trim --pieces` has 114 lines in each. Once the size and source text is removed, the output is identical (md5 equal). Every length and place is unchanged.
- Only sizes and sources differ, and each difference is a point 11 to 14 effect.
- I did not run a separate save-and-read-back test beyond `check` ("reads, its figures agree with what is drawn, and saving it back writes the same file").
- One slip in my own run: a soffit line given the wrong figure (`true_length`) correctly drew nothing and said so. I reran it with `true_length * overhang` (see Soffit above).

Accepting the piece: nothing here moves a dollar, a length or a saved byte, and points 11 to 14 behave as ruled, so nothing stands in the way of accepting it. Findings 1 and 2 are wrong sizes drawn under the line's own words. Neither is a regression, but finding 1 is widened by "by". The lead may want to decide them before the release.
