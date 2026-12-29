# tworeadings: a reading is not changed by the next reading

Call 551 (contract 543M, ruling 1). `demos/tworeadings.sh` checks it
at the command line on a made-up roof.

## The fault

A hip roof drawn off a plan over a wall line 24 ft by 16 ft: 6:12,
the eaves at 8 ft, the overhang 12 in, all Assumed. On site the eaves
are taped at 8 ft 2 in and the reply says so. Then the overhang is
taped at 16 in. The eave line goes 4 in out, and the program carried
the eave's edge down the slope with it (call 511: the plane stays
where it is at the walls): 4 in × 6/12 = 2 in, so the eave height
read 8 ft, Assumed, "moved with the overhang". The man's 8 ft 2 in
was gone, and nothing on the reply said a reading had been dropped.

## The rule

A value read on site is not worked again from another reading. Where
the eave height was measured, an overhang measured after it moves the
eave line and leaves the eave height as read, Known. What follows is
the plane: it is 2 in higher at the walls, and the reply says so. A
roof whose eave height was not measured is carried as before.

## By hand

| Step | Eave line | Eave height | Surface |
|---|---|---|---|
| as drawn | 26 ft × 18 ft | 8 ft, Assumed | 468.00 × 1.118034 = 523.24 SF |
| eaves taped 8 ft 2 in | the same | 8 ft 2 in, Known | 523.24 SF |
| overhang taped 16 in | 4 in out each side: 26 ft 8 in × 18 ft 8 in | **8 ft 2 in, Known** | 497.7778 × 1.118034 = 556.53 SF |

(A 6:12 slope is √(1 + 0.25) = 1.118034 on the slope. The surface is
the same as before this call: only the height moved.)

The second roof is the same and its eaves are never taped: the
overhang taped at 16 in carries its eave height to 7 ft 10 in, as
call 511 has it.
