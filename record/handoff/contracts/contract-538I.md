# Contract 538I: the owner's page says what is so (2026-12-28)

Call 539. Found by the homeowner's judge on a0682a87
(`record/research/judgment-homeowner-1228b.md` H13, H19, H18, H17, H15
and H20). Reproduce each first on `sixteen --assembled`. Read
`record/handoff/cloud-builder.md` first. Contract 533E's rulings stand
(call 537). This contract moves no figure of the price.

**Ruled.**
1. **A thing at the price of what it replaced is said wherever the
   price is read.** A window changed to a type with no price of its
   own keeps the old type's price, Assumed, as now, and the program
   says so to whoever changed it; the same sentence is on the owner's
   page and the proposal beside the price ("1 thing is at the price of
   what it replaced: front window"), in `compare` when a copy comes
   back, and after `take`. The judge's: a window half as big again
   lowered the price $94.59 and the owner's page said nothing.
2. **"The price covers everything drawn" is said only when it does**:
   not when anything is left out, at an old price, over an allowance
   that is carried, or changed since the price was sent. Otherwise the
   line says what it does not cover, by count, and points at the list.
3. **A window is set to a type the job has.** `set <window> type
   "Window 5 ft × 5 ft"` (by its name, with x or ×, or by its number)
   changes the window's type; "is already ... and has every line of
   it" is said only when the window is of that type already.
4. **A copy sent without the price says so.** On a copy made with no
   `--with price`, the proposal and the owner's page say "The price
   was not sent with this copy" in place of "no price yet" and of a
   count of items with no price; `estimate` on it says so once, in
   place of a line for each thing, and "generic" is not printed.
5. **What has no price is named on the owner's page** (the first few
   by name and the count of the rest: "Brick veneer on 4 walls has no
   price yet"), and the note stands beside the price, in the price's
   size of type, saying the price will go up when it has one.
6. **A price good until a day that is past says so** to the builder
   when it is written out and on the page ("was good until January 1,
   2020").

**Files.** `crates/world/src/owner.rs` (not `Against` and what prints
it: builder 538H has those), `crates/world/src/view/left_out.rs`,
`crates/world/src/job.rs` only in the `set` of a type,
`crates/world/src/copyback/said.rs` and `sent.rs` for the words,
`crates/files/src/party.rs`, `crates/cli/src/money.rs` for
`estimate`'s one line. Not `lines.rs`, `view.rs`'s price, `derive.rs`.

**Checks, red first.** `crates/cli/tests/call538i.rs` and
`demos/ownertrue.sh` with its `.md` by hand, on `sixteen --assembled`:
the 6 ft window: the page, the proposal and `compare` each say it is
at the old price, and the price is the one the program gives today
($422,057.87); "covers everything drawn" on the sample as made and
not after the window, a brick wall with no price, or a wall moved on
a priced copy; window-0024 set to the 5 ft type by name and by
number; a plain copy's proposal and page say the price was not sent,
and `estimate` on it has no line "generic"; the brick named; a
good-until of 2020-01-01 said to be past.
