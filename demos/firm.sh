#!/usr/bin/env bash
# A row is no surer than the thing it is on (call 469 points 1 and 2, contract 469A; the figures are in demos/firm.md,
# counted by hand before it was built). Every name and price is made up.
# Run from the root:  demos/firm.sh      BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
first() { grep -oE '[a-z]+-[0-9]{4}' <<<"$1" | head -1; }
K=(--status Known --source made-up); A=(--status Assumed --source made-up)

# ---- the small job
J="$T/small.json"
"$P" new "$J" "Two made-up walls (not a real job)" >/dev/null
LEVEL="$(first "$("$P" level "$J" Main --elevation "0 ft" --height "9 ft" "${K[@]}")")"
WT="$(first "$("$P" type "$J" wall "Six" --thickness "6 in" "${K[@]}")")"
W1="$(first "$("$P" wall "$J" "$LEVEL" "$WT" --points "0,0 10,0" --height "9 ft" "${A[@]}")")"
W2="$(first "$("$P" wall "$J" "$LEVEL" "$WT" --points "0,20 10,20" --height "9 ft" "${K[@]}")")"
line() { local n=(); [[ "$3" =~ ^[0-9.]+$ ]] && n=(--status Known --source "made-up count"); "$P" line "$J" "$1" "$2" "$3" "${n[@]}" --division "$4" >/dev/null && "$P" cost-type "$J" "$1" subcontract --line "$2" >/dev/null; }
line "$W1" "Paint, two coats" 3 9
line "$W1" "Skim coat" net_area 9
line "$W2" "Paint, two coats" 3 9
line job-0001 "Cleanup" 1 1
"$P" export subcontractor "$J" "$T/s.csv" >/dev/null
"$P" export page "$J" "$T/s.html" --for subcontractor >/dev/null

# ---- the samples
# h3 is h with the service conduit's elbow put under Division 15, as the sample had it until contract 488F2: an electrical line under it.
for h in h h2 h3; do
  "$P" sixteen "$T/$h.json" $([ $h = h2 ] && echo --assembled) >/dev/null
  [ $h = h3 ] && "$P" division "$T/h3.json" fitting-0259 15 --line "Fitting, installed" >/dev/null
  "$P" export page "$T/$h.json" "$T/$h-arch.html" --for architect >/dev/null
  "$P" export page "$T/$h.json" "$T/$h-owner.html" --for owner >/dev/null
  "$P" export page "$T/$h.json" "$T/$h-pm.html" --for pm >/dev/null
  for d in 15 16; do
    "$P" export subcontractor "$T/$h.json" "$T/$h-$d.csv" --division $d >/dev/null
    "$P" export page "$T/$h.json" "$T/$h-$d.html" --for subcontractor --division $d >/dev/null
  done
  "$P" proposal "$T/$h.json" > "$T/$h-proposal.txt"
done

cat > "$T/read.py" <<'PY'
import collections, csv, html, re, sys
t = sys.argv[1]
def read(n): return open(f"{t}/{n}", encoding="utf-8").read()
def words(s): return re.sub(r"\s+", " ", html.unescape(re.sub(r"<(script|style)\b.*?</\1>|<[^>]+>", " ", s, flags=re.S)))
def request(n):
    rows = list(csv.reader(open(f"{t}/{n}")))
    head = next(i for i, r in enumerate(rows) if r and r[0] == "Ref")
    body = []
    for r in rows[head + 1:]:
        if not any(r): break
        body.append(dict(zip(rows[head], r)))
    return rows, body
# A request names a thing by its number (call 464); the pages place it by its path.
def number(path): return re.sub(r"^(?:[a-z]+-0*|n)", "", path)  # "n17" on a page handed out (482P)
def rows_of(page, which):
    # A finding stands under its own heading (call 474) and is not one of the things to verify.
    return re.findall(r'<div class="row (?!finding)[^"]*" data-row="%s"(?: data-sure="(\w+)")?(?: data-at="([^"]*)")?' % which, page)
def say(point, ok, said):
    print(("PASS " if ok else "FAIL ") + point + ": " + said); return ok
ok = True
# f1: the small job
rows, body = request("s.csv")
got = [(b["Where"], b["Scope"], b["How sure"]) for b in body]
want = [("wall 1", "Paint, two coats", "Assumed"), ("wall 1", "Skim coat", "Assumed"), ("wall 2", "Paint, two coats", "Known"), ("the job", "Cleanup", "Known")]
ok &= say("f1", sorted(got) == sorted(want), "the small job's rows: %s" % got)
said = "2 rows are on things still to verify on site"
ok &= say("f2", sum(r == [said] for r in rows) == 1 and words(read("s.html")).count(said) == 1, "said once on the request and his page: %r" % said)
ok &= say("f2", "$" not in read("s.csv") and "$" not in words(read("s.html")), "no dollar of ours on either")
# f3: the samples, row for row against the architect's page
for h, d in (("h", 15), ("h", 16), ("h2", 15), ("h2", 16), ("h3", 15), ("h3", 16)):
    arch = read(f"{h}-arch.html")
    thing = {number(at): sure or "Known" for sure, at in rows_of(arch, "drawn")}
    listed = {number(p) for _, at in rows_of(arch, "verify") for p in at.split()}
    rows, body = request(f"{h}-{d}.csv")
    order = ["Known", "Assumed", "Unknown"]
    paths = [b["Ref"].split()[1].rstrip(":") for b in body]
    want = [thing[p] for p in paths]
    got = [b["How sure"] for b in body]
    bad = [(b["Ref"], g, w) for b, g, w in zip(body, got, want) if g != w]
    c = collections.Counter(got)
    ok &= say("f3", not bad and (h, d) not in (("h", 15), ("h3", 15)) or (not bad and [c[x] for x in order] == [78, 64 + (h == "h3"), 5]), "%s division %d: %d rows, %s; %d differ from the architect's page %s" % (h, d, len(got), dict(c), len(bad), bad[:2]))
    page = read(f"{h}-{d}.html")
    mine = {ref: sure or "Known" for sure, ref in re.findall(r'data-row="scope"(?: data-sure="(\w+)")?[^>]*?data-ref="([^"]*)"', page)}
    mine = {html.unescape(k): v for k, v in mine.items()}
    # Contract 499P: his page for division 15 is the plumber's and the HVAC man's. The service entrance's one elbow, on Power, is off it (it was on it before) and is counted under it.
    # Contract 488F2 put the sample's elbow in Division 16, so h and h2 have none; h3 has it back.
    off = [b for b in body if d == 15 and b["System"] == "Power"]
    ok &= say("f3", [b["Where"] for b in off] == ["service entrance, elbow 1"] * ((h, d) == ("h3", 15)) and words(page).count("1 electrical line under 15 Mechanical is not in this list") == ((h, d) == ("h3", 15)), "%s division %d: off his page and counted under it: %s" % (h, d, [b["Where"] for b in off]))
    ok &= say("f3", mine == {b["Ref"]: b["How sure"] for b in body if b not in off}, "%s division %d: his page's %d rows read as the request's" % (h, d, len(mine)))
    n = sum(p in listed for p in paths)
    said = "%d rows are on things still to verify on site" % n
    his = "%d rows are on things still to verify on site" % (n - sum(b["Ref"].split()[1].rstrip(":") in listed for b in off))
    ok &= say("f4", sum(r == [said] for r in rows) == 1 and words(page).count(his) == 1 and ((h, d) not in (("h", 15), ("h3", 15)) or (n, his[:3]) == ((58, "58 ") if h == "h" else (59, "58 "))), "%s division %d: %r on the request, %r on the page" % (h, d, said, his))
# f5: the homeowner
for h in ("h", "h2"):
    for name, text in ((f"{h}-owner.html", words(read(f"{h}-owner.html"))), (f"{h}-proposal.txt", read(f"{h}-proposal.txt"))):
        ok &= say("f5", text.count("Not firm yet") == 1, "%s says it is not firm: %r" % (name, (re.search(r"Not firm yet[^\n.]{0,60}", text) or [""])[0]))
# f6: the project manager's page
for h in ("h", "h2"):
    ok &= say("f6", words(read(f"{h}-pm.html")).count("Overhead, profit and the price are not on this page.") == 1, f"{h}: the PM's page says what is not on it")
sys.exit(0 if ok else 1)
PY
python3 -I "$T/read.py" "$T" || FAILS=$((FAILS + 1))

# ---- the allowance, on the budget
J="$T/allow.json"
"$P" new "$J" "One made-up wall (not a real job)" >/dev/null
LEVEL="$(first "$("$P" level "$J" Main --elevation "0 ft" --height "9 ft" "${K[@]}")")"
WT="$(first "$("$P" type "$J" wall "Six" --thickness "6 in" "${K[@]}")")"
W1="$(first "$("$P" wall "$J" "$LEVEL" "$WT" --points "0,0 10,0" --height "9 ft" "${A[@]}")")"
"$P" set "$J" "$W1" allowance 20 "${K[@]}" >/dev/null
"$P" export pm "$J" "$T/pm.csv" >/dev/null
"$P" export page "$J" "$T/pm.html" --for pm >/dev/null
ROW="$(grep -E '^Allowances,' "$T/pm.csv")"
check f7 "$(grep -qE '^Allowances,"?\$?1,?800(\.00)?"?,,1,"?Assumed; carried' <<<"$ROW" && echo yes || echo no)" "the budget's row: $ROW"
check f7 "$(python3 -I -c 'import re,sys
s=open(sys.argv[1]).read()
m=re.search(r"<div class=\"row [^\"]*\" data-row=\"budget\"( data-sure=\"(\w+)\")?[^>]*><span[^>]*>Allowances</span>",s)
print("yes" if m and m.group(2)=="Assumed" else "no")' "$T/pm.html")" "his page's Allowances row is marked Assumed"

# ---- the samples' checksums. The estimate's was f4e624b8646cd803 before contract 482E: the marks of lines on things not Known and the $20,146.70 they come to, and nothing else (linesure.md 2).
"$P" sixteen "$T/sum.json" >/dev/null
# The estimate was a725434ae45676b0 before contract 482E joined it: 482E adds its marks and the line saying what rests on them.
# Since call 464 (a wall's finish is measured on its face) the job gains its walls' face figures and the starter's rows name them: it was 945f47204b9a39b0 and its estimate f4e624b8646cd803 before.
check f8 "$([ "$(sha256sum < "$T/sum.json" | cut -c1-16)" = 3c22b2aa849db36e ] && [ "$("$P" estimate "$T/sum.json" | sha256sum | cut -c1-16)" = 06014cba61d0889b ] && echo yes || echo no)" "sixteen and its estimate unmoved"
[ $FAILS = 0 ] && echo "firm: every point passed" || { echo "firm: FAIL"; exit 1; }
