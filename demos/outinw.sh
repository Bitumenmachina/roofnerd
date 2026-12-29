#!/usr/bin/env bash
# Out of the window and into it: everything the command line has (contract 498X, call 498; demos/outinw.md, which is the standard).
# Four sessions: a (every row of Export, from the made-up whole house), b (every table alone into an empty job, the estimate, Any file),
# c (the whole database into another empty job) and d (a copy of the house takes its field sheet, a bid, markups and the plumber's copy).
# Then each file is set against the one the command line writes from the same job, and each job against the one the command
# line's verbs leave. Nothing is typed: every file and every choice is a click on a list.
# Run from the root through tools/window-run.sh:  [BUILDOS_BIN=<folder>] demos/outinw.sh [pictures]
# OUTINW_ONLY="a c" runs those sessions alone, for whoever is mending one; it then never says PASS for the whole.
set -euo pipefail
cd "$(dirname "$0")/.."
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/outin}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
export BUILDOS_ME="$T/me.txt"
ONLY="${OUTINW_ONLY:-a b c d}"
red=0
line() { if [ "$2" = yes ]; then echo "LINE $1 PASS: $3"; else echo "LINE $1 FAIL: $3"; red=$((red + 1)); fi; }
sum() { sha256sum "$1" | cut -c1-16; }

# The house: the made-up whole house with its assemblies and prices, the sample catalog with where its items connect, one crew
# rate and one mounting height of its own, so that every table has something to carry.
mkdir -p "$T/a" "$T/b" "$T/c" "$T/d" "$T/cli"
H="$T/a/house.json"
{ "$P" sixteen "$H" --assembled; "$P" import items "$H" starter; "$P" import connections "$H" starter
  "$P" crew "$H" 6 62 --status Assumed --source "made-up rate"; } > "$T/made.txt" 2>&1 || { cat "$T/made.txt"; exit 1; }
"$P" export database "$H" "$T/hung" >/dev/null
sed -i 's/^switch,top 4 ft up,/switch,top 3 ft 10 in up,/' "$T/hung/mounting heights.csv"
grep -q '^switch,top 3 ft 10 in up' "$T/hung/mounting heights.csv" || { echo "FAIL: the mounting heights have no switch at 4 ft to change"; exit 1; }
"$P" import database "$H" "$T/hung" >/dev/null
BEFORE="$(sum "$H")"

cat > "$T/kit.sh" <<'KIT'
win() { xdotool search --name 'BuildOS: model' | head -1; }
press() { xdotool windowraise "$(win)"; drawn_for 2 1; on "$1"; }
lines() { if [ -f "$BUILDOS_MAP.said" ]; then wc -l < "$BUILDOS_MAP.said"; else echo 0; fi; }
# Until something more has been said than the count given: a file is written, or a job read, before the next row is pressed.
wait_said() { local n=0; while [ "$n" -lt 60 ] && [ "$(lines)" -le "$1" ]; do sleep 1; n=$((n + 1)); done; drawn_for 3 2; }
# A row, then each pick it asks; done when the last is answered and said.
row_then() { local b; for w in "$@"; do b="$(lines)"; press "$w"; case "$w" in Import:*|Export:*) ;; *) wait_said "$b";; esac; done; echo "DID: $*"; }
keep_map() { sleep 1; cp "$BUILDOS_MAP" "$OUT/m-$1.txt"; }
KIT

cat > "$T/steps-a.sh" <<'STEPS'
open_window "$JOB"; park
press "Export"; drawn_for 4 3; park; keep_map export; shot              # 01 Export as it opens
press "Export: Database"; drawn_for 4 3; park; keep_map export-database; shot  # 02 with Database open
esc
row_then "Proposal (PDF)"
row_then "Estimate (Excel)"; row_then "Supplier report"; row_then "Subcontractor report"; row_then "IFC"
row_then "Estimate (CSV)"; row_then "PM report"
press "Job page"; drawn_for 4 3; park; shot                             # 03 who the page is for
row_then "Pick Homeowner"
row_then "Job page" "Pick Architect"; row_then "Job page" "Pick Supplier"; row_then "Job page" "Pick Project manager"
row_then "Job page" "Pick Subcontractor" "Pick Division 9, Finishes"
row_then "Plan set (PDF)" "Pick first floor"; row_then "CAD drawing (DXF)" "Pick first floor"
row_then "3D file"; row_then "Clash list"; row_then "Job copy" "Pick Architect"
row_then "VIF list"; row_then "Field sheet (Excel)"
row_then "Bid request"  "Pick Division 9, Finishes"
shot                                                                    # 04 a file written, said over the model
row_then "Database (Excel)"; row_then "Catalog (CSV)"; row_then "Assemblies (CSV)"; row_then "Price list (CSV)"; row_then "Shapes (CSV)"
row_then "Connections (CSV)"; row_then "Cabinet codes (CSV)"; row_then "Crew rates (CSV)"; row_then "Mounting heights (CSV)"
close_window
STEPS

cat > "$T/steps-b.sh" <<'STEPS'
open_window "$JOB"; park
press "Import"; drawn_for 4 3; park; keep_map import; shot              # 01 Import as it opens
press "Import: Database"; drawn_for 4 3; park; keep_map import-database; shot  # 02 with Database open
esc
row_then "Shapes" "File house shapes.csv"; row_then "Catalog" "File house catalog.csv"
row_then "Connections" "File house connections.csv"; row_then "Cabinet codes" "File house cabinet codes.csv"
row_then "Assemblies" "File house assemblies.csv"; row_then "Price list" "File house price list.csv"
row_then "Crew rates" "File house crew rates.csv"
shot                                                                    # 03 a table brought in, said over the model
row_then "Mounting heights" "File house mounting heights.csv"
press "Save"; drawn_for 4 4; cp "$JOB" "$T/b-tables.json"
row_then "Estimate" "File house estimate.csv"
press "Save"; drawn_for 4 4; cp "$JOB" "$T/b-prior.json"
row_then "Any file" "File house catalog.csv"
row_then "Any file" "File spec.pdf"; drawn_for 4 3; park; keep_map asks; shot   # 04 a file that can be two things: asked
esc
row_then "Sample database"
close_window
STEPS

cat > "$T/steps-c.sh" <<'STEPS'
open_window "$JOB"; park
row_then "Database" "File house database.xlsx"
press "Save"; drawn_for 4 4; cp "$JOB" "$T/c-database.json"
row_then "Product model" "File range-hood.obj" "Pick Equipment"; drawn_for 4 3; park; keep_map unit; shot  # 01 its unit, which the file does not have
row_then "Pick Centimeters"
press "Save"; drawn_for 4 4
close_window
STEPS

cat > "$T/steps-d.sh" <<'STEPS'
open_window "$JOB"; park
row_then "Field sheet" "File filled field sheet.xlsx"
row_then "Bid" "File filled bid.xlsx"; drawn_for 4 3; park; keep_map from; shot  # 01 whose bid it is
row_then "Pick Bay Interiors"
row_then "Markups" "File marked-plan.pdf"
press "Save"; drawn_for 4 4; cp "$JOB" "$T/d-before.json"
row_then "Job copy back" "File plumber.json"; drawn_for 4 3; park; keep_map copy; shot   # 02 what the copy changed
row_then "Pick Take all"
park; shot                                                              # 03 taken, and what the job cost came to
press "Save"; drawn_for 4 4
close_window
STEPS

session() {   # $1 the session, $2 its job
  case " $ONLY " in *" $1 "*) ;; *) return 0;; esac
  rm -f "$T/map.txt" "$T/map.txt.said" "$T/missing.txt"
  cat > "$T/session-$1.sh" <<WRAP
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT/$1" ICD="$ICD" JOB="$2" BUILDOS_SETTINGS="$T/settings-$1.txt" BUILDOS_ME="$T/me.txt"
mkdir -p "\$OUT"; rm -f "\$OUT"/*.png "\$OUT"/m-*.txt "\$OUT"/said.txt
. "$PWD/demos/window.sh"
. "$T/kit.sh"
bash -n "$T/steps-$1.sh" || exit 3
. "$T/steps-$1.sh"
touch "$T/end-$1"
WRAP
  chmod +x "$T/session-$1.sh"
  echo "---- session $1"
  timeout 3600 xvfb-run -a -s "-screen 0 2560x1440x24" "$T/session-$1.sh" || true
  cp "$T/map.txt.said" "$OUT/$1/said.txt" 2>/dev/null || true
  if [ -s "$T/missing.txt" ]; then echo "MISSING ($1): $(head -3 "$T/missing.txt")"; fi
  if grep -q panicked "$T/app.log" 2>/dev/null; then echo "PANIC ($1):"; grep -A3 panicked "$T/app.log" | head; fi
  line "$1-end" "$([ -e "$T/end-$1" ] && echo yes || echo no)" "session $1 reached its end"
}
ran() { case " $ONLY " in *" $1 "*) return 0;; *) return 1;; esac; }

# ---------------------------------------------------------------- 1. out
session a "$H"
C="$T/cli"
cli() { "$P" "$@" >> "$T/cli.txt" 2>&1 || echo "the command line refused: $*"; }
J="$C/house.json"; cp "$H" "$J"
F() { echo "$C/house$1"; }
cli export estimate "$J" "$(F ' estimate.xlsx')"; cli export estimate "$J" "$(F ' estimate.csv')"
cli export supplier "$J" "$(F ' supplier.xlsx')"; cli export subcontractor "$J" "$(F ' subcontractor.xlsx')"; cli export pm "$J" "$(F ' pm.xlsx')"
cli export vif "$J" "$(F ' vif.xlsx')"; cli export field-sheet "$J" "$(F ' field sheet.xlsx')"
cli export owner "$J" "$(F ' proposal.pdf')"
cli export page "$J" "$(F ' page for the homeowner.html')" --for owner; cli export page "$J" "$(F ' page for the architect.html')" --for architect
cli export page "$J" "$(F ' page for the supplier.html')" --for supplier; cli export page "$J" "$(F ' page for the project manager.html')" --for pm
cli export page "$J" "$(F ' page for the subcontractor, Division 9, Finishes.html')" --for subcontractor --division 9
cli plan-set "$J" "first floor" "$(F ' plan set, first floor.pdf')"; cli export dxf "$J" "$(F ' first floor.dxf')" --level "first floor"
cli export gltf "$J" "$(F .glb)"; cli export ifc "$J" "$(F .ifc)"; cli export bcf "$J" "$(F ' clashes.bcfzip')"
cli copy "$J" "$(F ' for Architect.json')" --for Architect
cli export subcontractor "$J" "$(F ' bid request, Division 9, Finishes.xlsx')" --division 9
cli export database "$J" "$(F ' database.xlsx')"; cli export items "$J" "$(F ' catalog.csv')"; cli export assemblies "$J" "$(F ' assemblies.csv')"
cli export prices "$J" "$(F ' price list.csv')"; cli export shapes "$J" "$(F ' shapes.csv')"; cli export connections "$J" "$(F ' connections.csv')"
cli export cabinet-rules "$J" "$(F ' cabinet codes.csv')"; cli export crew-rates "$J" "$(F ' crew rates.csv')"
cli export mounting-heights "$J" "$(F ' mounting heights.csv')" || true

if ran a; then
  # Each file of the command line's beside the window's of the same name (the window has called some by another ending since before: those are found by what is in them).
  python3 -I - "$T/a" "$C" <<'PY' | tee "$T/x.txt"
import os, re, sys, zipfile
win, cli = sys.argv[1:]
def dated(b):  # a day with a time of day, as the IFC head, a copy, the issue list and the head of a workbook have it
    return re.sub(rb"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ?", b"DAY", b)
def read(p):
    if p.endswith((".bcfzip", ".xlsx")):
        z = zipfile.ZipFile(p); return b"\0".join(n.encode() + b"\0" + dated(z.read(n)) for n in sorted(z.namelist()))
    return open(p, "rb").read()
theirs = sorted(f for f in os.listdir(cli) if f != "house.json")
ours = sorted(f for f in os.listdir(win) if f != "house.json")
left = [f for f in ours if f not in theirs]
same, stamped, bad = [], [], []
for f in theirs:
    b = read(os.path.join(cli, f))
    at = f if f in ours else next((o for o in left if o.rsplit(".", 1)[1] == f.rsplit(".", 1)[1] and read(os.path.join(win, o)) == b), None)
    if at is None: bad.append(f + " (no such file, or not the same)"); continue
    if at in left: left.remove(at)
    a = read(os.path.join(win, at))
    if a == b: (stamped if f.endswith((".bcfzip", ".xlsx")) else same).append(f)
    elif f.endswith((".ifc", ".json")) and dated(a) == dated(b): stamped.append(f)
    else: bad.append(f)
print(f"files {len(ours)} of {len(theirs)}")
print("same by cmp:", len(same)); print("same but for the date and time:", ", ".join(stamped))
print("bad:", "; ".join(bad) or "none"); print("written and not the command line's:", ", ".join(left) or "none")
PY
  line x1 "$(grep -q '^files 29 of 29$' "$T/x.txt" && echo yes || echo no)" "every row wrote its file (25 rows; Job page five times): $(head -1 "$T/x.txt")"
  line x2 "$(grep -q '^bad: none$' "$T/x.txt" && grep -q "^written and not the command line's: none$" "$T/x.txt" && echo yes || echo no)" "each is the command line's own: $(sed -n 2,3p "$T/x.txt" | tr '\n' ' ')"
  line x3 "$([ "$(sum "$H")" = "$BEFORE" ] && echo yes || echo no)" "the job is as it was"
fi

# ---------------------------------------------------------------- 2. in, on an empty job
if ran b || ran c; then
  # The files the command line wrote, which x2 holds to be the window's own.
  for f in "$C"/house*.csv "$C/house database.xlsx"; do [ -e "$f" ] && cp "$f" "$T/b/" && cp "$f" "$T/c/"; done
fi
cp demos/marks/no-bedroom.pdf "$T/b/spec.pdf"   # any PDF can be a plan or a maker's sheet
cp demos/maker-shape/range-hood.obj "$T/c/"
session b "$T/b/empty.json"
session c "$T/c/empty.json"
table_sums() { rm -rf "$T/tables"; "$P" export database "$1" "$T/tables" >/dev/null 2>&1 && "$P" export crew-rates "$1" "$T/tables/crew rates.csv" >/dev/null 2>&1; (cd "$T/tables" 2>/dev/null && sha256sum *.csv | awk '{h=substr($1,1,16); $1=""; print h $0}') || echo "no tables"; }
if ran b; then
  K="$T/cli-tables.json"; "$P" new "$K" "Empty" >/dev/null
  for k in shapes:shapes items:catalog connections:connections cabinet-rules:"cabinet codes" assemblies:assemblies "prices:price list" crew-rates:"crew rates" mounting-heights:"mounting heights"; do
    w="${k%%:*}"; add=(); [ "$w" = prices ] && add=(--add); "$P" import "$w" "$K" "$C/house ${k#*:}.csv" "${add[@]}" >> "$T/cli.txt" 2>&1 || true
  done
  if [ -s "$T/b-tables.json" ]; then
    a="$(table_sums "$T/b-tables.json")"; b="$(table_sums "$K")"
    line i1 "$([ "$a" = "$b" ] && "$P" check "$T/b-tables.json" >/dev/null 2>&1 && echo yes || echo no)" "the eight tables, one at a time: $(tr '\n' ';' <<<"$a")"
    [ "$a" = "$b" ] || diff <(echo "$a") <(echo "$b") || true
  else line i1 no "no job was saved with the tables in it"; fi
  if [ -s "$T/b-prior.json" ]; then
    "$P" import prior "$K" "$C/house estimate.csv" --name "house estimate" --status Assumed --source "house estimate.csv, brought in on screen" >/dev/null 2>&1 || true
    a="$("$P" compare "$T/b-prior.json" | sha256sum | cut -c1-16)"; b="$("$P" compare "$K" | sha256sum | cut -c1-16)"
    line i3 "$([ "$a" = "$b" ] && echo yes || echo no)" "the estimate brought in, set against the job as the command line's: $a, $b"
  else line i3 no "no job was saved with the estimate in it"; fi
  asked="$(awk -F'\t' '$1=="model" && $2 ~ /^Pick / {print $4 "\t" $2}' "$OUT/b/m-asks.txt" 2>/dev/null | sort -n | cut -f2 | tr '\n' ',' || true)"
  line i4 "$([ "$asked" = "Pick A plan, with 5 measured marks,Pick A maker's sheet," ] && [ "$("$P" kind "$T/b/spec.pdf")" = "$T/b/spec.pdf: a plan, with 5 measured marks, or a maker's sheet" ] && [ "$(grep -c '^Imported the catalog' "$OUT/b/said.txt")" -ge 2 ] && echo yes || echo no)" "Any file: the catalog came in unasked; a PDF asks: $asked"
fi
if ran c; then
  if [ -s "$T/c-database.json" ]; then
    a="$(table_sums "$T/c-database.json")"; b="$(table_sums "$H")"
    line i2 "$([ "$a" = "$b" ] && "$P" check "$T/c-database.json" >/dev/null 2>&1 && echo yes || echo no)" "the whole database, table by table, is the house's own: $(tr '\n' ';' <<<"$a")"
    [ "$a" = "$b" ] || diff <(echo "$a") <(echo "$b") || true
    K="$T/cli-hood.json"; cp "$T/c-database.json" "$K"
    "$P" import maker-model "$K" "$T/c/range-hood.obj" --as equipment --unit cm >> "$T/cli.txt" 2>&1 || true
    a="$(sum "$T/c/empty.json")"; b="$(sum "$K")"
    asked="$(awk -F'\t' '$1=="model" && $2 ~ /^Pick / {print $4 "\t" $2}' "$OUT/c/m-unit.txt" 2>/dev/null | sort -n | cut -f2 | tr '\n' ',' || true)"
    line i5 "$([ "$a" = "$b" ] && [ "$b" != "$(sum "$T/c-database.json")" ] && [ "$asked" = "Pick Inches,Pick Feet,Pick Millimeters,Pick Centimeters,Pick Meters,Pick Not known," ] && echo yes || echo no)" "a maker's model with no unit: asked $asked and the job is the command line's: $a, $b"
  else line i2 no "no job was saved with the database in it"; line i5 no "no job was saved with a maker's model in it"; fi
fi

# ---------------------------------------------------------------- 3. back into the house
if ran d; then
  D="$T/d/house.json"; cp "$H" "$D"; cp demos/marks/marked-plan.pdf "$T/d/"
  python3 - "$C/house field sheet.xlsx" "$T/d/filled field sheet.xlsx" "$C/house bid request, Division 9, Finishes.xlsx" "$T/d/filled bid.xlsx" <<'PY'
import openpyxl, sys
sheet, sheet_out, bid, bid_out = sys.argv[1:]
wb = openpyxl.load_workbook(sheet); ws = wb.active
head = [c.value for c in ws[1]]; row = 2
ws.cell(row, head.index("As found") + 1).value = "same"
ws.cell(row, head.index("Measured by") + 1).value = "A. Ruiz"
ws.cell(row, head.index("On") + 1).value = "2026-12-20"
wb.save(sheet_out)
wb = openpyxl.load_workbook(bid); ws = wb.active
for r in ws.iter_rows():
    if r[0].value == "Total": ws.cell(r[0].row, 2).value = 21500
    if r[0].value == "Bid by": ws.cell(r[0].row, 2).value = "Bay Interiors"
wb.save(bid_out)
PY
  "$P" copy "$H" "$T/d/plumber.json" --for "Reyes Plumbing" >/dev/null
  PIPE="$("$P" show "$H" | sed -n 's/^ *\(pipe-[0-9]*\) .*/\1/p' | head -1)"
  "$P" line "$T/d/plumber.json" "$PIPE" "Pipe hangers" 4 --status Known --source "made-up count" --cost-type subcontract --division 15 >/dev/null
  "$P" set "$T/d/plumber.json" "$PIPE" unit_cost 12.50 --line "Pipe hangers" --status Known --source "made-up price" >/dev/null
  session d "$D"
  K="$T/d/theirs.json"; cp "$H" "$K"
  # What each said, as the command line leaves the job: the same sources, the same names.
  "$P" import field-sheet "$K" "$T/d/filled field sheet.xlsx" >> "$T/cli.txt" 2>&1
  "$P" import bid "$K" "$T/d/filled bid.xlsx" --from "Bay Interiors" >> "$T/cli.txt" 2>&1
  "$P" import marks "$K" "$T/d/marked-plan.pdf" >> "$T/cli.txt" 2>&1
  undated() { sed -E 's/[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9:]{8}/DAY/g' "$1" | sha256sum | cut -c1-16; }
  if [ -s "$T/d-before.json" ]; then
    a="$(undated "$T/d-before.json")"; b="$(undated "$K")"
    line b1 "$([ "$a" = "$b" ] && echo yes || echo no)" "the field sheet, the bid and the markups leave the job the command line's: $a, $b"
    [ "$a" = "$b" ] || diff "$T/d-before.json" "$K" | head -20 || true
  else line b1 no "no job was saved with them in it"; fi
  "$P" take "$K" "$T/d/plumber.json" --all > "$T/took.txt" 2>&1 || true
  cost() { "$P" estimate "$1" | awk '/^  Job cost/ {print $3}'; }
  listed="$(awk -F'\t' '$1=="model" {print $2}' "$OUT/d/m-copy.txt" 2>/dev/null | grep '^Pick ' | tr '\n' ';' || true)"
  line b2 "$([ "$(undated "$D")" = "$(undated "$K")" ] && grep -q 'Pick Take all' <<<"$listed" && grep -qi 'hangers' <<<"$listed" && [ "$(cost "$D")" != "$(cost "$T/d-before.json" 2>/dev/null)" ] && echo yes || echo no)" "the plumber's copy: $listed job cost $(cost "$T/d-before.json" 2>/dev/null || true) to $(cost "$D"), the command line's $(cost "$K")"
fi

# Nothing the window said names a flag, a command, a folder of the machine or an ending of a file.
if cat "$OUT"/*/said.txt > "$T/said-all.txt" 2>/dev/null; then
  # A file written is said first by its name as it lies in its folder, ending and all, and by the folder's own name (contract 473M
  # point 5, call 503: "house.ifc written to Downloads."). That one sentence is let through, in that form and no other; an ending or
  # a folder anywhere else in what was said is still refused (call 506).
  odd="$(sed -E 's/[^|\t]*\.[a-z0-9]{2,6} written (to [^|.]*|beside the job)\.//g' "$T/said-all.txt" | grep -nE -- '(^|[ (`])--[a-z]|`|buildos |/tmp/|\.(json|csv|xlsx|html|dxf|glb|ifc)\b' | head -5 || true)"
  line x4 "$([ -z "$odd" ] && echo yes || echo no)" "no flag, command, folder or file's ending in the $(wc -l < "$T/said-all.txt") lines said${odd:+: $odd}"
fi
echo "lines red: $red"
[ "$red" = 0 ] || exit 1
[ "$ONLY" = "a b c d" ] || { echo "only sessions $ONLY were run"; exit 1; }
echo "PASS: out of the window and into it (demos/outinw.md, every line)"
