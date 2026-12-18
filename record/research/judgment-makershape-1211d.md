# The OBJ and STEP import, read a fourth time (2026-12-11)

The same judge (Sonnet), cold on the fixes of call 314, on the command-line program built from the tree of commit 7ba47fc. Its notes as it wrote them; its files stay in scratch. Ruled in DECISIONS.md call 316.

# Fourth reading (bin3 = commit 7ba47fc) vs bin2. Files: judge/f/ (all) and judge/r4/. Runner r4/run.sh.
Changed since the third reading (bin2 vs bin3), all in the right direction: bom-mid, bom-mid5, bom-mid6, bom-two, dbl, nbsp, nosp, trail, upper(V), wnan, wx (now Unknown x3 saying "N line(s) of the file was not read (the first, line N: "...")", mid-file mark named as such) and three-units / three-units2 (now name all three units in file order). No other made file changed. Steps 1-18 figures unchanged (hood 30/20/18; base box 23.622/19.685/33.4646; hinge 3.937/1.7717/0.3936; hinge-m 3.937/1.7716/0.3937; inch box 600/500/850; two-boxes 110/10/10; flat 10/20/Unknown; bom files; weight files 10/10/10; ftover refused). Every refusal left the job byte for byte (cr, cont, few, bin, latin, upper, fl2 cmp same).
T1..T5 held: T1 (a stray word after the faces -> Unknown x3, line 9 quoted, easy to find; "hello world"); T2 (three units named in order); T3 (x, nan not-read line); T4 ("1 point has a fourth number, which is not used"; "4 points have ..."); T5 (refusal then "save it again as an OBJ or a STEP file, or give it the ending of what it is").
OBJ words that do not count as not-read: mtllib usemtl o g s vt vn vp l p, # and blank lines, and cstype deg curv curv2 surf parm trim hole scrv sp end bevel c_interp d_interp lod usemap maplib shadow_obj trace_obj ctech stech mg con step bmat. Tab-separated, leading-space comment, CRCRLF, trailing spaces, a 5 MB comment, a point with a million trailing numbers: all read with sizes.

U1 (carpenter, estimator; should fix) A harmless control character at the end of an OBJ file costs the item all three sizes, and the quote cannot be read.
 $ import maker-model j ctrlz.obj --as furnishing --unit in   (sound OBJ + one 0x1A byte, the old end-of-file mark of DOS programs)
 said: `? width 1 line of the file was not read (the first, line 9: "?"), so its sizes are not given` (same for form feed, vertical tab, NUL, U+0085; U+200B shows a blank quote).
 Honest (Unknown, never a wrong size) but a builder sees "?" and cannot find or fix it. Expected: such characters are not a line (or are named: "a stray end-of-file mark"), or the quote says which character.
U2 (builder; small) Same quote problem for a no-break space before a word (nbsp.obj): the quote looks like a normal line ` v -500 0 0`.
U3 (builder; small) Refusals that name the wrong cause (job unchanged each time, no size given):
 - a file with old-Mac CR-only line ends (cr.obj): "the file has no faces ... (no face line found)" (the whole file is one line).
 - a continued line with a backslash (cont.obj, contv.obj): "face parse error" / "numbers are written with a decimal point, not a comma" (there is no comma).
 - a point with fewer than three numbers (few.obj `v 0 0`, `v 5`, `v`): the same comma sentence.
 Expected: say the line has too few numbers / the file's line ends are not read / a line is continued.
U4 (builder; small) A file with one Latin-1 letter (`g café`, a byte 0xE9) or other bytes that are not text: "the file could not be read (read error)", no next step; the whole item is lost for a letter in a group name. (bin.obj, bin0.obj, latin.obj.) Honest, but not a builder's sentence.
U5 (builder; small) The sentence "1 line of the file was not read (the first, ...)" says "the first" when there is one; and a trailing `;c` or other trailing words on a point line make it Unknown rather than read (trail.obj: was 500 in at third reading, now Unknown): conservative and said, noted as a changed answer, right by the ruling.
U6 (builder; nothing) A not-read line plus a face naming a missing point (fl3.obj) comes in with no sizes and names the line; fl2.obj (no such line) is refused as before.
Not found: no size was ever Assumed or Known when a point was lost (every case above is Unknown x3); nothing silently dropped in the cases I tried; no Known anywhere.

## Count: blocks 0; should fix 1 (U1); small 4 (U2, U3, U4, U5); nothing 1 (U6).
Does anything stand in the way of accepting: no; U1 is a sound-file-loses-sizes case from a trailing Ctrl-Z/form feed that the lead may want mended first, but no wrong size can arrive.

## The mends of call 316, confirmed (the same judge, on the program of the mended tree)

# Fifth reading (bin4 vs bin3). Files judge/f, judge/r4 (all), judge/r5 (new). Runner r5/run.sh.
Changed answers bin3 -> bin4, all right: (1) single not-read line now says "(line N: ...)" without "the first" (bom-mid*, bom-two, dbl, nosp, trail, upper, wnan, wx, fl, fl3, stray); two or more still "the first, line N" (ln_two). (2) nbsp.obj: quote now says "with a character in it that does not show". (3) sound files that lost their sizes at the fourth reading now keep them, 10/10/10: ctrlz, ff, vtab, nul, nel, zwsp, stray2 (a line holding only the three BOM bytes), and cr.obj (lone-CR file, was refused "no faces", now 10/10/10). No other file of f/ or r4/ changed. The demos/maker-shape files all answer the same on bin3 and bin4.
Break attempts, all right: lone CR everywhere, mixed CR/LF/CRLF, \r\r\n, BOM+lone CR, CR before a point line, Ctrl-Z / NUL at the end of a point line or after the last line (500 in), Ctrl-Z alone between lines, NEL at the end of a point line, vertical tab as separator: width 500 in each (hand figure 500). A point line led by NUL, Ctrl-Z, form feed, NEL, no-break space or zero-width space: Unknown x3, "line 4: ..." with "a character in it that does not show" (nothing lost silently). A NUL, Ctrl-Z or zero-width space INSIDE a point line (mid-number): refused (job unchanged), by the old comma sentence. Line numbers: LF, CR, CRLF and mixed files all say line 9 for the stray on line 9; \r\r\n says 17 (each \r\r\n is two line ends, as an editor shows a blank line between): right.
W1 (carpenter; small) A lone CR inside a comment now starts a live line: "# a\rv 9 9 9\n" + 4 points + faces (cr_in_comment.obj) gives the invented point 1 and width 9 in instead of 500, Assumed, no word. This follows the ruling (a lone CR ends a line; VS Code and most editors show a line break there), and the points are in the file, so I call it right; recorded only because the size differs from the text if an editor does not break there.
W2 (builder; small, as ruled) mid-line NUL/Ctrl-Z/zero-width space in a number still refuse with "decimal point, not a comma" (wrong cause; V5).
No size was Assumed or Known where a point was lost in any case tried. Job file unchanged after the refusals tried.
Count: blocks 0, should fix 0, small 2 (W1 nothing-to-do, W2 ruled).
Nothing stands in the way of accepting the import.
