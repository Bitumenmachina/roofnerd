#!/usr/bin/env bash
# The one pass of words (call 465; record/research/judgment-words-1225.md), a part for each piece the command line can show:
#   w3   the command line's replies and its usage (contract 465W3): each row of the judgment that is a reply's, the old line
#        NOT in what the program prints and the new line in it, and no figure moved
# (w4, the files written out, is contract 465W4's.) Every line and every figure is worked in demos/words5.md.
# Run from the repository root:  demos/words5.sh [w3]        (no part named: every part)
# The house is the made-up sample and the job is made up; both live in a temporary folder.
# Every check is run, and the script fails at its end if one did not hold: a red run names every row that is red.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
export BUILDOS_ME="$T/me.txt"
part="${1:-all}"
bad=0; held=0
row() { printf '\n%s\n' "$1"; }
ok() { held=$((held+1)); printf '    ok    %s\n' "$1"; }
no() { bad=$((bad+1)); printf '    FAIL  %s\n' "$1"; }
says() { if grep -qF -- "$2" "$T/$1"; then ok "says: $2"; else no "$1 does not say: $2"; fi; }
lacks() { if grep -qF -- "$2" "$T/$1"; then no "$1 still says: $2"; else ok "not said: $2"; fi; }
run() { local to="$1"; shift; ( cd "$T" && "$P" "$@" ) > "$T/$to" 2>&1 || true; }

w3() {
A=(--status Assumed --source "made-up tracing")
run made sixteen a.json --assembled
for v in show takeoff check price estimate vif clashes trim lines; do run "$v" "$v" a.json & done; wait
run road new j.json "Words"
run level level j.json Ground --elevation "0 ft" --height "9 ft" "${A[@]}"; L=$(grep -oE 'level-[0-9]+' "$T/level" | head -1)
run type type j.json wall w6 --thickness "6 in" "${A[@]}"; W=$(grep -oE 'type-[0-9]+' "$T/type")
run wall wall j.json "$L" "$W" --points "0,0 20,0 20,16 0,16" --height "9 ft" --closed "${A[@]}"; X=$(grep -oE 'wall-[0-9]+' "$T/wall" | head -1)
run type type j.json door d30 --width "3 ft" --height "6 ft 8 in" "${A[@]}"; D=$(grep -oE 'type-[0-9]+' "$T/type")
run type type j.json window w30 --width "3 ft" --height "5 ft" "${A[@]}"; N=$(grep -oE 'type-[0-9]+' "$T/type")
run door door j.json "$X" "$D" --offset "6 ft" --sill "0 ft" "${A[@]}"

row "Section 4, row 27: a verb with a word missing prints its own line, not the whole usage"
for v in trim check lines structure lineup; do run "bare-$v" "$v"; says "bare-$v" " $v <file>"; lacks "bare-$v" " sample <file>"; done
run usage
words=$(wc -w < "$T/usage"); long=$(awk '{ if (length($0) > m) m = length($0) } END { print m+0 }' "$T/usage")
if [ "$words" -lt 2800 ]; then ok "the whole usage is $words words (5,512 judged)"; else no "the whole usage is $words words (5,512 judged)"; fi
if [ "$long" -lt 500 ]; then ok "its longest line is $long characters (3,070 judged)"; else no "its longest line is $long characters (3,070 judged)"; fi
run bare-find find-walls; long=$(awk '{ if (length($0) > m) m = length($0) } END { print m+0 }' "$T/bare-find")
if [ "$long" -lt 1200 ]; then ok "find-walls: its longest line is $long characters"; else no "find-walls: its longest line is $long characters"; fi

row "Section 4, row 28: a thing is named; one that is not there is not in this job"
run gone show j.json wall-9999; says gone "Not in this job: wall-9999"; lacks gone "is not in the job"
run gone2 set j.json wall-9999 height "9 ft" --status Known --source tape; says gone2 "Not in this job: wall-9999"; lacks gone2 "no element"; lacks gone2 "a thing is given by its path"
says lines "on plane 1 [plane-0073] and plane 2 [plane-0074]"; lacks lines "on plane-0073 and plane-0074"
says show "job-0001  Sample whole house (not a real job)  [job]"; lacks show "job-0001  job-0001  [job]"

row "Section 4, row 29: a file that is not there, and one that is not a scan"
run none show none.json; says none "File not found: none.json"; lacks none "No such file"
printf 'hello\n' > "$T/bad.ply"; run ply find-walls j.json bad.ply --level "$L"; says ply "Not a scan file: bad.ply"; lacks ply "begins with the word ply"
run ply2 import scan j.json bad.ply --level "$L"; says ply2 "Not a scan file: bad.ply"; lacks ply2 "begins with the word ply"

row "Section 4, row 30: check says how many things it found"
says check "a.json: 3 things found"; lacks check "saving it back writes the same file"

row "Section 4, row 33: Known, Assumed or Unknown?"
run st1 set j.json "$X" height "9 ft" --status Sure --source tape; says st1 '"Sure": Known, Assumed or Unknown?'; lacks st1 "is not a status"
run st2 set j.json "$X" height "9 ft"; says st2 "--status: Known, Assumed or Unknown?"; lacks st2 "say whether"

row "Section 5, rows 5, 6 and 7: VIF list; Hard and Overlap; Within tolerance, Penetrations, Embedded"
says vif "VIF list (verify in field): 99 items, ~\$26,765.63 cost impact on 102 line items, each counted once."; lacks vif "rides on"; lacks vif "questions"
says vif "first-floor trunk, west, piece 2 of 3 [duct-0100] and soil stack [pipe-0246] overlap 3 1/2 in, on first floor"; lacks vif "in the same space"
says clashes "Hard clashes: 5 (2 Known, 3 to verify)"; lacks clashes "In the same space"
says clashes "first-floor trunk, west, piece 2 of 3 [duct-0100] and soil stack [pipe-0246]: overlap 3 1/2 in"; lacks clashes "in each other"
says clashes "Within tolerance (2 in or less, not a clash): 8 (6 Known, 2 to verify)"; lacks clashes "et against"
says clashes "Penetrations (a hole to cut): "; lacks clashes "Through a wall or a floor"
says clashes "Embedded in a floor or a wall (no hole to cut): "; lacks clashes "Laid in"
lacks clashes "finding"; lacks vif "finding"; lacks vif "Finding"

row "Section 6, row 38: an eave on one line; section 7, row 6: inches, not decimal feet"
says trim "eave 1 [eave-0077]: 42 LF, 9 in overhang. Corners counted twice: 1.125 SF."; lacks trim "0.75 ft"; lacks trim "lie over one another"

row "Section 6, row 39: a figure a wall has not"
run q line j.json "$X" Paint foo_area; says q 'No "foo area" on a wall.'; lacks q "is not a figure of this thing"; lacks q "foo_area"

row "Section 6, row 40: no allowance"
says price "Allowances: none."; lacks price "no allowance entered"

row "Section 6, rows 18 and 19: a door over a door, a window over its wall"
run over door j.json "$X" "$D" --offset "7 ft" --sill "0 ft" "${A[@]}"; says over "overlaps door 1"; lacks over "lie over each other"
run high window j.json "$X" "$N" --offset "15 ft" --sill "7 ft" "${A[@]}"; says high "head at 12 ft, wall is 9 ft"; lacks high "goes up"

row "Section 7: units as the trades write them, and every figure the one it was"
says estimate "~480 hr"; lacks estimate ".0000 hr"
says estimate "~9 pieces"; lacks estimate "9.00 piece "
says estimate "~13.2891 sheets"; lacks estimate "13.2891 sheet "
says show "2.088889 pails per 1,000 SF"; says show "1.48 rolls per 1,000 SF"; says show "2.7 lb per 1,000 SF"
# (The source of a factor is somebody's own words, kept as they were written: only the program's figures are read here.)
if grep -qE '(order factor: |ordered by the |production rate: )[^(]*: (~ )?0\.00[0-9]* [A-Za-z]+/' "$T/show"; then no "show has a factor nobody can read"; else ok "no factor under a hundredth is left as it was held"; fi
says estimate "Overhead at 10%"; says estimate "includes 5% waste"; if grep -qE '[0-9] %' "$T/estimate" "$T/price" || grep -qE 'waste: [^(]*: (~ )?[0-9.]+ %' "$T/show"; then no "a percent with a space before its sign"; else ok "no percent has a space before its sign"; fi
says takeoff "Duct     12x8 in"; says takeoff 'Duct     6" round'; lacks takeoff "12 in × 8 in"

row "Section 5, the rest: one word for one thing"
says estimate "SUB, GENERAL"
says takeoff "Elbow     12x8 in elbow: 1 EA"; lacks takeoff "Bend"
says takeoff "Placed on this level:"; lacks takeoff "Set down on this level:"
says show "assembly         General conditions"; lacks show "  condition  "
says show "in the catalog:"; lacks show "tool chest"
run div room-line j.json "$L" --points "10,0 10,16" "${A[@]}"; says div "1 room divider: "; lacks div "room line"
run opt options a.json; says opt "options sets two or three alternates side by side"; lacks opt "layouts"
run bare0 sample b0.json; run bare estimate b0.json; says bare "Unknown   ? overhead has not been entered"; lacks bare "no figure"
run est estimate j.json; says est "Nothing in this job has a line item."; lacks est "cost line"
run shp shape a.json "base cabinet"; says shp "a sample shape"; says shp "placed from them"; lacks shp "starter"; lacks shp "set down"

row "Section 8: this country's words"
run usage2 export; for w in metres coloured "plain colour"; do lacks usage2 "$w"; done

row "No figure moved: the job file is the one it was, and the price is"
says estimate "~\$355,347.19"; says estimate "~\$422,152.46"
}

case "$part" in all|w3) w3 ;; *) echo "no part $part: w3"; exit 1 ;; esac
printf '\n%s checks held, %s did not\n' "$held" "$bad"
[ "$bad" = 0 ] || exit 1
echo "words5 $part: done"
