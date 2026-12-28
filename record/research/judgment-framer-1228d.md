# Judgment (not ruled): framer and roofer, the estimator reading quantities, a house that is changed

Commit judged: `dd061aa7` (detached). Built `cargo build -p buildos` (debug);
`--offline` failed first for a missing crate, so it was built without it.
Command line only. `$B` is `target/debug/buildos`; `S='--status Known --source plan'`.
All sizes and prices are made up.

## Ranked, worst first
1. Finding 1: no floor by its walls in a plain 38 x 24 house with one partition.
2. Finding 2: east wall in 2 ft, both floors keep the old size and price, and cannot be laid again.
3. Finding 7: outside wall out (or moved `--alone`), floor priced on a shrunken shape, `check` says checks out.
4. Finding 6: a roof 12 ft in the air, `check` says checks out.
5. Finding 4: doors and windows across a partition's end.
6. Finding 11: 36 ft 2x10 joists priced without a word.
7. Finding 5: wall through the floor above; level height changes nothing.
8. Finding 8: missing floor, footing, roof: `check` silent.
9. Finding 3: no way to lengthen a wall or change its type.
10. Findings 10, 9, 12 (words and names).

All of 1, 2, 4, 5, 6 and 7 were run a second time on a freshly drawn job and did the same.

## Findings (numbered in the order found)

### 1. A floor cannot be laid by its walls in a plain house with one partition (wrong money / quantity)
Seat: framer, estimator. Reproduced many times.

    $B new f.json F
    $B level f.json L1 --elevation "0 ft" --height "9 ft" $S
    $B type f.json wall W6 --thickness "6 in" $S
    $B type f.json wall P4 --thickness "4.5 in" $S
    $B type f.json floor F --thickness "12 in" $S
    $B wall f.json L1 W6 --points "0,0 38,0 38,24 0,24" --closed --face outside --height "9 ft" $S
    $B wall f.json L1 P4 --points "12,0.25 12,23.75" --height "9 ft" $S
    $B floor f.json L1 F --walls $S

Said: `buildos: the new floor, its floor boundary: points 2 and 3 are the same point` (exit 1).
Right: a 38 x 24 floor, 912 SF, 124 LF. Nothing is wrong with the drawing.
- Partition at x = 12 or 20 ft fails; at 8, 10, 14, 16, 19 it works. Same with a 3 1/2 in or 6 in partition.
- L-shaped houses too: refused at overall widths 38 and 39 ft with a partition at 12; fine at 37 and 40.
- The sentence names "points 2 and 3" the person never typed, and says nothing to do about it.
- `--edge center` does lay it, at 881.25 SF: 30.75 SF less than the outside-face floor (measured a different way).

### 2. Move an outside wall in 2 ft: both floors stay at the old size and price (wrong money)
Seat: estimator, framer. Same cause as 1, met as a change.

Draw (two levels, L outside walls, three partitions a level, floors by the walls, starter
assemblies): the script at the end of these notes. East wall of the first floor is wall-0124.

    $B move c.json wall-0124 --by "-2,0" $S

Said: `floor 1 on First floor: its walls no longer enclose it; it keeps its last outline, 1,248 SF, 152 LF`
(and the same for the second floor). The walls do enclose it. Right: 1,200 SF, 148 LF each.
- -1.9 ft gives 1,202.4 SF and -2.1 ft gives 1,197.6 SF; only exactly -2 ft fails.
- Subfloor stays 40.95 sheets (right 39.375), rim 80 LF (right 76), floor labor 59.43 hr (right 57.14), on both floors.
- `check` ends `floor 1 reaches 2 ft 3 in past its walls`, printed twice as `floor 1` with no level; its first line is still `job checks out`.
- `estimate` marks the floor lines `! its quantity: to the outside face of the walls`, which is now false. No line of the estimate says "last outline"; `price`, `export pm`, `export supplier` say nothing of it either (subfloor 82 sheets goes to the yard).
- The way out a person would try, remove the floor and lay it again, is refused (finding 1's sentence). Job cost drops by $8,290.26 with the floors gone and they cannot be put back by the walls.
- Moving the wall back +2 restores every figure to the cent. That held.

### 3. There is no way to lengthen a wall, change its type or thickness, or set its height; the refusals point the wrong way (misleading)
Seat: framer. From the job of finding 2 (`c.json`; wall-0123 is a first floor outside wall, wall-0136 a partition).

- `$B set c.json wall-0136 length "22 ft" $S` says `wall-0136 has 13 cost lines; say which one with --line`. A person follows it: `--line "Studs, 2x4 at 16 in"` then says the line `carries "length", which its quantity, "studs", does not use`.
- `$B set c.json wall-0123 type "Partition 2x4" $S` gets the same "say which one with --line" answer.
- `$B set c.json "Outside 2x6" thickness "8 in" $S` answers with a list of fields; `measure ... thickness` says the wall has no such value. Neither says "remove it and draw it again", which is the only road found.
- `$B set c.json wall-0123 height "10 ft" $S` sends to `measure`, which is for a tape reading on site, not for a design change.

### 4. A door or window goes right across a partition's end, and `check` says the job checks out (wrong work / misleading)
Seat: framer. From `c.json`. wall-0135 is a partition at x = 20 that tees into first floor wall-0123; its end is 19 ft 9 in along wall-0123.

    $B move c.json window-0147 --offset "20 ft" $S     # 3 ft window, glass across the partition
    $B move c.json door-0143 --offset "19.75 ft" $S    # entry door dead on the partition
    $B door c.json wall-0128 "Door 2868" --offset "15.75 ft" --sill "0 ft" $S   # door on the other partition's tee
    $B check c.json

Said each time: taken, `job checks out`. Moving the door there also drops wall-0123 studs from 46 to 44.
Right: a partition cannot die into a door or a window; refuse it, or say so in `check`, naming both.

### 5. A wall measured 1 ft taller than the storey goes through the floor above and nothing says so; a level height "measured" changes nothing and does not say that (wrong quantity / misleading)
Seat: framer, estimator. From `c.json` (first floor walls were drawn `--height "9 ft"`, level two at 10 ft with a 12 in floor).

- `$B measure c.json wall-0123 height "10 ft" --source me` — siding, sheathing, board and labor grow (+$622.50, figures add up); the wall now stands 1 ft past the underside of the floor and the wall over it. `check`: `job checks out`. The other five outside walls stay 9 ft and nothing says the corners no longer meet at the top.
- `$B measure c.json level-0114 "level height" "10 ft" --source me` — said `First floor: level height is 10 ft, measured`. No wall, quantity or dollar moves (walls carry their own height) and it does not say so. The second floor stays at 10 ft.
- Both say `the price has no figure yet` on a job whose estimate reads ~$121,889.36.

### 6. A roof raised off its walls stays priced and `check` says the job checks out (a thing left in the air)
Seat: roofer, framer. From `c.json` (walls' top 18 ft).

    $B set c.json roof-0167 eave_height "30 ft" $S
    $B check c.json

Said: `set roof-0167 eave height = 30 ft (Known) and worked the roof again`, then `job checks out`. Price unchanged to the cent.
Right: a roof 12 ft 6 in clear of the top plate is not a house; `check` should say so. Only `vif` shows it, as one item among others: `~roof 12 ft 6 in above the walls' top`.

### 7. Take an outside wall out: the floor is priced on a shrunken shape, the house is open, and `check` says the job checks out (wrong quantity / misleading)
Seat: estimator, framer. From `c.json`.

    $B remove c.json wall-0124
    $B check c.json

Said at the time: `The house is open where wall 2 was, 24 ft`, and `floor 1 on First floor follows its walls: 1,248 SF and 152 LF before, 726.75 SF and 112.38 LF now`.
`check`: `job checks out`. The estimate prices subfloor 23.85 sheets, 28 joists, 72 LF rim, 34.6 hr, with no flag. The second floor wall over the gap, the roof and footing 2 stay, the upper floor stays 1,248 SF.
The same happens with `$B move c.json wall-0124 --by "2,0" --alone $S` (corners left open 2 ft): floor 1,248 -> 726.75 SF, job $121,889.36 -> $109,125.97. The move says `the corner of wall 1 ... and wall 2 ... is open, 2 ft apart`; `check` afterwards lists the roof and footing 2 but not one open corner and not the shrunken floor.
Right: nobody took 521 SF of floor out of the house. Keep the last outline and say so (as it does elsewhere), and `check` should say the house is open and what stands over nothing.
Held: drawing the wall and its window back returns every figure to the cent.

### 8. `check` says nothing about other things left with nothing under them or missing (misleading)
Seat: estimator. From `c.json`, each alone: `remove c.json floor-0141` (a level with walls and rooms and no floor, $4,145.13 gone), `remove c.json footing-0161` (an outside wall on no footing), `remove c.json roof-0167`. Each then `check`: `job checks out`. The removal line says the dollars; a day later nothing does.

### 9. A room, a wall, a type cannot be renamed; a floor cannot be moved or reshaped (misleading refusal)
Seat: estimator, framer. `$B rename c.json "Living" "Great room"` (also `"wall 1"`, `wall-0123`, `"Outside 2x6"`): `"Living" is not an item of the job; buildos items <file> lists them`. A person cannot tell that rooms are not renamed at all. `$B move c.json floor-0141 --by "10,0" $S`: `a floor is not moved this way; a wall, a run, ... is` — no road named.

### 10. The estimate and `check` name `wall 1`, `floor 1`, `door 1` with no level (misleading)
Seat: estimator. Two-storey job: `estimate` has two `wall 1  [wall]` blocks and two `floor 1`; only the number in brackets tells them apart. `check` printed `floor 1 is on its last outline` twice over, one per floor, with no level.

### 11. Floor joists 36 ft long, in 2x10, priced with no word (wrong work)
Seat: framer. From `c.json`: `show c.json floor-0141` gives `joist longest 36 ft`, 32 joists of `Joist, 2x10` at one price each; `check`: `job checks out`. No 2x10 spans 36 ft or 24 ft, and lumber does not come so. Only the supplier list says `over 20 ft: ask the yard; longest 36'-0"`. The estimate line says only `joists usually span the short way: say which way these run`. The partitions under are not taken as bearing and it does not say the span is from outside wall to outside wall.

### 12. Corner and tee studs are not counted; the estimate calls their allowance "waste" (a word)
Seat: framer. A 16 ft partition has 13 studs with or without a partition teeing into it or a corner at its end. The starter table's source for the 10% reads `culls, corners and blocking: the estimator's allowance`, but the estimate line reads `includes 10% waste`. A framer cannot tell whether his corners and backing are in.

## What I tried that held
- From the drawn house, by hand: wall lengths, gross and net face per wall and side (inside faces 2,462.33 SF to the hundredth), room floor area 1,145.38 SF, footing 150 LF and 7.41 CY, roof 1,569.72 SF, eave 160, hip 97.5, ridge 28, valley 19.5, 55 bundles of shingles, plates, headers, sills, sheathing.
- East wall out 2 ft: walls, floors, rooms, footing, roof, shingles, rafters all follow and add up; back again is zero change to the cent. Every other outside wall by 2 ft either way followed, except finding 2.
- Partition moves: rooms re-measure, names and lines kept. A partition pushed into an outside wall it does not meet is refused with the distance it can go.
- Split a room (partition at x = 8): `check` names the new area with no room; taking the partition out returns to the cent.
- Window widened by a new type: headers 13 -> 19 LF, sill 3 -> 6 LF, siding and board down 12 SF, casing 20 LF, and it says to check the prices.
- Window, door, outside wall removed and put back: to the cent.
- Door or window past a wall's end, or over another opening: refused, with the distance.
- Roof pitch 8:12 by edges, overhang 2 ft, eave height, an edge moved and moved back, gable and back to hip: figures match by hand and return to the cent. A second roof or floor on the same ground is refused. Roof removed and drawn again: same price.
- Gable walls: sheathing and siding take the gable; the estimate says the gable's frame is not counted.

## Not run
The window (`buildos-app`); `tools/check.sh`, `committed.sh`, `window-run.sh`; `--top <level>` walls under a level change; low-slope roofs; stairs; openings in floors; the workbook export; IFC out; a footing on its own moves; `try`; party copies.

## The builder's findings (`judgment-builder-1228c.md`, read after the walk above was written)
- 1, second roof over the same walls: not met in my cold walk (I only tried the identical roof, refused); tried after reading, the roof with the overhang left off is taken and `check` says `job checks out`.
- 2, moved outside wall leaves a teed partition short: not met; my teed partitions followed on every outside wall move.
- 4, a door where a partition tees in: met (my finding 4).
- 8, soffit as eave length times overhang: not met; I did not check the soffit.

## The job the findings start from
Save as `draw.sh`; `./draw.sh c.json`. `$B` and `S` as at the top.

```sh
J=$1
$B new $J "Judge house"
$B import assemblies $J starter >/dev/null
$B level $J "First floor" --elevation "0 ft" --height "9 ft" $S
$B level $J "Second floor" --elevation "10 ft" --height "8 ft" $S
$B type $J wall "Outside 2x6" --thickness "6 in" $S
$B type $J wall "Partition 2x4" --thickness "4.5 in" $S
$B type $J floor "Floor 12" --thickness "12 in" $S
$B type $J door "Entry 3068" --width "3 ft" --height "6 ft 8 in" $S
$B type $J door "Door 2868" --width "2 ft 8 in" --height "6 ft 8 in" $S
$B type $J window "Win 3040" --width "3 ft" --height "4 ft" $S
$B type $J footing "Footing 16" --width "16 in" $S
$B wall $J "First floor" "Outside 2x6" --points "0,0 40,0 40,24 24,24 24,36 0,36" --closed --face outside --height "9 ft" $S
$B wall $J "Second floor" "Outside 2x6" --points "0,0 40,0 40,24 24,24 24,36 0,36" --closed --face outside --height "8 ft" $S
for L in "First floor" "Second floor"; do
[ "$L" = "First floor" ] && H="9 ft" || H="8 ft"
$B wall $J "$L" "Partition 2x4" --points "20,0.25 20,35.75" --height "$H" $S
$B wall $J "$L" "Partition 2x4" --points "0.25,20 20,20" --height "$H" $S
$B wall $J "$L" "Partition 2x4" --points "20,12 39.75,12" --height "$H" $S
done
$B check $J | tail -15
for L in "First floor" "Second floor"; do $B floor $J "$L" "Floor 12" --walls $S; done
$B door $J wall-0123 "Entry 3068" --offset "10 ft" --sill "0 ft" $S
$B door $J wall-0135 "Door 2868" --offset "25 ft" --sill "0 ft" $S
$B door $J wall-0136 "Door 2868" --offset "10 ft" --sill "0 ft" $S
$B door $J wall-0137 "Door 2868" --offset "8 ft" --sill "0 ft" $S
$B window $J wall-0123 "Win 3040" --offset "30 ft" --sill "3 ft" $S
$B window $J wall-0124 "Win 3040" --offset "12 ft" --sill "3 ft" $S
$B window $J wall-0128 "Win 3040" --offset "10 ft" --sill "3 ft" $S
$B window $J wall-0127 "Win 3040" --offset "12 ft" --sill "3 ft" $S
$B window $J wall-0129 "Win 3040" --offset "30 ft" --sill "3 ft" $S
$B window $J wall-0134 "Win 3040" --offset "10 ft" --sill "3 ft" $S
$B room $J "First floor" "Living" --at "10,8" $S
$B room $J "First floor" "Bedroom 1" --at "10,28" $S
$B room $J "First floor" "Kitchen" --at "30,6" $S
$B room $J "First floor" "Dining" --at "30,18" $S
$B room $J "Second floor" "Loft" --at "10,8" $S
$B room $J "Second floor" "Bedroom 2" --at "10,28" $S
$B room $J "Second floor" "Bedroom 3" --at "30,6" $S
$B room $J "Second floor" "Bedroom 4" --at "30,18" $S
$B footing $J "First floor" "Footing 16" --points "0.25,0.25 39.75,0.25 39.75,23.75 23.75,23.75 23.75,35.75 0.25,35.75" --closed --depth "12 in" $S
$B roof $J "Main roof" --points "0,0 40,0 40,24 24,24 24,36 0,36" --pitch 6:12 --eave-height "18 ft" --overhang "1 ft" $S
$B set $J "Outside 2x6" priced_as "Exterior wall, 2x6, lap siding"
$B set $J "Partition 2x4" priced_as "Interior partition, 2x4"
$B set $J "Floor 12" priced_as "Framed floor"
$B set $J "Entry 3068" priced_as "Entry door"
$B set $J "Door 2868" priced_as "Interior door"
$B set $J "Win 3040" priced_as "Window"
$B set $J rooms priced_as "Room, hardwood floor"
$B set $J roofs priced_as "Asphalt shingle roof, whole roof"
$B set $J "Footing 16" priced_as "Strip footing, formed, two #4 bars"
```

Prices (made up), for the dollar figures: `$B export prices c.json p.csv`, give row n (from 1)
the price `2 + ((n-1) mod 13)`, `Known`, `made up`, and `$B import prices c.json p.csv --status Known --source "made up"`;
then `$B set c.json "<name>" price <n> $S` for `Joist, 2x10` 9, `Stud, 2x6` 6, `Stud, 2x4` 4, `Rafter, 2x8` 12;
then `$B crew c.json <2|3|6|7|8|9> 50 --status Known --source made-up`. Job cost $121,889.36, 49 lines
left out for no price (window units, casing, trim and the like).
