#!/usr/bin/env bash
# N1 (DECISIONS.md calls 246, 396 and 397): the program's name through the code, by one rule.
#
#   rename.sh <Name>       e.g. rename.sh BuildOS
#
# Run from the root of the tree it changes (the current directory), from a copy of this file kept
# OUTSIDE that tree: a script that rewrites the tree it lies in can rewrite itself while it runs
# (call 397, what went wrong (1)). Run twice with one name, it gives the same tree.
#
# From the one argument, as it is shown (BuildOS), it takes the lower form (buildos) and the upper
# form (BUILDOS). By one rule on every file it does not skip:
#   PLUMBLINE_  -> <UPPER>_     the environment names, one name each, the old not read (PLUMBLINE_OLD too)
#   plumbline   -> <lower>      the nine crates (with a hyphen and with an underscore), the three
#                               programs (plumbline, plumbline-app, plumbline-body-reader), every
#                               sentence that names a command, the scripts, the hook, the gates, the
#                               documents that say what is so now
#   BuildOS     -> <Name>       only when <Name> is not BuildOS: the shown word, in the same files
#   one file moved: crates/bodies/src/bin/plumbline-body-reader.rs (the third program, call 396).
#   Cargo.lock: the names by text, then its packages put back in cargo's order (no version moves).
#   docs/manual/index.html: written again by tools/manual.py, not by text.
#   demos/window.sh: a guard put in, that stops a demonstration started with a name of the old
#   spelling set, saying what it is called now (call 396).
#
# What it never touches:
#   - record/ (the record is left as written), and demos/*-before.txt (what the program said
#     before a mend, kept as it said it);
#   - the file format's words (call 246 point 2; a later call): Plumbline_Values, Plumbline_Roof; the
#     BIM file's FILE_NAME words; a written PDF's Producer; a job's header (id plumbline/<name>,
#     author plumbline or "plumbline sample") in the program, in tests and in the four saved jobs
#     kept as test input. With another shown name, the shown word where a written file or the
#     settings carry it: a BCF's author, a glTF's generator, the settings file's first line and
#     the settings folder's name, and the tests that read them;
#   - the folder name `plumbline/` where it is said as the folder the program stood in;
#   - the old program's name where a demonstration runs a build of an older commit
#     ("$PLUMBLINE_OLD/plumbline" becomes "$<UPPER>_OLD/plumbline": that build is called plumbline).
set -euo pipefail
usage() { echo "usage: rename.sh <Name>  (letters and digits, a letter first; run from the root of the tree it changes, from a copy outside it)"; }
[ $# -eq 1 ] || { usage; exit 2; }
[[ "$1" =~ ^[A-Za-z][A-Za-z0-9]*$ ]] || { usage; exit 2; }
SHOWN="$1"; LOW="$(printf '%s' "$SHOWN" | tr 'A-Z' 'a-z')"; UP="$(printf '%s' "$SHOWN" | tr 'a-z' 'A-Z')"
[ "$LOW" != plumbline ] || { echo "rename: $SHOWN is the working name itself; nothing to do"; exit 2; }

TOP="$(git rev-parse --show-toplevel 2>/dev/null)" || { echo "rename: not in a git tree; run it from the root of the tree it changes"; exit 2; }
TOP="$(cd "$TOP" && pwd -P)"
[ "$(pwd -P)" = "$TOP" ] || { echo "rename: run it from the root of the tree it changes ($TOP), not from inside it"; exit 2; }
SELF="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)/$(basename "${BASH_SOURCE[0]}")"
case "$SELF" in "$TOP"/*) echo "rename: this script lies inside the tree it would change ($SELF); copy it outside and run the copy"; exit 2;; esac
[ -d crates ] && [ -d record ] && [ -f Cargo.toml ] || { echo "rename: no crates/, record/ and Cargo.toml here: this is not the tree as call 397 left it"; exit 2; }
[ -z "$(git ls-files plumbline/ | head -1)" ] || { echo "rename: git still holds a folder plumbline/: this is the tree before call 397"; exit 2; }

# The third program's source file, moved only if it is still under its old name.
if [ -e crates/bodies/src/bin/plumbline-body-reader.rs ]; then
  git mv crates/bodies/src/bin/plumbline-body-reader.rs "crates/bodies/src/bin/$LOW-body-reader.rs"
fi

python3 -I - "$SHOWN" "$LOW" "$UP" <<'PY'
import re, subprocess, sys
SHOWN, LOW, UP = sys.argv[1:4]
OTHER = SHOWN != "BuildOS"

def git(*a):
    return subprocess.run(["git", *a], capture_output=True, text=True, check=True).stdout

# Whole files left as they are.
SKIP_FILES = re.compile(r'^(?:'
    r'record/.*'                                # the record, as written (calls 246 point 3, 397)
    r'|demos/[^/]+-before\.txt'                 # what the program said before a mend
    r'|crates/world/tests/call211m_item_before\.json'                   # saved jobs kept as test input: format
    r'|crates/world/tests/data/call227m_before\.json'
    r'|crates/world/tests/data/job-with-connections-before-round-3\.json'
    r'|demos/words5a/before-329\.json'
    r'|docs/manual/index\.html'                 # written again below by tools/manual.py
    r'|Cargo\.lock'                             # done below, with its order
    r')$')

# Places inside a file kept word for word.
KEEP = [
    r'Plumbline_Values', r'Plumbline_Roof',                        # the BIM file's property sets
    r"'plumbline','plumbline'",                                    # the BIM file's FILE_NAME words
    r'text_string\("plumbline"\)',                                 # a written PDF's Producer
    r'format!\("plumbline/\{\}"',                                  # a job's id, plumbline/<name>
    r'Job::new\(\s*(?:"(?:[^"\\]|\\.)*"|[^,"()]+)\s*,\s*"plumbline(?: sample)?"',  # a job's author
    r'"(?:id|author)": "plumbline',                                # the same, in a saved job
    r'(?<=_OLD)/plumbline"',                                       # the program as it was, by its name then
    r'a folder holding `plumbline`',                               # the same, said (demos/sheetroad.sh)
    r'\\?`plumbline/\\?`',                                         # the folder the program stood in, said as that
    r'^for old in \$\(compgen -v PLUMBLINE_\).*$',                 # the kit's guard against the old names
]
# With another shown name: where a written file or the settings carry the shown word (a later call).
KEEP_SHOWN = [
    r'AUTHOR: &str = "BuildOS"',                                   # a written BCF's author (crates/ifc/src/bcf.rs)
    r'<CreationAuthor>BuildOS</CreationAuthor>',                   # the test that reads it
    r'"generator": "BuildOS"', r'\["generator"\], "BuildOS"',       # a written glTF's generator, and its test
    r'"# BuildOS, as set on this computer\.',                      # the settings file's first line
    r'\.join\("BuildOS"\)',                                        # the settings folder (Windows, macOS)
]
KEEP_RE = re.compile("|".join(f"(?:{k})" for k in KEEP + (KEEP_SHOWN if OTHER else [])), re.M)

counts = {"PLUMBLINE_": 0, "plumbline": 0, "BuildOS": 0}
def change(text):
    kept = []
    def hold(m):
        kept.append(m.group(0)); return f"\x00{len(kept)-1}\x00"
    t = KEEP_RE.sub(hold, text)
    counts["PLUMBLINE_"] += t.count("PLUMBLINE_")
    t = t.replace("PLUMBLINE_", UP + "_")
    counts["plumbline"] += t.count("plumbline")
    t = t.replace("plumbline", LOW)
    if OTHER:
        counts["BuildOS"] += t.count("BuildOS")
        t = t.replace("BuildOS", SHOWN)
    left = re.findall(r'(?i)[a-z_]*plumbline[a-z_]*', t)
    if left:
        raise SystemExit(f"rename: a form of the word no rule covers: {sorted(set(left))}")
    return re.sub(r'\x00(\d+)\x00', lambda m: kept[int(m.group(1))], t)

files = set(f for f in git("grep", "-Iil", "plumbline").split("\n") if f)
if OTHER:
    files |= set(f for f in git("grep", "-Il", "BuildOS").split("\n") if f)
changed = 0
for f in sorted(files):
    if SKIP_FILES.match(f):
        continue
    with open(f, encoding="utf-8", newline="") as h:
        before = h.read()
    after = change(before)
    if after != before:
        with open(f, "w", encoding="utf-8", newline="") as h:
            h.write(after)
        changed += 1

# The window kit's guard (call 396): put in once, after the substitution, so it keeps the old spelling.
KIT = "demos/window.sh"
kit = open(KIT, encoding="utf-8", newline="").read()
if "compgen -v PLUMBLINE_" not in kit:
    at = kit.index("\nexport VK_ICD_FILENAMES=") + 1
    guard = ("# A script of before the rename sets a name of the old spelling, which nothing reads now: it stops here (call 396).\n"
             "for old in $(compgen -v PLUMBLINE_); do echo \"window kit: $old is set; it is called " + UP + "_${old#PLUMBLINE_} now\" >&2; exit 1; done\n")
    open(KIT, "w", encoding="utf-8", newline="").write(kit[:at] + guard + kit[at:])
    changed += 0 if KIT in files else 1

# Cargo.lock: the names by text, then the packages and each list of dependencies in cargo's order
# (by name, then by version). The order is first proved to be the one the file has now.
LOCK = "Cargo.lock"
text = open(LOCK, encoding="utf-8", newline="").read()
head, *blocks = text.split("\n[[package]]\n")
def vkey(v):
    return [(0, int(p), "") if p.isdigit() else (1, 0, p) for p in re.split(r"[.+-]", v)]
def pkey(b):
    name = re.search(r'^name = "([^"]+)"', b, re.M).group(1)
    ver = re.search(r'^version = "([^"]+)"', b, re.M).group(1)
    return (name, vkey(ver))
def dkey(d):
    parts = d.strip().strip('",').split(" ")
    return (parts[0], vkey(parts[1]) if len(parts) > 1 else [])
def order(bs):
    out = []
    for b in sorted(bs, key=pkey):
        m = re.search(r'(dependencies = \[\n)((?: "[^"\n]+",\n)+)(\])', b)
        if m:
            deps = sorted(m.group(2).splitlines(keepends=True), key=dkey)
            b = b[:m.start(2)] + "".join(deps) + b[m.end(2):]
        out.append(b)
    return out
def join(h, bs):
    return h + "".join("\n[[package]]\n" + b for b in bs)
if "plumbline" in text and join(head, order(blocks)) != text:
    raise SystemExit("rename: Cargo.lock's order is not the one this script keeps; nothing done to it")
lock_names = sum(b.count("plumbline") for b in blocks)
new = join(head, order([b.replace("plumbline", LOW) for b in blocks]))
if new != text:
    open(LOCK, "w", encoding="utf-8", newline="").write(new)
    changed += 1
print(f"rename: {changed} files written")
print(f"rename: PLUMBLINE_ -> {UP}_ {counts['PLUMBLINE_']} places; plumbline -> {LOW} {counts['plumbline']} places"
      f" (and {lock_names} in Cargo.lock); BuildOS -> {SHOWN} {counts['BuildOS'] if OTHER else 'not asked'}"
      + (f" places" if OTHER else ""))
PY

# The manual's page is written by its tool from manual.md and STATUS.md as they now are; the index of
# the record by its own (the record is not changed, so the index comes out as it was).
python3 tools/manual.py build >/dev/null
bash tools/index.sh >/dev/null

# What is left of the word outside the record is only what is kept: counted, for the lead.
git grep -Ii -c plumbline -- . ':!record' ':!demos/*-before.txt' \
  | awk -F: '{n+=$2; f++} END {print "rename: kept outside record/ (format words, the old program, the folder said as it was, the guard): " n " lines in " f " files"}' || true
