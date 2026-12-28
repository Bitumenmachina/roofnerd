# Join A, the lead's own part (2026-12-28; call 546). Not committed as code.

The first eight hand-backs were staged on the branch's tip 5a292fb6
in this order, three-way: 542A, 542B, 542C, 542D, 542F, 542H, 542S,
543P (`git apply --3way --index` each). It built. Its tests were
running when the work was stopped, so no checkpoint was made. To
make the join again: apply the eight in that order, then this file's
difference, then the two edits below that a difference of their own
could not carry.

**One conflict**, `crates/world/src/copyback/said.rs`, where 542F and
542H both changed the last lines of the function that reads a job
(`Reading { ... }`). Both are kept: 542F's `let bare = ...` line with
its `.chain(crate::export::with_no_price(job, &est))` stays as the
line before, and the struct is built with 542H's two new fields:

    Reading { at_old_price, is: HashMap::new(), apart: HashMap::new(), lines, allowed, cost: (est.job_cost.value, est.job_cost.left_out.len()), price: est.price.value, bare, est }

**`crates/world/tests/call196.rs`** (542S changes another line of
it): the test `a_price_list_row_that_names_an_item_priced_as_nothing_sets_its_price_and_says_it_prices_nothing_yet`
is renamed `..._sets_its_price_and_buys_the_ones_placed`, and its
line that wanted a note "prices nothing on the job yet" naming the
heater now wants a note holding "2 had no line that buys it, and
have one now" and no note holding the old words (contract 543P point
7: a priced item buys each one placed; 2 x $1,850.00 = $3,700.00).

**In `joinA-lead.diff`:**
- `crates/world/tests/call533c.rs`: $5,589.06 becomes $6,815.06 (542B
  point 3: the two partitions that end on the outside walls follow
  the face, so 187 SF and 119.5 SF at $4.00, $1,226.00, ride on the
  thickness too).
- `crates/app/src/tools.rs`: the window's Roof tool takes a roof over
  ground another roof is over (`solve::new_roof_over`) and says "is
  roofed twice" in its message; the command line refuses until
  `--over` (542A), and the window has no word for that yet.
- `docs/PORTMAP.md`: eight rows (`RoofThere`, `roofs_there`,
  `roofs_there_said`, `RoofedTwice`, `roofed_twice_in`, `CountsSure`,
  `turn_said`, `bought_said`), each with its search over BIMCraft;
  `tools/portmap.sh` passed on the staged join (666 public items).

**Run on the staged join:** `cargo build -p buildos -p buildos-app`
passed; the port map passed. Not run to the end: the tests (the
model's crate was 61 programs in, none failed, when stopped). Not
run: the mends' demonstrations, `call409`, the gates on the joined
tree, the lists of calls 426, 430, 439 and 495.
