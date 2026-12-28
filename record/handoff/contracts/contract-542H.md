# Contract 542H: the owner's page after a change (2026-12-28)

Call 542. Found on dd061aa7 by the homeowner's judge
(`record/research/judgment-homeowner-1228c.md` findings J1 to J6).
Reproduce each first, by its commands. Read
`record/handoff/cloud-builder.md` first.

**On file** (`record/research/survey-practice-1224.md` section 1,
with its sources): an allowance is the cost of the thing, with
overhead and profit outside it; when the cost is more or less the
price is adjusted by the difference; an owner is shown three
figures, the allowance, what was chosen and the difference.

**Ruled.**
1. **A thing at the price of what it replaced is said wherever its
   price is shown, however it came to be so.** Contract 538I said it
   for a new type with no price of its own. A window set to another
   size the job already has keeps the $1,080.00 of the size it was
   (the window's unit has one price a size in the sample), so a
   bigger window lowers the price by $39.18 and a smaller one raises
   it by $104.89, and the owner's page, `proposal` and `compare` say
   nothing; for the smaller one not even the reply does. Ruled: the
   test is the thing, not its type: a door or a window whose size
   changed while the line that buys its unit kept the price it had is
   at the price of what it replaced, and the reply, the owner's page
   and PDF, `proposal`, `compare` and `take` each say so by name with
   both sizes ("front window, first floor: priced as the 4 ft x 5 ft
   it was; it is 5 ft x 5 ft now"). It stops when the unit's line is
   priced again. Nothing is said for a size change where the unit is
   priced by its size and its price followed.
2. **Work that left a room is named on the page.** `apply <room>
   "Bath, tile floor" --change` on the kitchen takes the cabinets,
   countertops and appliances out with the floor: $422,152.46 to
   $388,139.12. The builder's reply lists the six lines; the owner's
   page says only that bath accessories have no price yet. Ruled:
   where a change took priced work off a thing and nothing of the
   same kind took its place (cabinets off, no cabinets on), the page
   says so at its head by name and dollars ("Kitchen: cabinets,
   countertops and kitchen appliances are no longer in the price:
   $34,013.34 less") for as long as the copy or the job holds the
   record of that change, and `compare` and `take` say it to the
   builder when it comes from a copy. Work it from what the saved job
   already records of a change; if it records nothing that can carry
   this, stop and report before adding a field: the saved job's form
   is the lead's.
3. **A copy sent without the price does not say an allowance has no
   rate.** "Kitchen: for its floor, base and ceiling, no rate yet on
   156.82 SF" beside "not sent", where the builder set $8.00/SF.
   Ruled: on a copy without the price it reads "an allowance; its
   rate was not sent with this copy". "No rate yet" is only for an
   allowance that has none.
4. **An allowance, what was chosen and the difference are on one
   footing, and the price's change is the fourth figure.** The page
   reads "Allowance: Kitchen $1,254.53" and "Over the allowance:
   $1,459.14 more than the price": the first is the cost, the second
   has overhead and profit on it, and they cannot be added. Ruled:
   the page gives the three at cost ("allowance $1,254.53; chosen
   $2,482.77; $1,228.24 over") and then what that does to the price
   ("with overhead and profit, $1,459.14 more than the price"). The
   builder's replies (`carry lines` and the like) say the same two
   figures in the same words, so "$9,118.02 under its allowance" and
   "$10,832.21 under" are never one difference said two ways.
5. **A choice shown is the one priced.** On a changed copy "What you
   are buying" lists tile in the kitchen while "Yours to decide"
   says "Chosen: Hardwood flooring". Where what a room is priced as
   is no longer one of the choices offered for it, the page says
   that in place of "Chosen".
6. **What changed is named.** "17 things changed since: not in this
   price" names the first five and counts the rest, as other lists
   of the program do.
7. **A thing is named so it can be found.** "west window" is four
   windows in the sample. Wherever the page, `proposal`, `compare`
   or a reply names a thing whose name another thing shares, it adds
   the level, and the room or wall if that is still not enough
   ("west window, first floor, living room").

**Files.** `crates/world/src/owner.rs`, `crates/world/src/page/`,
`crates/world/src/copyback.rs` only the function contract 538I added
for a thing at the price of what it replaced and the place `compare`
says it (two other contracts change other sentences in this file:
leave the counts of open ends and unpriced things, and the sentence
about the job cost), `crates/cli/src/` only where a reply of points
1 and 4 is printed. Not `bids.rs`, `lines.rs`, `tables/`, `library/`,
`view/awarded.rs`.

**Checks, red first.** `crates/world/tests/call542h.rs` and
`demos/ownerchange.sh` with `demos/ownerchange.md` worked by hand,
on the assembled sample: the two windows of J1 (each said on the
reply, the page, `proposal` and `compare`; the unit's line priced
again and it stops); the kitchen of J2 (named at the head with the
dollars worked by hand from the six lines); the copy without the
price of J3; the allowance of J4 (four figures, each worked by hand:
156.82 x $8.00, the lines at cost, the difference, the difference
with 10 % and 8 %) and the builder's reply in the same words; J5's
page; J6's sentence; J7's four windows each named apart. The tests
and demonstrations of 538H and 538I pass unchanged, or each moved
expectation is listed with the old words and the new (call 495's
list). The two samples save byte for byte as before.
