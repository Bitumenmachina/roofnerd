#!/usr/bin/env python3
# Two pictures of the model window read at named places (demos/places.md; calls 490 and 492): white trim on light siding is mostly
# under what a count of strong dots sees, and a mean over the whole window drowns it, so each place is read by itself.
#   places.py seen LIMIT A.png B.png FOLDER name ...   at each place the pictures differ by more than LIMIT
#   places.py same LIMIT A.png B.png FOLDER name ...   at each place they differ by LIMIT at most
#   places.py view A.txt B.txt                         the two were taken from one place (the program's own view lines)
# A place is FOLDER/box-<name>, the dots `place_box` (demos/window.sh) asked of the program. The difference at a dot is the greatest of
# red, green and blue, of 255; a place is the mean over all its dots.
import sys

def view(path):
    f = open(path).read().rstrip("\n").split("\t")
    return [float(v) for part in f[2:7] for v in part.split()]

def main(a):
    if a[0] == "view":
        p, q = view(a[1]), view(a[2])
        far = max(abs(x - y) for x, y in zip(p, q)) if len(p) == len(q) == 9 else float("inf")
        print(("  ok   " if far <= 0.01 else "  FAIL ") + f"taken from one place: the view differs by {far:.4f} at most (feet, degrees)")
        return far <= 0.01
    import numpy as np
    from PIL import Image
    how, limit, folder, names = a[0], float(a[1]), a[4], a[5:]
    p, q = (np.asarray(Image.open(f).convert("RGB")).astype(int) for f in a[2:4])
    if how not in ("seen", "same") or not names or p.shape != q.shape:
        sys.exit("FAIL: places.py: seen or same, two pictures of one size, and a place or more")
    ok = True
    for name in names:
        x0, y0, x1, y1 = map(int, open(f"{folder}/box-{name}").read().split())
        inside = 0 <= x0 and 0 <= y0 and x1 < p.shape[1] and y1 < p.shape[0]
        if not inside:
            print(f"  FAIL {name}: the place is not on the picture ({x0} {y0} {x1} {y1})"); ok = False; continue
        d = float(np.abs(p[y0:y1 + 1, x0:x1 + 1] - q[y0:y1 + 1, x0:x1 + 1]).max(axis=2).mean())
        good = d > limit if how == "seen" else d <= limit
        ok = ok and good
        print(("  ok   " if good else "  FAIL ") + f"{name}: mean difference {d:.2f} of 255 over {x1 - x0 + 1} by {y1 - y0 + 1} dots ({'over ' if how == 'seen' else ''}{limit:g}{' wanted' if how == 'seen' else ' at most'})")
    return ok

if __name__ == "__main__":
    sys.exit(0 if main(sys.argv[1:]) else 1)
