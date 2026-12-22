# Judge 440b notes (sheets and drivers in work/; j.py = helper; scripts a.py..u.py make each sheet)
## First judge: 1 mended, 2 mended (other-job remainder known), 3 mended, 4 mended (but see l5), 5 mended, 6 mended,
## 7 mended, 8 mended for $0 rows (Total 0 alone still a low bid, f8t), 9 mended, 10 cover sheet NOT mended,
## 11 mended, 12 not mended (known), 18 not mended (known)
## New
- wrong: l5.csv Total + 120 rows deleted -> "-$5,210.11; Submitted", unmarked (f.py)
- wrong: l4/l4b Total + "N/A" or "-" on a row -> unmarked (f.py)
- wrong/rule: l8/l9 own row "excluded NIC"/"Painting by others" under a Total -> not read, unmarked
- wrong/rule: x1 x3 x5 x8 exclusions as "Exclusions", row under Excludes, "Excludes painting..", note line -> unmarked under; not kept on job (d.py)
- wrong/rule: g1 g2 g3 g5 Grand Total / tax / deduct / alternate "not read", unmarked; show/bids never say (f.py)
- refused wrongly: lab3-7,10-12 Grand Total/Subtotal/Total price/Bid total/Lump-sum alone -> "nothing is filled in"
- rule: f8t Total 0 alone -> $0.00, -$45,210.11 unmarked; l10 Total 0.001 same
- refused wrongly: s2 "SCOPE: DIVISION 9, FINISHES" (caps) -> "does not say what cut to"
- confusing: q12/q13 unit "sheets" -> not like for like; round2 quantities to 2 places -> 196 rows marked
- words: v36/v50 "...this is priced per ; a price does not carry" (Amount column)
- confusing: hdrdollar "Unit Price ($)" heading -> "nothing is filled in"; totabove same
- confusing: xlcover refusal does not mention --sheet
- excl 'No exclusions','None noted','no','--' -> "excludes: No exclusions"
## Held
refusals byte-identical; estimate/export/supplier/pm/vif same hashes with bids; h.json unchanged by check; remove differs only next_id
rows-vs-estimate hand sums 1,209.73 / 24,721.21 / 332.38 / 45,049.03 correct; cent tolerance boundary right both sides
