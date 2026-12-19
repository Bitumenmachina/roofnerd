#!/usr/bin/env bash
# The name's gate (DECISIONS.md calls 246 point 4, 396 and 397): the program's working name, in any
# case, is nowhere in the tree but in the places listed here, each with its reason. It reads what
# git holds (every tracked file, by its text and by its path). Run from anywhere.
#
#   tools/gate-name.sh              PASS, or each line that names it and is not one of the places
#   tools/gate-name.sh --self-test  the places below against lines made up to pass and to fail
set -euo pipefail
cd "$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
python3 -I - "$@" <<'PY'
import re, subprocess, sys

W = "plumb" + "line"          # the word, so that this line is not a place of its own
def git(*a):
    return subprocess.run(["git", *a], capture_output=True, text=True).stdout

# Whole files: the records of what was so (call 246 point 3), left as they were written.
RECORDS = [
    (r'record/', "the record (decisions, its index, the history, research, contracts, briefs), as written"),
    (r'demos/[^/]+-before\.txt$', "what the program said before a mend, kept as it said it"),
]
# Places inside a file: the words of the file format (call 246 points 2 and 5, a later call), and the few others.
PLACES = [
    (r'.', r'Plumbline_Values|Plumbline_Roof', "a BIM file's property sets: models already written must keep reading"),
    (r'crates/ifc/src/write\.rs$', r"'" + W + r"','" + W + r"'", "the BIM file's FILE_NAME words"),
    (r'crates/world/src/paper/pdf\.rs$', r'text_string\("' + W + r'"\)', "a written PDF's Producer"),
    (r'crates/world/src/job\.rs$', r'format!\("' + W + r'/\{\}"', "a job's id, " + W + "/<name>"),
    (r'crates/.*\.rs$', r'Job::new\(\s*(?:"(?:[^"\\]|\\.)*"|[^,"()]+)\s*,\s*"' + W + r'(?: sample)?"', "a job's author: the sample house is 880d9fd3c364b5f7 byte for byte"),
    (r'(crates/[^/]+/tests|demos)/.*\.json$', r'"(?:id|author)": "' + W, "a job saved before, kept as a test's input: its header as written"),
    (r'demos/[^/]+\.sh$', r'\$\{?[A-Z][A-Z0-9]*_OLD\}?/' + W + r'"', "the program as it was, a build of an older commit, is called by its name of then (call 396)"),
    (r'demos/[^/]+\.sh$', r'a folder holding `' + W + r'`', "the same program of then, said"),
    (r'(CLAUDE\.md|tools/index\.sh)$', r'\\?`' + W + r'/\\?`', "the folder the program stood in until call 397, said as that folder"),
    (r'demos/window\.sh$', r'^for old in \$\(compgen -v ' + W.upper() + r'_\).*$', "the kit's guard: a name of the old spelling stops a demonstration (call 396)"),
    (r'tools/gate-name\.sh$', r'.*', "this gate, which names the word it looks for"),
]

def allowed(path, line):
    for rx, _ in RECORDS:
        if re.match(rx, path):
            return True
    rest = line
    for prx, lrx, _ in PLACES:
        if re.match(prx, path):
            rest = re.sub(lrx, "", rest)
    return not re.search(W, rest, re.I)

if sys.argv[1:] == ["--self-test"]:
    cases = [
        (False, "crates/world/src/lib.rs", "// " + W + " is said here"),
        (False, "crates/cli/src/main.rs", 'eprintln!("' + W + ': {e}");'),
        (False, "README.md", "cargo run -p " + W + " -- sixteen h.json"),
        (False, "tools/check.sh", "export " + W.upper() + "_BIN=x"),
        (False, "crates/world/src/lib.rs", "use " + W + "_world::Job;"),
        (True, "crates/ifc/src/write.rs", "IFCPROPERTYSET({},$,'Plumbline_Values',$,({}))"),
        (True, "crates/world/src/sample.rs", 'let mut job = Job::new("Sample whole house (not a real job)", "' + W + ' sample", "sample");'),
        (False, "crates/world/src/sample.rs", 'let mut job = Job::new("x", "' + W + ' sample", "sample"); // ' + W),
        (True, "record/research/judgment-x.md", W + " everywhere"),
        (True, "demos/pricedas-before.txt", "SKIP p0b: (" + W.upper() + "_OLD not given)"),
        (False, "demos/pricedas.sh", 'echo "SKIP p0b: (' + W.upper() + '_OLD not given)"'),
        (True, "demos/pricedas.sh", 'draw "$BUILDOS_OLD/' + W + '" "$T/x.json"'),
        (False, "demos/pricedas.sh", 'draw "$BUILDOS_BIN/' + W + '" "$T/x.json"'),
        (True, "crates/world/tests/data/x.json", '    "author": "' + W + '",'),
        (False, "crates/world/tests/data/x.json", '    "title": "' + W + '",'),
        (True, "CLAUDE.md", "the folder `" + W + "/` the program stood in is gone"),
        (False, "CLAUDE.md", "the folder `" + W + "/` the program stood in; " + W + " is its name"),
        (True, "demos/window.sh", "for old in $(compgen -v " + W.upper() + "_); do echo \"$old\"; exit 1; done"),
        (False, "demos/other.sh", "for old in $(compgen -v " + W.upper() + "_); do echo \"$old\"; exit 1; done"),
    ]
    bad = 0
    for want, path, line in cases:
        got = allowed(path, line)
        if got != want:
            bad = 1; print(f"self-test: {path}: {line!r} was {'let through' if got else 'refused'}")
    print("gate-name self-test: " + ("FAIL" if bad else f"PASS ({len(cases)} cases, {sum(not w for w, _, _ in cases)} must fail)"))
    sys.exit(bad)

hits = []
for row in git("grep", "-I", "-n", "-i", "-e", W).splitlines():
    path, n, line = row.split(":", 2)
    if not allowed(path, line):
        hits.append(f"{path}:{n}: {line.strip()[:140]}")
for path in git("ls-files").splitlines():
    if re.search(W, path, re.I) and not any(re.match(rx, path) for rx, _ in RECORDS):
        hits.append(f"{path}: a file's name")
if hits:
    print(f"gate-name: FAIL. The working name is in {len(hits)} places outside those listed in tools/gate-name.sh:")
    for h in hits[:60]:
        print("  " + h)
    if len(hits) > 60:
        print(f"  ... and {len(hits) - 60} more")
    sys.exit(1)
print("gate-name: PASS")
PY
