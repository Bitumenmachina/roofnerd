# A yard's prices are taken as the yard gave them (call 538, contract 538C)

`demos/yardtrue.sh`, at the command line. Written before it was built. The shed is `yardsizes.md`'s: two walls 40 ft long,
2x6 at 16 in, one 9 ft high with a 3'-0" and two 6'-0" windows in it, one 12 ft high. The yard's sheet asks 60 studs for the
9'-0" wall, 35 for the 12'-0" and 27 sheets of gypsum board (10.3125 + 16.5 = 26.8125). Paint is by the 200 SF gallon:
300 SF and 480 SF inside are 1.5 and 2.4 gal. Every name and price is made up.

- **t1** The job's board is $14.00 and its paint $40.00. Oak quotes the board at $15.00 and the paint at $300.00, which is held
  (7.5 times). Oak's total is 27 x 15.00 = **$405.00** over 2 lines. (As it was: 26.8125 x 15 = 402.19, and the held paint
  450.00 + 720.00 with it, $1,572.19.) The paint's rows still read `$450.00 held` and `$720.00 held`, in no total.
- **t2** The estimate's workbook, tab Suppliers, read with openpyxl: Oak's paint cells are the word `held`; the figures its SUM
  takes in come to **405.00**, and so does the cell's own figure.
- **t3** Cedar's list has a Size column: board 4x12 (the job buys 4x8, 1/2 in), tape 500 ft roll (250 ft), sheathing 4x9 7/16
  (4x8, 7/16 in), weather barrier 9x150 (900 SF). None is taken, each says both sizes, nothing is set, and the column is not
  said to be unread. Board at `4' x 8'` is taken.
- **t4** One stud row at $6.00 with no size: not taken, and the reply says the job asks 9'-0" wall and 12'-0" wall. No stud has a
  price.
- **t5** Studs at $6.20 and $10.90, their sizes written `9'`, `9 ft`, `9'-0"`, `108 in` and `9'-0" wall` (and 12 ft the same way):
  each time 60 x 6.20 = **$372.00** and 35 x 10.90 = **$381.50**. `10 ft` is a size the job has none of, and is said to be.
- **t6** Another shed: two lone walls, 140 ft at 9 ft and 115 ft at 12 ft, no openings: 1,260 + 1,380 = 2,640 SF, x 1.05 / 32 =
  86.625 sheets of sheathing, 87 on the sheet. At $20.00 the yard's column is 87 x 20.00 = **$1,740.00** and says it is on the
  sheet's whole quantities; the job cost is its two walls', 41.34375 x 20.00 =
  826.88 and 45.28125 x 20.00 = 905.63, **$1,732.51**, as it was before. The row that takes the column to whole is 7.49.
- **t7** The sheet to quote back with both studs priced: 21 rows read, 2 set, 19 with no price (2 + 19 = 21); under it "set: 2",
  the same count; and the column Note, which the sizes were read from, is not said to be unread.
- **t8** The side by side says "ours" and never "generic"; on a job no yard has quoted there is no column of ours.

Windows and doors on a yard's own list go by size too, in `crates/world/tests/call538c.rs` on the sample house: one row with no size
is not used; one size priced moves that size alone, 4 x (900 - 1,080) = **-$720.00**; all eight sizes, each written another way (5-0 x
5-0, 48 x 60, 3040, 2868), come to 11,950 + 2,600 = **$14,550.00**.
