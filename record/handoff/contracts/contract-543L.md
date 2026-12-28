# Contract 543L: a line changed on the sheet (2026-12-28)

Call 543. Found on dd061aa7 by the estimator's judge
(`record/research/judgment-estimator-1228d.md` findings 1 to 8, 10
and 11) and twice by the builder's (`judgment-builder-1228c.md`
finding 10). Reproduce each first. Read
`record/handoff/cloud-builder.md` first.

**Ruled.**
1. **Taking a line off changes that line and no other.**
   `remove-line a.json wall-0010 "Studs, 2x6 at 16 in"` on the
   assembled sample: the reply says $390.45; the job cost falls
   $630.08, because Plates $122.40, Headers $108.63 and Sills $8.60
   go Unknown ("a figure it is worked out from is not known"). The
   wall has not changed. Those lines are worked from the wall; where
   a line's quantity is worked from another line's figure, taking
   that line off leaves the figure. Find it for every pair in the
   starter assemblies, not for studs alone.
2. **A reply's count and its dollars are the same line.** "took ...
   51 EA, $390.45" where the sheet has 57 EA at $6.85: the count is
   before waste, the dollars after. The reply says the quantity the
   sheet shows.
3. **An allowance on a wall is on the area the wall's lines read.**
   An outside wall 10 ft long and 8 ft high: its allowance is carried
   on 76 SF (its center line), its siding and framing lines on 80 SF
   (its outside face), and `price` prints "$50.00 per SF" over "which
   is ~$8.7489 per SF of its outside net area", two rates on two
   areas. Call 511: an outside wall is read at its outside face on
   every list. Ruled: the allowance of an outside wall is on its
   outside net area, a partition's on the face its list gives; the
   two rates in `price` are on the same area and say which; the
   owner's page prints that area. If either sample's price or saved
   job moves by this, stop and report before going on.
4. **A plain number typed on a line that prints in hours is asked
   which.** "Hang the siding ~7.5833 hr": `set ... quantity 1`
   answers "quantity = 1 SF" and the line is $1.80 where it was
   $409.50; `"24 hr"` is refused in words nobody can act on. Ruled:
   on a line shown in hours and worked from a production rate, a
   plain number is refused in one line that gives both ("24 SF of
   work, or 24 hr") and `"24 hr"` is taken as the line's hours, said
   with what they were and that the production rate no longer works
   them. Do it with what the saved job already holds for a line's
   hours; if nothing can hold hours typed on such a line, stop and
   report: the saved job's form is the lead's.
5. **A formula changed by the program is said.** `set ... quantity
   net_area` on an outside wall is kept as `outside_net_area` (335 SF
   for 330) and the reply shows the new words without saying they
   were changed or why; `line ... net_area` does not echo it at all.
   Both say it: "net_area on an outside wall is its outside face:
   outside_net_area, 335 SF".
6. **A unit price typed on a line says what it did.** `set ...
   unit_cost "9,500"` on a line at $9.50: "set ... unit cost = 9,500
   (Known)", and the price is up $2.5 million with no word. Ruled:
   the reply gives the price before and after, as `set ... quantity`
   does, and a figure far from the one it replaces is held and asked,
   by the test and in the words a price list's far price gets on
   import.
7. **A refusal says what to do.** `cost-type ... subcontract` on a
   labor line with a production rate, `labor off` on a material line,
   `$100/LF` as a wall's allowance, "its row says no size": each
   names the road that exists (or says there is none and what to do
   instead).
8. **A thing carried at an allowance is named on the sheet.** With
   two allowances and no lines `estimate` shows "Allowances
   $8,930.00  2 things priced by an allowance and no cost line" and
   names neither. Each is a row with its name, its area and its rate.
9. **In the workbook a price left blank is not $0.00.** A unit cost
   cleared in the written workbook: the amount reads 0.00, the recap
   falls with no note, and "Hours" does not follow a change. Ruled:
   an amount whose price or quantity cell is empty is empty, not 0,
   and the recap counts such lines beside its total ("1 line with no
   price") by a formula; the hours cell of the recap is a formula
   over the lines' hours where the lines' hours are cells. Say
   exactly which formulas changed; `tools/` has the workbook's own
   check.

**Files.** `crates/world/src/editing/items.rs` and `lines.rs` /
`derive.rs` only where a line's figure is worked from another's
(point 1: say what you changed in the arithmetic and prove no
quantity of either sample moves), `crates/cli/src/main.rs` (the
replies of `remove-line`, `set`, `cost-type`, `labor`; another
contract changes the `line` verb's handling of a bare count: leave
it), `crates/world/src/components.rs`, `crates/world/src/view.rs`
only for points 3 and 8, `crates/sheets/` and `export.rs` for point
9. Not `bids.rs`, `vif.rs`, `tables/prices.rs`, `owner.rs` beyond the
one area of point 3.

**Checks, red first.** `crates/world/tests/call543l.rs` and
`demos/linechanged.sh` with `demos/linechanged.md` worked by hand:
the studs off wall-0010 (job cost falls $390.45 and no other line
moves; put back, to the cent); each other line of the wall taken off
alone; the 10 ft wall's allowance on 80 SF ($4,000.00) and its two
rates; hours typed plain (refused both ways named) and as "24 hr"
(24 x the rate, worked by hand); `net_area` said; "9,500" held and
"9.75" taken with the price before and after; the four refusals;
the two allowances named; the workbook recalculated with LibreOffice
if it is on the machine (a blank price: no 0.00, the count beside
the total). The two samples save byte for byte as before and their
prices do not move.
