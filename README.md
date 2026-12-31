# BuildOS

A 3D estimating program for the whole house, every trade. Trace the drawings you are
given, build the 3D house from the tracing, price it division by division (the sixteen
divisions), and get the list of what has to be verified in the field with the dollars
riding on each question. The job is one model; the 3D view, the estimate sheet, the
workbook and the lists are views of it. Every value is Known, Assumed or Unknown and
says where it came from. The program sends no job data and no costs anywhere.

**It is not a release.** [STATUS.md](STATUS.md) is one page: what works, what works in
part, what does not, and what was run. The [manual](docs/manual/manual.md) shows how
each thing is done, with a picture of each.

## Install on Linux

Tested on Ubuntu 24.04. Three steps, in order.

**1. What the build needs** (a C toolchain, the X11 development files the window is
built against, and a Vulkan driver; Mesa's runs on any machine, with or without a
graphics card):

```
sudo apt-get update
sudo apt-get install -y build-essential pkg-config curl git libx11-dev libxcursor1 libxi6 libxkbcommon-x11-0 mesa-vulkan-drivers
```

(The window opens these libraries by name when it starts, so a missing one shows as a
window that will not open, not as a build that fails. `tools/installs.sh` checks this
list against what the running window has open.)

**2. Rust**, through rustup. The repository names the version it builds with
(`rust-toolchain.toml`, 1.97.1) and rustup fetches it on the first build:

```
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
. "$HOME/.cargo/env"
```

**3. The program:**

```
git clone --depth 1 -b claude/nifty-tesla-qmn44n https://github.com/Bitumenmachina/roofnerd
cd roofnerd
cargo build                         # the first build is about 15 minutes on four cores: it builds the 3D engine
cargo run -p buildos-app          # a new job, job.json, in the model window and the sheet window
```

The window needs a screen (on a machine with none, `sudo apt-get install -y xvfb`, then
`xvfb-run -a cargo run -p buildos-app` gives it one that is not seen). The first `cargo run` of each program builds a few
minutes more. The tests are not needed to run the program. `cargo test --workspace` (the model, the
command line, the window's crate) takes about an hour and a half on four cores,
prints little while it works, and leaves about 27 GB in `target/`.

(The program is on the branch named there; the repository's default branch holds an
earlier roofing program only.)

## Try it

The window opens on an empty job with the next step in one line at the top left, under
the job's name: add a level, add a drawing and set its scale, draw the walls, and so on
to a price. Click it to see all nine steps. To try it on a real plan,
`tools/fetch-plans.sh` fetches a public-domain USDA farmhouse plan into `plans/` (it
needs the network once); in the window, Drawing (in the job's menu, under Import)
lists it to pick.

A made-up whole house, priced in all sixteen divisions, to look at and take apart:

```
cargo run -p buildos -- sixteen house.json    # write the sample house
cargo run -p buildos -- estimate house.json   # its estimate, by division
cargo run -p buildos -- vif house.json        # what to verify in the field, by dollars
cargo run -p buildos -- clashes house.json    # hard clashes, penetrations and what is within tolerance
cargo run -p buildos-app -- house.json        # the model window and the estimate window
cargo run -p buildos                          # every verb, one line each (it ends "exit 1": no verb was given)
```

[docs/using.md](docs/using.md) goes through the window and the command line task by
task: drawing, tracing a plan, bringing files in, sending them out, assemblies and
pricing, the list to verify, measuring on site.

## What is where

| Folder or file | What it holds |
|---|---|
| `crates/` | The code. `world` is the model and its arithmetic; `plans` reads drawings; `ifc`, `sheets`, `files`, `bodies`, `roofing` read and write files; `cli` is the command line; `app` is the two windows |
| `library/` | The tables a new job starts from: items, shapes, connections, cabinet rules, the sixteen divisions |
| `demos/` | The demonstrations: each is a script that drives the real program from the start of a path and checks what it did. [demos/README.md](demos/README.md) lists them |
| `tools/` | The checks (`check.sh`, `committed.sh`, `window-run.sh`), the three gates every commit passes, and the tools that write the lists |
| `docs/` | The manual, the model and the saved-job format (`SPEC.md`), the visual standard, the vocabulary, what is linked and under what licence, how a change is put into git |
| `record/` | How it came to be so: every decision with its reason (`DECISIONS.md`, found through `DECISIONS-index.md`), open questions, proposals, what judges and surveys found, the papers work was handed out on |
| `STATUS.md` | What is so now, on one page |
| `CLAUDE.md` | The rules the work is done under |

## The checks

The first three lines are installed once, before any check or window demonstration is run.

```
sudo apt-get install -y xvfb xdotool openbox tint2 x11-utils python3 python3-pil python3-openpyxl python3-numpy
tools/fetch-plans.sh            # the public plan set the plan demonstrations read (the network, once)
pip install ifcopenshell        # the outside check of a BIM file written out (tools/ifc-check.py); ten demonstrations call it, demos/itemsw.sh among them; never linked
tools/check.sh                 # every test, every command-line demonstration, the gates, the licences
demos/d1.sh                    # one command-line demonstration
tools/window-run.sh pricew     # one window demonstration, on a virtual display; its pictures land in demos/captured/price
```

## Licence

Apache-2.0 or MIT, at your choice (`LICENSE-APACHE`, `LICENSE-MIT`). `NOTICE` names what
was ported and from where; `docs/LICENSES.md` lists every linked crate and its licence.
Nothing under GPL, AGPL or LGPL is linked.
