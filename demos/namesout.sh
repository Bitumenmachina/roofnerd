#!/usr/bin/env bash
# What is written out is in the names on the screen (DECISIONS.md call 464 part D; the house and every figure are in
# demos/namesout.md, written before it was built). A small made-up house from an empty job, at the command line.
# Run from the root:  demos/namesout.sh      BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
A=(--status Assumed --source made-up)
J="$T/small.json"
first() { grep -oE '[a-z]+-[0-9]{4}' <<<"$1" | sed -n 1p; }
quiet() { "$@" >/dev/null || { echo "FAIL: ${*:2:2} was refused"; exit 1; }; }

quiet "$P" new "$J" "A made-up small house (not a real job)"
quiet "$P" import assemblies "$J" starter
LEVEL="$(first "$("$P" level "$J" "Main floor" --elevation "0 ft" --height "8 ft" "${A[@]}")")"
WT="$(first "$("$P" type "$J" wall "Outside, 6 in" --thickness "6 in" "${A[@]}")")"
quiet "$P" set "$J" "Outside, 6 in" priced_as "Exterior wall, 2x6, lap siding"
WALLS=($("$P" wall "$J" "$LEVEL" "$WT" --points "0,0 24,0 24,16 0,16" --closed --height "8 ft" "${A[@]}" | sed -n 1p | grep -oE 'wall-[0-9]{4}'))
FT="$(first "$("$P" type "$J" floor "Slab" --thickness "4 in" "${A[@]}")")"
FLOOR="$(first "$("$P" floor "$J" "$LEVEL" "$FT" --walls "${A[@]}")")"
WA="$(first "$("$P" type "$J" window "Window A" --width "3 ft" --height "4 ft" "${A[@]}")")"
WB="$(first "$("$P" type "$J" window "Window B" --width "6 ft" --height "4 ft" "${A[@]}")")"
DA="$(first "$("$P" type "$J" door "Door A" --width "3 ft" --height "6 ft 8 in" "${A[@]}")")"
quiet "$P" set "$J" "Window A" priced_as "Window"
quiet "$P" set "$J" "Window B" priced_as "Window"
quiet "$P" set "$J" "Door A" priced_as "Entry door"
quiet "$P" window "$J" "${WALLS[0]}" "$WA" --offset "8 ft" --sill "3 ft" "${A[@]}"
quiet "$P" window "$J" "${WALLS[1]}" "$WB" --offset "8 ft" --sill "3 ft" "${A[@]}"
quiet "$P" window "$J" "${WALLS[2]}" "$WA" --offset "8 ft" --sill "3 ft" "${A[@]}"
quiet "$P" door "$J" "${WALLS[0]}" "$DA" --offset "18 ft" --sill "0 ft" "${A[@]}"
ROOF="$("$P" roof "$J" "Main roof" --points "-1,-1 25,-1 25,17 -1,17" --pitch 6:12 --eave-height "8 ft" "${A[@]}" | grep -oE 'roof-[0-9]{4}' | sed -n 1p)"
quiet "$P" room "$J" "$LEVEL" "Living" --at "6,8" "${A[@]}"
quiet "$P" apply "$J" rooms "Room, hardwood floor" --source made-up
quiet "$P" apply "$J" floors "Slab on grade, 4 in" --source made-up
quiet "$P" apply "$J" roofs "Asphalt shingle roof, whole roof" --source made-up
quiet "$P" line "$J" "$ROOF" "Re-flash the valleys" "valley_length" --cost-type subcontract
echo "drawn: ${WALLS[*]}, $ROOF"

for what in estimate supplier subcontractor pm vif field-sheet; do
  for as in csv xlsx; do quiet "$P" export "$what" "$J" "$T/$what.$as"; done
done

python3 -I - "$P" "$T" "${WALLS[0]}" "$FLOOR" <<'PY'
import csv, re, shutil, subprocess, sys
import openpyxl
P, T, WALL, FLOOR = sys.argv[1:5]
INSIDE = re.compile(r"\b[a-z]+-\d{4,}\b")
fails = 0
def check(name, ok, said):
    global fails
    fails += not ok
    print(("PASS " if ok else "FAIL ") + name + ": " + str(said)[:420])
def rows(path):
    return list(csv.reader(open(path)))
def tabs(path):
    book = openpyxl.load_workbook(path)
    return {w.title: [["" if c is None else str(c) for c in r] for r in w.iter_rows(values_only=True)] for w in book.worksheets}
def under(table, head):
    at = next(i for i, r in enumerate(table) if r and r[0] == head)
    out = []
    for r in table[at + 1:]:
        if not any(r):
            break
        out.append(dict(zip(table[at], r)))
    return out
def run(*a):
    r = subprocess.run([P, *a], capture_output=True, text=True)
    return r.returncode, r.stdout + r.stderr

KINDS = ["estimate", "supplier", "subcontractor", "pm", "vif", "field-sheet"]
found = {}
for k in KINDS:
    for name, table in [(k + ".csv", rows(f"{T}/{k}.csv"))] + [(f"{k}.xlsx {t}", r) for t, r in tabs(f"{T}/{k}.xlsx").items()]:
        hits = [c for r in table for c in r if INSIDE.search(c)]
        if hits:
            found[name] = (len(hits), hits[0][:60])
check("n1", not found, f"cells with an inside name, by sheet: {found or 'none'} (by hand none in 12 files)")

book = tabs(f"{T}/estimate.xlsx")
on = {f'{r["Element"]}: "{r["Line"]}"' for r in under(book["Estimate"], "Element")}
at = next(i for i, r in enumerate(book["Recap"]) if r[0].startswith("Left out of the job cost"))
said = int(re.search(r"(\d+) lines", book["Recap"][at][0]).group(1))
left = [r[0] for r in book["Recap"][at + 1:] if r[0]]
lost = [x for x in left if x not in on]
check("n2", len(left) == said and not lost, f"the Recap says {said} left out and names {len(left)}; not on the Estimate tab: {len(lost)} {lost[:1]}")

field = under(rows(f"{T}/vif.csv"), "Done")
heads = rows(f"{T}/vif.csv")[0]
drawn = {r["Item"]: r.get("As drawn", "") for r in field if r["Done"] == "[  ]"}  # a finding asks for nothing, and the foot is no row
want = {"wall 1": "height 8 ft; type Outside, 6 in; wall line 24' 0\" long", "Door A": "width 3 ft; height 6' 8\""}
ok = heads[-2:] == ["As drawn", "As found"] and all(drawn.get(k) == v for k, v in want.items())
ok = ok and "wall line 16' 0\" long" in drawn["wall 2"] and "type Window A, 3' 0\" × 4' 0\"" in drawn["window 1"] and "type Window B, 6' 0\" × 4' 0\"" in drawn["window 2"] and drawn["floor 1"] == "type Slab"
ok = ok and all(drawn.values())
check("n3", ok, f"headings end {heads[-2:]}; wall 1: {drawn['wall 1']!r}; window 2: {drawn['window 2']!r}; Door A: {drawn['Door A']!r}; floor 1: {drawn['floor 1']!r}; blank: {[k for k, v in drawn.items() if not v][:3]}")

sheet = rows(f"{T}/supplier.csv")
quote = under(sheet, "What to quote")
notes = [r["Note"] for r in quote]
board = next(r["Note"] for r in quote if r["What to quote"] == "Drywall")
listed = [n for n in notes if re.search(r"wall \d+[^;]*, wall \d+", n)]
check("n4", "counts on" not in " ".join(notes) and "waste" in board and not listed and max(map(len, notes)) < 200, f"Drywall: {board!r}; notes that list walls: {len(listed)}; the longest: {max(map(len, notes))} characters")

nothing = [r["What to quote"] for r in quote if r["Quantity"] in ("0", "0.0")]
tail = [c for r in sheet for c in r if c.startswith("Not in this list")]
boot = next((r["Quantity"] for r in quote if r["What to quote"] == "Pipe boot"), "not on it")
check("n5a", not nothing and any("Valley flashing" in t and "Headwall flashing" in t for t in tail) and boot == "no quantity", f"rows of nothing: {nothing}; under it: {tail}; Pipe boot: {boot}")
bid = rows(f"{T}/subcontractor.csv")
asked = under(bid, "Ref")
tail = [c for r in bid for c in r if c.startswith("There is no")]
check("n5b", not [r for r in asked if r["Quantity"] == "0"] and any("Re-flash the valleys" in t for t in tail) and any(r["Scope"] == "Excavation and grading" for r in asked), f"the bid request: {[(r['Scope'], r['Quantity']) for r in asked]}; under it: {tail}")

def of(name):
    return [(r["Quantity"], r["Note"].split(";")[0], r["How sure"]) for r in quote if r["What to quote"] == name]
check("n6", sorted(of("Window unit")) == [("1", "6'-0\" x 4'-0\", Window B", "Assumed"), ("2", "3'-0\" x 4'-0\", Window A", "Assumed")] and of("Entry door, prehung") == [("1", "3'-0\" x 6'-8\", hand not said", "Assumed")] and of("Door hardware") == [("1", "door 1: hand not said", "Assumed")], f"Window unit {of('Window unit')}; Entry door {of('Entry door, prehung')}; Door hardware {of('Door hardware')}")

def back(name, prices, *how):
    job, sent = f"{T}/{name}.json", f"{T}/{name}.csv"
    shutil.copy(f"{T}/small.json", job)
    table = [list(r) for r in sheet]
    for r in table:
        if r and r[0] == "Window unit":
            r += [""] * (6 - len(r))
            r[5] = prices.get(r[4].split(";")[0], "")
    csv.writer(open(sent, "w", newline="")).writerows(table)
    code, out = run("import", "prices", job, sent, "--status", "Assumed", "--source", "made-up quote", *how)
    run("export", "estimate", job, f"{T}/{name}-est.csv")
    amounts = {r["Element"]: r["Amount"] for r in under(rows(f"{T}/{name}-est.csv"), "Element") if r["Line"] == "Window unit"}
    return code, amounts, round(sum(float(x or 0) for x in amounts.values()), 2), out
SMALL, LARGE = "3'-0\" x 4'-0\", Window A", "6'-0\" x 4'-0\", Window B"
for name, prices, how, want in [("n7a", {SMALL: "410", LARGE: "760"}, [], (1580.00, "760.00")), ("n7b", {SMALL: "400", LARGE: "400"}, [], (1200.00, "400.00")), ("n7c", {SMALL: "410"}, [], (820.00, "")), ("n7d", {SMALL: "410", LARGE: "760"}, ["--supplier", "North Yard", "--add"], (1580.00, "760.00"))]:
    code, amounts, total, out = back(name, prices, *how)
    ok = code == 0 and (total, amounts.get("window 2")) == want and "added, bought by" not in out
    check(name, ok, f"{prices} {how}: exit {code}; {amounts}, {total:.2f} in all (by hand {want[0]:.2f}, window 2 {want[1] or 'no price'}); {[l.strip() for l in out.splitlines() if 'Window unit' in l][:2]}")

number = str(int(WALL.split("-")[1]))
def filled(name, kind, column, reference, cell, value, verb):
    job, sent = f"{T}/{name}.json", f"{T}/{name}.csv"
    shutil.copy(f"{T}/small.json", job)
    table = [list(r) for r in rows(f"{T}/{kind}.csv")]
    head = next(i for i, r in enumerate(table) if column in r)
    c, v = table[head].index(column), table[head].index(cell)
    hit = 0
    for r in table[head + 1:]:
        if len(r) > c and r[c] in reference:
            r[c], r[v], hit = reference[0], value, hit + 1
            if "Measured by" in table[head]:  # a row that names no one is not taken (call 567)
                r[table[head].index("Measured by")] = "JM"
    csv.writer(open(sent, "w", newline="")).writerows(table)
    code, out = run("import", verb, job, sent, *(["--from", "Dirt Co."] if verb == "bid" else []))
    return hit, code, job, out
field_refs = [f"{number} height", f"{WALL} height"]
for name, refs in [("n8a", field_refs), ("n8b", field_refs[::-1])]:
    hit, code, job, out = filled(name, "field-sheet", "Reference", refs, "As found", "8' 1\"", "field-sheet")
    known = [l.strip() for l in run("show", job, WALL)[1].splitlines() if re.search(r"\bheight\s+8' 1\"", l)]
    written = any(r[-1:] == [f"{number} height"] for r in rows(f"{T}/field-sheet.csv"))
    check(name, written and hit == 1 and code == 0 and bool(known), f"written as {number} height: {written}; back as {refs[0]!r}: exit {code}; wall 1 {known[:1]}; {out.splitlines()[:1]}")
ref = next(r["Ref"] for r in asked if r["Scope"] == "Excavation and grading")
# Contract 501F: written as No. 121: Excavation and grading; the two older ways of writing it are still read.
floor = int(FLOOR.split("-")[1])
bid_refs = [f"No. {floor}: Excavation and grading", f'{floor} "Excavation and grading"', f'{FLOOR} "Excavation and grading"']
for name, refs in [("n8c", bid_refs), ("n8d", bid_refs[::-1]), ("n8e", [bid_refs[1], bid_refs[0], bid_refs[2]])]:
    hit, code, job, out = filled(name, "subcontractor", "Ref", refs, "Amount", "900", "bid")
    listed = run("bids", job)[1]
    check(name, ref == bid_refs[0] and hit == 1 and code == 0 and "$900.00" in listed, f"written as {ref}; back as {refs[0]}: exit {code}; {[l.strip() for l in listed.splitlines() if '$900.00' in l][:1]}")
print()
print("namesout: every point passes" if not fails else f"namesout: {fails} FAILED")
sys.exit(1 if fails else 0)
PY
