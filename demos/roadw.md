# The road to a price is on the screen (call 464 part C, contract 464P): written before it is built

An estimator took a first job to 540 line items and could not find where a price goes:
the cells that said "Not priced" were dead, the price could not be clicked, "Price it"
stood shut behind the ducts, and brick put on a wall made the house cheaper and did not
say why (`record/research/judgment-firstjob-1225.md`, part 2, sections 2c, 2e and 3).

The script is `demos/roadw.sh`: the real program, a real pointer and keyboard, on a
virtual display. Every name and every figure is made up. A control is pressed only where
the map says it can be seen, and is brought in sight with the wheel.

## The house

Four walls 9 ft high round 24 ft by 16 ft, a door 3 ft by 7 ft and a window 3 ft by 5 ft
in wall 1, each wall "Exterior wall, 2x6, lap siding" of the starter's assemblies,
nothing priced, no roof and no ducts. Overhead 10 %, profit 8 %.

- Walls 1 and 3: 24 x 9 = 216 SF each. Walls 2 and 4: 16 x 9 = 144 SF each. Together 720 SF.
- Lap siding, less the door (21 SF) and the window (15 SF): 720 - 36 = **684 SF**.
- Wall sheathing, by the 32 SF sheet: 720 / 32 = **22.5 sheets**.
- Weather barrier, by the 900 SF roll, less the openings as the assembly has it (`net_area`): 684 / 900 =
  **0.76 roll**. (Written first as 0.8, off the whole face: the hand figure was wrong, not the program's.)

## The session, and what each step has to show

- **r1, the price can be pressed.** The house opened: the price's own words ("N lines not
  priced") are a control. Pressed, the estimate window shows the list "Not priced", its
  count the same N, and an item's unit cost there is a field.
- **r2, a price typed on an item prices it on every line.** 4 typed for Lap siding: each
  of the four walls holds $4.00 a SF. 684 x 4 = **$2,736.00**. Overhead 273.60, profit
  8 % of 3,009.60 = 240.77: the price **$3,250.37**. The window says how many lines took it.
  Four lines fewer are not priced, and the siding is off the list.
- **r3, a price with lines left out reads as so far**: "Price so far" beside the
  $3,250.37 in the model window and in the Recap. Under it the divisions with no line
  item are named (Mechanical and Electrical among them), and By division says "No line
  items" on their rows.
- **r4, By item's own cell.** "Whole estimate" pressed: the Recap, By division, By item
  and Line items stand as before. 20 typed in By item for Wall sheathing: 22.5 x 20 =
  **$450.00** over the four walls.
- **r5, "Price it" is open** in Getting started, with the roof and the ducts not drawn,
  and names both roads: the unit costs, and the yard's (Supplier report out, Price list
  back in).
- **r6, a change that adds lines with no price says how many.** Wall 1 changed to brick
  veneer: "2 line items added. 2 not priced." (the brick and its ties), and what came off
  is said as it was: its siding, 216 - 36 = 180 SF at $4.00, **$720.00** out of the job cost.
- **r7, Unit cost on the wall's panel lets the brick be picked**: under the field, the
  wall's lines not priced; Brick veneer pressed and 24 typed: 180 x 24 = **$4,320.00**.
- **r8, the yard's road.** Supplier report pressed on the list; the yard (the script)
  types 180 in Unit price for Weather barrier and saves; Price list pressed, the file
  picked: 0.76 x 180 = **$136.80**.
- **r9, a price the program cannot read is refused**, in the window it was typed in, and the field stays open with what
  was typed; nothing is changed.

At the end: siding 684 - 180 = 504 SF x 4 = 2,016.00; with sheathing 450.00, brick
4,320.00 and wrap 136.80 the job cost is **$6,922.80**; overhead 692.28; profit 8 % of
7,615.08 = 609.21; the price **$8,224.29**.
