#!/usr/bin/env bash
# A fitting set on a run changes nothing known of its line (call 472 point 7). The figures
# are worked by hand in demos/fittingkeeps.md. The job is made up.
# Run from the repository root:  demos/fittingkeeps.sh
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
J="$T/job.json"
K=(--status Known --source "made-up plan")
E=(--status Assumed --source "made-up eye")

made() { sed -E 's/^([a-z]+-[0-9]+).*/\1/' <<<"$1"; }
last() { sed -nE '1{s/^[^:]*: //; p}' <<<"$1"; }
fail() { echo "FAIL: $*"; exit 1; }

"$P" new "$J" "Fittings keep what is known (not a real job)"
S="$(made "$("$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
DT="$(made "$("$P" type "$J" duct "6 in round" --round "6 in" "${K[@]}")")"
PT="$(made "$("$P" type "$J" pipe "1 in" --round "1 in" "${K[@]}")")"
AIR="$(made "$("$P" system "$J" "Supply air" "Supply Air")")"
COLD="$(made "$("$P" system "$J" "Cold water" "Domestic Cold Water")")"
duct() { local how=("${@:2}"); last "$("$P" run "$J" "$S" duct "$DT" --points "$1" --height "8 ft" --system "$AIR" "${how[@]}")"; }
pipe() { last "$("$P" run "$J" "$S" pipe "$PT" --points "$1" --height "${2:-8 ft}" --system "$COLD" "${K[@]}")"; }
A="$(duct "0,5 20,5" "${K[@]}")"
P1="$(pipe "5,2 5,8")"
BR="$(duct "12,5 12,14" "${E[@]}")"
P2="$(pipe "9,10 15,10")"
P3="$(pipe "11.5,4.78 12.5,4.78" "8.22 ft")"
B="$(duct "0,25 20,25" "${E[@]}")"
P4="$(pipe "5,22 5,28")"
BB="$(duct "12,25 12,30" "${K[@]}")"

# clashed <when> <how many> <findings> <how many to verify>
clashed() {
  "$P" clashes "$J" > "$T/clashes.txt"
  grep -qF "In the same space: $2 ($3 finding$([ "$3" = 1 ] || echo s), $4 to verify in the field)" "$T/clashes.txt" || { cat "$T/clashes.txt"; fail "$1: wanted $2 clashes, $4 to verify"; }
  echo "    $1: $2 in the same space, $4 to verify in the field"
}
# is <finding|question> <thing> <thing>: the report marks a question with ~ and a finding with nothing.
is() {
  local mark="    "; [ "$1" = question ] && mark="  ~ "
  grep -E "\[($2|$3)\].*\[($2|$3)\]" "$T/clashes.txt" > "$T/hit.txt" || { cat "$T/clashes.txt"; fail "no clash of $2 and $3"; }
  [ "$(wc -l < "$T/hit.txt")" = 1 ] && grep -q "^${mark}[^~ ]" "$T/hit.txt" || { cat "$T/hit.txt"; fail "$2 and $3 is not a $1"; }
  echo "    $2 and $3: a $1"
}
# line <run> <status> <source>: the saved run's line, and what show says of it
line() {
  python3 - "$J" "$1" "$2" "$3" <<'PY'
import sys, json
job, path, status, source = sys.argv[1:]
def walk(x):
    if isinstance(x, dict):
        yield x
        for v in x.values(): yield from walk(v)
    elif isinstance(x, list):
        for v in x: yield from walk(v)
data = json.load(open(job))["data"]
found = [e for e in data if path in (e.get("path"), e.get("id"))]
if not found: sys.exit("FAIL: %s is not in the saved job: %s" % (path, sorted(data[-1])))
v = found[0]["attributes"]["pl::segment"]["line"]
if (v["status"], v["source"]) != (status, source):
    sys.exit("FAIL: %s's line is %s from %r, wanted %s from %r" % (path, v["status"], v["source"], status, source))
print("    %s's line: %s, %s" % (path, status, source))
PY
}

echo "== Before any tee =="
clashed "three crossings" 3 1 2
is finding "$A" "$P1"; is question "$BR" "$P2"; is question "$B" "$P4"
"$P" takeoff "$J" | tr -s ' ' > "$T/takeoff.txt"; grep -qF "54.00 LF" "$T/takeoff.txt" || fail "wanted 54 LF of duct"

echo "== A tee, Assumed, on the Known duct where the branch meets it =="
TEE="$("$P" fitting "$J" "$S" --at "12,5" --status Assumed --source "made-up eye")"; echo "    $TEE"
A2="$(grep -oE "duct-[0-9]+" <<<"$TEE" | tail -1)"
line "$A" Known "made-up plan"
line "$A2" Known "made-up plan"
line "$BR" Assumed "made-up eye"
# show writes each value's source beside it, and marks an Assumed one with ~.
for d in "$A" "$A2"; do
  "$P" show "$J" "$d" > "$T/show.txt"
  grep -qE "^ +line on the plan .*\(made-up plan\)$" "$T/show.txt" || { cat "$T/show.txt"; fail "$d: its line's source is not the run's"; }
  grep -qE "^    = +true length" "$T/show.txt" || { cat "$T/show.txt"; fail "$d: its length is not shown as Known"; }
  grep -q "^ *=\? *~" "$T/show.txt" && { cat "$T/show.txt"; fail "$d: something of it is shown Assumed"; } || true
done
TEEPATH="$(grep -oE "fitting-[0-9]+" <<<"$TEE" | head -1)"
clashed "after the tee" 4 1 3
is finding "$A" "$P1"; is question "$BR" "$P2"; is question "$B" "$P4"; is question "$TEEPATH" "$P3"
"$P" takeoff "$J" | tr -s ' ' > "$T/takeoff.txt"; grep -qF "54.00 LF" "$T/takeoff.txt" || fail "wanted 54 LF of duct still"

echo "== A tee, said Known, on the Assumed duct =="
TEE="$("$P" fitting "$J" "$S" --at "12,25" --status Known --source "made-up tape")"; echo "    $TEE"
B2="$(grep -oE "duct-[0-9]+" <<<"$TEE" | tail -1)"
line "$B" Assumed "made-up eye"
line "$B2" Assumed "made-up eye"
line "$BB" Known "made-up plan"
clashed "a question stays a question" 4 1 3
is question "$B" "$P4"
python3 - "$J" <<'PY'
import sys, json
fittings = [e for e in json.load(open(sys.argv[1]))["data"] if e["attributes"].get("pl::class") == "Fitting"]
if len(fittings) != 2 or any(f["attributes"]["pl::placed"]["at"]["status"] != "Assumed" for f in fittings):
    sys.exit("FAIL: both tees are Assumed in their place: %r" % [f["attributes"]["pl::placed"]["at"] for f in fittings])
print("    both tees Assumed")
PY
echo "  PASS"
