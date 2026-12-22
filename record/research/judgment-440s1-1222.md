# Judge notes, call 440 (bid request / bid). All files in work/. B = ../buildos
Base job: work/s.json (sixteen --assembled). Request: work/d9.csv (241 rows, Estimate ~$45,210.11).
Test method: cp s.json t.json; B import bid t.json <sheet> --from Zed

## Wrong (Builder seat)
1 wrong. Sub changes quantities: accepted. u_qtyall.csv (every qty = 1): bid $2,410.00, "-$42,800.11; Submitted", no flag in `bids`. Message says "the request said 1 sheet" -- false, the request said 11.3434. s_qty.csv, s_unit.csv (sheet->SF: "request said 11.3434 SF", false). Claim 4 false.
2 wrong. Wrong job accepted: import b_all10.csv into hh.json (B house): bid $178,919.35 kept, "Estimate: no figure, 0 lines", every row "job no longer has this line". Same into s16.json. Claim 4 false.
3 wrong. Scope line altered is accepted: sc3.csv (Div 9 rows, "Scope: Division 3, Concrete") kept vs $20,490.95, each row "no longer in Division 3" (false). scsysx.csv "system Nope": kept, "no figure, 0 lines" (export refuses Nope). s_ref.csv Ref wall-9999 accepted.
4 wrong. Deleted rows: u_delhalf.csv (120 of 241 rows gone): `bids` shows "-$36,379.40; Submitted", no flag; import says "Not priced: 0". s_deltot same. Claim 3 false.
5 wrong. Sub's own added row ($90,000 scaffold, u_add.csv) left out of bid; `bids` shows "-$27,318.19; Submitted", no flag. Said only once at import.
6 wrong. Total not equal to rows is accepted: s_totlow.csv Total $1.00 vs rows $178,919.35 -> bid $1.00. u_tot0.csv Total 0 -> $0.00 bid. s_TOTAL, s_tothigh. `bids` line does not mention mismatch. Claim 4 false.
7 wrong. Partial bids are called lower: c_part10.csv 10 of 241 rows: "his bid is $38,359.84 under". Claim 3. Excluded paint/ceilings (c_excl.csv): "-$27,318.19".
8 wrong. $0 prices count as priced: z_zeros.csv -> "$0.00, rows priced 241, Not priced 0"; t_zero.csv Total 0.

## Refused wrongly (Sub)
9 incl., Included, NIC, NC, "-", "$-", N/A in one cell refuse whole sheet (v_*.csv, s_incl.csv). N/A message: 'is a price per A, and this is priced per sheet'.
10 A column inserted left of the whole sheet (s_leftcol.csv) is refused "does not say what the request was cut to" -- wrong reason. A column moved within the table only is refused (u_reorder.csv). Extra first sheet in xlsx refused "no Ref column" (x_2sheet.xlsx), --sheet not mentioned.
11 "Lump sum,5000" / "Base bid,5000" line: "nothing is filled in" (z_lump, z_base).

## Sub seat: missing/confusing/words
12 No sizes: ducts (16x8 in in job), pipe, conduit, cable, doors, windows: "Ductwork, installed 3.4 LF". Not biddable.
13 Internal estimator notes go out: "joists usually span the short way: say which way these run...", "less 6.3 ft behind 2 things", "7.3333 rounded up to 8", "includes 10 % waste". "How sure Assumed/Known", "Work: new work", Ref wall-0010 with doubled quotes.
14 Material rows (11.3434 sheet, 0.6893 pail) plus labor rows: paint appears as gal and as SF; 241 rows, no Amount formula, no total formula.
15 No sender, job address, due date, reply-to.
16 Div 1: Superintendent 480 hr shows as "60 EA" days.
17 export --system "Supply air" --division 16 writes an empty request (0 rows) without saying so.

## Other (Builder)
18 Same sheet under "Acme Inc" after "Acme": two bids, no word. 
19 Good until 1/1/2020 accepted, not flagged.
20 `bids` line carries no flag for over/under twice, rows-vs-Total, missing lines, own rows, qty changed.
21 Formula sheet with unrounded SUM: Total $178,919.27 vs rows $178,919.35 reported as mismatch (lo/x_formula.xlsx).

## Held
estimate sha256 cd9a7f417c58...080e45 before and after 3+ bids; export estimate csv 76cd73e2b995... same; pm 6428f0621f65..., supplier fd494b1f..., vif e0181f41... same. s0.json dde47e33... unchanged after refused import. Saved job with bid differs (expected); after remove, differs only next_id 420->421 (s2.json). check passes with bids.
No $, unit cost, hours, supplier or yard names, hidden sheets or formulas found in d1..d16 csv, all.csv, d9.xlsx. A labor line with no rate is refused at `line`.
Hand checks: 178,919.35-45,210.11=133,709.24; 40,000-45,210.11=-5,210.11; 83,416.05-45,210.11=38,205.94; 178,919.35 = sum of per-row cents (independent).
BOM, CRLF, CR, LF, cp1252, trailing extra columns, reversed rows, blank rows, duplicate row refused, UTF-16/semicolon/tab refused plainly, 1,250 / $1,250.00 / 1250 read, 1,25 and 1.250,00 refused, cached formulas read, same name replaces (case/space ignored), empty --from refused.
