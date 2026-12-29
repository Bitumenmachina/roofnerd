# A maker's sheet read as it is written (contract 543P)

`demos/sheetread.sh`. Every maker, model, size and price here is made up. The sheets are PDFs of words, one
line of the sheet to a line, made with reportlab where the machine has it and written by hand where it has not
(the script says which).

A size read wrong and said to be the sheet's is worse than a size not read. By hand:

1. **Three sizes on one line, each to its own name.** The order named in the line gives each figure its name.

   | the line | width | depth | height |
   |---|---|---|---|
   | Dimensions (W x D x H): 17-1/2 x 28 x 33 in | 17 1/2 | 28 | 33 |
   | Dimensions (H x W x D): 33 x 17-1/2 x 28 in | 17 1/2 | 28 | 33 |
   | Dimensions (W x H x D): 21 in x 33 in x 28 in | 21 | 28 | 33 |
   | Width x Depth x Height: 36 x 21 x 34 in | 36 | 21 | 34 |
   | Dimensions (W x D x H): 440 x 330 x 750 mm | 440 / 25.4 = 17.3228 | 330 / 25.4 = 12.9921 | 750 / 25.4 = 29.5276 |

   Three names and two figures (`(W x D x H): 28 x 33 in`): none is taken, and the line is quoted as not read.
   Three figures and no names (`60" x 30" x 20"`): width by depth by height, and said to be read by position.
2. **Two models.** BX-060 is 17 x 28 x 33 and BX-100 is 24 x 30 x 40, in blocks and in a table. With no model
   named nothing is made; with `--model BX-100` it is 24, 30, 40 and nothing of the other.
3. **The unit's own sizes.** Cabinet 24 wide, 16 deep, 14 high; the collar's 6 and the carton's 30 x 18 x 20 are
   quoted as not read. Two `Width` lines, 30 and 36: neither, both quoted.
4. **A range.** `33 to 35 in`, `14-16 in`, `28 in - 32 in`: each Unknown, with the range said.
5. **What is there is found.** Diameter 22 in: 22 wide and 22 deep. 0.75 m = 750 mm = 29.5276 in.
   `Width (in): 21`, `Depth (in): 28`, `Height (in): 33`. The furnace's sheet has five lines with a figure that are
   not its sizes, its weight or its model: supply opening, return opening, gas, vent and electrical.
6. **The sheet's own word.** Borealis Comfort, Gas Furnace Model BX96-080: a piece of equipment by its own word, called
   "Borealis Comfort BX96-080", its maker Borealis Comfort. BX96-100 of the same maker is taken beside it.
7. **An item with a price is in the price.** Into the sample house: one furnace placed, then `price-item` at $2,450:
   the job cost goes up by 1 EA x $2,450.00 = $2,450.00. The other priced at $3,100 before it is placed, then placed:
   up by $3,100.00. Repriced at $2,500 it goes up by $50.00. A thing of the item table with a Unit cost of $700 and one
   on a price list at $900, each placed with no line: up by $700.00 and by $900.00.
8. **The sample whole house saves as it did**: its checksum is the one `tools/check.sh` holds.
