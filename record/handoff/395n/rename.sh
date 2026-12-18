#!/usr/bin/env bash
# N1 of contract 395N (DECISIONS.md calls 246 and 395): the name BuildOS through the code.
# Run from the repository root, on the head, with a clean tree. Run twice, it gives the same tree.
#
# What it changes (call 246 point 1), by one rule on every file it does not skip:
#   PLUMBLINE_  -> BUILDOS_     the environment names, one name each (PLUMBLINE_OLD too)
#   plumbline   -> buildos      the crates (with a hyphen and with an underscore), the three
#                               programs (plumbline, plumbline-app, plumbline-body-reader), every
#                               sentence that names a command, the scripts, the hook, the gates,
#                               the documents that say what is so now
#   and one file is moved: crates/bodies/src/bin/plumbline-body-reader.rs (it is the third program).
#   Cargo.lock: the same names, by text, then its packages put back in the order cargo keeps them
#   (no version moves). manual/index.html: written again by its own tool, not by text.
#
# What it never touches (each named below, in SKIP_FILES and KEEP):
#   - the file format's words (point 2): Plumbline_Values, Plumbline_Roof; the BIM file's FILE_NAME
#     words; a written PDF's Producer; a job's header (its id `plumbline/<name>`, its author
#     `plumbline` or `plumbline sample`), in the program, in tests and in the four saved jobs kept
#     as test input;
#   - the records (point 3): DECISIONS.md, DECISIONS-index.md, STATUS-history.md, research/,
#     handoff/contracts/ (all, this contract too), handoff/briefs/, handoff/judge-brief-299V4f.md,
#     and demos/*-before.txt (what the program said before a mend, kept as it said it);
#   - the folder: every `plumbline/` and the few places that name the folder bare (N2 moves it);
#   - the old program's own name where a demonstration runs the program as it was
#     ("$PLUMBLINE_OLD/plumbline" becomes "$BUILDOS_OLD/plumbline": that build is called plumbline).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
[ -d plumbline/crates ] || { echo "rename: plumbline/crates is not here; N1 runs before N2"; exit 1; }

# The third program's source file. git mv only if it is still under its old name.
if [ -e plumbline/crates/bodies/src/bin/plumbline-body-reader.rs ]; then
  git mv plumbline/crates/bodies/src/bin/plumbline-body-reader.rs plumbline/crates/bodies/src/bin/buildos-body-reader.rs
fi

python3 -I - <<'PY'
import re, subprocess, sys

def git(*a):
    return subprocess.run(["git", *a], capture_output=True, text=True, check=True).stdout

# Whole files left as they are.
SKIP_FILES = re.compile(r'^(?:'
    r'plumbline/DECISIONS\.md'                 # record (point 3); N2 adds its one head line
    r'|plumbline/DECISIONS-index\.md'          # record, written by tools/index.sh from DECISIONS.md
    r'|plumbline/STATUS-history\.md'           # record
    r'|plumbline/research/.*'                  # records: judgments, surveys, reports
    r'|plumbline/handoff/contracts/.*'         # issued contracts, this one too
    r'|plumbline/handoff/briefs/.*'            # the briefs of 2026-11-11
    r'|plumbline/handoff/judge-brief-299V4f\.md'  # an issued brief, with its paths of that day
    r'|plumbline/demos/[^/]+-before\.txt'      # what the program said before a mend
    r'|plumbline/crates/world/tests/call211m_item_before\.json'               # saved jobs: format
    r'|plumbline/crates/world/tests/data/call227m_before\.json'
    r'|plumbline/crates/world/tests/data/job-with-connections-before-round-3\.json'
    r'|plumbline/demos/words5a/before-329\.json'
    r'|plumbline/manual/index\.html'           # written again below by tools/manual.py
    r'|plumbline/Cargo\.lock'                  # done below, with its order
    r')$')

# Places inside a file that are kept, word for word.
KEEP = [
    r'Plumbline_Values', r'Plumbline_Roof',                       # the BIM file's property sets
    r"'plumbline','plumbline'",                                   # the BIM file's FILE_NAME words
    r'text_string\("plumbline"\)',                                # a written PDF's Producer
    r'Job::new\(\s*(?:"(?:[^"\\]|\\.)*"|[^,"()]+)\s*,\s*"plumbline(?: sample)?"',  # a job's author
    r'"author": "plumbline(?: sample)?"',                         # the same, in a saved job
    r'plumbline/',                                                # the folder (N2), and the job id plumbline/<name>
    r'^\s*cd plumbline$',                                         # CLAUDE.md: the folder
    r'cd plumbline &&',                                           # tools/gate-egress.sh: the folder
    r'"\$ROOT/plumbline"', r'"\$T/plumbline"',                    # tools/committed.sh: the folder
    r'archive "\$\{COMMIT:-HEAD\}" plumbline ',                   # tools/committed.sh: the folder
    r'roofnerd/plumbline',                                        # README: the clone's folder
    r'(?<=_OLD)/plumbline"',                                      # the program as it was, by its name then
]
KEEP_RE = re.compile("|".join(f"(?:{k})" for k in KEEP), re.M)

def change(text):
    kept = []
    def hold(m):
        kept.append(m.group(0)); return f"\x00{len(kept)-1}\x00"
    t = KEEP_RE.sub(hold, text)
    t = t.replace("PLUMBLINE_", "BUILDOS_").replace("plumbline", "buildos")
    left = re.findall(r'(?i)[a-z_]*plumbline[a-z_]*', t)
    if left:
        raise SystemExit(f"rename: a form of the word no rule covers: {sorted(set(left))}")
    return re.sub(r'\x00(\d+)\x00', lambda m: kept[int(m.group(1))], t)

changed = 0
for f in [f for f in git("grep", "-Iil", "plumbline").split("\n") if f]:
    if SKIP_FILES.match(f):
        continue
    with open(f, encoding="utf-8", newline="") as h:
        before = h.read()
    after = change(before)
    if after != before:
        with open(f, "w", encoding="utf-8", newline="") as h:
            h.write(after)
        changed += 1

# Cargo.lock: the names by text, then the packages and each list of dependencies in cargo's order
# (by name, then by version). The order is first proved to be the one the file has now.
LOCK = "plumbline/Cargo.lock"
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
if join(head, order(blocks)) != text and "buildos" not in text:
    raise SystemExit("rename: Cargo.lock's order is not the one this script keeps; nothing done to it")
new = join(head, order([b.replace("plumbline", "buildos") for b in blocks]))
if new != text:
    open(LOCK, "w", encoding="utf-8", newline="").write(new)
    changed += 1
print(f"rename: {changed} files written")
PY

# The manual's page is written by its tool, from manual.md and STATUS.md as they now are.
python3 plumbline/tools/manual.py build >/dev/null

# What is left of the word in the files this script changes is only what it keeps: shown, for the lead.
echo "rename: kept in changed files (format words, the folder, the old program):"
git grep -Ii -c plumbline -- . \
  ':!plumbline/DECISIONS.md' ':!plumbline/DECISIONS-index.md' ':!plumbline/STATUS-history.md' \
  ':!plumbline/research' ':!plumbline/handoff/contracts' ':!plumbline/handoff/briefs' \
  ':!plumbline/handoff/judge-brief-299V4f.md' ':!plumbline/demos/*-before.txt' ':!*.json' \
  | awk -F: '{n+=$2; f++} END {print "  " n " places in " f " files"}' || true
