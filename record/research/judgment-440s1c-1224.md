# judge 440c notes (scripts in work/: j.py helper, a.py a2.py b.py)
## second judge 1-6 (a.py/a2.py, sample div 9)
1 mended (s1: half rows gone + Total -> marked)   2 mended (s2a N/A, s2b dash marked)
3 mended (own row NIC/by others -> "1 thing not read")  4 mended (t4*, s4*)   5 mended (t5*)
6 not (known): labels refused as "nothing is filled in; not read: Grand Total 10000" (t6*)
- f8t Total 0 alone / 0.001 refused (mended)
- confusing: note/tax line typed ABOVE Total (after blank) -> "row 247: its Ref, "Sales tax", is not one this program wrote" (s5*, s6*)
## new (b.py c.py d.py e.py f.py g.py h.py k.py; *.out has lines; job copies work/j_<tag>.json)
W1 wrong: second xlsx tab "Exclusions" (visible or hidden) -> plain under; import says "not read" once, bids/show never (f.py x_tab, x_hiddentab)
W2 wrong: cells Where/How sure/Work/Division/System rewritten "NOT INCLUDED"/"by others" -> unmarked, dropped (d.py, b.py, c.py row_*)
W3 wrong: line "N other lines, painting excluded, are not in this list" -> swallowed (b count_line_repl2, c count_fake_*)
W4 wrong: Bid by 2nd row / 3rd cell "price is labor only" -> dropped silently (d_bid_twice, d_bid_third)
W5 rule: Includes "labor only..." / Good until "subject to escalation" / Date condition -> kept in show, unmarked under
W6 rule/minor: xlsx cell comment, page footer, sheet name "Labor only" -> unread unmarked; strikethrough/hidden priced rows counted
W7 missing: show on marked bid lacks not-like-for-like, Not priced count, qty/unit mismatch, Total vs rows, no charge, same-rows comparison
W8 confusing: Amount "-" beside Unit price 5 reads priced 5x qty (e_amt_dash_price); price N/A beside Amount 500 accepted while NC/excluded/incl refused
W9 amounts rounded to whole dollars refused (g_whole) - line clear
held: est-same-rows exact for k1 k2 k3; check resaves same bytes; cent tolerance; xlsx formulas via LibreOffice; CSV BOM/CRLF/$ honest reads plain; UTF-16 refusal clear; semicolon/tab refusal says "no Ref column" (confusing)
