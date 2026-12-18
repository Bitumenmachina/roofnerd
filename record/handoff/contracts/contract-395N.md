# Contract 395N: the name BuildOS through the code, and the program at the root (worker; mechanical)

Call 395 makes this first (call 246 had it last). It takes the place of contract
246N. Read `CLAUDE.md` whole, then `DECISIONS.md` calls 115, 174 (point 4), **246
(every point)** and **395**. Two changes, each one script, each one commit of the
lead's: **N1, the name**; **N2, the tree**. You commit nothing and push nothing.

## Part 1: on paper, in your own copy, with no build (issued now)

You work in a clone of your own that the lead names, never in the lead's. **No
cargo, no window, no demonstration is run in part 1**: timed window runs are going
on this machine and a build beside them spoils them. `git`, `grep`, `sed`, `python3`
and reading are all you need. Notes as you go to the report file the lead names,
after every step.

1. **Every place the word plumbline is, in any case** (`git grep -il`), each file
   sorted into one of three: **changes** (call 246 point 1); **the file format's
   words, never changed** (point 2), each with file and line; **records left as
   written** (point 3). A place that fits none is listed for the lead and not
   touched. The same for the word roofnerd.
2. **Every sentence the program says that names a command**, by file and line, in
   source, tests and demonstrations: the expectations that move by the one
   substitution and by nothing else.
3. **`rename.sh` (N1)**, run from the repository root on the head: the crates'
   names with a hyphen and with an underscore (`plumbline-world` and
   `plumbline_world` to `buildos-world` and `buildos_world`, and so on; the command
   line's crate `plumbline` to `buildos`), the two commands (`plumbline`,
   `plumbline-app` to `buildos`, `buildos-app`), the environment names
   (`PLUMBLINE_` to `BUILDOS_`, one name each, the old not read), the sentences of
   list 2, the scripts, the hook, the gates, `.gitignore`, and the documents that
   say what is so now. `Cargo.lock` is brought to the new names with no version
   moved (by text; the lead's build proves it). It never touches a place of point 2
   or point 3: the script names them and skips them. Run twice it gives the same
   tree. **The folder is not renamed by N1** (N2 removes it).
4. **`layout.sh` (N2)**, run after N1: the program comes to the root of the
   repository and the working record goes under one folder.

       README.md  CLAUDE.md  STATUS.md  LICENSE-APACHE  LICENSE-MIT  NOTICE
       Cargo.toml  Cargo.lock  rust-toolchain.toml
       crates/  library/  demos/  tools/
       docs/     manual/  SPEC.md  VISUAL.md  VOCABULARY.md  PORTMAP.md
                 LICENSES.md  CONTRIBUTING.md  divisions/
       record/   DECISIONS.md  DECISIONS-index.md  STATUS-history.md
                 PROPOSALS.md  QUESTIONS.md  research/  handoff/

   `git mv` only, then every path a script, the hook, a gate, a tool, a test,
   `.gitignore`, `CLAUDE.md`, the README and the manual's builder holds is brought
   to the new place. The two `tools/` folders become one (say if two names meet).
   The root `README.md` and `LICENSE` and the program's own: say which stands and
   list what the lead must write by hand. Records are not edited: one line at the
   head of `record/DECISIONS.md`, of its index (by its tool) and of
   `record/handoff/README.md` says what `plumbline/` meant.
5. **`tools/gate-name.sh`** and its line for the hook: the word, in any case, is
   nowhere in the tree but in the listed places, each with its reason in the gate.
   Written; proved by the lead in part 2.
6. **What you could not settle**: each with file and line and what you would do.

Hand back: the report, the two scripts, the gate, and for each script the count of
files it changes and `git diff --stat | tail -n 1` after a dry run in your clone
(then `git checkout . && git clean -fd` there so the clone is as it was).

## What must not change (both parts)

- **No byte of anything the program writes**: the sample whole house stays
  `880d9fd3c364b5f7`; a job saved before opens after and saves byte for byte; a BIM
  file, a workbook, a CSV, a PDF, a field sheet written after are byte for byte
  what they were. (What a written file says of the program that wrote it is a
  call of its own after this, call 246 point 5.)
- No number, no meaning, no test's name but for its crate's name, no count, no
  expectation but by the one substitution in a sentence that names a command. No
  test or demonstration is skipped, deleted or weakened.
- Every control's name on the map. A demonstration's file name.
- The sentences in `CLAUDE.md` and the READMEs that explain the working name are
  the lead's to rewrite: you list them and give them the mechanical change only.

## Part 2: proved (the lead runs it, when no window run is going)

Before, on the head: every test's name; `tools/check.sh`'s output; what each
command-line demonstration prints; what the command with no verb prints; the
sample house and its checksum. Then N1; the same set, which must be the "before"
set with the substitution applied line for line; `tools/check.sh` `check: PASS`
with every count as before; the name's gate red then green; commit. Then N2 the
same way; all window demonstrations on the build of the result; commit.

If a tool asks a permission you do not have, stop and say so in the report; do
not ask the lead to do it.
