#!/usr/bin/env bash
# A tee taken off at the command line, by lines and by an allowance, and a run given another size (call 484, contract 496T).
# The figures are worked by hand in demos/teeoff.md. The job is made up.
# Run from the repository root:  demos/teeoff.sh
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
K=(--status Known --source "made-up plan")
E=(--status Assumed --source "made-up eye")
bad=0
fail() { echo "FAIL: $*"; exit 1; }
wrong() { echo "    WRONG: $*"; bad=1; }
made() { sed -E 's/^([a-z]+-[0-9]+).*/\1/' <<<"$1"; }
last() { sed -nE '1{s/^[^:]*: //; p}' <<<"$1"; }

# A new job at $J: a level, two duct sizes, a pipe size, supply air and cold water.
start() {
  "$P" new "$J" "A tee taken off (not a real job)" >/dev/null
  S="$(made "$("$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
  DT="$(made "$("$P" type "$J" duct "6 in round" --round "6 in" "${K[@]}")")"
  AIR="$(made "$("$P" system "$J" "Supply air" "Supply Air")")"
}
duct() { last "$("$P" run "$J" "$S" duct "$DT" --points "$1" --height "8 ft" --system "$AIR" "${K[@]}")"; }
# tee <x,y>: a tee there; sets TEE and PIECE, the second piece of the run it cut
tee() {
  local out; out="$("$P" fitting "$J" "$S" --at "$1" "${E[@]}")"
  TEE="$(grep -oE "^fitting-[0-9]+" <<<"$out")"; PIECE="$(grep -oE "duct-[0-9]+" <<<"$out" | tail -1)"
}
# rig <line|allowance> <run> <branch> <where they meet>: the run at $10.00/LF, cut by a tee; sets RUN TEE PIECE
rig() {
  RUN="$(duct "$2")"; duct "$3" >/dev/null
  if [ "$1" = line ]; then
    "$P" line "$J" "$RUN" "Duct" true_length --cost-type material >/dev/null
    "$P" set "$J" "$RUN" unit_cost 10 --line "Duct" "${K[@]}" >/dev/null
  else
    "$P" set "$J" "$RUN" allowance 10 "${K[@]}" >/dev/null
  fi
  tee "$4"
}
# piece <run> <length> <Known|Assumed>
piece() {
  "$P" show "$J" "$1" > "$T/show.txt" 2>&1 || { wrong "$1 is not in the job"; return; }
  local want="^    = +true length +$2 LF"; [ "$3" = Assumed ] && want="^    = ~ true length +$2 LF"
  if grep -qE "$want" "$T/show.txt"; then echo "    $1: $2 LF, $3"; else wrong "$1: wanted $2 LF, $3"; grep "true length" "$T/show.txt" || true; fi
}
gone() { if "$P" show "$J" "$1" >/dev/null 2>&1; then wrong "$1 is still in the job"; else echo "    $1: gone"; fi; }
cost() { "$P" estimate "$J" | tr -s ' ' > "$T/est.txt"; if grep -qE " Job cost ~?\\\$$1 " "$T/est.txt"; then echo "    job cost \$$1"; else wrong "job cost: wanted \$$1"; grep "Job cost" "$T/est.txt" || true; fi; }
# told <verb> ...: the verb run on $J, its reply kept and shown
told() { local v="$1"; shift; "$P" "$v" "$J" "$@" > "$T/said.txt" 2>&1 || { cat "$T/said.txt"; fail "$v was refused"; }; sed 's/^/    | /' "$T/said.txt"; }
has() { if grep -qF -- "$1" "$T/said.txt"; then echo "    said: $1"; else wrong "not said: $1"; fi; }
hasnt() { if grep -qF -- "$1" "$T/said.txt"; then wrong "said: $1"; else echo "    not said: $1"; fi; }

for by in line allowance; do
  J="$T/$by.json"; start
  rig "$by" "0,5 54,5" "12,5 12,14" "12,5"; A="$RUN" TA="$TEE" A2="$PIECE"
  rig "$by" "0,20 30,20" "10,20 10,28" "10,20"; B="$RUN" TB="$TEE" B2="$PIECE"
  "$P" move "$J" "$B2" --by "0,1" "${K[@]}" >/dev/null
  rig "$by" "0,34 30,34" "10,34 10,41" "10,34"; C="$RUN" TC="$TEE" C2="$PIECE"
  "$P" size "$J" "$C2" "8 in round" "${K[@]}" >/dev/null 2>&1 || wrong "no verb gives $C2 another size"
  "$P" check "$J" >/dev/null
  echo "== By $by: three ducts, each cut by a tee =="
  piece "$A" 12 Assumed; piece "$A2" 42 Assumed; cost "1,140.00"
  cp "$J" "$T/start.json"

  echo "== By $by, 1: A's tee removed =="
  told remove "$TA"
  has "are one run again"; hasnt "went with it"; hasnt "out of the job cost"; hasnt "the job cost was"
  piece "$A" 54 Known; gone "$A2"; gone "$TA"; cost "1,140.00"

  echo "== By $by, 2: A's 12 LF piece removed, then its tee =="
  cp "$T/start.json" "$J"
  told remove "$A"; has "\$120.00 is out of the job cost"
  told remove "$TA"; has "not joined"; hasnt "went with it"; hasnt "out of the job cost"
  piece "$A2" 42 Known; gone "$A"; cost "1,020.00"

  echo "== By $by, 3: B's tee removed, its pieces not in line =="
  cp "$T/start.json" "$J"
  told remove "$TB"; has "not joined: they no longer meet end to end in line"; hasnt "went with it"
  piece "$B" 10 Known; piece "$B2" 20 Known; cost "1,140.00"

  echo "== By $by, 3b: C's tee removed, its pieces two sizes =="
  cp "$T/start.json" "$J"
  told remove "$TC"; has "not joined: they are no longer one size, type and system"; hasnt "went with it"
  piece "$C" 10 Known; piece "$C2" 20 Known; cost "1,140.00"
done

# The verb's own checks. sized <run> <size> <status> <source>: the size the saved job holds for it, by its type and its own word for it
J="$T/size.json"; start
"$P" size "$J" nothing "8 in" "${K[@]}" 2>&1 | grep -q "usage:" && { echo; fail "there is no verb that gives a run a size (4 to 11)"; }
sized() {
  python3 -I - "$J" "$@" <<'PY' || bad=1
import json, sys
job, run, size, status, source = sys.argv[1:]
of = {e["path"]: e["attributes"] for e in json.load(open(job))["data"] if "attributes" in e and "path" in e}
kind = of[run]["pl::segment"]["type"]
t = of[kind["value"]]["pl::segment_type"]
order = ["Known", "Assumed", "Unknown"]
got = " x ".join("%g %s" % (v["value"], v["unit"]) for v in (t["width"], t.get("depth")) if v) + (" round" if t["round"] else "")
sure = max([kind["status"], t["width"]["status"]] + ([t["depth"]["status"]] if t.get("depth") else []), key=order.index)
if (got, sure, kind["source"]) != (size, status, source):
    sys.exit("    WRONG: %s is %s, %s, from %r; wanted %s, %s, from %r" % (run, got, sure, kind["source"], size, status, source))
print("    %s: %s, %s, from %r" % (run, size, status, source))
PY
}
D="$(duct "0,50 30,50")"
"$P" line "$J" "$D" "Duct" true_length --cost-type material >/dev/null
"$P" set "$J" "$D" unit_cost 10 --line "Duct" "${K[@]}" >/dev/null
"$P" line "$J" "$D" "Wrap" surface_area --cost-type material >/dev/null
"$P" set "$J" "$D" unit_cost 4 --line "Wrap" "${K[@]}" >/dev/null
echo "== Duct E, 6 in round =="; piece "$D" 30 Known; cost "488.50"
echo "== 4: 8 in round, Assumed =="
told size "$D" "8 in round" --status Assumed --source "made-up sketch"
has "size is 8 in round, Assumed (it was 6 in round, Known: made-up plan)"; has "the job cost was \$488.50 and is now \$551.33"
sized "$D" "8 in round" Assumed "made-up sketch"; piece "$D" 30 Known; cost "551.33"
echo "== 5: 16 x 8 in, Known =="
told size "$D" "16 x 8 in" "${K[@]}"
has "size is 16 in × 8 in, Known"; sized "$D" "16 in x 8 in" Known "made-up plan"; cost "780.00"
echo "== 6: 6 in round again =="
told size "$D" "6 in" "${K[@]}"; sized "$D" "6 in round" Known "made-up plan"; cost "488.50"

echo "== 7: a tee on it, and one piece made 8 in round =="
duct "10,50 10,58" >/dev/null; tee "10,50"
told size "$PIECE" "8 in round" "${K[@]}"
has "6 in round tee is on it, and keeps the size it was made: check it"; has "the job cost was \$488.49 and is now \$530.38"; sized "$D" "6 in round" Known "made-up plan"
echo "== 8: made 6 in round again, and the tee removed =="
told size "$PIECE" "6 in round" "${K[@]}"; hasnt "keeps the size it was made"
told remove "$TEE"; has "are one run again"; piece "$D" 30 Known; cost "488.50"

echo "== 9: a pipe =="
J="$T/pipe.json"; start
PT="$(made "$("$P" type "$J" pipe "3/4 in" --round "3/4 in" "${K[@]}")")"
CT="$(made "$("$P" type "$J" cable "12-2" --round "0.4 in" "${K[@]}")")"
W="$(last "$("$P" run "$J" "$S" pipe "$PT" --points "0,60 20,60" --height "1 ft" "${K[@]}")")"
CB="$(last "$("$P" run "$J" "$S" cable "$CT" --points "0,70 20,70" --height "1 ft" "${K[@]}")")"
"$P" line "$J" "$W" "Pipe" true_length --cost-type material >/dev/null
"$P" set "$J" "$W" unit_cost 2 --line "Pipe" "${K[@]}" >/dev/null
cost "40.00"
told size "$W" "1 in" "${K[@]}"
has "size is 1 in, Known (it was 3/4 in, Known: made-up plan)"; has "the job cost is as it was: \$40.00"; cost "40.00"

echo "== 10: refused, and the job as it was =="
D="$(duct "0,50 30,50")"; duct "10,50 10,58" >/dev/null; tee "10,50"
cp "$J" "$T/before.json"
# refused <what is said> <thing> <size> ...
refused() {
  local want="$1"; shift
  if "$P" size "$J" "$@" > "$T/said.txt" 2>&1; then wrong "taken: $*"; elif grep -qF -- "$want" "$T/said.txt"; then echo "    refused: $(head -1 "$T/said.txt")"; else wrong "refused in other words: $(head -1 "$T/said.txt")"; fi
  cmp -s "$J" "$T/before.json" || wrong "the job was changed"
}
refused "has no unit" "$D" "8" "${K[@]}"
refused "has no unit" "$D" "16 x 8" "${K[@]}"
refused "a pipe is round" "$W" "3 x 2 in" "${K[@]}"
refused "a cable" "$CB" "1/2 in" "${K[@]}"
refused "a fitting" "$TEE" "8 in" "${K[@]}"
refused "--status: Known or Assumed?" "$D" "8 in"

echo "== 11: as sure as it is said to be =="
"$P" type "$J" duct "8 in round" --round "8 in" --status Assumed --source "made-up guess" >/dev/null
told size "$D" "8 in" "${K[@]}"; sized "$D" "8 in round" Known "made-up plan"
"$P" check "$J" >/dev/null || wrong "the job does not check"
echo
[ "$bad" = 0 ] || fail "what is marked WRONG above"
echo "  PASS"
