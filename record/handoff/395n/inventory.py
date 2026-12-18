#!/usr/bin/env python3
"""Inventory for contract 395N part 1. Run from the repository root of a clean head.
Writes into the folder named as argv[1]: files.tsv, format.txt, sentences.txt, roofnerd.tsv."""
import os, re, subprocess, sys
from collections import Counter

out = sys.argv[1]
def git(*a):
    return subprocess.run(["git", *a], capture_output=True, text=True, check=True).stdout

RECORD_RE = re.compile(r'^plumbline/(DECISIONS\.md|DECISIONS-index\.md|STATUS-history\.md|research/|handoff/contracts/|handoff/briefs/|handoff/judge-brief-299V4f\.md)')
BEFORE_RE = re.compile(r'^plumbline/demos/[^/]+-before\.txt$')
FORMAT_FILE_RE = re.compile(r'^plumbline/(crates/world/tests/call211m_item_before\.json|crates/world/tests/data/call227m_before\.json|crates/world/tests/data/job-with-connections-before-round-3\.json|demos/words5a/before-329\.json)$')

# The format words (call 246 point 2), each as a regex.
FORMAT = [
    ("BIM file property set Plumbline_Values", re.compile(r'Plumbline_Values')),
    ("BIM file property set Plumbline_Roof", re.compile(r'Plumbline_Roof')),
    ("BIM file FILE_NAME words", re.compile(r"'plumbline','plumbline'")),
    ("PDF Producer", re.compile(r'text_string\("plumbline"\)')),
    ("job header id plumbline/<name>", re.compile(r'format!\("plumbline/\{\}"|"id": "plumbline/')),
    ("job header author", re.compile(r'Job::new\(\s*(?:"(?:[^"\\]|\\.)*"|[^,"]+)\s*,\s*"plumbline( sample)?"|"author": "plumbline( sample)?"')),
]

files = [f for f in git("grep", "-Iil", "plumbline").split("\n") if f]
rows = []
fmt_lines = []
for f in files:
    text = open(f, encoding="utf-8", errors="replace").read()
    n = len(re.findall(r'(?i)plumbline', text))
    if RECORD_RE.match(f): cls = "record"
    elif BEFORE_RE.match(f): cls = "record (a demonstration's copy of what the program said before a mend)"
    elif FORMAT_FILE_RE.match(f): cls = "format (a saved job kept as a test's input)"
    elif f == "plumbline/handoff/contracts/contract-395N.md": cls = "record"
    else: cls = "change"
    for i, line in enumerate(text.split("\n"), 1):
        for what, rx in FORMAT:
            if rx.search(line):
                fmt_lines.append(f"{f}:{i}\t{what}\t{'(record: left whole)' if cls.startswith('record') else ''}\t{line.strip()[:150]}")
    rows.append((cls, f, n))

with open(os.path.join(out, "files.tsv"), "w") as o:
    o.write("class\tfile\toccurrences\n")
    for r in sorted(rows):
        o.write(f"{r[0]}\t{r[1]}\t{r[2]}\n")
with open(os.path.join(out, "format.txt"), "w") as o:
    o.write("\n".join(fmt_lines) + "\n")
c = Counter(r[0].split(" ")[0] for r in rows)
print("files by class:", dict(c), "total", len(rows))
print("format places:", len(fmt_lines), "of which in records:", sum('(record' in l for l in fmt_lines))

# Sentences that name a command: in source, tests and demonstrations (not records).
CMD = re.compile(r'plumbline(-app)?(:| [a-z<`\-"\\]|`|\))')
sent = []
for f in files:
    if RECORD_RE.match(f) or f.startswith("plumbline/handoff/contracts/"): continue
    if not re.match(r'^plumbline/(crates|demos|tools)/', f): continue
    if f.endswith((".md",)) and not f.startswith("plumbline/demos/"): continue
    for i, line in enumerate(open(f, encoding="utf-8", errors="replace").read().split("\n"), 1):
        s = line.strip()
        if f.endswith(".rs") and (s.startswith("//")): continue
        if f.endswith((".sh", ".py", ".inc")) and s.startswith("#"): continue
        if CMD.search(line):
            if re.search(r'cargo (build|run|test)[^"]*-p plumbline', line) and not re.search(r'"[^"]*plumbline [a-z]', line):
                continue
            sent.append(f"{f}:{i}\t{s[:170]}")
with open(os.path.join(out, "sentences.txt"), "w") as o:
    o.write("\n".join(sent) + "\n")
print("lines naming a command (source, tests, demonstrations):", len(sent))

# roofnerd
rr = []
for f in [f for f in git("grep", "-Iil", "roofnerd").split("\n") if f]:
    cls = "record" if RECORD_RE.match(f) or f.startswith("plumbline/handoff/contracts/") else "live"
    rr.append((cls, f))
with open(os.path.join(out, "roofnerd.tsv"), "w") as o:
    for r in sorted(rr): o.write(f"{r[0]}\t{r[1]}\n")
print("roofnerd files:", Counter(r[0] for r in rr))
