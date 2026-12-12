# Contract 329V5a: the reasons under the Recap, cut to a line

The model's reasons (why a figure is missing, what a total excludes) are
sentences that explain themselves; the Estimate tab, the command line, the
workbook and the CSV show them word for word. Call 329 rules what each
becomes. **Words of a reason, and one rule of comparison on opening a job,
and nothing else**: no quantity, dollar, status, formula, input or file
format moves.

Read first: `CLAUDE.md` ("Speak construction", "Flag, never fabricate"),
`VOCABULARY.md` (rules 1 to 8), `DECISIONS.md` call 329,
`demos/words5a.md` (the page: the standard, sentence by sentence), and
`research/survey-recap-sentences-1212.md` (where each sentence is written,
every test and demonstration line that holds one, and the code that reads a
sentence back; its line numbers are of e1f37b3).

## What you may touch

- `crates/world/src/lines.rs`, `derive.rs`, `view.rs`, `value.rs`,
  `file.rs` (the comparison on opening only), `export.rs` only where it
  reads a sentence back.
- `crates/cli/src/money.rs`: only the command line's own twin of a sentence
  the page changes ("no cost type: it is in no column and no row of the
  recap", "not priced at all: ...").
- `crates/app/src/model.rs` line 1099's test of a sentence's first words
  (it follows the new words, or better, stops reading words: say which and
  why). Nothing else in `crates/app`: the window shows the model's reason
  as it is given.
- Tests and demonstrations **only on the lines that hold an old sentence
  the page changes**, each moved to the new sentence and nothing else, each
  listed in the hand-back (file, line, before, after). The survey's tables
  are the list to start from; grep each old sentence again.
- New: `demos/words5a.sh` (the page's steps 1 to 7, in the manner of
  `demos/d5.sh`: `says` and `lacks` on what `estimate` prints, from an
  empty job), `demos/words5a/before-329.json` (copied from
  the file the lead names in the brief), a test file
  `crates/world/tests/call329.rs`, the README's line for the new
  demonstration, and `tools/words-retired.txt` (below).

## What is built

1. Each sentence of the page's tables becomes the words in its "after"
   column, to the letter. Where the page gives a form with a name or a
   source in it, the form holds for every name and source.
2. Rule 2 of the page: one function, in one place, says whether a source
   says only that nothing was entered ("not entered", "no price entered",
   "no production rate entered"); `percent_not_entered` and every reason
   use it. The sources themselves are not changed anywhere.
3. Code that reads a sentence back follows (`lines.rs` reads "no
   production rate" out of a note; `export.rs` and `view.rs` as the survey
   lists). Where it can be made to stop reading words at no cost, do that
   and say so.
4. Rule 5 of the page: on opening a job, a figure of the file and the
   figure worked again are compared without the words of their reasons
   (number, unit, status, formula, inputs). `Derived`'s own equality is not
   changed. A test in `call329.rs` reads `before-329.json`: nothing is
   reported as not matching; the estimate's price is $1,544.40; saved and
   read again, the same. **Show it red first** (with the new words and the
   old comparison it names two things).
5. `tools/words-retired.txt` gains lines for the retired sentences as they
   stand in what the program prints ("the line has no", "has not been
   entered", "enter a percentage", "there is no job cost", "does not say
   what it is made of", "is priced on", "it leaves out"), each seen red once on a temporary
   file. If a line would fire on words this piece does not change, leave
   that pattern off and say so.
6. `demos/words5a.sh`: every line of steps 1 to 6 red on the program of
   before, green after; step 7 as the page says.

## What is not this piece's

Everything under the page's last heading. If a sentence of the same
functions is not on the page, leave it and list it.

## The check

`cargo test --no-fail-fast -p plumbline-world -p plumbline -p
plumbline-files` green; every demonstration under `demos/` whose script you
touched run and green on your build (`PLUMBLINE_BIN`); `demos/words5a.sh`;
the sample house's price unchanged (`plumbline sixteen`, then `estimate`:
say the figure before and after); the three gates; `tools/licenses.sh`.
The window's crate must still build (`cargo build -p plumbline-app`) but no
window demonstration is yours to run: list each window demonstration that
holds a changed sentence and the lead runs it.

## How it is handed back

As text: each file changed; each expectation moved (file, line, before,
after) and that nothing else in that test or line changed; the red and the
green; the counts; what you saw that is not right and did not touch. No
test removed, renamed or made easier. No git commit or push.

## The machine

Your own working copy and your own build folder, named in the brief. Every
cargo command through `tools/quiet.sh`. Never create, remove or touch
`/tmp/buildos-window.lock` or anything named after it. No window.
