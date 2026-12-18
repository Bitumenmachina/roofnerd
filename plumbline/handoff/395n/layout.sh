#!/usr/bin/env bash
# N2 of contract 395N (DECISIONS.md call 395 point 4): the program comes to the root of the
# repository and the working record goes under one folder. Run after N1 (rename.sh), from the
# repository root, with a clean tree. Run twice, it gives the same tree.
#
#   README.md  CLAUDE.md  STATUS.md  LICENSE-APACHE  LICENSE-MIT  NOTICE
#   Cargo.toml  Cargo.lock  rust-toolchain.toml
#   crates/  library/  demos/  tools/
#   docs/     manual/  SPEC.md  VISUAL.md  VOCABULARY.md  PORTMAP.md  LICENSES.md  CONTRIBUTING.md  divisions/
#   record/   DECISIONS.md  DECISIONS-index.md  STATUS-history.md  PROPOSALS.md  QUESTIONS.md  research/  handoff/
#
# git mv only. Then every path a script, the hook, a gate, a tool, .gitignore, .gitattributes,
# CLAUDE.md, the README and the manual's builder holds is brought to the new place. The records
# are not edited, but for one line at the head of record/DECISIONS.md, of its index (written by
# tools/index.sh) and of record/handoff/README.md.
#
# The two README.md and the two MIT licences: the program's README.md stands at the root and the
# root's README.md is removed (what it said that the program's does not is for the lead to fold in
# by hand: see the report); the program's LICENSE-MIT and LICENSE-APACHE stand, and the root's
# LICENSE (roofnerd's MIT licence) is removed: NOTICE holds it whole, under "Code ported from roofnerd".
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
grep -q '^name = "buildos-world"' plumbline/crates/world/Cargo.toml 2>/dev/null \
  || grep -q '^name = "buildos-world"' crates/world/Cargo.toml 2>/dev/null \
  || { echo "layout: N1 (rename.sh) has not been run"; exit 1; }

if [ -n "$(git ls-files plumbline)" ]; then
  # The root's own README and licence give way to the program's.
  git rm -q README.md LICENSE
  # The program, at the root.
  git mv plumbline/Cargo.toml plumbline/Cargo.lock plumbline/rust-toolchain.toml .
  git mv plumbline/LICENSE-APACHE plumbline/LICENSE-MIT plumbline/NOTICE plumbline/STATUS.md plumbline/README.md .
  git mv plumbline/crates crates
  git mv plumbline/library library
  git mv plumbline/demos demos
  # The two tools/ folders become one: no two files in them have one name (checked on e1fae889).
  for f in $(git ls-files plumbline/tools); do git mv "$f" "tools/$(basename "$f")"; done
  # What says how the program is and is used.
  mkdir -p docs
  git mv CONTRIBUTING.md docs/CONTRIBUTING.md
  git mv plumbline/SPEC.md plumbline/VISUAL.md plumbline/VOCABULARY.md plumbline/PORTMAP.md plumbline/LICENSES.md docs/
  git mv plumbline/manual docs/manual
  git mv plumbline/divisions docs/divisions
  # The working record.
  mkdir -p record
  git mv plumbline/DECISIONS.md plumbline/DECISIONS-index.md plumbline/STATUS-history.md plumbline/PROPOSALS.md plumbline/QUESTIONS.md record/
  git mv plumbline/research record/research
  git mv plumbline/handoff record/handoff
  # The program's own ignore lines go into the root's (below); its file goes.
  git rm -q plumbline/.gitignore
fi
[ -z "$(git ls-files plumbline)" ] || { echo "layout: still tracked under plumbline/:"; git ls-files plumbline | head; exit 1; }

# What git does not hold and was under plumbline/: the reference plans and the fetched plans move
# with the program when nothing is in their way; the build folder is left (it is rebuilt at the root).
for d in refs plans; do
  if [ -d "plumbline/$d" ]; then
    if [ -e "$d" ]; then echo "layout: plumbline/$d and $d are both here: not moved, the lead puts them together"
    else mv "plumbline/$d" "$d"; echo "layout: plumbline/$d moved to $d"; fi
  fi
done
# The folders git mv leaves empty (rmdir takes only an empty one).
if [ -d plumbline/tools ]; then rmdir plumbline/tools 2>/dev/null || true; fi
if [ -d plumbline ]; then rmdir plumbline 2>/dev/null || true; fi
if [ -d plumbline ]; then echo "layout: plumbline/ is left on disk with what git does not hold (its build folder): $(ls -A plumbline | tr '\n' ' ')"; fi

python3 -I - <<'PY'
import re, subprocess

def git(*a):
    return subprocess.run(["git", *a], capture_output=True, text=True, check=True).stdout

RECORD = re.compile(r'^record/(DECISIONS\.md|DECISIONS-index\.md|STATUS-history\.md|research/|handoff/contracts/|handoff/briefs/|handoff/judge-brief-299V4f\.md)')
SKIP = re.compile(r'^(demos/[^/]+-before\.txt|.*\.json|docs/manual/index\.html)$')

TOP = ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "LICENSE-APACHE", "LICENSE-MIT", "NOTICE",
       "STATUS.md", "README.md", "crates", "library", "demos", "tools", "refs", "plans", "target"]
DOCS = ["SPEC.md", "VISUAL.md", "VOCABULARY.md", "PORTMAP.md", "LICENSES.md", "manual", "divisions"]
REC = ["DECISIONS-index.md", "DECISIONS.md", "STATUS-history.md", "PROPOSALS.md", "QUESTIONS.md", "research", "handoff"]
where = {n: n for n in TOP}
where.update({n: "docs/" + n for n in DOCS})
where.update({n: "record/" + n for n in REC})
names = sorted(where, key=len, reverse=True)
BARE = re.compile(r'`(' + "|".join(re.escape(n) + (r'(?![A-Za-z0-9_-])' if n.endswith(".md") else "/") for n in sorted(DOCS + REC, key=len, reverse=True)) + r')')
PATH = re.compile(r'plumbline/(' + "|".join(re.escape(n) for n in names) + r')(?![A-Za-z0-9_-])')

# Edits by file: (old, new), each made wherever the old text is; run again, the old text is gone.
ONE = {
    "CLAUDE.md": [("    cd plumbline\n", ""), ("`CONTRIBUTING.md` has how", "`docs/CONTRIBUTING.md` has how")],
    "README.md": [("cd roofnerd/plumbline\n", "cd roofnerd\n"), ("](SPEC.md)", "](docs/SPEC.md)")],
    "tools/gate-egress.sh": [("$(cd plumbline && cargo tree", "$(cargo tree")],
    "tools/committed.sh": [('HERE="$ROOT/plumbline"', 'HERE="$ROOT"'),
                           ('archive "${COMMIT:-HEAD}" plumbline |', 'archive "${COMMIT:-HEAD}" |'),
                           ('cd "$T/plumbline"\n', 'cd "$T"\n')],
    "tools/check.sh": [("( cd .. && bash tools/$g >/dev/null 2>&1 )", "( bash tools/$g >/dev/null 2>&1 )")],
    "tools/index.sh": [("grep -nE '^#{2,3} ' DECISIONS.md", "grep -nE '^#{2,3} ' record/DECISIONS.md"),
                       ("make | cmp -s - DECISIONS-index.md", "make | cmp -s - record/DECISIONS-index.md"),
                       ("make > DECISIONS-index.md\n", "make > record/DECISIONS-index.md\n"),
                       ("grep -c '^| [0-9]' DECISIONS-index.md", "grep -c '^| [0-9]' record/DECISIONS-index.md"),
                       ('  echo "starts on. A call with \\"as built\\" in its heading is the record of what was made."\n',
                        '  echo "starts on. A call with \\"as built\\" in its heading is the record of what was made."\n'
                        '  echo "In the calls, \\`plumbline/\\` is the folder the program stood in until call 395: it is the root now, with its documents in \\`docs/\\` and this record in \\`record/\\`."\n')],
    "tools/licenses_doc.py": [('open("LICENSES.md").read()', 'open("docs/LICENSES.md").read()'),
                              ('open("LICENSES.md", "w")', 'open("docs/LICENSES.md", "w")')],
    "tools/portmap.py": [('os.path.join(ROOT, "PORTMAP.md")', 'os.path.join(ROOT, "docs", "PORTMAP.md")')],
    "tools/manual.py": [('MAN = os.path.join(ROOT, "manual")', 'MAN = os.path.join(ROOT, "docs", "manual")'),
                        ('<code>manual/manual.md</code>', '<code>docs/manual/manual.md</code>'),
                        ('<code>manual/pictures/</code>', '<code>docs/manual/pictures/</code>'),
                        ('print("manual/index.html is not', 'print("docs/manual/index.html is not')],
    "record/handoff/README.md": [("of `../STATUS.md`", "of `../../STATUS.md`"),
                                 ("not written here: `../STATUS.md`", "not written here: `../../STATUS.md`"),
                                 ("so, and `../README.md`", "so, and `../../README.md`")],
}
# One line at the head of two records (the index's is written by its tool, above).
HEAD = {
    "record/DECISIONS.md": ("# Decisions\n\n", "In these calls, `plumbline/` is the folder the program stood in until call 395: it is the repository's root now, with its documents in `docs/` and this record in `record/`.\n\n"),
    "record/handoff/README.md": ("# Handoff: how this branch is worked, for whoever picks it up\n\n", "In the papers of this folder, `plumbline/` is the folder the program stood in until call 395: it is the repository's root now, with its documents in `docs/` and this record in `record/`.\n\n"),
}

changed = set()
for f in [f for f in git("ls-files").split("\n") if f]:
    try:
        with open(f, encoding="utf-8", newline="") as h:
            text = h.read()
    except (UnicodeDecodeError, IsADirectoryError, FileNotFoundError):
        continue
    new = text
    if f in HEAD:
        top, line = HEAD[f]
        if new.startswith(top) and not new[len(top):].startswith(line):
            new = top + line + new[len(top):]
    if not RECORD.match(f) and not SKIP.match(f):
        new = PATH.sub(lambda m: where[m.group(1)], new)
        new = re.sub(r'([Rr]un )?from plumbline/', lambda m: (m.group(1) or "") + "from the root", new)
        if f in ("README.md", "CLAUDE.md", "STATUS.md"):
            # These three now stand at the root: a name in them that was the program folder's own
            # (`DECISIONS.md`, `research/...`) is given its new place. Only at the head of a code span.
            new = BARE.sub(lambda m: "`" + where[m.group(1).rstrip("/")] + ("/" if m.group(1).endswith("/") else ""), new)
        for old, rep in ONE.get(f, []):
            if not (old in rep and rep in new):   # an edit that adds after the old text is made once
                new = new.replace(old, rep)
    if new != text:
        with open(f, "w", encoding="utf-8", newline="") as h:
            h.write(new)
        changed.add(f)

# The program's ignore lines, in the root's file.
gi = open(".gitignore", encoding="utf-8").read()
add = ("\n# The program's own (they stood in its own .gitignore until call 395). Anchored, so\n"
       "# crates/plans and demos/plans, which are the program's own, are not caught by /plans/.\n"
       "*.local.json\n/plans/\n")
if "*.local.json" not in gi:
    open(".gitignore", "w", encoding="utf-8").write(gi.rstrip("\n") + "\n" + add)
    changed.add(".gitignore")
print(f"layout: {len(changed)} files written")
PY

# The two pages a tool writes, written by their tools from where things are now.
bash tools/index.sh >/dev/null
python3 tools/manual.py build >/dev/null

echo "layout: what still names the folder outside the records (for the lead):"
git grep -n -P 'plumbline/(?![{])' -- . ':!record/DECISIONS.md' ':!record/DECISIONS-index.md' ':!record/STATUS-history.md' \
  ':!record/research' ':!record/handoff/contracts' ':!record/handoff/briefs' ':!record/handoff/judge-brief-299V4f.md' \
  ':!demos/*-before.txt' ':!*.json' | cut -c1-160 || true
