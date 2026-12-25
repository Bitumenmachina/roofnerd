# Hand-back, not applied: joined-5 (464X, 464L, then call 483 point 1)

Base **6caa3b3** (brought again to the tip: 480A, the window pieces, the fixtures' second round, 452C4b; the hand-backs fetched after it, up to edf7fcd, change no program file; no "485D" or "482E" commit as built work). `joined-5.diff` is the whole difference; `joined-5-steps/01`, `02`, `03` apply one on the other with `git apply --index` and give the same tree (1f41d6f2). Tests removed or renamed: none. Added: 20 (464X 12, 464L 7, the join 1).

## Step 01, 464X
On this base it applies with no conflict. Joined as before: conflicts then in `bids.rs` (4), `export.rs` (1), `page.rs` (1).
- `bids.rs`: the tip keeps his cells and compares them later, so 464X's old-sheet rule is applied as a cell is kept (where only an inside name differs it is kept in today's names). "Gone" rows: the tip's `on_sheet` and `lump`, with 464X's `of_nothing`, there and in `differing`. The one-Total test is the tip's (464X's `of_nothing` rows carry no amount).
- `export.rs`: a row of nothing is left off first, then what is left is counted to verify. `page.rs`: both imports; and a line that merged clean but was wrong: the sub's page's own-work list now turns the Ref's number into the thing (`names.path`).
- Demonstrations that found a row by `wall-`: `bids.sh`, `firm.sh` find it by number. No figure or point moved.

## Step 02, 464L
On this base three files conflict: `cli/main.rs` (in `apply`, not the usage text, which merged clean: the tip's all-or-nothing and floors-followed lines kept, `trades` added to what is taken from `Changed`), `pricedas.sh`, `pricedas2.sh` (the marks below). The earlier join of `database.rs`, `file.rs`, `lib.rs`, `prices.rs` stands as before (`KNOWN_KEYS` 51; 7 tabs).
- `files/write.rs`: `table_bytes` now takes the job's name (the tip's). `changed.rs`: `follow_line` carries `crew`; test `a4_a_trade_written_in_the_database_follows_...` (red without it: $162.65 stays; green: $125.11).
- Tip's call409 name check: 464L's three messages said "buildos"; they use `WORD`.
- `crew.sh` c6: sample job sum 880d9fd3c364b5f7 > 945f47204b9a39b0 (the tip's since call 409).
- Marks (56 labor rates; with the library put back the old ones return): cottage 218e449dfdc88e86 (452C4b's: the floor laid by its walls is saved as following them) > e5f0b39138a5e2f2 (and the 56 rates on it); `pricedas2` m5c c8af37f19f47054a > 23527ebac607d5cd, 2a9ce523fe76398f > aa9c688a0131bf7b.
- 464L's own moved expectations: as its notes list.

## Step 03, forms priced once (lead's ruling in session)
On this base only the two demonstrations' marks conflict.
- Starter: both poured walls "Form and place the wall", `2 * face_area`, 9 SF/hr > "Place the wall concrete", `net_area * thickness`, 2.5 CY/hr; pad "Form, place and strip", 0.45 CY/hr > "Place the pad concrete", 2.5 CY/hr. Division 3. Source on all three: the strip footing's, FM 5-412 table 8-1 p. 8-3, "placed direct into the forms 0.40 man-hour to the CY". Judged to cover walls: it is not about footings, and 464L's own wall rows cited the same table for placing in a wall. The manual itself was not opened.
- Sample (`assembled.rs`): 12 SF/hr, $55 > 1.5 CY/hr, $50 (its footing's). It prices "Wall forms, both faces" beside all four walls; it has no pad footing.
- By hand: two walls 160 SF x 8 in / 27 = 3.9506 CY / 1.5 = 2.6337 hr x $50 = $131.69 (was 320 / 12 = 26.6667 hr x $55 = $1,466.67); two 112 SF: 2.7654 CY, 1.8436 hr, $92.18 (was 18.6667 hr, $1,026.67). Together -$4,538.94.
- Old > new: labor $46,734.56 > $42,195.62; hours 841.4611 > 759.7489; column total $87,534.56 > $82,995.62; Div. 3 $20,490.95 > $15,952.01; **job cost $358,570.88 > $354,031.94**; overhead $35,857.09 > $35,403.19; profit $31,554.24 > $31,154.81; **price $425,982.21 > $420,589.94**.
- Built on those: after-price-list costs $358,619.32 > $354,080.38, $358,506.21 > $353,967.27, $358,629.23 > $354,090.29, $356,090.88 > $351,551.94, $358,586.88 > $354,047.94, $357,495.44 > $352,956.50, $1,496,915.01 > $1,492,376.07. Bid: over $1,509.05 > $6,047.99; all-rows bid $22,940.00 > $21,517.78 ($2,449.05 > $5,565.77 over). Wall 1's bid row 320 SF > 3.9506 CY. Files: cli call410, 433, 440; world call399, 410b, 410c, 410d, 411b, 411d, 440; `bids`, `samplejob`, `unitprice`, `yard`. `call464l` a1 and `structure.sh`: the new names and rates.
- Checksums: `sixteen` 945f47204b9a39b0 and print f4e624b8646cd803 did not move. `sixteen --assembled`: job 096bcb2cb548280e > 607fc977184221ca, print cd9a7f417c58e5d5 > 1aef52b353728302 (no file holds these).
- Cottage (three starter rows only): e5f0b39138a5e2f2 > 223a084d3fe97f9b; m5c 23527ebac607d5cd > f15f8929d7f70fbb, aa9c688a0131bf7b > c5ab61aa651ebf27.

## Run, on this base
After the three steps (tree 1f41d6f2): `cargo build` of the two programs; `cargo test` of world, cli, sheets, files, ifc and the window crate: **1,696 passed, 0 failed** (call 470's is mended by 452C4b). Every command-line demonstration: **113 passed, none red** (the checksum, order and starter-row ones, and `slabholds`, `slabfollows`, `slabedge`, `allowsaid`, `carry`, `rooftwice`, `bids`, `page`, `yard`, among them). After steps 01 and 02 alone only `pricedas` and `pricedas2` were run again, for the marks. Gates: language, egress, name, client data pass (client data: no terms file here, so names and job numbers are not checked). **The whole `check.sh` was not run on this base** (it passed on 5eb2a14f); so roofing, plans, bodies, licences, the window lock were not run here.

## Not right, for you
- **On the tip, found by the join's test:** the starter's 2x4 partition has a material "Paint, both sides" and a labor "Paint both sides", one name to `check::same_name`. A database that changes the labor row is read against the material row ("Cost type Material becomes Labor, Painter") and priced walls do not follow. Other assemblies with both names were not looked for.
- A crew-rate row taken out of a database tab is not named as "in the job and not in the tab" (the tip's notes cover its six tabs; 464L's is the seventh).
- Both hand-backs' own "not right" lists stand.
- No window demonstration or judge. `portmap.sh` not run (no BIMCraft source).

## Window demonstrations to run (they read what changed)
`startw` (the assembled sample), `foundw`, `tradesw` (poured walls, pads), `sheetsw`, `moneyw`, `quietw` (Recap, written files), `bringw` (464X's tables), `pricew`, `pricedw`, `pricedcardw` (starter rows, labor rates).
