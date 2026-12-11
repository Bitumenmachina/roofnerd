# Contract 301F1b-fix3: the third reading's five points

`research/judgment-makershape-1211c.md` (T1 to T5), ruled in `DECISIONS.md`
call 314. The page is `demos/maker-shape.md` step 19, written first: do not
edit it. Same files, rules and machine's rules as
`contract-301F1b-fix2.md`.

1. **T1.** In an OBJ file, a line that is not empty, is not a comment (`#`)
   and does not begin with a word OBJ has (v, vt, vn, vp, f, l, p, o, g, s,
   mtllib, usemtl, usemap, and the words of its curves and surfaces: cstype,
   deg, bmat, step, curv, curv2, surf, parm, trim, hole, scrv, sp, end, con,
   mg, bevel, c_interp, d_interp, lod, shadow_obj, trace_obj, ctech, stech,
   maplib, call, csh), each followed by a space, a tab or the line's end, is
   counted, after the three bytes at the file's head are taken off. Where
   there is one or more, the item's three sizes are Unknown, the reason
   saying how many lines were not read and quoting the first (at most 40
   characters of it) with its line number; the reply says the same under
   "not in the model, or not read". The file is not refused and nothing is
   guessed. The road is the one `unmeshed` takes in
   `crates/files/src/body.rs` today. Step 19.
2. **T2.** Every unit a context names is named in the reply, in the file's
   order, each once ("inches, millimetres and centimetres").
3. **T3.** A point's fourth word that is not a number is an unread line
   (point 1), not a weight; `nan` and `inf` as a fourth number likewise.
4. **T4.** "1 point has a fourth number, which is not used" (and "{n}
   points have ...") in place of "carries a weight that is not used". The
   page's steps 16 says "carries a weight": the lead changes the page; hold
   the new words.
5. **T5.** The refusal of a file whose ending lies ends "save it again as
   an OBJ or a STEP file, or give it the ending of what it is", after the
   words `kind` gives. `kind`'s own words do not change.

Each seen red before on your tests or on
`/tmp/claude-0/-home-user-roofnerd/ca6a484f-c0e5-523e-99ce-c9d574b09f03/scratchpad/312/bin2/plumbline`.
Report to `.../312/fix3-report.md`, patch to `.../312/fix3.diff`
(`demos/maker-shape.md` left out). The judge's own files, which you may run
but not change, are in `.../312/judge/f/`: `bom-mid6.obj`, `upper.obj` and
their like must each come in with three sizes Unknown and the count said.
