# Contract 461P: a plan drawn with both faces of its walls (2026-12-25)

Call 461 point 2; `record/research/judgment-files-1225.md` A3.

A one-page vector PDF of a 40 ft by 24 ft house drawn the ordinary way
(two nested rectangles: the outside and the inside face of the outside
walls, 6 in apart; one partition as two lines; no border and no title
block) gives, after `calibrate`, 1 wall "in doubt" from `find-walls`,
and four of its lines are called "the sheet's border".

1. The outside walls of such a plan are found as walls: the pairing of
   an outside face with its inside face at a wall's thickness wins over
   reading the largest rectangle as the sheet's border. A border is a
   rectangle with no paired line inside it at a wall's thickness (and
   the checks keep the plans with a real border finding what they find).
2. By hand for the plan above: 5 walls (4 outside at 6 in, 1 partition),
   their lengths on their center lines, each said with how sure.
3. The same plan with a border and a title block drawn round it finds
   the same 5.

Checks first, red first: the PDFs are made by the test or the script
itself (the repository already makes small PDFs for its plan checks:
use that maker, not a new one); `demos/` plan demonstrations that exist
still pass with no expectation moved. If an expectation of an existing
plan check would have to move, stop and say which and why.

May touch: `crates/plans/src/` (the finder), its tests, one new
demonstration page and script. The window's use of the finder is not
changed.
