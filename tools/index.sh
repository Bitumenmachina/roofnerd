#!/usr/bin/env bash
# Two lists that went stale when they were kept by hand, kept by this instead.
#   tools/index.sh            write DECISIONS-index.md: every heading and the line it starts on
#   tools/index.sh --check    fail if that index is not the one DECISIONS.md gives today, or if
#                             demos/README.md does not name a demonstration that is in demos/, has two
#                             rows for one, or has a row for one that is gone
# The commit hook runs the check. Run from anywhere.
set -u
cd "$(dirname "$0")/.." || exit 1
make() {
  echo "# Index of DECISIONS.md"
  echo
  echo "Written by \`tools/index.sh\`; not edited by hand. Every heading of \`DECISIONS.md\` and the line it"
  echo "starts on. A call with \"as built\" in its heading is the record of what was made."
  echo "In the calls, \`plumbline/\` is the folder the program stood in until call 395: it is the root now, with its documents in \`docs/\` and this record in \`record/\`."
  echo
  echo "| Line | Heading |"
  echo "|---:|---|"
  grep -nE '^#{2,3} ' record/DECISIONS.md | sed -E 's/^([0-9]+):#{2,3} (.*)$/| \1 | \2 |/'
}
if [ "${1:-}" = --check ]; then
  bad=0
  if ! make | cmp -s - record/DECISIONS-index.md; then echo "DECISIONS-index.md is not what DECISIONS.md gives: run tools/index.sh"; bad=1; fi
  # The demonstrations git holds or is about to (a file not yet added is not in the commit this guards: call 241).
  for f in $(git ls-files -- 'demos/*.sh'); do
    n=$(basename "$f")
    case $n in window.sh|field-job.sh) continue;; esac
    grep -qF "demos/$n" demos/README.md || { echo "demos/README.md does not name demos/$n"; bad=1; }
  done
  # Each demonstration has one row in the list under "Run it" (a row begins with its name), and no row
  # names one that is gone. The install steps above that heading show two as examples: they are not rows.
  rows=$(sed -n '/^## Run it/,$p' demos/README.md | grep -oE '^demos/[A-Za-z0-9_-]+\.sh' | sort)
  for d in $(echo "$rows" | uniq -d); do echo "demos/README.md has two rows for $d"; bad=1; done
  for d in $(echo "$rows" | uniq); do [ -e "$d" ] || { echo "demos/README.md has a row for $d, which is not there"; bad=1; }; done
  exit $bad
fi
make > record/DECISIONS-index.md
echo "DECISIONS-index.md: $(grep -c '^| [0-9]' record/DECISIONS-index.md) headings"
