#!/usr/bin/env python3
# What a map (BUILDOS_MAP) says stands on the model window: is a message's first words on screen, on the card or on the
# strip, and does the card lie on no other floating thing (contract 472S, points 1 and 3).
#   onscreen.py MAP "first words"        the words are read on screen, on a card or strip of their own
#   onscreen.py MAP --clear              no floating thing lies on the picked thing (docs/VISUAL.md G14), 0 dots over
#   onscreen.py MAP --off-plan E0 N0 E1 N1 "first words"   on a plan, the card or strip with those words lies off the box (E0, N0) to (E1, N1) ft
import sys

def rows(path):
    out = []
    for line in open(path, encoding="utf-8"):
        out.append(line.rstrip("\n").split("\t"))
    return out

def box_of(r, words):
    """The box of the card or strip that the words are drawn on, and the floating boxes."""
    shown = [f for f in r if f[0] == "type" and f[1] == "model" and words.lower() in f[8].lower()]
    if not shown:
        sys.exit(f"FAIL: not on screen: {words}")
    x, y, w, h = (float(v) for v in shown[0][4:8])
    floats = [tuple(float(v) for v in f[2:6]) for f in r if f[0] == "float" and f[1] == "model"]
    inside = [b for b in floats if b[0] - 1 <= x and x + w <= b[0] + b[2] + 1 and b[1] - 1 <= y and y + h <= b[1] + b[3] + 1]
    if not inside:
        sys.exit(f"FAIL: the words stand on no card: {words}")
    return min(inside, key=lambda b: b[2] * b[3]), floats

def off_plan(r, e0, n0, e1, n1, words):
    x0, y0, k = next((float(f[1]), float(f[2]), float(f[3])) for f in r if f[0] == "plan")
    left, right, top, bottom = x0 + e0 * k, x0 + e1 * k, y0 - n1 * k, y0 - n0 * k
    (x, y, w, h), _ = box_of(r, words)
    ow, oh = min(right, x + w) - max(left, x), min(bottom, y + h) - max(top, y)
    if ow > 1 and oh > 1:
        sys.exit(f"FAIL: \"{words}\" at {x:.0f},{y:.0f} {w:.0f}x{h:.0f} lies {ow:.0f}x{oh:.0f} dots on the house on the plan")
    print(f"    off the house on the plan ({e0:g},{n0:g}) to ({e1:g},{n1:g}) ft: {words}")

def clear(r):
    sel = [f for f in r if f[0] == "selected"]
    if not sel:
        sys.exit("FAIL: nothing is picked on this screen")
    name, cx, cy, w, h = sel[0][1], *(float(v) for v in sel[0][2:6])
    left, top, right, bottom = cx - w / 2, cy - h / 2, cx + w / 2, cy + h / 2
    over = []
    for f in r:
        if f[0] == "float" and f[1] == "model":
            x, y, bw, bh = (float(v) for v in f[2:6])
            ow, oh = min(right, x + bw) - max(left, x), min(bottom, y + bh) - max(top, y)
            if ow > 1 and oh > 1:
                over.append(f"a floating thing at {x:.0f},{y:.0f} {bw:.0f}x{bh:.0f} lies {ow:.0f}x{oh:.0f} dots on {name}")
    if over:
        sys.exit("FAIL: " + "; ".join(over))
    print(f"    nothing floats on the picked thing ({name}, {w:.0f}x{h:.0f} dots)")

def main():
    path, words = sys.argv[1], sys.argv[2]
    r = rows(path)
    if words == "--off-plan":
        off_plan(r, *(float(v) for v in sys.argv[3:7]), sys.argv[7])
        return
    if words == "--clear":
        clear(r)
        return
    card, floats = box_of(r, words)
    cards = [tuple(float(v) for v in f[2:6]) for f in r if f[0] == "message" and f[1] == "model"]
    for b in floats:
        if all(abs(a - c) < 2 for a, c in zip(b, card)):
            continue
        over_w = min(card[0] + card[2], b[0] + b[2]) - max(card[0], b[0])
        over_h = min(card[1] + card[3], b[1] + b[3]) - max(card[1], b[1])
        if over_w > 1 and over_h > 1:
            sys.exit(f"FAIL: the card of \"{words}\" lies {over_w:.0f} x {over_h:.0f} dots on another floating thing at {b}")
    kind = "card" if any(all(abs(a - c) < 2 for a, c in zip(c0, card)) for c0 in cards) else "strip"
    print(f"    on screen ({kind}), clear of every other floating thing: {words}")

if __name__ == "__main__":
    main()
