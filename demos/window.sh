# What every window demonstration does with the real program: start it, find a button
# by the word on it, move the real pointer there and press the real button, type, and
# have the program save a picture of both windows.
#
# Sourced by a session script that runs under xvfb-run, with these set: APP (the
# program), T (a scratch folder), OUT (where the pictures go), ICD (the Vulkan driver).
#
# Where a button is comes from the program itself (BUILDOS_MAP): it writes the place
# of everything on screen that can be clicked, by the word on it. A button that is not
# on screen stops the session and is named in $T/missing.txt, which fails the
# demonstration. A place on the plan or on the model is still given in pixels: the plan
# is drawn about the middle of the window, at the scale the script says.
# A script of before the rename sets a name of the old spelling, which nothing reads now: it stops here (call 396).
for old in $(compgen -v PLUMBLINE_); do echo "window kit: $old is set; it is called BUILDOS_${old#PLUMBLINE_} now" >&2; exit 1; done
export VK_ICD_FILENAMES="$ICD" WGPU_BACKEND=vulkan BUILDOS_SHOTS="$OUT" BUILDOS_MAP="$T/map.txt"

# Waiting is on the window, not on the clock. With BUILDOS_MAP set the program writes beside the map
# (`<map>.frames`) how many frames it has drawn; a press is held until a frame has been drawn with it down, and what a
# press did is waited for until frames have been drawn after it is let go. A sleep that stays is a floor under that
# (an animation runs in the program's own time, and a fast machine draws its frames fast). A window that stops
# drawing is a failure: it is said plainly, the window is closed and the script ends.
frames() { local n; n="$(cat "$BUILDOS_MAP.frames" 2>/dev/null)"; case "$n" in ''|*[!0-9]*) echo 0;; *) echo "$n";; esac; }
# Until `$1` frames more than when this was called have been drawn, and at least `$2` seconds have gone (a floor).
drawn_for() {
  local n="$1" floor="${2:-0}" start now t0=$SECONDS
  start="$(frames)"
  [ "$floor" = 0 ] || sleep "$floor"
  while :; do
    now="$(frames)"
    [ "$now" -lt "$start" ] && start="$now"     # a program started again counts from its own zero
    [ "$now" -ge $((start + n)) ] && return 0
    if [ $((SECONDS - t0)) -ge "${DRAWN_CEILING:-120}" ]; then
      echo "the window has stopped drawing: $n frames wanted, $((now - start)) drawn in $((SECONDS - t0)) s (${BUILDOS_MAP}.frames reads $now)" | tee -a "$T/missing.txt" >&2
      close_window; exit 1
    fi
    sleep 0.05
  done
}
# `drawn [n]`: returns when the window has drawn n more frames (2 if not said).
drawn() { drawn_for "${1:-2}"; }
# A button held down until a frame has been drawn with it down (at least 0.3 s, as a hand holds it).
hold_button() { xdotool mousedown "$1"; drawn_for 2 0.3; xdotool mouseup "$1"; }
focus() { xdotool windowfocus "$(xdotool search --name 'BuildOS: model' | head -1)"; drawn_for 2 1; }
open_window() {
  rm -f "$BUILDOS_MAP.frames"
  "$APP" "$@" > "${LOG:-$T/app.log}" 2>&1 &
  APP_PID=$!
  for i in $(seq 1 60); do xdotool search --name "BuildOS: model" >/dev/null 2>&1 && break; sleep 1; done
  sleep 40   # the first frames are slow on a software renderer
  DRAWN_CEILING=300 drawn 5   # and it is drawing, or this is a window that never came
  focus
}
close_window() { kill "$APP_PID"; wait "$APP_PID" 2>/dev/null; }
# A picture of both windows. The pointer stays where it is: what it is over is part of
# the picture. `park` puts it on the model, clear of every panel and of the building.
shot() { xdotool key F12; drawn_for 3 12; }
# The model's picture is steadied over several frames (the camera in `scene.rs`), so a still taken a few frames after the job opens or a
# layer is switched is still closing on what it will be: two stills that are to be compared are each taken when it has settled. Forty
# frames and six seconds at least (call 520: at ten frames a door head read 2.6 of 255 off its settled self, at eighteen 1.9).
settle() { drawn_for "${1:-40}" 6; }
park() { xdotool mousemove 1000 800; drawn_for 2 1; }
# A key struck, and what it did waited for ($2 seconds at least, 3 frames).
strike() { xdotool key "$1"; drawn_for 3 "${2:-2}"; }
# A click held until a frame has been drawn with the button down.
click() { xdotool mousemove "$1" "$2"; drawn_for 2 1.5; hold_button 1; drawn_for 3 3; }
# A double-click as a hand makes one: the second press a frame after the first, so inside the half second the program tells
# a double-click by (its clock counts no frame for more than a quarter second), at a fast frame as at a slow one.
# `double_press` is the two presses where the pointer already is: the first is held until a frame has seen it down, the
# second as a click is. `double_click X Y` moves there first and waits after for what it did.
double_press() { xdotool mousedown 1; drawn_for 1; xdotool mouseup 1; xdotool mousedown 1; drawn_for 2 0.3; xdotool mouseup 1; }
double_click() { xdotool mousemove "$1" "$2"; drawn_for 2 2; double_press; drawn_for 3 8; }
where() { awk -F'\t' -v w="$1" -v n="$2" '$1==w && $2==n {print $3, $4}' "$BUILDOS_MAP" 2>/dev/null; }
found() {
  local at="" try
  for try in 1 2 3 4 5 6; do at="$(where "$1" "$2")"; [ -n "$at" ] && break; sleep 2; done
  if [ -z "$at" ]; then
    { echo "not on screen in the $1 window: $2"; echo "what is:"; awk -F'\t' -v w="$1" '$1==w {print "  " $2}' "$BUILDOS_MAP"; echo "scrolled away (name, way), as the program lists them:"; awk -F'\t' '$1=="away" {print "  " $2 ", " $3 " (wheel at " $4 " " $5 ")"}' "$BUILDOS_MAP"; echo "what stands in the left panel (name, y on screen):"; awk -F'\t' '$1=="model" && $3 < 270 {print "  " $2 ", " $4}' "$BUILDOS_MAP"; echo "the boxes that float (x y w h):"; awk -F'\t' '$1=="float" {print "  " $3, $4, $5, $6}' "$BUILDOS_MAP"; } >> "$T/missing.txt"
    close_window; exit 1
  fi
  # And it has to be holding still: a panel still moving under the wheel, on a machine
  # whose frames are slower than this script's waits, is listed where it was a frame
  # ago, and the click lands a row off (2026-11-16: a price typed on its line of the
  # sheet selected the row instead, twice, with the compiler running beside it).
  # The two readings have two drawn frames between them, not a second by the clock (call 520): where a frame took longer than the
  # wait, both read the same stale place, and a click meant for the last row of a card landed under the card, on the ground.
  # A control that was listed and then is not (its panel was laid out again and it is scrolled off) has no place: the place it had is
  # never given, or the click lands where it was, on the ground (call 545: gablew pressed Work, Gable showed for a frame at the panel's
  # foot, the panel grew shorter, and the click on the kept place said "Nothing selected."). `found` ends 2 with nothing said, and
  # `on` turns the wheel for it as it does for any control scrolled away.
  local again gone=0
  for try in 1 2 3 4 5 6; do
    drawn_for 2 1.2; again="$(where "$1" "$2")"
    [ "$again" = "$at" ] && { gone=0; break; }
    if [ -n "$again" ]; then at="$again"; gone=0; else gone=1; fi
  done
  if [ "$gone" = 1 ] && [ -z "$(where "$1" "$2")" ]; then echo "listed, then gone from the $1 window: $2" >&2; return 2; fi
  echo "$at"
}
# A button, a row or a field of the model window, by the word on it.
# One that a panel has scrolled out of sight is brought on screen with the wheel first,
# as a person would: the program's list says which way it lies ("away", down or up) and
# leaves it out of what can be clicked until it shows.
away() { awk -F'\t' -v n="$1" '$1=="away" && $2==n {print $3}' "$BUILDOS_MAP" 2>/dev/null | head -1; }
# Where to turn the wheel for it: a place inside the panel that clips it, as the program says (the left panel's 120 400 when it says nothing).
away_at() { local at; at="$(awk -F'\t' -v n="$1" '$1=="away" && $2==n && $4!="" {print $4, $5}' "$BUILDOS_MAP" 2>/dev/null | head -1)"; echo "${at:-120 400}"; }
# The way to a control that is in a menu that is shut (call 242, point 3): the program writes `way<TAB>control<TAB>opener` for each, and `on` presses
# the opener (itself reached the same way, if it must be), waits for a drawn frame, and then presses the control, as a person does. A control with
# no way that is not in view is still the failure `found` writes.
way_of() { awk -F'\t' -v n="$1" '$1=="way" && $2==n {print $3}' "$BUILDOS_MAP" 2>/dev/null | head -1; }
on() {
  local at n=0 way opener
  [ -n "$(where model "$1")" ] || sleep 3
  if [ -z "$(where model "$1")" ]; then
    opener="$(way_of "$1")"
    if [ -n "$opener" ]; then echo "the way to $1 is through $opener" >&2; on "$opener"; drawn_for 3 1; fi
  fi
  local round held
  for round in 1 2 3 4; do
    while [ -z "$(where model "$1")" ] && [ "$n" -lt 40 ]; do
      way="$(away "$1")"; [ -n "$way" ] || break
      xdotool mousemove $(away_at "$1"); drawn_for 1 0.5; xdotool click "$([ "$way" = down ] && echo 5 || echo 4)"; drawn_for 2 2; n=$((n + 1))
    done
    at="$(found model "$1")"; held=$?
    [ "$held" = 0 ] && break
    # Listed and gone again: the wheel once more. Four times over, it is a failure, written where `found` writes its own.
    if [ "$held" = 2 ] && [ "$round" = 4 ]; then echo "listed and gone, four times over, in the model window: $1" >> "$T/missing.txt"; close_window; exit 1; fi
    [ "$held" = 2 ] || exit 1
    drawn_for 2 1
  done
  click $at
}
# The same, in the sheet window. The keyboard goes back to the model window after. A page under the sheet's "More" tab is reached as a person reaches
# it (call 487, point 5): the program writes `way<TAB>sheet <page><TAB>More`, "sheet" before the name so that it is not the model window's tool of that name.
sheet() {
  local at opener
  if [ -z "$(where sheet "$1")" ]; then
    opener="$(way_of "sheet $1")"
    if [ -n "$opener" ]; then echo "the way to the sheet's $1 is through $opener" >&2; at="$(found sheet "$opener")" || exit 1; click $at; focus; fi
  fi
  at="$(found sheet "$1")" || exit 1; click $at; focus
}
# A row or a figure of the sheet brought on screen with the wheel, a step at a time
# (5 is down, 4 is up), then clicked.
sheet_at() {
  local n=0 way="${2:-5}" back
  while [ -z "$(where sheet "$1")" ] && [ "$n" -lt 40 ]; do xdotool mousemove 2000 600; drawn_for 1 0.5; xdotool click "$way"; drawn_for 2 1.5; n=$((n + 1)); done
  # Not that way: it lies the other way (the sheet's lines are in the order of their
  # divisions, and a line is not always where a script written before that put it).
  back=$([ "$way" = 5 ] && echo 4 || echo 5); n=0
  while [ -z "$(where sheet "$1")" ] && [ "$n" -lt 80 ]; do xdotool mousemove 2000 600; drawn_for 1 0.5; xdotool click "$back"; drawn_for 2 1.5; n=$((n + 1)); done
  sheet "$1"
}
# A row of the model window's left panel brought on screen with the wheel, then clicked.
on_at() {
  local n=0
  # The program says where a control is that is in a menu that is shut (its way) or scrolled out of a panel (its away): `on` does what a person does.
  if [ -n "$(where model "$1")" ] || [ -n "$(way_of "$1")" ] || [ -n "$(away "$1")" ]; then on "$1"; return; fi
  while [ -z "$(where model "$1")" ] && [ "$n" -lt 30 ]; do xdotool mousemove 120 600; drawn_for 1 0.5; xdotool click "${2:-5}"; drawn_for 2 1.5; n=$((n + 1)); done
  on "$1"
}
# The same on the right panel (what is selected, and an item's own panel): the wheel
# over that panel until the control is on screen, down unless a second word says up (4).
on_right() {
  local n=0
  if [ -n "$(where model "$1")" ] || [ -n "$(way_of "$1")" ] || [ -n "$(away "$1")" ]; then on "$1"; return; fi
  while [ -z "$(where model "$1")" ] && [ "$n" -lt 30 ]; do xdotool mousemove 1450 500; drawn_for 1 0.5; xdotool click "${2:-5}"; drawn_for 2 1.5; n=$((n + 1)); done
  on "$1"
}
# The plan as it lies on screen, from the program: where its zero is and how many pixels
# a foot is. There only on the plan view, once the view has come to rest.
plan_line() { awk -F'\t' '$1=="plan" {print $2, $3, $4}' "$BUILDOS_MAP" 2>/dev/null; }
# A place on the plan, in feet east and north, as a pixel on screen; and a pixel as feet.
plan_px() {
  local x0 y0 k d; read -r x0 y0 k <<<"$(plan_line)"
  d="$(awk -v x0="$x0" -v y0="$y0" -v k="$k" -v e="$1" -v n="$2" 'BEGIN { printf "%d %d", x0 + e * k + 0.5, y0 - n * k + 0.5 }')"
  echo "plan place ($1, $2) ft is the dot $d" >&2    # said, as the model places are (call 250), so that a run's log says where each went
  echo "$d"
}
plan_ft() { local x0 y0 k; read -r x0 y0 k <<<"$(plan_line)"; awk -v x0="$x0" -v y0="$y0" -v k="$k" -v x="$1" -v y="$2" 'BEGIN { printf "%.4f %.4f", (x - x0) / k, (y0 - y) / k }'; }
# A click at a place on the plan given in feet east and north.
at() { if [ -z "$(plan_line)" ]; then echo "the plan is not on screen, or the view has not come to rest: no place for $1, $2" >> "$T/missing.txt"; close_window; exit 1; fi; click $(plan_px "$1" "$2"); }
# A place on the house or the ground in the model view, given in feet (east, north, up of the job's own zero), as a dot of the
# window (call 250). Where a thing stands on the screen depends on how the view frames the house, so a script says where the thing
# IS and the kit asks the program where the view stands: the program writes the view's pose beside the map (`<map>.view`, one line
# a frame it moves: the eye, what it looks at, the tilt, the turn), and the dot is worked from the last of them, once it has come to
# rest. The view's own zero is the middle of the job on plan (the middle of everything the job draws, the roof's edge included),
# which a script says in MODEL_ORIGIN as "east north", in feet; the kit does not guess it.
#   place_dot E N U       prints "x y"; or, when the view has not come to rest, the place is behind the eye or is off the window,
#                         says so in $T/missing.txt and returns 1
#   place_xy E N U        the same, in PX and PY; stops the session and closes the window, as `at` does, when there is no dot
#   at_model E N U        a click on that place; model_to E N U: the pointer on it
#   place_box NAME E N U E N U   the two places as a box of the window, in BX0 BY0 BX1 BY1 and in $T/box-NAME ("x0 y0 x1 y1"), for a
#                         picture read after the window is closed
# The arithmetic is the one demos/navw.sh read its checks with, which now takes it from here.
place_lib() {
  cat <<'PY'
import math, os, sys
FOV = 0.698_131_7
W, H = 1600.0, 960.0
ORIGIN = tuple(float(s) for s in os.environ.get("MODEL_ORIGIN", "").split()) or None   # the middle of the building on plan: the view's origin
def parse(line):
    f = line.rstrip("\n").split("\t")
    return dict(t=float(f[1]), eye=tuple(map(float, f[2].split())), at=tuple(map(float, f[3].split())), d=float(f[4]), tilt=float(f[5]), turn=float(f[6]), flying=(f[7] == "flying"), real=float(f[8]) if len(f) > 8 else 0.0)
def views(path):
    try:
        return [parse(l) for l in open(path) if l.startswith("view\t")]
    except OSError:
        return []
def last(path):
    v = views(path)
    return v[-1] if v else None
def sub(a, b): return (a[0]-b[0], a[1]-b[1], a[2]-b[2])
def dot(a, b): return a[0]*b[0] + a[1]*b[1] + a[2]*b[2]
def cross(a, b): return (a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0])
def norm(a):
    l = math.sqrt(dot(a, a)); return (a[0]/l, a[1]/l, a[2]/l)
def basis(v):
    f = norm(sub(v["at"], v["eye"])); up = (0, 0, -1) if v["tilt"] > 85.9 else (0, 1, 0)
    r = norm(cross(f, up)); u = cross(r, f); return f, r, u
def project(v, p):
    f, r, u = basis(v); d = sub(p, v["eye"]); z = dot(d, f)
    if z <= 0: return None
    t = math.tan(FOV / 2)
    return ((dot(d, r) / (z * t * W / H) + 1) / 2 * W, (1 - dot(d, u) / (z * t)) / 2 * H)
def ray(v, px, py):
    f, r, u = basis(v); t = math.tan(FOV / 2)
    nx, ny = px / W * 2 - 1, 1 - py / H * 2
    return v["eye"], norm(tuple(f[i] + r[i]*nx*t*W/H + u[i]*ny*t for i in range(3)))
def ray_box(o, d, lo, hi):
    t0, t1 = 0.0, 1e9
    for i in range(3):
        if abs(d[i]) < 1e-12:
            if o[i] < lo[i] or o[i] > hi[i]: return None
        else:
            a, b = (lo[i]-o[i])/d[i], (hi[i]-o[i])/d[i]
            if a > b: a, b = b, a
            t0, t1 = max(t0, a), min(t1, b)
    return t0 if t0 <= t1 else None
def view_of(x, y, z): return (x - ORIGIN[0], z, -(y - ORIGIN[1]))
PY
}
# What `place_dot` runs: the library and one verb, `dot VIEWFILE E N U`.
place_py() {
  place_lib
  cat <<'PY'
if __name__ == "__main__":
    v = last(sys.argv[2])
    e, n, u = map(float, sys.argv[3:6])
    if v is None: print("the program has written no view yet"); sys.exit(1)
    if v["flying"]: print("the view is still flying"); sys.exit(1)
    if ORIGIN is None: print("the middle of the job on plan (MODEL_ORIGIN) is not said"); sys.exit(1)
    p = project(v, view_of(e, n, u))
    if p is None: print("it is behind the eye"); sys.exit(1)
    if not (0 <= p[0] < W and 0 <= p[1] < H): print(f"it is off the window, at {round(p[0])} {round(p[1])}"); sys.exit(1)
    print(round(p[0]), round(p[1]))
PY
}
[ ! -d "${T:-/nonexistent}" ] || place_py > "$T/place.py"
# The view at rest: no new line of `<map>.view` for two looks, two seconds apart (a wheel's ease and a flight write a line a frame).
view_rest() {
  local v="$BUILDOS_MAP.view" a b n=0 same=0
  a=$([ -f "$v" ] && wc -l < "$v" || echo 0)
  while [ $n -lt 40 ] && [ $same -lt 2 ]; do
    sleep 2; b=$([ -f "$v" ] && wc -l < "$v" || echo 0)
    if [ "$a" = "$b" ]; then same=$((same + 1)); else same=0; a=$b; fi
    n=$((n + 1))
  done
}
# The way the view is turned, in degrees, -180 to 180, as the program says it (the last line of `<map>.view`).
view_turn() { awk -F'\t' '$1=="view" {t=$7} END {print t}' "$BUILDOS_MAP.view" 2>/dev/null; }
# turn_to DEGREES: the view turned to that way by the Left and Right arrows, the short way round, to within 6 degrees. A held
# arrow turns the view by the time its frames count for, and no frame counts for more than a tenth of a second: a hold of 1.2
# seconds is two frames where a frame takes half a second (14.9 degrees, measured seven times of seven) and one frame where it
# takes a little longer (half that). demos/gableendw.sh counted six holds, came half way to the wall it was to show in such
# runs, and picked the roof's edge for it. So the turn is asked of the program after each press, and the arrow is held while
# the way is far and tapped while it is near.
# turn_by DEGREES: the same, from where the view is now (less is to the left, as the Left arrow turns it).
turn_to() {
  local want="$1" now d far k n=0
  while [ $n -lt 80 ]; do
    view_rest; now="$(view_turn)"
    [ -n "$now" ] || { echo "no turn to $want degrees: the program has written no view" >> "$T/missing.txt"; close_window; exit 1; }
    d="$(python3 -I -c 'import sys; print(round((float(sys.argv[1]) - float(sys.argv[2]) + 180) % 360 - 180))' "$want" "$now")"
    far="${d#-}"; k=Right; [ "$d" -ge 0 ] || k=Left
    [ "$far" -gt 6 ] || { echo "the view is turned to $now degrees (asked for $want)" >&2; return 0; }
    focus
    if [ "$far" -gt 30 ]; then xdotool keydown $k; sleep 1.2; xdotool keyup $k
    elif [ "$far" -gt 12 ]; then xdotool keydown $k; sleep 0.4; xdotool keyup $k
    else xdotool key $k; fi
    n=$((n + 1))
  done
  echo "the view did not come to $want degrees: it is at $(view_turn)" >> "$T/missing.txt"; close_window; exit 1
}
turn_by() { local now; view_rest; now="$(view_turn)"; turn_to "$(python3 -I -c 'import sys; print(round((float(sys.argv[1]) + float(sys.argv[2]) + 180) % 360 - 180))' "${now:-0}" "$1")"; }
place_dot() {
  local out
  view_rest
  if ! out="$(python3 -I "$T/place.py" dot "$BUILDOS_MAP.view" "$1" "$2" "$3" 2>&1)"; then
    echo "no dot for the place $1 ft east, $2 ft north, $3 ft up: $out" >> "$T/missing.txt"; return 1
  fi
  echo "place ($1, $2, $3) ft is the dot $out" >&2
  echo "$out"
}
place_xy() { local d; d="$(place_dot "$1" "$2" "$3")" || { close_window; exit 1; }; read -r PX PY <<<"$d"; }
at_model() { place_xy "$1" "$2" "$3"; click "$PX" "$PY"; }
model_to() { place_xy "$1" "$2" "$3"; xdotool mousemove "$PX" "$PY"; }
place_box() {
  local a b
  a="$(place_dot "$2" "$3" "$4")" || { close_window; exit 1; }
  b="$(place_dot "$5" "$6" "$7")" || { close_window; exit 1; }
  read -r BX0 BY0 <<<"$a"; read -r BX1 BY1 <<<"$b"
  if [ "$BX0" -gt "$BX1" ]; then local t=$BX0; BX0=$BX1; BX1=$t; fi
  if [ "$BY0" -gt "$BY1" ]; then local t=$BY0; BY0=$BY1; BY1=$t; fi
  echo "$BX0 $BY0 $BX1 $BY1" > "$T/box-$1"
}
# Shift held with a click: adds the thing to what is selected, or takes it out (call 169).
shift_click() { xdotool mousemove "$1" "$2"; drawn_for 2 1.5; xdotool keydown shift; drawn_for 2 0.8; hold_button 1; drawn_for 2 0.8; xdotool keyup shift; drawn_for 3 3; }
shift_at() { if [ -z "$(plan_line)" ]; then echo "the plan is not on screen, or the view has not come to rest: no place for $1, $2" >> "$T/missing.txt"; close_window; exit 1; fi; shift_click $(plan_px "$1" "$2"); }
esc() { xdotool key Escape; drawn_for 3 2; }
# Typed, then Enter. With a second word, a picture is taken before the Enter.
typed() { xdotool type --delay 250 -- "$1"; drawn_for 2 1; if [ -n "${2:-}" ]; then shot; fi; xdotool key Return; drawn_for 3 3; }
# A tool taken in hand; with a second word, what it draws with, typed into its fields
# (a comma goes on to the next field, as Tab does).
# A tool picked again shows the sizes it will place (DECISIONS.md call 64): with nothing
# new to type, Enter keeps them as they were.
tool() {
  on "$1"; drawn_for 2 2
  if [ -n "${2:-}" ]; then typed "$2" "${3:-}"
  elif awk -F'\t' '$1=="model" && $2 ~ / field$/' "$BUILDOS_MAP" 2>/dev/null | grep -q .; then xdotool key Return; drawn_for 3 3
  fi
}
# A length: the pointer shows the way, the first digit opens the field, and the rest is
# typed once the field is up (on a software renderer the frame that draws a new field is
# slow, and keys typed during it are lost).
len() { xdotool mousemove "$1" "$2"; drawn_for 2 2; xdotool type "${3:0:1}"; drawn_for 3 3; xdotool type --delay 250 "${3:1}"; drawn_for 2 1; if [ -n "${4:-}" ]; then shot; fi; xdotool key Return; drawn_for 3 4; }
# A laser in keyboard mode: the reading typed in one burst, then the key it is set to send.
laser() { xdotool type --delay 20 -- "$1"; xdotool key "$2"; drawn_for 3 4; }
