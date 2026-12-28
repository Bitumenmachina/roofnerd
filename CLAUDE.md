# Working on this repository

This codebase is yours. You own it, you will maintain it, and its design is your call.
Product scope and the fixed rules belong to Patrick.

Read this first, every session. A session does not remember the last one; the repository
does. Each rule is here once. Patrick's rulings of 2026-11-11 are folded in and override
anything older that conflicts (`record/DECISIONS.md` call 42 has them as he gave them);
so are his of 2026-11-12 (call 57) and of later that day (call 62, which replaced the
look and asked for this file's last section). His of 2026-11-13 (calls 75 and 76: a
harness for each division) are folded in below. His of 2026-11-25 are folded in too:
call 217 (the lead makes the calls and runs to the finish without him; **two windows
stay, and the second can show plans**; the order of work) and call 220 (the main thing
to remember). His of 2026-11-26 are folded in (call 239: the look is reviewed as the
function is, and by other eyes than the builder's; call 237: the repository was not
acceptable as it stood; it is cleaned before anything new is built; **one manual,
changed in place, takes the place of pictures piling up**). His of 2026-11-28 (call 251: the name is
BuildOS; nothing is brought to him until the release candidate is tagged) and of
2026-12-04 (call 260: the work was stopped, to be carried on from a fresh copy of the
branch) are folded in. His of 2026-12-07 are folded in (call 286: the work stays
in the cloud; at each major change the repository, the README, the manual and its
pictures are brought to what is so; **pictures are read from the seats of the people
who will use it**). His of 2026-12-08 is folded in (call 297: **the screens were wordy
and read as a machine's; the words are construction's, short, and confirmed against
existing construction software for each trade**). His of later that day is folded
in (call 300: **local-only is client data on the machine; it was never about using
other tools**). His of 2026-12-16 is folded in (call 379: **one file every
party works on; what follows the bid is in scope; a question of business practice is
searched, not asked**). His of 2026-12-18 is folded in (call 395: **a demo and a plain
deck of what works and what does not; the repository, the code and the name are cleaned
before anything new; the mark is a real-world demo to a homeowner, an architect, a
builder, a supplier and a subcontractor; a question search does not settle may be put
to him**). His of 2026-12-19 is folded in (call 403: **the name is BuildOS; this is the
repository; the results are to be ones another trade can trust; it is time to finish**). His
of 2026-12-24 is folded in (call 452: **the work runs without gates, to the finish; a
review by another session is answered before anything else; a question goes to him only
after published building and estimating practice has been searched for it**; the gates
of call 444 are ended). His of later that day is folded in (call 455: **a slab is always
measured to the outside of the wall; the name is not raised with him again, and is in
one place in the code so that it can be changed whole; what a person would see wrong
comes before what is in hand**).

## What this is

**BuildOS** (Patrick's name for it, 2026-11-17, and kept by him on 2026-12-19: `record/DECISIONS.md` call 403; the crates are `buildos-*` and the three commands `buildos`, `buildos-app` and `buildos-body-reader` since call 401's run; the folder `plumbline/` the program stood in is gone, and the program is at the root): a 3D estimating program for the whole house, every trade.
The job is one world; the 3D view, the estimate sheet, the reports and the lists are
views of it. `STATUS.md` says where the build is (short, and rewritten in
place: call 238), `docs/SPEC.md` what the model is, `record/DECISIONS.md` what
was decided and why (`record/DECISIONS-index.md` finds a call). `record/STATUS-history.md`
is everything STATUS.md held before 2026-11-26, under the headings it had, and, as its
later sections, what STATUS.md held from then until it was cut to a page on 2026-12-18,
and from then until it was cut again on 2026-12-24 and on 2026-12-25 and on 2026-12-28:
a script, a contract or a decision that names STATUS.md and a heading it no longer has
means that file.

**The focus is a full 16-division building platform.** The whole building is estimated,
every division from General Requirements to Electrical: each cost line carries its
division, the estimate and its recap read division by division, and each division has
assemblies behind it. Clash detection matters and is one of its tools; it is not the
centre. (The sixteen are MasterFormat 1995's; `record/DECISIONS.md` call 57 has the
list and its source.)

**The mission.** Trace the drawings we are given, build the 3D house from the tracing,
price it division by division, and show the clashes the drawings hid. A veteran with
simple field tools then confirms or clears each one. Things are put in the house from
their makers' sheets (mechanicals, fixtures, furniture), picked up and moved, and the
clashes light and clear as they move: "the whole point of clash is also moving a
bathroom vanity around". The building goes out as a BIM file (IFC).

**The main thing to remember** (Patrick, 2026-11-25, `record/DECISIONS.md` call
220): "user will be able to bring any of their file types that are common to AEC in,
export out similar, they own their database and it has the depth of a full high end
home custom build but without overwhelming field guys and new users, clean code clean
screens". Four tests for anything built: does a file a builder already has come in,
and go out again in a form another program takes; is every table of the program (items,
shapes, assemblies, prices, rules) theirs, in the open, written out and brought back
whole; is the depth there for the estimator and out of the way of the man in the
field and the first-time user; is the screen clean and the code clean.

**How it should feel** (Patrick, call 62): "editing software for construction that
feels like playing a hyper realistic video game"; "more like an Apple product with
windows depth"; "think Google Earth feel".

**Where it is going** (Patrick, call 395): "While it's a house now this has the ability
to be a 3d first building platform that allows translation not only from human to human
but human to machine and from the physical to digital in a way that will better suit
reality". The house is the first building, not the limit: nothing built for it closes
the door on another building, and what a machine reads and writes (the job file, the BIM
file, the tables) is held to the standard of what a person reads. **The mark to reach
next is a real-world demo to five parties**: a homeowner, an architect, a builder, a
supplier and a subcontractor; work is judged from those five seats.

**One file, every party** (Patrick, call 379): "a program all parties can use
interchangeably as a spoken language IE I send a plumber the file they are able to
work on it as a framer or architect would the idea being like in gaming where the UI
is clear but bags , stats , in depth min maxing is there just not overwhelming. It
would feel more like Google earth or paint to untrained eye learning it then have
detail a CAD user in a milling plant or a structural engineer could appreciate and
use". The job's file is the shared thing: it is sent, and whoever has it opens the
whole job and works on it. Two tests are added to the four above: does a party who
was sent the file find its own work first with everyone else's still there, and can
its copy come back into the job with what it changed said and who changed it; and is
the first thing a person does done without reading, with the deepest figure of a
thing reached from that same thing, never on another screen. Bidding, ordering,
stock on hand and billing are part of the program (`record/PROPOSALS.md` 50, 51);
their shape comes from published practice, surveyed first.

**The loop.** Traced values start as Assumed. A clash between Assumed elements is a
field question; a clash between Known elements is a finding. The program produces a
verify-in-field (VIF) list: each question, where it is, and the dollars riding on it,
sorted by dollars. A field measurement turns Assumed into Known.

**Each division will have its own AI harness** (Patrick, calls 75 and 76): its own
knowledge base, pricing and tweaking, run locally beside the program. The program is
built so that a division can be handed to one and taken back whole
(`record/PROPOSALS.md` 21; not built yet). `docs/divisions/README.md` is what
the program has for each of the sixteen today.

**The earlier program** (roofnerd, roofing estimating in a Tauri shell) is the lineage
this came from. It is not being built on and it is not on this branch: it is on the
branch `main`, whole, and left this branch on 2026-11-26 (call 237).

## Patrick's fixed rules

- **Open source, permissive licences only.** GPL, AGPL and LGPL code is reference only
  and is never linked. `tools/licenses.sh` checks it.
- **Real job, client or supplier data never enters the repository.** Nothing out of a
  real report: no bid names, job numbers, home paths, quantities, prices, hours or
  margins, in code, tests, comments, demonstrations or commit messages. Invent the
  number; it reads the same. `refs/`, `fixtures/` and `evidence/` are ignored by git.
  Anything placed in `refs/` is sanitized first: the model this is built with keeps data
  for 30 days. A real plan set Patrick gave on 2026-12-14 is a reference for testing "as
  long as nothing is public facing" (call 343): it stays in `refs/plans/` under
  a name that is not the job's, and no picture, figure or name of it goes in the
  repository, a commit, the manual or a search.
- **Local-only is client data on the machine** (Patrick, call 300: "it was never
  about using other tools"). A client's job data and costs stay on the machine the
  program runs on and are sent nowhere. Other tools are used freely: in building the
  program, beside it, and by it, wherever nothing of a client's passes to them. A
  harness is a thing beside the program and is given its own division and nothing
  else. Today the program opens no connection and `tools/gate-egress.sh` holds it
  there; a piece that has the program reach a tool over a connection writes its call
  first, saying what is sent and that none of it is a client's. The code lives in the
  cloud, on this branch.
- **Flag, never fabricate.** Every value is Known, Assumed or Unknown and says where it
  came from. What a division's harness writes arrives Assumed, with the harness
  named as its source, and is never Known on a harness's say-so (call 76). Nothing is silently zero, silently dropped, or shown as Known when it rests
  on something that is not. A total that leaves something out says what it left out.
  Prove it at every layer a number can collapse.
- **Imports matter as much as exports.** People bring in what they already have: PDF
  plans, vector and scanned; PNG and JPEG plans and aerial images; CSV and XLSX supplier
  price lists, prior estimates and assembly libraries; IFC models from other trades and
  designers; manufacturers' sheets, each made into an item to place (its sizes Assumed
  and sourced to the line of the sheet, what the sheet does not say Unknown); the
  program's own job file. A file is picked from a list; nobody types where a file lies.
  Everything that can be written out can be written out from the window. The job file and CSV round-trip without loss.
  For any other format, loss is reported, never silent.
- **Speak construction.** Every word on screen is a builder's or estimator's word. Units
  are written the way trades write them: SF, LF, EA, SQ, LS, LB, sheets, rolls, boxes, M.
  No software term appears anywhere a user sees. **US construction language is a known
  language and the builder of this program chooses the words.** A wording question is
  never put to Patrick: decide it, write the call down, and go on. **Short, and the
  trade's own** (call 297): a label is a word or two; a message is one short line and
  does not explain itself; a word that the estimating, takeoff and coordination
  programs of a trade put on their own screens is the word used here, in place of a
  coined one, and it is confirmed from the makers' own pages
  (`record/research/survey-words-*.md`), never from memory. One thing has one word
  on every screen. Known, Assumed and Unknown stay, as a word or a mark.
- **Teach by doing.** A new user completes a first takeoff from a PDF without a manual.
  Every number can show what it is made of and where it came from. Depth is on demand:
  macro to micro means zooming into the same job, never changing screens.
- **The window is glass over the model, with depth.** The model fills the window. What
  is on screen with it is a layer of frosted, translucent, rounded panels floating over
  it, each with a soft shadow, each able to be put away; nearer things read nearer. It
  moves like Google Earth: the wheel dives at what is under the pointer, a drag slides
  the ground with the hand, everything eases and carries momentum, a double-click flies
  to a thing, and no view ever jumps. A panel scrolls smoothly under the wheel and
  shows where it is. Every layer of the job, and every panel, has a switch that reads
  on or off at a glance. (This replaces "the look is an instrument": flat, dense and
  matte was shown to Patrick and read to him as no better. On a plan, edges are still
  drawn by line type and the plan still reads like a drawing.)
- **Quiet, with room** (call 239). The window is not busy and its tools are not
  cramped: the model keeps most of the window, a first screen shows the few things a
  person needs first and the rest is one step away, and a tool can be read at a
  glance. `docs/VISUAL.md` section G holds the numbers (sixteen lines, from the
  review call 239 ordered; `demos/quietw.md` is their check). Function does not buy the look and
  the look does not buy function: both are owed, and a window job is not accepted
  until an agent that did not build it has read its pictures against the standard.
- **It looks real.** Physically based materials, soft shadows, light that reads as a
  place. Whether there is a sky is `record/QUESTIONS.md` Q22; the working answer is
  a soft sky and horizon, and no grass, trees or scenery.
- **The 3D house looks like the house.** It is dressed as it will be built, to the
  standard of high-end residential work: siding, masonry and stone, roofing, windows
  with their frames, sashes and glass, doors, trim. What it is dressed in is what the
  estimate prices.
- **See it as a person would.** Walk the program cold, as someone opening it for the
  first time, and read every screen as they would. A figure proven by a script is not
  a screen a builder can use. **And as each person who will use it would** (call 286):
  a picture is read from the seat of the trade whose work is on it (the electrician,
  the plumber, the HVAC man, the framer, the roofer, the mason, the finish carpenter),
  the builder's, the engineer's, the architect's and the homeowner's, and what each
  cannot find, cannot read or would not trust is written under that seat's name.
- **New features go to `record/PROPOSALS.md`.** Product scope is Patrick's. Where he
  has said a thing is in (call 379), how it is done and when is the lead's, and a
  question of construction or business practice is searched online and decided, not
  put to him.
- **Judges and every other subagent run on Opus or Sonnet**, never on the model that
  builds.

## What needs no approval, and what does

Run autonomously. Search the web whenever it helps. These need no approval:

- anything in the repository or the cloud workspace;
- installing packages and toolchains there;
- pushing to the branch;
- starting judges.

**Ask Patrick before** rewriting branch history or touching any other branch. No pull
request unless he asks for one.

Log each call in `record/DECISIONS.md`. A question goes to `record/QUESTIONS.md`
with the working assumption, and the build keeps going.

## Order of work

The order is Patrick's; how each step is done is yours.

1. Finish fittings and clashes, and have them judged.
2. PDF underlay: calibrate from one dimension, trace, and snap to vector lines where they
   exist.
3. The remaining imports, plus a language pass over every screen.
4. Field entry. Any field that takes a length accepts a laser in keyboard mode (a Leica
   DISTO types the reading at the cursor, with units). Marking a value Known works in the
   window. (Bosch GLM over Bluetooth is in PROPOSALS.md.)
5. Floors, rooms and roofs drawn in the window.
6. The VIF list and the teach-by-doing first job.
7. The visual standard and a visual judge.
8. IFC export, xlsx export and publishing.
9. The window rebuilt to call 62: glass with depth, Google Earth navigation, switches,
   smooth scrolling, a thing picked up and moved with its clashes live, items from
   makers' sheets, everything exported from the window. `record/STATUS-history.md` ("The
   rebuild after call 62") has the plan, part by part, and where it stands. This comes
   before the release candidate: items 9 to 12 of the deliverable are judged on the
   rebuilt window.

Where the work stands in this order, and the steps it is in now (the cleaning of call
237, the layout of calls 239 and 240), is `STATUS.md`.

## The deliverable: a release candidate

It is done when `STATUS.md` shows each item below with evidence (screenshots or
a recording, plus command output). Then tag the release candidate on the branch, stop,
and ask Patrick for the production ruling.

1. A clean clone installs on Linux by following the README in one pass.
2. Every import in the fixed rules works as stated.
3. Starting from an empty job, it opens a real residential plan PDF (a public set whose
   licence allows it, or a sanitized set Patrick places in `refs/`), calibrates it, and
   traces walls, openings, floors, rooms and the roof. The 3D house builds from the
   tracing.
4. Clashes show their certainty, and the VIF list is sorted by dollars.
5. A typed or lasered measurement makes a value Known. The clash confirms or clears, and
   the price changes live in the second window.
6. A design-phase price per SF or LF grows into line items for the same condition, and
   the detail rolls back up.
7. The estimate sheet has stretch-out editable on the line, labor switchable per line,
   editable overhead and profit, and three suppliers side by side.
8. Exports: xlsx with live formulas, CSV, and IFC4 validated by IfcOpenShell. Supplier,
   subcontractor and PM lenses come out of one estimate.
9. A judge lists every word on every screen, and none is a software term.
10. A fresh judge, briefed as a veteran estimator with no software background, completes
    a whole-house takeoff from a PDF using only the in-app help.
11. The visual judge passes every screen against `docs/VISUAL.md` (rewritten to
    call 62's standard; it names the lines the window is known to fail today).
12. A fresh judge walks the whole path cold and cannot break the money path.
13. A hand estimate in `refs/` is reproduced, with every difference explained line by
    line. If `refs/` has none, this item is marked pending.

## How the work is done

Each of these was paid for at least once.

- **Search before asking: the machine, then what was already surveyed, then the web.**
  Where a tree has an index or a manifest, that is the first read. A claim that
  something is missing, made without that search, is a defect. A claim about another
  product or a standard is checked against its source, never written from memory.
- **Do not invent what already has a name.** Construction is a solved trade with
  published standards and a settled vocabulary. Coining a word, a table or an algorithm
  for something that has one is drift that looks like progress.
- **Port from source that is open in front of you.** What comes from BIMCraft is listed
  in `docs/PORTMAP.md`, item by item, and `tools/portmap.sh` checks it.
  Owning the code includes keeping that map true when the code is moved.
- **Write each demonstration before building what it demonstrates**, in
  `demos/<name>.md` beside its script, with the figures worked by hand.
- **One arithmetic for one number.** A quantity that can be worked out from the model is
  worked out in the core; no window recomputes it. A formula is visible and editable on
  the line. The stretch-out belongs to the detail, not to the material.
- **A check that bypasses the path a person uses is not a check.** A demonstration
  drives the real program from an empty job or the start of the path, through the
  buttons and the fields.
- **Look at every picture, as a person, before anything is called shown.** A check that
  passes while the window is wrong is a defect in the check. Evidence is the program as
  committed; pictures taken before a change to what they show are retaken or said to be
  stale.
- **Nothing is done until an agent that did not build it has tried to break it.** A fix
  is not judged until it has been. The look is judged the same way as the money.
- **Never loosen a gate, and prove a gate red before trusting it.** If one fires on
  legitimate work, fix the work or narrow the pattern and say why. A test is not
  deleted, skipped or weakened to get green; an expectation changes only after the
  decision behind the change is written down.
- **Fix what you find, and say what you changed.** A known defect is not left as a
  report. Every change to an existing behaviour or number is named in the call's
  "as built" entry in DECISIONS.md.
- **Anything meant to survive is written to disk in the turn it is produced.**
- **At each major change the record is brought to what is so** (call 286): the
  README, STATUS.md, the manual's section and its picture, in the commits of that
  change, pushed. A picture older than the change it shows is retaken.
- **Report by updating STATUS.md** at each stopping point: what is so now, what was
  run on which commit and what it showed, what is next, what is not right. It is
  rewritten, not added to: what is no longer so comes out, and the story of how it
  got there is the calls in DECISIONS.md. Reporting is not stopping.

## Running BuildOS

    cargo test --workspace                      # the model, the command line, the window's crate
    tools/check.sh                              # the whole check before work is accepted: tests one program at a time, every command-line demonstration, gates, licences, the sample house
    tools/window-run.sh all                     # window demonstrations, one at a time, on a frozen copy, nothing beside them
    tools/quiet.sh cargo build                  # any cargo command while window runs may be going: it waits for them
    tools/portmap.sh                            # every public item against BIMCraft's source
    tools/licenses.sh                           # every linked crate's licence
    tools/committed.sh                          # the last commit builds and passes from what is in it; before a push
    demos/draw.sh                               # each demonstration is a script; demos/README.md lists them
    cargo run -p buildos -- house house.json  # a made-up whole house
    cargo run -p buildos-app -- house.json    # the model window and the sheet window

From the repository root, the three gates that cover the whole tree:

    tools/gate-language.sh
    tools/gate-egress.sh
    tools/gate-clientdata.sh --all              # the three are the pre-commit hook: git config core.hooksPath .githooks

The window demonstrations run on a virtual display (`xvfb-run`, `xdotool`, Mesa's
software Vulkan). On that renderer a key or a click that begins and ends inside one slow
frame can be lost; the scripts hold each one longer than a frame.

`refs/` holds Patrick's brief and the first handoff. It is local-only; if it is
empty on a clone, the rules above still stand.

## Who holds what (Patrick asked, 2026-11-17)

Four seats. One mind does not sit in two of them on the same piece of work.

**Patrick: the owner.** Scope, rulings, the name, real data, and the look. He reads
the pictures and has all along: when he says he does not see it, it is not there.
**What he is shown is the manual** (call 237): one page, `docs/manual/`, that
says how each thing is done in the program with one current picture of it and the
state of each part, published to him as one artifact at one address. When a thing
changes, its section and its picture are replaced in place; nothing is added beside
them, and `demos/captured/` is not kept in the repository (a demonstration writes
its pictures there for whoever runs it to read). When a question is his
(`record/QUESTIONS.md`) a ruling from him is a few words and ends days of a
working assumption. Since call 395 a question that search does not settle may be put to him, few and plain,
each with its working assumption; the question is also written there, and the build goes on.

**The lead: one session at a time, the strongest model on hand.** It holds what
breaks everything else when it is wrong, and it is never delegated:
- what a number means: the model's rules, one arithmetic for one number, Known,
  Assumed and Unknown, how a quantity is kept and rounded, what is in the price;
- the saved job and every file written out (the format is a promise to old jobs);
- every decision in `record/DECISIONS.md`, written before an expectation moves;
- the gates and the expectations of tests and demonstrations (never loosened);
- reading what a judge found and deciding what is so;
- what goes in one commit, and in what order, when two risks could meet;
- the truth of `STATUS.md`: what was run, on which commit, and what was
  not. Nobody else says "done".

**Workers: any capable model, given a contract.** A piece of work can be handed off
when it has all four: the files it may touch; a check that already exists or is
written first (a test, a demonstration with its figures worked by hand, a gate); a
rule that it changes no number, no meaning, no file format and no expectation; and a
result the lead can accept by reading a diff and its pictures. That covers most of
what is owed: a division's assemblies, items and prices as tables (they arrive
Assumed); a shape for a thing or a detail of the house, one file each; the wording
pass against a list the lead has decided; running the window demonstrations and
reading their pictures; mechanical changes (the rename to BuildOS, splitting a long
file); an installer; a reader or a writer for a file behind a table the lead has
fixed; a survey of what others do, from their own pages. At most two agents work at a time
(call 187).

**Judges: never the mind that built it.** They try to break it cold and write as
they go. They find; they do not decide. A judge of pictures is given its seats by name
(call 286) and says whose each finding is.

**Where the cost went, so it is not paid again.** Most of the lead's effort on this
branch was not judgment: it was waiting on window runs at a frame a second, reading
contact sheets, and keeping the record. All of that is a worker's. **The machine the work is run on and its pictures are the evidence** (Patrick, calls 174 and 217: "please
stop saying this needs a machine the environment with screenshots are fine"): another
machine is not spoken of to him, in a reply, a page or a record. Feel is judged here by
measuring the view's path frame by frame and by strips of pictures across a move.

## For whoever builds next

Patrick asked for this section. Whoever builds next starts from a fresh copy of the
branch and remembers nothing of the session before: the repository is the memory
(call 260). This is how to use the program and how to change it without breaking what
it promises.

**Read, in this order, before touching anything.** This file. Then
`STATUS.md`, whole: it is one page, it says what is so, what was run on which
commit and what is not right, and its section "The order of work" is the next work, in
order. Then `record/DECISIONS.md` calls 395 and 396 (Patrick's ruling of 2026-12-18,
the walk made for it and what the five seats found), and calls 256 to 260 (how the
second builder's work was left). Then `docs/divisions/README.md` and
`record/research/README.md`. For why the window is as it is: call 62 (Patrick's
words and how each clause was read), call 63 (the two surveys the rebuild rests on),
calls 239 and 240 (busy and cramped; the numbers in `docs/VISUAL.md` section G),
and `record/QUESTIONS.md` Q22. `record/STATUS-history.md` is the story before
2026-11-26 and is read only when a call or a script points into it.

**Use it.**

    cargo run -p buildos -- sixteen /tmp/h.json    # a made-up whole house, priced in all sixteen divisions
    cargo run -p buildos -- estimate /tmp/h.json   # the estimate, by division; `buildos` alone lists every verb
    cargo run -p buildos -- vif /tmp/h.json        # what to verify in the field, by dollars
    cargo run -p buildos -- clashes /tmp/h.json
    cargo run -p buildos-app -- /tmp/h.json        # the two windows
    demos/spec.sh                                    # a demonstration: a script that drives the real program and checks it

The window demonstrations drive the window on a virtual display with a real pointer
and keyboard, whether or not the machine has a screen, and the window is seen by
taking pictures and **reading them**:

    tools/window-run.sh pricew        # one to three names a call; pictures land in demos/captured/price

`tools/window-run.sh` freezes a copy of the two programs for its call, holds a lock
while it runs, waits for cargo to be gone, runs each demonstration alone, runs one that
fails a second time, and writes what passed to `target/window-run/results.txt`
(`WINDOW_RUN_OUT` names another folder when two working copies share a machine). Every
other cargo command goes through `tools/quiet.sh`, which waits for the lock. **No
build runs on the machine while a timed window demonstration is running, in any
working copy and at any priority**: on 2026-11-26 builds in the idle class beside them
cost three demonstrations their clicks and a day's window evidence, and a commit's
checks beside one probably cost another a click. Pictures of a demonstration are not
used until its run has ended.

`demos/window.sh` is the kit every window demonstration uses: `open_window`, `on
"Wall"` (click the control with that name), `sheet "Estimate"`, `typed`, `shot` (F12
saves a picture of both windows), `park`. **A place on the house is asked of the
program, never written as a dot of the window** (call 250): `place_xy`, `place_dot`,
`at_model`, `model_to`, `found model "<name>"`. **A turn of the view is asked the same
way** (call 256): `turn_to DEGREES`, `turn_by DEGREES`, never a count of key holds.
Every message the window gives is written, in the words on the screen, to
`$T/map.txt.said`: check what a person was told there (`demos/moneyw.sh` does), not
only what the saved job holds. Controls are found by name through a map the program
writes when `BUILDOS_MAP` is set (`crates/app/src/map.rs`): **keep every control's
name when restyling it, or every script that clicks it breaks.** A control inside a
menu that is shut has a `way` row on the map and the kit's `on` opens the menu first
(`clusters::ways`; `demos/waysw.md`). A control on a thing that does not scroll (a
cluster, the dock) is given `Named { scrolls: false }`; with `scrolls: true` the map
leaves it out as "scrolled off its panel" and no script can click it. The renderer is
software and slow (about a frame a second at worst): a click that begins and ends
inside one frame is lost, so the kit holds each one. F2 saves.

**Where each thing is changed.**

| To change | Go to |
| a colour, a size of type, a corner, a shadow, a word on a button | `crates/app/src/theme.rs` |
| what panels there are and what is in them | `crates/app/src/panels.rs` (model window), `crates/app/src/sheet.rs` (estimate window) |
| the camera, the light, how the house is drawn, what a click on the model does | `crates/app/src/scene.rs` |
| a drawing tool (wall, door, run, move), its fields, what typing does | `crates/app/src/tools.rs`, and the entry state in `crates/app/src/main.rs` |
| the patterns the house is dressed in (brick, lap siding, shingles) | `crates/app/src/dress.rs`; what finish a priced line names: `crates/world/src/finish.rs` |
| the sun, the sky's light, how the range of light is folded to the screen | `crates/app/src/scene.rs` (`SKY_LIGHT`, `SUN_LIGHT`, `SUN_COLOUR`, `FOLD`), `crates/app/src/skylight.rs` (the two pictures the sky lights the house from) |
| what a placed thing is drawn as (a tub, a sink, a range, a receptacle: by a word in its name) | `crates/world/src/building/forms.rs` (twenty-seven forms: eleven are BIMCraft's, sixteen ours); a shape as rows of a table: `library/shapes.csv`, `crates/world/src/solids.rs`; drawn in `scene.rs`; DECISIONS.md calls 102, 203, 233 |
| how the view moves (the wheel, a drag, a flight, a double-click, when a label shows) | `crates/app/src/nav.rs`; DECISIONS.md call 218 |
| the window's place and size, folding panels, lettering size, the recovery copy, what is kept between runs | `crates/app/src/screen.rs`; call 222 |
| a plan in the second window | `crates/app/src/second.rs`; call 222 part C |
| the bench (an item looked at alone, its shape, its price) | `crates/app/src/bench.rs`; calls 195, 205 |
| the frosted panels themselves; the trades drawn in the model | `crates/app/src/glass.rs`; `crates/app/src/trades.rs` |
| every table of the job in one workbook, out and back | `crates/world/src/database.rs`; call 223 |
| a price list as rows; a price set by name | `crates/world/src/pricelist.rs`; call 207 |
| measured marks on a PDF read as quantities | `crates/plans/src/marks.rs`, `crates/world/src/marks.rs`; call 227 |
| the field's sheet written out and its measurements brought back | `crates/world/src/fieldsheet.rs`; call 234 |
| the job's menu, the price, the next step, the view's cluster and the sheets that open from them (part B1 of the layout, not accepted: STATUS.md) | `crates/app/src/clusters.rs`; the way to a control inside a shut menu: `ways`; call 242 |
| what floats over the model and where it stands (the layout, the dock of tools, a thing's panel) | `crates/app/src/panels.rs` (`layout`, `glass_edges`, `panels_on`); a panel's "more below" strip: `more_below` |
| a footing (a strip footing is held as a wall is, and is never counted as one) | `crates/world/src/building/faults.rs` and `figures.rs` (search `Kind::Footing`), `editing/put.rs` (`footings`); DECISIONS.md call 70 |
| how a wall's frame is laid out; what a framing line names | `crates/world/src/building/framing.rs`; drawn in `scene.rs` behind the Framing switch; call 71 |
| bringing a file in from the window | `crates/app/src/bring.rs`, `crates/app/src/plans.rs` |
| what the model holds and its rules | `crates/world/src/building/model.rs`, `components.rs`, `check.rs`; the saved job: `file.rs`, and `docs/SPEC.md` |
| a quantity, a formula on a line, a price | `crates/world/src/lines.rs`, `formula.rs`, `derive.rs`, `view.rs` |
| clashes; the verify-in-field list | `crates/world/src/building/clash.rs`; `vif.rs` |
| a maker's sheet read into an item | `crates/plans/src/lib.rs` (`words`), `crates/world/src/spec.rs` |
| the item library: items by trade as a table, brought in and written out; the starter items; a placed thing following its item, and turned | `crates/world/src/tables/items.rs` (`items_in`, `items_in_missing`, `items_out`), `library/items.csv`, `crates/world/src/editing/items.rs` (`placed_follow`) and `editing/changes.rs` (`turn`); in the window `crates/app/src/bring.rs`, the Items list and an item's panel in `panels.rs` (New item, Rename item, Delete item: `tools.rs` `new_item`, `rename_item`); DECISIONS.md calls 105, 107, 109, 111 |
| what a file is said to be; every kind of file brought in and written out (the command line calls it; the window is to) | `crates/files/src/kind.rs`, `bring.rs`, `write.rs`, `said.rs`; `buildos kind`; DECISIONS.md calls 242, 247 |
| the workbook, CSV, the three lenses; IFC in and out | `crates/world/src/export.rs`, `crates/sheets`; `crates/ifc` |
| a command-line verb and what it prints | `crates/cli/src/main.rs` (`run`: each verb's words, and `usage`); what a verb does, in `crates/cli/src/drawing.rs`, `look.rs`, `money.rs`, `show.rs`, `tables_cmd.rs` |
| a long file cut into parts (call 237, step 7) | the old file keeps its name and takes its parts in by `mod` and `pub use`, in a folder of its name: `building/`, `editing/`, `tables/` (the model), `found/`, `drawn/` (the plans), `bringing.rs` and `entry.rs` (the BIM file); the model's tests are `crates/world/tests/world*.rs` with `tests/common/` |

**Change it the way that has held.** In this order, every time:

1. Write the demonstration first, in `demos/<name>.md`, with the figures worked by hand.
2. If the change alters something a person sees or a number, write the decision in
   DECISIONS.md before changing any expectation. A wording question is yours; decide
   it and write it down.
3. Build it. One arithmetic for one number: the model works a figure out, a window
   only shows it. Every value is Known, Assumed or Unknown and says where it came from.
4. Run `cargo test --workspace`, the demonstrations, and the gates listed under
   "Running BuildOS" (`tools/portmap.sh` after any new public item in
   `crates/world/src/building*` or `editing*`: say where in BIMCraft you looked).
5. Look at every picture yourself, as a person opening it for the first time.
6. Have an agent that did not build it try to break it; its notes are a file in
   `record/research/`, written the turn they arrive, and what is decided about them is a call. Tell a judge to write its notes as it goes: a usage
   limit can cut one off mid-run, and the eighteenth was cut off once.
7. Say what changed in the call's "as built" entry, and bring STATUS.md to what is so
   now, with what is not right. `tools/committed.sh`, then commit and push to the branch.
   `docs/CONTRIBUTING.md` has how a commit is made: one thing a commit, a first line of 72
   characters or fewer that says what it does (the hook refuses a longer one).

**What the first builder got wrong, so you do not.** Seventeen judgments went to the
command line and the arithmetic and one, cut short, to the window a person uses. The
window demonstrations typed sizes the one way that worked, so they never met what the
first estimator met in his first hour: a tool that throws typing away and places a
different size without a word (J18-1, J18-2). Walk the path a stranger walks, not the
path you know. When a demonstration is written, make it accept what a tool offers at
least once, not only type over it: the first digit of a typed length was once thrown
away on exactly that path. And the look was built to a written rule and judged against
that rule rather than against whether anyone would want to open it. Patrick's test is
his own eyes: when he says he does not see it, it is not there.

**What the second builder got wrong, so you do not** (the lead's own review,
2026-12-04; call 260 and STATUS.md have the particulars).

- **The next part was issued before the last was accepted.** Part B1 of the layout
  was handed out while part A's acceptance run was still going; two faults of part A
  then lay under B1's edits. One part is accepted (run by the lead, judged, the commit
  check passed) before the next is issued.
- **A worker's work was committed without its diff being read for what it took
  away.** One test was dropped, two were renamed with other expectations, and a check
  was given allowances, with no call. Before a worker's work is committed, the lead
  reads its diff for tests removed or renamed and for a check, a gate or an
  expectation made easier, and each is written down with its reason or taken back.
- **Rounds without an acceptance.** Part A went three rounds and a round of mends and
  was never accepted. When a part comes back a second time not accepted, it is made
  smaller before it is sent back.
- **The record outran the result.** A call says what was decided and why, in as few
  lines as carry it. STATUS.md stays short. Neither is the work.
- **The lead ran out of room with most of its allowance unused.** A listing, a log or
  a diff is cut to what is needed before it is read; a long folder is never listed
  whole; window runs and the reading of their pictures are a worker's.

**Work that is not accepted is still committed and pushed at each stable point** (it
builds and its tests pass), with "Checkpoint, not accepted" as the first words of the
commit, so that nothing lives on one machine only. STATUS.md says which commit was last
run by the lead and which last passed `tools/committed.sh`; nothing after those is
evidence.

**Before saying BIMCraft lacks something, search all of it.** `grep -rln <word>
crates` and read the whole list. The framing layout was first written up as "ours"
on a list of file names cut short by `head`; BIMCraft's `crates/core/src/timber.rs`
has it. `tools/portmap.sh` checks every "finds nothing" claim and caught a second.

**The seven trades Patrick asked to see** (QUESTIONS.md Q23, DECISIONS.md calls 69 to
74): electrical, plumbing, HVAC, foundation, framing, waterproofing and interior
woodwork each have something in the model, drawn only where the estimate prices it,
each with a switch under Show. `demos/tradesw.sh` is their window demonstration.
`docs/divisions/README.md` says what each division has today, and STATUS.md what
is not right.

**Small things that cost time.** `target/` grows past 12 GB: delete
`target/debug/incremental` and scratch targets when a link fails or the disk is short
(`COMMITTED_LEAN=1 tools/committed.sh` is the commit check for a short disk, call 253).
**Two working copies never build into one build folder**: cargo names a
workspace crate's built files by its place in the workspace, not on the disk,
and judges freshness by time, so a second copy takes the first's build as its
own (on 2026-12-12 a lead's run failed on a worker's older build of the bodies crate
that way; the reverse would have passed on code that was not there). Each copy
has its own folder, or one copy uses a folder at a time and touches each
crate's root before its first build.
A removal names the literal path, not a shell variable. IfcOpenShell is LGPL and is
only ever run as an outside checker (`tools/ifc-check.py`), never linked. The default
branch `main` has none of this (it holds the earlier program). The same commits are
pushed to two branches, `claude/hopeful-cannon-kng8eo` and
`claude/nifty-tesla-qmn44n`; the README's clone line names the second, which is the
one Patrick was first given.
