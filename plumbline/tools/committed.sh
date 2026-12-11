#!/usr/bin/env bash
# Is what is committed enough to build? Takes the last commit as git holds it (nothing
# from the working folder), lays it out in a scratch folder, and builds and tests the
# workspace there. A file the build needs that is in the folder and not in git, because an
# ignore line caught it or it was never added, fails here and nowhere else.
# Run from anywhere in the repository:  plumbline/tools/committed.sh [--quick]
# (COMMIT=<commit> checks that one instead of the last. COMMITTED_LEAN=1 where the disk is short: see below.)
#   --quick  stop after cargo has found every crate of the workspace and the files the
#            demonstrations read; do not build
# It links in this folder's build of what the workspace is built on, and compiles the
# workspace's own crates afresh in a build folder of its own, which it removes.
set -euo pipefail
# A step that fails says which one: on 2026-12-11 a run ended failed without a word (DECISIONS.md call 308).
trap 'echo "committed: FAIL. It stopped at line $LINENO: $BASH_COMMAND"' ERR
ROOT="$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
HERE="$ROOT/plumbline"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
# (Until 2026-11-26 two files of the earlier program were laid out beside it for the roofing
# tests; they are kept inside the roofing crate now: DECISIONS.md call 238, point 6.)
git -C "$ROOT" archive "${COMMIT:-HEAD}" plumbline | tar -x -C "$T"
cd "$T/plumbline"
cargo metadata --offline --no-deps --format-version 1 >/dev/null || { echo "committed: FAIL. The last commit is not a workspace cargo can read: a crate is missing from it."; exit 1; }
missing=0
# Every file a demonstration or a test names under demos/ or tools/ has to be in the
# commit: any folder of demos/ but captured/ (which the demonstrations write), and every
# script one of them runs.
for f in $(grep -rhoE '(demos|tools)/([a-z]+/)?[A-Za-z0-9._-]+\.[a-z0-9]+' demos/*.sh crates/*/tests/*.rs 2>/dev/null | grep -v '^demos/captured/' | sort -u); do
  [ -e "$f" ] || { echo "committed: $f is read by a demonstration or a test and is not in the commit"; missing=1; }
done
# Nothing in the source folders may be a file git is told to ignore: an ignore line that
# catches a folder of the program (as "plans/" once caught crates/plans) hides it from
# every commit after. Looked for in the working folder, when it is the last commit that
# is being checked.
if [ -z "${COMMIT:-}" ]; then
  # demos/captured/ is ignored on purpose (call 237): a demonstration writes its pictures there and
  # nothing reads them back; the line above already leaves it out of what a script may name.
  hidden="$(git -C "$ROOT" status --ignored --porcelain -- plumbline/crates plumbline/demos plumbline/tools 2>/dev/null | sed -n 's/^!! //p' | grep -vx 'plumbline/demos/captured/' || true)"
  if [ -n "$hidden" ]; then
    echo "committed: git ignores these, and they are inside the program's own folders:"; echo "$hidden" | sed 's/^/  /'
    echo "committed: an ignore line is catching part of the program; anchor the line (/name/) or move the files"; missing=1
  fi
fi
[ "$missing" = 0 ] || { echo "committed: FAIL."; exit 1; }
if [ "${1:-}" = "--quick" ]; then echo "committed: PASS (quick). Every crate and every file the demonstrations read is in the last commit."; exit 0; fi
# A build folder of its own, so nothing built from the archive is ever taken for a build of
# the working folder or the other way round. What the workspace is built on is linked in
# from this folder's build (hard links: no copying, no rebuilding); the workspace's own
# crates are always built afresh from the archive.
SCRATCH="$HERE/target/committed"
rm -rf "$SCRATCH"; mkdir -p "$SCRATCH/debug"
# (COMMITTED_FROM=<a build folder> links in from that one, when this folder's own has no build.)
FROM="${COMMITTED_FROM:-$HERE/target}"
for part in deps build .fingerprint; do
  [ -d "$FROM/debug/$part" ] && cp -al "$FROM/debug/$part" "$SCRATCH/debug/$part"
done
rm -rf "$SCRATCH"/debug/.fingerprint/plumbline* "$SCRATCH"/debug/build/plumbline*
# (Where this folder has no build yet there is nothing to link in and nothing to take out: the check then builds everything afresh.)
if [ -d "$SCRATCH/debug/deps" ]; then find "$SCRATCH/debug/deps" -maxdepth 1 \( -name 'plumbline*' -o -name 'libplumbline*' \) -delete; fi
trap 'rm -rf "$T" "$SCRATCH"' EXIT
export CARGO_TARGET_DIR="$SCRATCH"
# (COMMITTED_LEAN=1, where the disk is short: the workspace's own crates are built without the data a debugger
# reads. The model's 65 test programs are several GB with it. The commit, the crates and the tests are the same.)
LEAN=()
if [ "${COMMITTED_LEAN:-}" = 1 ]; then
  for c in $(cargo metadata --offline --no-deps --format-version 1 | python3 -c 'import json,sys; print(" ".join(p["name"] for p in json.load(sys.stdin)["packages"]))'); do
    LEAN+=(--config "profile.dev.package.$c.debug=false")
  done
fi
cargo test --workspace --offline ${LEAN[@]+"${LEAN[@]}"} 2>&1 | grep -E "^test result|^error|FAILED" > "$T/out.txt" || true
if grep -qE "^error|FAILED" "$T/out.txt" || ! grep -q "^test result" "$T/out.txt"; then cat "$T/out.txt"; echo "committed: FAIL. The last commit does not build and pass its tests from what is in it."; exit 1; fi
echo "committed: PASS. The last commit builds and passes its tests from what is in it ($(grep -c '^test result: ok' "$T/out.txt") test runs)."
