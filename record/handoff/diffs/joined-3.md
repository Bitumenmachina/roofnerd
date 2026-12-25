# Hand-back: joined-3 (the pages, the workbook, the bid, the opening, the roof). Not applied.

**Base: f6e6a5ba** (program as it stood then). The branch has moved since (call 477 among it); the steps apply
cleanly on 474fa06 too, with nothing left over but the branch's own eight files. `joined-3.diff` is the whole;
`joined-3-steps/01` to `09`, applied in order on the base, give exactly the joined tree (checked: no file differs).

## Still red, and why
1. `demos/page.sh` s1, three points (pm rows, their order, architect rows): 90 rows on the page, 92 on the sheet.
   The two are the sheet's foot sentences ("Rows share lines ... $17,683.44", "Findings ... $3,369.90 sits on them").
   s1 would have them as rows; s2 forbids a dollar on the architect's page. Needs s1 changed (skip sheet rows with
   no What): yours. The PM's page does carry the findings sentence, as a note.
2. App `walls_traced_by_their_faces_over_a_drawn_plan_are_the_size_it_draws_them` (call 470): fails, as known.
Nothing else is red.

## Joins, by file and line (final tree)
- 01 `world/src/export.rs:453`: 462W x 462A, `formulas && !l.counts()` with `IN_NO_TOTAL`. `demos/README.md` rows: both.
- 02 `demos/README.md:91`: a row for `firm.sh` (the commit check refused the list without it).
- 03 `owner.rs:335,344,357`: `not_firm` and `good_until` both; the line is 469A's, set as plainly as 469H sets it.
  `page.rs:134`: 469H's homeowner page stands; legend as the tip. `cli/src/main.rs` usage, merged verb by verb;
  `money.rs:764,782` and `paper/pdf.rs:94,144`: the program's name from its one place (409N) with 469H's flag and
  `producer`. `demos/page.sh` s5: 469H's extra proposal run, the tip's checksum.
- 04 `page.rs:872`: 469P's "Not in 3D" span and 469H's `unmarked` both; 469P's word for an empty list on the old
  homeowner page goes with that page (469H has no verify list, call 469 point 3).
- 05 440S1e was built on a base never pushed (0d82dac2 + 440S1d): rebuilt locally so the 3-way had its blobs.
  `sheets/src/lib.rs:77-102`: one `not_read` and one Windows-1252 reader (461S's, held by its test); 461S's words.
  `bids.rs:234-239,878`: 440S1e's `gone()` with 469A's line: ours at any count, said when taken out.
  **`export.rs:977`: the "to verify" line now stands before the "other lines" count line, not after it** (my choice:
  440's two tests hold the count line as the last row, and both then hold as written). `docs/SPEC.md:306`: each row
  its own side.
- 06 461A2: `cli/src/main.rs` usage only, both sides' rows.
- 07 `page.rs:280,390,395`: findings under "Findings", rows from `vif`'s list; dollars on the PM's page only.
  Under 80 lines. The rows are `verify` rows of class `finding`.
- 08 462R: `view.rs:1207`, its roof condition inside 461A2's list (with `Opening`). `docs/SPEC.md:637`: 462A's
  paragraph kept, 462R's added from "A roof's allowance stands for the whole roof", as you said.
- 09 `page.rs:291`: **a fault on the tip**: the PM's page would not write for a job with an allowance ("sheet has 1
  lines and the estimate 0", 462 point 8's rows). Found by `firm.sh` f7. The page now takes them.

## Expectations moved (old -> new, ruling)
- `tests/call469.rs`: "62 rows are on things still to verify on site" -> "64" (assembled sample; call 467 point 2,
  the two door's-way clashes). The plain sample's 62 stands.
- `demos/firm.sh` f8: 880d9fd3c364b5f7 -> 945f47204b9a39b0 (409N on the tip; calls 467 point 6, 474). Estimate
  f4e624b8646cd803 unmoved.
- `demos/firm.sh` `rows_of`: reads past rows of class `finding` (a reading, no figure moves; step 07, call 474).
- `demos/bids.sh` h10: "save it as a workbook (.xlsx) or CSV" -> "save it as XLSX or CSV" (your ruling).
- `bids.sh` c2, k4: "the job Known" -> "the job Assumed" (call 469 point 1).
- `bids.sh` a1q, h2: step added (`sure_wall1`: wall 1's type, line, height, its level's elevation, its type's
  thickness measured as found), your ruling. a1q's words stand. h2: "wall 1, Paint, two coats, How sure: his sheet
  Assumed, the job Known" -> the same for Gypsum board, Hang and tape, and Paint, in sheet order. `bids.md` h2 says so.
- 461A2's in `ifc/tests/call461a.rs` and 462R's (roofwhole r3, r6; shingle; call374; d4; world_rooms): as their
  notes list. None met a line another step moved.
- `proposal.sh` keeps the `carry lines` step and the overhead sentence.

## Read for what is taken away
No test removed, renamed or ignored; no file deleted. Tests in the touched files: call461a 8 -> 11, call462r +5,
call462w +2, call469 +1, owner 9 -> 12; the rest unchanged in number.

## Run (on base + 01..09)
- Build of both programs; four gates; licences; window lock: pass.
- `JOBS=4 tools/check.sh`: model 1,127, command line 182, sheets 12, IFC 145, roofing 122, plans 241, files 11,
  bodies 84 passed, 0 failed. Demonstrations 105 passed; its two reds were `page` (above) and `foundation`, which
  was my setup (IfcOpenShell on PYTHONPATH, which its `python3 -I` does not read). Installed with pip outside the
  tree, `foundation` passes, as do the other eight that use it. So the check itself ended FAIL on those two.
- Window crate (`check.sh` leaves it out): 168 passed, 1 failed (above).
- page 104 pass 3 fail; proposal 97, firm 24, recalc 29, bids 85, rooftwice 32, 0 fail; export, lists,
  casedopening exit 0.
- `-p buildos-cli` is the package `buildos`. The six crates ran through `check.sh` and the window's run, not in one
  cargo command (that ran the disk out linking them together).
- On the branch at 285ddd91: `joined-3.diff` applies with no conflict; build, call233m, `devices.sh` pass;
  `page.sh` the same three. Nothing else was rerun there.

## Not run
Window demonstrations, `committed.sh`, `portmap.sh` (no BIMCraft source here), no picture of any page or window
looked at, no judge. 462R's and 461A2's own "not done" lines stand (the window still draws a door for an opening).
