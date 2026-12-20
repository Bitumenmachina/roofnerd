# Contract 400A: a new job starts with the assemblies in, and what is drawn is priced as drawn (2026-12-19)

Call 400 (read it whole; it is the decision, this is the work). Issued after
contracts 402L and 406C are accepted: the starter's rows and the card are then
as they will be.

## Part 1: the model and the window (this contract)

1. `crates/world/src/starter.rs` (new), `pub fn start(job: &mut Job) -> Start`:
   brings the starter's assemblies into the job (the reader that exists:
   `tables::assemblies_in` over `tables::STARTER_LIBRARY`), sets the rule for
   the kind Room to "Room, hardwood floor" and for Roof to "Asphalt shingle
   roof, whole roof" (`editing::kind_priced_as`), and gives back the first pick
   for each card: Wall "Exterior wall, 2x6, lap siding", Door "Entry door",
   Window "Window", Floor "Slab on grade, 4 in". Each name is checked against
   the job's assemblies; one that is not there is an error said, never a
   silent "Not priced".
2. The window calls it once for a job that has no file yet
   (`crates/app/src/main.rs` `build_doc_with`), and each card starts on its
   pick (`doc.draw.priced`, `crates/app/src/tools.rs`). A job opened from a
   file, and every job made at the command line, are as they were.
3. A type drawn from a card and an assembly may not share a name (the starter's
   reader refuses it: contract 399D met this with the slab). Find whether a
   card on a new job can make such a type; if it can, report how and stop on
   that point: the name of a type is the lead's.
4. The sample's made-up price list is written out by the command line as a
   file a yard's list is read from (`buildos sixteen <file> --assembled` has
   the prices; if no verb writes a job's price list out as rows today, say so
   and stop on that point).

## The demonstration, written first

`demos/startw.md`, figures by hand, then `demos/startw.sh` on the kit
(`demos/window.sh`), from a new job with no file:

- s1 the job's assemblies are the starter's (45), before anything is drawn;
- s2 each of the four cards reads its pick without a click;
- s3 a wall 24 ft long, 9 ft high, is drawn **accepting what the card offers**
  (no size typed over), then one typed 30 ft: both priced as the pick; the
  estimate's lines for them, each quantity worked by hand from the starter's
  rows (studs, plates, sheathing, siding, a part of a roll of weather barrier);
- s4 a door and a window in the first wall: their lines;
- s5 a floor 24 ft by 30 ft: its lines; a room on it: "Room, hardwood floor";
- s6 the estimate reads quantities and hours and no dollars, and says a price
  is owed on each line in the words the sheet uses today (find them; coin
  none); the price in the window says what it leaves out;
- s7 the wall is dressed as lap siding in the model (a picture; read it);
- s8 the card changed to "Interior partition, 2x4": the next wall is priced as
  that, the first two keep theirs;
- s9 the job saved, opened again: nothing brought in twice, the cards read
  what they read;
- s10 the made-up price list brought in from its file by the window's own
  list of files: the lines then carry dollars, and the price is the sum the
  page works by hand.

Every message is checked in `$T/map.txt.said`. A test in the model
(`crates/world/tests/call400.rs`) holds `start` (the 45, the two rules, the
four picks, a second call changes nothing).

## Part 2: what moves, found and listed, not yet changed

Every window demonstration that opens a new job (grep for those that give
`open_window` no file) is run once on the new programs through
`tools/window-run.sh`, three names a call. For each that fails: the point, what
it wanted, what it got, and whether call 400 is the reason. **No expectation of
an existing demonstration is changed in this contract**: the list comes back to
the lead, who rules it.

## The worker may touch

`crates/world/src/starter.rs` (new) and its `mod` line in
`crates/world/src/lib.rs`; `crates/app/src/main.rs`, `tools.rs`, `bring.rs` in
the places named; the new test and demonstration; `demos/README.md` (one row);
`docs/PORTMAP.md` if `tools/portmap.sh` asks for the new public item (say
where in BIMCraft you looked; its source is not on this machine, so say that).
No control's name changes. No number, no file format, no rule of the model.

## Runs, and the hand-back

`cargo test --workspace` through `tools/quiet.sh`; `startw` and `cardw`,
`pricedcardw`, `toolsw`, `firstw`, `quietw`; part 2's runs; the four gates.
Pictures read by the worker as a person would, and what each shows written
down. Notes as the work goes. Not committed.
