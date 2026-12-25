#!/usr/bin/env bash
# Every workbook written out prints (call 461 point 6, contract 461W; demos/printing.md): each sheet's headings are on every
# page of it, one page wide, with the job's name and the page in the footer.
# Run from the repository root:  demos/printing.sh
# The job is the made-up sample house priced as a job is (`sixteen --assembled`), in a temporary folder.
# Where LibreOffice is on the machine each workbook is printed to PDF and its pages are read; without it that part is said to
# be left out. BUILDOS_BEFORE names an earlier program: each workbook is written with it too and the cells of the two compared.
set -euo pipefail
cd "$(dirname "$0")/.."
python3 -c "import openpyxl" 2>/dev/null || { echo "demos/printing.sh needs Python 3 with openpyxl, which is not installed"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
BOOKS="estimate supplier subcontractor pm vif field-sheet database items prices assemblies shapes connections cabinet-rules"

# The house priced as a job is takes a minute to make: it is made once, beside a second sample house with the starter's items,
# shapes and connections in it, so that those tables have rows.
"$P" sixteen "$T/job.json" --assembled >/dev/null & house=$!
"$P" sixteen "$T/tables.json" >/dev/null; for w in items connections; do "$P" import $w "$T/tables.json" starter >/dev/null; done
wait $house

write() { # <program> <folder>
  mkdir -p "$2"; local w j; for w in $BOOKS; do
    case $w in database|items|shapes|connections) j="$T/tables.json";; *) j="$T/job.json";; esac
    "$1" export "$w" "$j" "$2/$w.xlsx" >/dev/null &
    while [ "$(jobs -rp | wc -l)" -ge 4 ]; do wait -n || true; done
  done; wait
  for w in $BOOKS; do [ -s "$2/$w.xlsx" ] || { echo "FAIL: $w is not written"; exit 1; }; done
}

echo "== Thirteen workbooks written, each sheet set up to print =="
write "$P" "$T/now"
python3 -I tools/prints.py setup "$T/now"

if [ -n "${BUILDOS_BEFORE:-}" ]; then
  echo; echo "== The cells against those of $BUILDOS_BEFORE =="
  write "$BUILDOS_BEFORE" "$T/before"
  python3 -I tools/prints.py cells "$T/before" "$T/now"
fi

echo; echo "== Printed: every page has its sheet's headings and its footer =="
if ! command -v soffice >/dev/null || ! command -v pdftotext >/dev/null; then
  echo "    left out: LibreOffice or pdftotext is not on this machine"; exit 0
fi
for w in $BOOKS; do
  # Each with a profile of its own, so that they print side by side.
  soffice "-env:UserInstallation=file://$T/office-$w" --headless --convert-to pdf --outdir "$T/now" "$T/now/$w.xlsx" >/dev/null 2>&1 &
  while [ "$(jobs -rp | wc -l)" -ge 4 ]; do wait -n || true; done
done
wait
python3 -I tools/prints.py pages "$T/now"
