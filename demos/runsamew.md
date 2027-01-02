# A duct's size checked as drawn, in the window (calls 572, 573)

The made-up whole house. Three ducts are of one size, "Duct 20 in × 10 in,
assumed": the return riser's two pieces and the first-floor return. The man in
the field puts a tape on the riser's first piece and finds it as drawn.

`demos/runsamew.sh` makes the house on the command line and does the rest in
the window: the VIF list, the riser picked from its row, Size, "same".

## What is so, by hand

1. **The list says where** (call 572). Each row's Location is the level, the
   room and the place in it from the southwest corner, as the written list has
   it; a type's row says the things it stands for. Read in picture 01.
2. **Only the piece read is Known** (calls 568, 573). Said: "return riser,
   piece 1 of 2: size is 20 in × 10 in, found as drawn"; "it is duct 20 in ×
   10 in now, a type of its own"; "2 ducts stay Duct 20 in × 10 in, assumed,
   as they were". Nothing is said to be "still to measure": both sides were
   read.
3. **The clashes it settles are said** (calls 569, 573). The riser's first
   piece goes through the north wall and the floor; with its size Known each
   is "clash confirmed, now a finding". The window's lines are the command
   line's for the same two readings (width same, depth same).
4. **The price does not move**: nothing was resized. $468,909.98 before and
   after.
5. **The saved job is the command line's**: `vif`, `clashes` and `estimate`
   print the same for the job the window saved and for one given the two
   readings at the command line.
