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
# show writes each value's source beside it, and marks an Assumed one with ~. The line is as the run's was; the
# piece's length is Assumed, as the tee's place is (call 484).
for d in "$A" "$A2"; do
  "$P" show "$J" "$d" > "$T/show.txt"
  grep -qE "^ +line on the plan .*\(made-up plan\)$" "$T/show.txt" || { cat "$T/show.txt"; fail "$d: its line's source is not the run's"; }
  grep -qE "^    = ~ true length" "$T/show.txt" || { cat "$T/show.txt"; fail "$d: its length is not shown Assumed"; }
  grep -E "^ *=? *~" "$T/show.txt" | grep -qvE "true length|surface area" && { cat "$T/show.txt"; fail "$d: something else of it is shown Assumed"; } || true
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

echo
echo "== A cut run is recorded, and comes back when its fitting goes (call 484) =="
# start: an empty job, the 54 LF duct with its line, and the branch; sets J S DT AIR A
start() {
  J="$T/$1.json"
  "$P" new "$J" "A cut run (not a real job)" >/dev/null
  S="$(made "$("$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
  DT="$(made "$("$P" type "$J" duct "6 in round" --round "6 in" "${K[@]}")")"
  AIR="$(made "$("$P" system "$J" "Supply air" "Supply Air")")"
  [ "${2:-}" = bare ] && return
  A="$(duct "0,5 54,5" "${K[@]}")"
  duct "12,5 12,14" "${K[@]}" >/dev/null
  "$P" line "$J" "$A" "Duct" true_length --cost-type material >/dev/null
  "$P" set "$J" "$A" unit_cost 10 --line "Duct" "${K[@]}" >/dev/null
}
tee() { OUTP="$("$P" fitting "$J" "$S" --at "${1:-12,5}" --status Assumed --source "made-up eye")"; TEE="$(grep -oE "^fitting-[0-9]+" <<<"$OUTP")"; A2="$(grep -oE "duct-[0-9]+" <<<"$OUTP" | tail -1)"; }
off() { "$P" remove "$J" "$TEE" > "$T/off.txt"; sed 's/^/      /' "$T/off.txt"; }
has() { grep -qF -- "$2" "$1" || { cat "$1"; fail "not said: $2"; }; }
# piece <run> <length> <Known|Assumed>: show's true length of it, ~ where Assumed
piece() {
  "$P" show "$J" "$1" > "$T/show.txt"
  local want="^    = +true length +$2 LF"; [ "$3" = Assumed ] && want="^    = ~ true length +$2 LF"
  grep -qE "$want" "$T/show.txt" || { cat "$T/show.txt"; fail "$1: wanted $2 LF, $3"; }
  echo "    $1: $2 LF, $3"
}
pairs() { python3 -c 'import json,sys
for e in json.load(open(sys.argv[1]))["data"]:
    if e["path"]==sys.argv[2]: print(json.dumps(e["attributes"]["pl::fitting"].get("cut",[])))' "$J" "$TEE"; }
cost() { "$P" estimate "$J" > "$T/est.txt"; tr -s ' ' < "$T/est.txt" | grep -qF " Job cost $1 " || { grep "Job cost" "$T/est.txt"; fail "job cost: wanted $1"; }; echo "    job cost $1"; }
gone() { ! "$P" show "$J" "$1" >/dev/null 2>&1 || fail "$1 is still there"; }

echo "-- 1: the tee, its place Assumed"
start c1
P1="$(pipe "5,2 5,8" 2>/dev/null || true)"; PT="$(made "$("$P" type "$J" pipe "1 in" --round "1 in" "${K[@]}")")"; COLD="$(made "$("$P" system "$J" "Cold water" "Domestic Cold Water")")"; pipe "5,2 5,8" >/dev/null
cp "$J" "$T/before-tee.json"
tee
[ "$(pairs)" = "[[\"$A\", \"$A2\"]]" ] || fail "the tee does not name the pair: $(pairs)"
echo "    the tee names [$A, $A2]"
piece "$A" 12 Assumed; piece "$A2" 42 Assumed
grep -q "cut at 6 in round tee" "$T/show.txt" || { cat "$T/show.txt"; fail "the piece does not say where it was cut"; }
cost '~$540.00'
"$P" vif "$J" > "$T/vif.txt"; has "$T/vif.txt" "Verify in field: 1 question."; has "$T/vif.txt" '$540.00'; has "$T/vif.txt" "the pieces add to the run's length wherever the cut is"
sed 's/^/      /' "$T/vif.txt"
"$P" clashes "$J" > "$T/clashes.txt"; has "$T/clashes.txt" "In the same space: 1 (1 finding)"
echo "-- 2: the tee's place marked Known"
"$P" measure "$J" "$TEE" position same --source "made-up tape" >/dev/null
piece "$A" 12 Known; piece "$A2" 42 Known
echo "-- 3: the tee removed"
off; gone "$A2"; piece "$A" 54 Known; cost '$540.00'
grep -q "out of the job cost" "$T/off.txt" && fail "nothing left the job cost, and it is said to have" || true
line "$A" Known "made-up plan"
python3 - "$T/before-tee.json" "$J" <<'PY'
import sys, json
a, b = (json.load(open(p)) for p in sys.argv[1:])
def diff(x, y, at=""):
    if isinstance(x, dict) and isinstance(y, dict):
        for k in sorted(set(x) | set(y)):
            yield from diff(x.get(k), y.get(k), at + "/" + k)
    elif isinstance(x, list) and isinstance(y, list) and len(x) == len(y):
        for i, (p, q) in enumerate(zip(x, y)):
            yield from diff(p, q, "%s/%d" % (at, i))
    elif x != y:
        yield at, x, y
d = list(diff(a, b))
if [p.rsplit("/", 1)[-1] for p, _, _ in d] != ["next_id"]:
    sys.exit("FAIL: the job differs from the one before the tee by more than the next number: %r" % d)
print("    the job is the one before the tee but for the next number: %s to %s" % d[0][1:])
PY

echo "-- 4: one piece given a line of its own"
start c4; tee
"$P" line "$J" "$A2" "Damper" "1 EA" --cost-type material --status Known --source "made-up plan" >/dev/null
"$P" set "$J" "$A2" unit_cost 25 --line "Damper" "${K[@]}" >/dev/null
off; has "$T/off.txt" "not joined"; has "$T/off.txt" "carry different cost lines"
piece "$A" 12 Known; piece "$A2" 42 Known; cost '$565.00'

echo "-- 5: one piece moved off the line"
start c5; tee
"$P" move "$J" "$A2" --by "0,1" "${K[@]}" >/dev/null
off; has "$T/off.txt" "not joined"; has "$T/off.txt" "no longer meet end to end in line"
"$P" show "$J" "$A2" >/dev/null || fail "a piece was lost"

echo "-- 6: a cross where two branches meet one run"
start c6 bare
A="$(duct "0,0 20,0" "${K[@]}")"; duct "10,0 10,5" "${K[@]}" >/dev/null; duct "10,0 10,-5" "${K[@]}" >/dev/null
tee "10,0"
[ "$(pairs)" = "[[\"$A\", \"$A2\"]]" ] || fail "a cross names the run it cut: $(pairs)"
off; gone "$A2"; piece "$A" 20 Known

echo "-- 6b: two tees on one run, either removed first"
for order in "10 20" "20 10"; do
  start "c6b-${order// /-}" bare
  A="$(duct "0,0 30,0" "${K[@]}")"; duct "10,0 10,5" "${K[@]}" >/dev/null; duct "20,0 20,5" "${K[@]}" >/dev/null
  set -- $order; tee "$1,0"; FIRST="$TEE"; tee "$2,0"; SECOND="$TEE"
  TEE="$FIRST"; off; grep -q "not joined" "$T/off.txt" && fail "the first tee off: not joined" || true
  TEE="$SECOND"; off; grep -q "not joined" "$T/off.txt" && fail "the second tee off: not joined" || true
  piece "$A" 30 Known
  "$P" takeoff "$J" | tr -s ' ' > "$T/takeoff.txt"; grep -qF "3 pieces 40.00 LF" "$T/takeoff.txt" || { cat "$T/takeoff.txt"; fail "wanted the run and its two branches, 40 LF"; }
done

echo "-- 7: a tee saved before cuts were recorded"
J="$T/c7.json"; cp demos/fittingkeeps-before.json "$J"; TEE=fitting-0007
"$P" check "$J" >/dev/null || fail "the older job does not check"
cost '$540.00'
off; has "$T/off.txt" "the job does not say they were one run"
piece duct-0004 12 Known; piece duct-0006 42 Known; cost '$540.00'

echo "-- 8: the program before this change refuses a job that records a cut"
if [ -n "${OLD_BUILDOS:-}" ]; then
  start c8; tee
  if "$OLD_BUILDOS" check "$J" > "$T/old.txt" 2>&1; then fail "the older program took it"; fi
  sed 's/^/      /' "$T/old.txt"; has "$T/old.txt" "cut"
else
  echo "    not run here: OLD_BUILDOS names no program built before call 484"
fi
echo "  PASS"
