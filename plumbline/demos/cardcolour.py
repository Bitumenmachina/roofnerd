# What a message card's colour says (call 178 item 5): the colour of its bar and first line, read
# off the picture the window saved. Blue: a question, or the next thing to type. Amber: a caution.
# Red: refused or wrong. Plain: done, said in ink with no bar of colour (call 248: green is off the
# glass; call 255, point 2). The inks are the ones the window draws them in (theme.rs: accent, amber,
# red, as call 248 point 6 darkened them to read at 4.5 to 1); how near a dot must be is not changed.
# Usage: CARD_BOX=x0,y0,x1,y1 cardcolour.py <picture> <word> [<picture> <word> ...]
# CARD_BOX is the card's box at the moment of the picture, from the `message` line of the program's map.
import os, sys
from PIL import Image
INKS = {"blue": (0x1A, 0x44, 0xC2), "amber": (0x70, 0x43, 0x06), "red": (0xA8, 0x2B, 0x20)}
def read(path):
    # The card's bar is a column of its colour, 4 pixels wide and as tall as the card: the longest
    # vertical run of each ink in one column is read (a button's blue edge, or the red of a dashed
    # wall on the plan below, is not a run that long).
    # Where the card is, is asked of the program (call 250; call 254, point 4): no box, no reading.
    if not os.environ.get("CARD_BOX"): sys.exit("FAIL: cardcolour.py was not told where the card is (CARD_BOX, from the map's message line)")
    box = tuple(int(v) for v in os.environ["CARD_BOX"].split(","))
    # (call 269, point 3) Only the card's left 32 dots are read: its round mark stands there, and blue words further along
    # (a stroke of a letter is 8 to 14 tall) are not a card's tone.
    box = (box[0], box[1], min(box[2], box[0] + 32), box[3])
    im = Image.open(path).convert("RGB").crop(box)
    w, h = im.size
    px = im.load()
    best = {k: 0 for k in INKS}
    for x in range(w):
        run = {k: 0 for k in INKS}
        for y in range(h):
            for k, c in INKS.items():
                if all(abs(px[x, y][i] - c[i]) <= 14 for i in range(3)):
                    run[k] += 1
                    best[k] = max(best[k], run[k])
                else:
                    run[k] = 0
    top = max(best, key=best.get)
    # (call 268, point 5) The run asked is 8, not 20: the card's round mark is 10 across at the default lettering, a button's
    # edge is one or two tall; the box is still the card's own, from the map.
    return (top if best[top] >= 8 else "plain"), best
ok = True
a = sys.argv[1:]
for path, want in zip(a[::2], a[1::2]):
    got, n = read(path)
    good = got == want
    ok = ok and good
    print("    card in %s: %s, wanted %s %s (longest vertical run of its ink, in pixels: %s)" % (path.split("/")[-2] + "/" + path.split("/")[-1], got, want, "as wanted" if good else "FAIL", n))
sys.exit(0 if ok else 1)
