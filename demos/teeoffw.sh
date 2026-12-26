#!/usr/bin/env bash
# A tee taken off in the window (call 484, contract 484W): the run it cut is one piece again and nothing is said to have left
# the job cost; a tee picked with a piece of its run takes only what was picked; pieces that cannot be one run stay two and
# the window says why; one Undo after each puts the job back whole. A tee as wide as its run is picked with a click (contract 496T),
# and a piece is given another size on its panel. The figures are worked by hand in demos/teeoffw.md.
# The job is made up. Run from the repository root:  demos/teeoffw.sh [folder for the pictures]
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool; do
  command -v "$tool" >/dev/null || { echo "demos/teeoffw.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/teeoffw.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"; APP="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/teeoffw}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
J="$T/job.json"
K=(--status Known --source "made-up plan")
fail() { echo "FAIL: $*"; exit 1; }
made() { sed -E 's/^([a-z]+-[0-9]+).*/\1/' <<<"$1"; }
last() { sed -nE '1{s/^[^:]*: //; p}' <<<"$1"; }

echo "== The job: three ducts, each cut by a tee where its branch meets it =="
"$P" new "$J" "A tee taken off (not a real job)" >/dev/null
S="$(made "$("$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
DT="$(made "$("$P" type "$J" duct "6 in round" --round "6 in" "${K[@]}")")"
AIR="$(made "$("$P" system "$J" "Supply air" "Supply Air")")"
duct() { last "$("$P" run "$J" "$S" duct "$DT" --points "$1" --height "8 ft" --system "$AIR" "${K[@]}")"; }
# rig <run> <branch> <where they meet>: the run with its line at $10.00/LF, cut by a tee; sets RUN TEE PIECE
rig() {
  local out
  RUN="$(duct "$1")"; duct "$2" >/dev/null
  "$P" line "$J" "$RUN" "Duct" true_length --cost-type material >/dev/null
  "$P" set "$J" "$RUN" unit_cost 10 --line "Duct" "${K[@]}" >/dev/null
  out="$("$P" fitting "$J" "$S" --at "$3" --status Assumed --source "made-up eye")"
  TEE="$(grep -oE "^fitting-[0-9]+" <<<"$out")"; PIECE="$(grep -oE "duct-[0-9]+" <<<"$out" | tail -1)"
}
rig "0,5 54,5" "12,5 12,14" "12,5"; A="$RUN" TA="$TEE" A2="$PIECE"
rig "0,20 30,20" "10,20 10,28" "10,20"; B="$RUN" TB="$TEE" B2="$PIECE"
"$P" move "$J" "$B2" --by "0,1" "${K[@]}" >/dev/null
rig "0,34 30,34" "10,34 10,41" "10,34"; C="$RUN" TC="$TEE" C2="$PIECE"
"$P" size "$J" "$C2" "8 in round" "${K[@]}" >/dev/null
"$P" check "$J"

# piece <job> <run> <length> <Known|Assumed>: show's true length of it
piece() {
  "$P" show "$1" "$2" > "$T/show.txt" || fail "$2 is not in the job"
  local want="^    = +true length +$3 LF"; [ "$4" = Assumed ] && want="^    = ~ true length +$3 LF"
  grep -qE "$want" "$T/show.txt" || { cat "$T/show.txt"; fail "$2: wanted $3 LF, $4"; }
  echo "    $2: $3 LF, $4"
}
gone() { ! "$P" show "$1" "$2" >/dev/null 2>&1 || fail "$2 is still in the job"; echo "    $2: gone"; }
cost() { "$P" estimate "$1" | tr -s ' ' > "$T/est.txt"; grep -qE " Job cost ~?\\\$$2 " "$T/est.txt" || { grep "Job cost" "$T/est.txt"; fail "job cost: wanted \$$2"; }; echo "    job cost \$$2"; }
line_of() { grep -qE "extension: Duct +$1 [$]" "$T/show.txt" || { cat "$T/show.txt"; fail "its line: wanted \$$1"; }; echo "    its line: \$$1"; }
piece "$J" "$A" 12 Assumed; piece "$J" "$A2" 42 Assumed
piece "$J" "$B" 10 Assumed; piece "$J" "$B2" 20 Assumed
piece "$J" "$C" 10 Assumed; piece "$J" "$C2" 20 Assumed
cost "$J" "1,140.00"
cp "$J" "$T/start.json"
# name <path>: what the job calls it
name() { "$P" show "$J" "$1" | sed -nE "1s/^ *$1  (.*[^ ])  \\[.*/\\1/p"; }
echo "    the tees: $(name "$TA"), $(name "$TB"), $(name "$TC")"

echo
echo "== The session: on the plan, each tee picked and deleted, and one Undo after each =="
cat > "$T/session.sh" <<SESSION
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD"
. "$PWD/demos/window.sh"
# done_as <name>: the job saved and kept under that name
done_as() { focus; xdotool key F2; drawn_for 3 3; cp "$J" "$T/\$1.json"; }
# off <name>: what is picked deleted, what the window said of it kept, the job saved; then one Undo, and the job saved again
off() {
  local said
  park; shot                              # what is picked
  said=\$(wc -l < "$T/map.txt.said")
  on "Delete"; sleep 2; park
  tail -n +\$((said + 1)) "$T/map.txt.said" > "$T/\$1.said"
  shot                                    # what the window says of it
  done_as "\$1"
  on "Undo"; sleep 2; park
  done_as "\$1-undone"
}
open_window "$J"
on "Plan"; sleep 5; park
sheet "VIF list"
sheet "Verify $(name "$TA")"; off one                      # 01 02 A's tee
at 6 5; shift_at 11.85 5; off two                          # 03 04 A's 12 LF piece, clear of the tee, and the tee, as wide as its run, with Shift
sheet "Verify $(name "$TB")"; off three                    # 05 06 B's tee: its second piece was moved
sheet "Verify $(name "$TC")"; off size                     # 07 08 C's tee: its second piece is 8 in
sheet "Verify $(name "$TA")"; at 20 5                      # the view back on A, and its 42 LF piece picked
on "Where it came from"; on "Size"                         # its size on its panel
said=\$(wc -l < "$T/map.txt.said"); typed "8 in round" picture # 09 what is typed
sleep 2; tail -n +\$((said + 1)) "$T/map.txt.said" > "$T/sized.said"; park; shot # 10 its size now
done_as sized; on "Undo"; sleep 2; park; done_as sized-undone
close_window
SESSION
chmod +x "$T/session.sh"
timeout 1500 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
[ ! -s "$T/missing.txt" ] || { cat "$T/missing.txt"; fail "the session stopped"; }
! grep -A3 panicked "$T/app.log" || fail "the program stopped"
for n in 01 02 03 04 05 06 07 08 09 10; do [ "$OUT/$n-model.png" -nt "$T/start.json" ] || fail "no picture $n from this run"; done

bad=0
# has / hasnt <case> <words>: what the window said of that delete. Every one is looked at before the script fails.
has() { if grep -qiF -- "$2" "$T/$1.said"; then echo "    said: $2"; else echo "    NOT SAID: $2"; bad=1; fi; }
hasnt() { if grep -qiF -- "$2" "$T/$1.said"; then echo "    WRONGLY SAID: $2"; bad=1; else echo "    not said: $2"; fi; }
held() { if ( "$@" ); then :; else bad=1; fi; }
# back <case>: the job after the one Undo is the job before the delete, whole
back() {
  python3 -I - "$T/start.json" "$T/$1-undone.json" <<'PY' || bad=1
import json, sys
a, b = (json.load(open(p)) for p in sys.argv[1:])
def diff(x, y, at=""):
    if isinstance(x, dict) and isinstance(y, dict):
        for k in sorted(set(x) | set(y)): yield from diff(x.get(k), y.get(k), at + "/" + k)
    elif isinstance(x, list) and isinstance(y, list) and len(x) == len(y):
        for i, (p, q) in enumerate(zip(x, y)): yield from diff(p, q, "%s/%d" % (at, i))
    elif x != y: yield at, x, y
d = list(diff(a, b))
if d: sys.exit("    NOT PUT BACK by one Undo: %r" % d[:4])
print("    one Undo: the saved job is the one before, whole")
PY
}
say() { echo; echo "== $1 =="; sed 's/^/    | /' "$T/$2.said"; }

say "1: A's tee deleted" one
has one "are one run again"; hasnt one "went with it"; hasnt one "out of the job cost"; hasnt one "2 things"
held piece "$T/one.json" "$A" 54 Known; held line_of 540
held gone "$T/one.json" "$A2"; held gone "$T/one.json" "$TA"; held cost "$T/one.json" "1,140.00"; back one

say "2: A's tee and its 12 LF piece deleted together" two
has two "Deleted 2 things"; has two "1 cost line went with it: \$120.00 is out of the job cost"; hasnt two "one run again"
held gone "$T/two.json" "$A"; held gone "$T/two.json" "$TA"
held piece "$T/two.json" "$A2" 42 Known; held line_of 420; held cost "$T/two.json" "1,020.00"; back two

say "3: B's tee deleted, its pieces not in line" three
has three "not joined: they no longer meet end to end in line"; hasnt three "went with it"; hasnt three "out of the job cost"
held gone "$T/three.json" "$TB"; held piece "$T/three.json" "$B" 10 Known; held piece "$T/three.json" "$B2" 20 Known
held cost "$T/three.json" "1,140.00"; back three

say "3b: C's tee deleted, its pieces two sizes" size
has size "not joined: they are no longer one size, type and system"; hasnt size "went with it"; hasnt size "out of the job cost"
held gone "$T/size.json" "$TC"; held piece "$T/size.json" "$C" 10 Known; held piece "$T/size.json" "$C2" 20 Known
held cost "$T/size.json" "1,140.00"; back size

say "5: A's 42 LF piece made 8 in round on its panel" sized
has sized "size is 8 in round, Assumed (it was 6 in round, Known: made-up plan)"; has sized "is on it, and keeps the size it was made: check it"
"$P" show "$T/sized.json" "$A2" > "$T/show.txt"
if grep -qE "~ type +.*8 in round" "$T/show.txt"; then echo "    $A2: 8 in round, Assumed"; else grep " type " "$T/show.txt" || true; echo "    WRONG: $A2 is not 8 in round, Assumed"; bad=1; fi
held piece "$T/sized.json" "$A2" 42 Assumed; held cost "$T/sized.json" "1,140.00"; back sized
echo
[ "$bad" = 0 ] || fail "what is marked above"
echo "  PASS (pictures in $OUT)"
