# The made-up sheets of demos/facewalls.md (every size invented): facewalls.py bare|border|double|shell <out.pdf>
# The page is written by tools/made-up-plan.py's own writer; only what is drawn on it is ours.
import os, sys
which, out = sys.argv[1:3]
tool = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tools", "made-up-plan.py")
plan = {"__file__": tool, "__name__": "made_up_plan"}
exec(open(tool).read().split("def pictures")[0], plan)   # its page writer, and not the files it writes when run
K, X, Y = 18.0, 36.0, 126.0            # points a foot; the house's southwest outside corner on the page
ops = ["0 G 0.6 w"]
def box(x0, y0, x1, y1): ops.append(f"{x0} {y0} m {x1} {y0} l {x1} {y1} l {x0} {y1} l h S")
def line(x0, y0, x1, y1): ops.append(f"{x0} {y0} m {x1} {y1} l S")
W, H, T = 40 * K, 24 * K, 0.5 * K
box(X, Y, X + W, Y + H)                 # the outside face
box(X + T, Y + T, X + W - T, Y + H - T) # the inside face
if which != "shell":
    for x in (24.0, 24.375):            # the partition, 4 1/2 in
        line(X + x * K, Y + T, X + x * K, Y + H - T)
if which == "border":
    box(9, 9, 783, 603)
if which == "double":
    box(6, 6, 786, 606); box(12, 12, 780, 600)
if which in ("border", "double"):       # the title block
    box(500, 20, 770, 95); line(500, 45, 770, 45); line(500, 70, 770, 70)
plan["content"] = lambda: "\n".join(ops).encode("latin-1")
open(out, "wb").write(plan["pdf"]())
