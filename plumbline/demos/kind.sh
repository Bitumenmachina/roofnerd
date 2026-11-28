#!/usr/bin/env bash
# What a file is (call 242 point 1): `plumbline kind <file> [<file> ...]` says what each file is, one line to a file, by the
# one rule that the window's Bring in list also calls (crates/files). The figures are worked by hand in demos/kind.md.
# Run from the repository root:  demos/kind.sh   Every step fails the script (FAIL) if the program does not say what it expects.
# Call 247 ruled the five library files; `plumbline kind` prints what a file is said to be, and the readers' whole answer (what else
# would take it) is printed by crates/files/examples/taken-by.rs, built here as scan-files.sh builds its example.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${PLUMBLINE_BIN:-}" ]; then echo "using the program in $PLUMBLINE_BIN, not building"; else cargo build --quiet -p plumbline -p plumbline-plans; fi
B="${PLUMBLINE_BIN:-$PWD/target/debug}"
P="$B/plumbline"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
fails=0
# one FILE WORDS: the line for FILE is exactly "FILE: WORDS"
one() { local got; got="$("$P" kind "$1")"; if [ "$got" = "$1: $2" ]; then printf '    %s\n' "$got"; else echo "FAIL: expected [$1: $2]"; echo "      got      [$got]"; fails=1; fi; }
# begins FILE START: the line for FILE begins "FILE: START"
begins() { local got; got="$("$P" kind "$1")"; case "$got" in "$1: $2"*) printf '    %s\n' "$got";; *) echo "FAIL: expected [$1: $2...]"; echo "      got      [$got]"; fails=1;; esac; }

echo "== 1. Plans: a PDF, a PDF with measured marks, one that does not open, pictures, a TIFF, a CAD drawing =="
one demos/plans/made-up-plan.pdf "a plan, or a maker's sheet"
# marked-plan.pdf: seven marks on its page, of which one is a note: six measure something (`plumbline marks` says 7 marks, 1 note)
one demos/marks/marked-plan.pdf "a plan, with 6 measured marks, or a maker's sheet"
# unreadable.pdf opens (it is the marks on it that are not read: 4 marks, 1 length that measures, 3 not read)
one demos/marks/unreadable.pdf "a plan, with 1 measured mark (3 more not read), or a maker's sheet"
# a PDF that does not open: it begins as a PDF and holds nothing a reader can open
printf '%%PDF-1.4\nthis is not a plan\n' > "$T/cut-short.pdf"
begins "$T/cut-short.pdf" "not read: "
one demos/plans/made-up-plan.png "a plan (a picture)"
one demos/plans/made-up-plan.jpg "a plan (a picture)"
one demos/marks/two-pages.tif "a plan (a picture of 2 pages)"
one demos/dxf/plan-inches.dxf "a plan (a CAD drawing)"

echo "== 2. Scans: by ending, each file made up by demos/scan-files/make.py =="
python3 demos/scan-files/make.py "$T" >/dev/null
MAKER="$B/examples/made-up-scan-files"
[ -x "$MAKER" ] || cargo build --quiet -p plumbline-plans --example made-up-scan-files
"$MAKER" "$T/room.las" "$T" >/dev/null
for e in ply las laz e57; do one "$T/room.$e" "a scan"; done

echo "== 3. Models: with a level and walls, and with no level =="
one demos/ifc/made-up-house.ifc "a designer's model, or a maker's model"
one demos/maker-model/nl-2018.ifc "a maker's model"

echo "== 4. Price lists and a prior estimate =="
one demos/tables/tinners-yard.csv "a price list, or a prior estimate"
one demos/tables/tinners-yard.xlsx "a price list, or a prior estimate"
one demos/tables/prior-estimate.csv "a prior estimate, or a price list"

echo "== 4b. The library files: a particular table is said alone =="
one library/sixteen-divisions.csv "assemblies"
one library/items.csv "items"
one library/shapes.csv "shapes"
one library/connections.csv "connections"
one library/cabinet-rules.csv "cabinet rules"

echo "== 5. The program's own: a database, a field sheet in both forms, a job =="
"$P" sixteen "$T/house.json" >/dev/null
"$P" export database "$T/house.json" "$T/db.xlsx" >/dev/null
"$P" export field-sheet "$T/house.json" "$T/field.xlsx" >/dev/null
"$P" export field-sheet "$T/house.json" "$T/field.csv" >/dev/null
one "$T/db.xlsx" "my database"
one "$T/field.xlsx" "a field sheet"
one "$T/field.csv" "a field sheet"
one "$T/house.json" "a job"
one demos/kind.md "not a kind BuildOS reads"

echo "== 6. A file with the wrong ending is not read, with the reader's reason, and never guessed from its inside =="
cp demos/tables/tinners-yard.csv "$T/really-a-table.pdf"
begins "$T/really-a-table.pdf" "not read: "
cp demos/plans/made-up-plan.png "$T/really-a-picture.pdf"
begins "$T/really-a-picture.pdf" "not read: "
cp demos/tables/tinners-yard.csv "$T/really-a-table.png"
begins "$T/really-a-table.png" "not read: "

echo "== 7. Nothing is changed: the files and the job are as they were =="
sum_before="$(sha256sum demos/plans/* demos/marks/*.pdf demos/tables/* library/*.csv "$T/house.json" "$T/db.xlsx" | sha256sum)"
"$P" kind demos/plans/made-up-plan.pdf library/items.csv "$T/house.json" "$T/db.xlsx" demos/tables/prior-estimate.csv >/dev/null
sum_after="$(sha256sum demos/plans/* demos/marks/*.pdf demos/tables/* library/*.csv "$T/house.json" "$T/db.xlsx" | sha256sum)"
if [ "$sum_before" = "$sum_after" ]; then echo "    no file changed"; else echo "FAIL: a file changed"; fails=1; fi

echo "== 8. Saying otherwise: every kind whose reader would take a file, what it is said to be first (not what \`kind\` prints) =="
TAKEN="$B/examples/taken-by"
[ -x "$TAKEN" ] || cargo build --quiet -p plumbline-files --example taken-by
got="$("$TAKEN" demos/tables/tinners-yard.xlsx)"
if [ "$got" = "demos/tables/tinners-yard.xlsx: a price list | a prior estimate | my database" ]; then printf '    %s\n' "$got"; else echo "FAIL: tinners-yard.xlsx is taken by: $got"; fails=1; fi
echo "    (printed, not judged:)"
"$TAKEN" library/sixteen-divisions.csv | sed 's/^/    /'

[ "$fails" = 0 ] && echo "kind: all rows as worked by hand" || { echo "FAIL: kind: a row is not as worked by hand"; exit 1; }
