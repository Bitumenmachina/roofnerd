#!/usr/bin/env bash
# The name's gate (DECISIONS.md calls 246 point 4 and 395): the program's working name, in any
# case, is nowhere in the tree but in the places listed here, each with its reason. It reads what
# git holds (every tracked file, by its text and by its path). Run from anywhere.
#
#   tools/gate-name.sh              PASS, or each line that names it and is not one of the places
#   tools/gate-name.sh --self-test  the places below against lines made up to pass and to fail
#
# Before N2 (the program still under its old folder), the folder's own name is a place too; once
# git holds nothing under that folder, it is not.
set -euo pipefail
cd "$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
python3 -I - "$@" <<'PY'
import re, subprocess, sys

W = "plumb" + "line"          # the word, so that this line is not a place of its own
def git(*a):
    return subprocess.run(["git", *a], capture_output=True, text=True).stdout

before_n2 = bool(git("ls-files", W + "/").strip())
P = r'(?:' + W + r'/|record/)?'   # a record's folder, before and after N2
C = r'(?:' + W + r'/)?'           # the program's folder before N2, the root after

# Whole files: the records of what was so (call 246 point 3), left as they were written.
RECORDS = [
    (P + r'DECISIONS\.md$', "the record of decisions; its head line says what the folder's name meant"),
    (P + r'DECISIONS-index\.md$', "written by tools/index.sh from the record of decisions"),
    (P + r'STATUS-history\.md$', "what STATUS.md held before 2026-11-26"),
    (P + r'research/', "judgments, surveys and reports, as written"),
    (P + r'handoff/contracts/', "the contracts as issued"),
    (P + r'handoff/briefs/', "the briefs of 2026-11-11, as written"),
    (P + r'handoff/judge-brief-299V4f\.md$', "a judge's brief as issued, with its paths of that day"),
    (C + r'demos/[^/]+-before\.txt$', "what the program said before a mend, kept as it said it"),
]
# Places inside a file: the words of the file format (call 246 point 2), and the few others.
PLACES = [
    (r'.', r'Plumbline_Values|Plumbline_Roof', "a BIM file's property sets: models already written must keep reading"),
    (C + r'crates/ifc/src/write\.rs$', r"'" + W + r"','" + W + r"'", "the BIM file's FILE_NAME words"),
    (C + r'crates/world/src/paper/pdf\.rs$', r'text_string\("' + W + r'"\)', "a written PDF's Producer"),
    (C + r'crates/world/src/job\.rs$', r'format!\("' + W + r'/\{\}"', "a job's id, " + W + "/<name>"),
    (C + r'crates/.*\.rs$', r'Job::new\(\s*(?:"(?:[^"\\]|\\.)*"|[^,"()]+)\s*,\s*"' + W + r'(?: sample)?"', "a job's author: the sample house is 880d9fd3c364b5f7 byte for byte"),
    (C + r'(crates/[^/]+/tests|demos)/.*\.json$', r'"(?:id|author)": "' + W, "a job saved before, kept as a test's input: its header as written"),
    (C + r'demos/[^/]+\.sh$', r'\$BUILDOS_OLD/' + W + r'"', "the program as it was, a build of an older commit, is called by its name of then"),
    (r'(' + P + r'DECISIONS\.md|' + C + r'tools/index\.sh|' + P + r'handoff/README\.md)$', r'`?\\?`' + W + r'/\\?`? is the folder the program stood in until call 395', "the one line that says what the folder's name meant"),
    (C + r'tools/gate-name\.sh$', r'.', "this gate, which names the word it looks for"),
]
FOLDER = [  # before N2 only: the folder's own name
    r'(?<![\w-])' + W + r'/', r'^\s*cd ' + W + r'$', r'cd ' + W + r' &&', r'"\$ROOT/' + W + r'"', r'"\$T/' + W + r'"',
    r'archive "\$\{COMMIT:-HEAD\}" ' + W + r' ', r'roofnerd/' + W,
]

def allowed(path, line):
    for rx, _ in RECORDS:
        if re.match(rx, path):
            return True
    rest = line
    for prx, lrx, _ in PLACES:
        if re.match(prx, path):
            rest = re.sub(lrx, "", rest)
    if before_n2:
        for lrx in FOLDER:
            rest = re.sub(lrx, "", rest)
    return not re.search(W, rest, re.I)

if sys.argv[1:] == ["--self-test"]:
    cases = [
        (False, "crates/world/src/lib.rs", "// " + W + " is said here"),
        (False, "crates/cli/src/main.rs", 'eprintln!("' + W + ': {e}");'),
        (False, "README.md", "cargo run -p " + W + " -- sixteen h.json"),
        (False, "tools/check.sh", "export " + W.upper() + "_BIN=x"),
        (True, "crates/ifc/src/write.rs", "IFCPROPERTYSET({},$,'Plumbline_Values',$,({}))"),
        (True, "crates/world/src/sample.rs", 'let mut job = Job::new("Sample whole house (not a real job)", "' + W + ' sample", "sample");'),
        (False, "crates/world/src/sample.rs", 'let mut job = Job::new("x", "' + W + ' sample", "sample"); // ' + W),
        (True, "record/research/judgment-x.md", W + " everywhere"),
        (True, "crates/world/tests/data/x.json", '    "author": "' + W + '",'),
        (False, "crates/world/tests/data/x.json", '    "title": "' + W + '",'),
    ]
    bad = 0
    for want, path, line in cases:
        got = allowed(path, line)
        if got != want:
            bad = 1; print(f"self-test: {path}: {line!r} was {'let through' if got else 'refused'}")
    print("gate-name self-test: " + ("FAIL" if bad else f"PASS ({len(cases)} cases)"))
    sys.exit(bad)

hits = []
for row in git("grep", "-I", "-n", "-i", "-e", W).splitlines():
    path, n, line = row.split(":", 2)
    if not allowed(path, line):
        hits.append(f"{path}:{n}: {line.strip()[:140]}")
for path in git("ls-files").splitlines():
    if re.search(W, path, re.I) and not any(re.match(rx, path) for rx, _ in RECORDS) and not (before_n2 and path.startswith(W + "/") and not re.search(W, path[len(W) + 1:], re.I)):
        hits.append(f"{path}: a file's name")
if hits:
    print(f"gate-name: FAIL. The working name is in {len(hits)} places outside those listed in tools/gate-name.sh:")
    for h in hits[:60]:
        print("  " + h)
    if len(hits) > 60:
        print(f"  ... and {len(hits) - 60} more")
    sys.exit(1)
print("gate-name: PASS" + (" (before N2: the folder's own name is let through)" if before_n2 else ""))
PY
