#!/usr/bin/env bash
# A maker's sheet read as it is written (contract 543P; demos/sheetread.md has the figures by hand): three sizes on one
# line each to its own name; a sheet of two models takes the one named; a size that is not the unit's own, a range and
# two sizes that differ are not taken and are said; a furnace is called by its maker and model; an item with a price is
# in the price when it is placed.
# Run from the repository root:  demos/sheetread.sh
# Every maker, model, size and price is made up. Every check is run; the script fails at its end if one did.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
FAILS=0
ok() { echo "    $1"; }
bad() { echo "FAIL: $1"; [ -n "${OUT:-}" ] && sed 's/^/      | /' <<<"$OUT" | cut -c1-260 | head -24; FAILS=$((FAILS + 1)); }
says() { if grep -qF -- "$2" <<<"$OUT"; then ok "$1: $2"; else bad "$1: not said: $2"; fi; }
lacks() { if grep -qF -- "$2" <<<"$OUT"; then bad "$1: said, and is not so: $2"; else ok "$1: not said: $2"; fi; }

if python3 -c "import reportlab" 2>/dev/null; then echo "(the sheets are made with reportlab)"; else echo "(no reportlab on this machine: the sheets are written by hand)"; fi
sheet() { # $1 out.pdf, then the lines of the sheet
  python3 - "$@" <<'PY'
import sys
out, lines = sys.argv[1], sys.argv[2:]
try:
    from reportlab.pdfgen import canvas
    c = canvas.Canvas(out, pagesize=(612, 792))
    y = 740
    for line in lines:
        c.setFont("Helvetica", 11)
        c.drawString(60, y, line)
        y -= 20
    c.save()
except ImportError:
    body, y = "BT\n/F1 11 Tf\n", 740
    for line in lines:
        body += "1 0 0 1 60 %d Tm\n(%s) Tj\n" % (y, line.replace("\\", "\\\\").replace("(", "\\(").replace(")", "\\)"))
        y -= 20
    body += "ET"
    objs = ["<< /Type /Catalog /Pages 2 0 R >>", "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>",
            "<< /Length %d >>\nstream\n%s\nendstream" % (len(body), body),
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"]
    pdf, at = b"%PDF-1.4\n", []
    for i, o in enumerate(objs):
        at.append(len(pdf)); pdf += ("%d 0 obj\n%s\nendobj\n" % (i + 1, o)).encode("latin-1")
    xref = len(pdf)
    pdf += ("xref\n0 %d\n0000000000 65535 f \n" % (len(objs) + 1)).encode()
    for a in at: pdf += ("%010d 00000 n \n" % a).encode()
    pdf += ("trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, xref)).encode()
    open(out, "wb").write(pdf)
PY
}
# A new job with the sheet's item in it: the lines are given, `AS` the flags after the file.
N=0
AS=(--as equipment)
read_sheet() {
  N=$((N + 1)); J="$T/j$N.json"
  sheet "$T/s$N.pdf" "$@"
  "$P" new "$J" "One sheet (not a real job)" >/dev/null
  OUT="$("$P" import spec "$J" "$T/s$N.pdf" "${AS[@]}" 2>&1)"; RC=$?
}
# What the job holds of its one item: width by depth by height in inches, "?" where it is Unknown; every one read is Assumed
# and its source quotes the sheet.
sizes() { # $1 what, $2 "17.5 28 33"
  local got
  got="$(python3 - "$J" <<'PY'
import json, sys
items = [e["attributes"]["pl::item"] for e in json.load(open(sys.argv[1]))["data"] if "pl::item" in e["attributes"]]
if len(items) != 1:
    print(f"{len(items)} items"); sys.exit()
out = []
for k in ("width", "depth", "height"):
    v = items[0][k]
    if v.get("value") is None:
        out.append("?")
        continue
    out.append(f"{round(v['value'], 4):g}" if v["value"] == round(v["value"], 1) else f"{v['value']:.4f}")
    if v["status"] != "Assumed" or "\u201c" not in v["source"]:
        out.append(f"({k} is {v['status']}, from {v['source']})")
print(" ".join(out))
PY
)"
  if [ "$got" = "$2" ]; then ok "$1: $2"; else bad "$1: wanted $2, got $got"; fi
}

echo "== 1. Three sizes on one line, each to its own name =="
one() { read_sheet "Unit A" "$1"; sizes "$1" "$2"; }
one "Dimensions (W x D x H): 17-1/2 x 28 x 33 in" "17.5 28 33"
one "Dimensions (H x W x D): 33 x 17-1/2 x 28 in" "17.5 28 33"
one "Dimensions (W x H x D): 21 in x 33 in x 28 in" "21 28 33"
one "Width x Depth x Height: 36 x 21 x 34 in" "36 21 34"
one "Dimensions (W x D x H): 440 x 330 x 750 mm" "17.3228 12.9921 29.5276"
says "the millimetres" "750 mm on the sheet"
one "Dimensions (W x D x H): 28 x 33 in" "? ? ?"
says "quoted" "“Dimensions (W x D x H): 28 x 33 in”"
says "as not read" "not read"
one '60" x 30" x 20"' "60 30 20"
says "by position" "in the order written"

echo; echo "== 2. A sheet with more than one model =="
BLOCKS=("Heat Pump" "Model BX-060" "Width: 17 in" "Height: 33 in" "Depth: 28 in" "Model BX-100" "Width: 24 in" "Height: 40 in" "Depth: 30 in")
TABLE=("Heat Pump" "Model Width Depth Height" "BX-060 17 in 28 in 33 in" "BX-100 24 in 30 in 40 in")
for how in blocks table; do
  if [ $how = blocks ]; then S=("${BLOCKS[@]}"); else S=("${TABLE[@]}"); fi
  AS=(); read_sheet "${S[@]}"
  [ $RC != 0 ] && ok "$how: nothing is made" || bad "$how: an item was made with no model named"
  says "$how, the models" "BX-060, BX-100"
  says "$how, how to choose" "--model"
  AS=(--model BX-100); read_sheet "${S[@]}"; sizes "$how, BX-100" "24 30 40"
  says "$how, its model" "~ model   BX-100"
  AS=(--model bx-060); read_sheet "${S[@]}"; sizes "$how, BX-060" "17 28 33"
  AS=(--model BX-900); read_sheet "${S[@]}"
  [ $RC != 0 ] && ok "$how: BX-900 is refused" || bad "$how: BX-900 is not on the sheet and was taken"
done
AS=(--as equipment)

echo; echo "== 3. A size is the unit's own =="
read_sheet "Heat recovery ventilator HRV-7" "Duct collar width: 6 in" "Shipping width: 30 in" "Shipping height: 20 in" "Shipping depth: 18 in" "Cabinet width: 24 in" "Cabinet height: 14 in" "Cabinet depth: 16 in"
sizes "the ventilator" "24 16 14"
says "the collar" "“Duct collar width: 6 in”"
says "the carton" "“Shipping width: 30 in”"
read_sheet "Unit A" "Width: 30 in" "Width: 36 in" "Depth: 20 in" "Height: 34 in"
sizes "two widths" "? 20 34"
says "the first" "“Width: 30 in”"; says "the second" "“Width: 36 in”"

echo; echo "== 4. A range is not a size =="
read_sheet "Unit A" "Width: 33 to 35 in" "Depth: 14-16 in" "Height: 28 in - 32 in"
sizes "three ranges" "? ? ?"
for r in "33 to 35 in" "14-16 in" "28 in - 32 in"; do says "a range" "$r on the sheet: say which"; done
OUT="$("$P" show "$J")"; says "on the item" "33 to 35 in on the sheet: say which"

echo; echo "== 5. What is on the sheet is not said to be missing =="
read_sheet "Water heater WH-50" "Diameter: 22 in" "Height: 0.75 m"
sizes "round" "22 22 29.5276"; says "it says so" "diameter"
read_sheet "Unit A" "Width (in): 21" "Depth (in): 28" "Height (in): 33"
sizes "the unit in brackets" "21 28 33"
read_sheet "Unit A" "Width: 21 in"
says "no line for it" "not found on the sheet"; lacks "no line for it" "not on the sheet"

echo; echo "== 6. The sheet's own word says the kind =="
furnace() { AS=(); sheet "$T/$1.pdf" "Borealis Comfort" "Gas Furnace Model $1" "Dimensions (W x D x H): 17-1/2 x 28 x 33 in" "Weight: 120 lb" "Supply opening: 16 x 18 in" "Return opening: 14 x 22 in" "Gas connection: 1/2 in" "Vent: 2 in" "Electrical: 120 V, 15 A"; }
J="$T/house.json"
"$P" sixteen "$J" >/dev/null
HOUSE="$(sed -n 's/^HOUSE=\([0-9a-f]*\).*/\1/p' tools/check.sh)"
SUM="$(sha256sum "$J" | cut -c1-16)"
furnace BX96-080; furnace BX96-100
OUT="$("$P" import spec "$J" "$T/BX96-080.pdf" 2>&1)"
F1="$(sed -nE '1s/^(type-[0-9]+):.*/\1/p' <<<"$OUT")"
says "its name and kind" "Borealis Comfort BX96-080, a piece of equipment"
says "its maker" "~ maker   Borealis Comfort"
says "its model" "~ model   BX96-080"
says "what was not read" "5 lines with a figure"
for l in "Supply opening: 16 x 18 in" "Return opening: 14 x 22 in" "Gas connection: 1/2 in" "Vent: 2 in" "Electrical: 120 V, 15 A"; do says "by name" "“$l”"; done
OUT="$("$P" import spec "$J" "$T/BX96-100.pdf" 2>&1)"
F2="$(sed -nE '1s/^(type-[0-9]+):.*/\1/p' <<<"$OUT")"
says "a second of the maker" "Borealis Comfort BX96-100, a piece of equipment"

echo; echo "== 7. An item with a price is in the price when it is placed =="
cost() { "$P" estimate "$J" | sed -nE 's/^ *Job cost +~?\$([0-9,]+\.[0-9]{2}).*/\1/p' | tr -d , | head -1; }
moved() { # $1 what, $2 by how much; from $WAS
  local now; now="$(cost)"
  if [ -n "$WAS" ] && [ -n "$now" ] && [ "$(python3 -c "print('%.2f' % ($now - $WAS))")" = "$2" ]; then ok "$1: the job cost, $WAS to $now, moves by $2"; else OUT=; bad "$1: the job cost, $WAS to $now, does not move by $2"; fi
  WAS="$now"
}
put() { "$P" place "$J" "first floor" "$1" --at "$2" --status Assumed --source "set by eye" 2>&1; }
Q=(--status Assumed --source "made-up quote")
WAS="$(cost)"
OUT="$(put "${F1:-none}" "12,10")"; moved "placed with no price" 0.00
OUT="$("$P" price-item "$J" "Borealis Comfort BX96-080" '$2,450' "${Q[@]}" 2>&1)"
says "how many" "priced 1 Borealis Comfort BX96-080 at \$2,450"
says "the line" "1 had no line that buys it, and has one now"
moved "price-item" 2450.00
OUT="$("$P" price-item "$J" "Borealis Comfort BX96-080" '$2,500' "${Q[@]}" 2>&1)"; moved "priced again" 50.00
OUT="$("$P" price-item "$J" "Borealis Comfort BX96-100" '$3,100' "${Q[@]}" 2>&1)"
says "none placed yet" "each one placed takes it"; moved "priced before it is placed" 0.00
OUT="$(put "${F2:-none}" "16,10")"; moved "placed after its price" 3100.00
printf 'Item,Trade,Kind,Drawn as,Width,Width: how sure,Width: where from,Depth,Depth: how sure,Depth: where from,Height,Height: how sure,Height: where from,Unit cost,Unit cost: how sure,Unit cost: where from\nWine cooler,11 Equipment,equipment,box,24 in,Assumed,made-up,24 in,Assumed,made-up,34 in,Assumed,made-up,%s\n' ",," > "$T/a.csv"
"$P" import items "$J" "$T/a.csv" >/dev/null 2>&1
OUT="$(put "Wine cooler" "20,10")"; moved "the cooler placed" 0.00
sed 's/,,,$/,700,Assumed,made-up/; s/,,$/,700,Assumed,made-up/' "$T/a.csv" > "$T/b.csv"
OUT="$("$P" import items "$J" "$T/b.csv" 2>&1)"; moved "the item table's Unit cost" 700.00
sed 's/Wine cooler/Ice maker/' "$T/a.csv" > "$T/c.csv"
"$P" import items "$J" "$T/c.csv" >/dev/null 2>&1
OUT="$(put "Ice maker" "24,10")"
printf 'Item,Unit,Price\nIce maker,EA,$900.00\n' > "$T/p.csv"
OUT="$("$P" import prices "$J" "$T/p.csv" "${Q[@]}" 2>&1)"
says "what the list did" "had no line that buys it"; moved "a price list's row" 900.00
OUT="$("$P" set "$J" "Ice maker" price '$950' "${Q[@]}" 2>&1)"; moved "a price set by name" 50.00
OUT="$("$P" check "$J" 2>&1)" && ok "the job checks" || bad "the job does not check"

echo; echo "== 8. The sample house saves as it did =="
OUT="$SUM"; [ -n "$HOUSE" ] && [ "$SUM" = "$HOUSE" ] && ok "$SUM" || bad "the sample house: $SUM, not $HOUSE"
echo
[ "$FAILS" = 0 ] && echo "PASS: a sheet is read as it is written, what is not read is said, and an item with a price is in the price" || { echo "sheetread: $FAILS checks fail"; exit 1; }
