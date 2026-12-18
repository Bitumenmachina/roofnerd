# The window's lock, as tools/window-run.sh, tools/quiet.sh and tools/check.sh read it. Sourced, never run.
# The lock names who holds it (the holder's process). A holder that is killed leaves its lock behind: on 2026-12-15 a
# worker's killed run held every later window run and every tools/quiet.sh command for an hour (call 356). A lock whose
# holder is gone is nobody's. A lock with nothing in it was written before this, and is nobody's once it is a minute old.
lock_held() {   # $1 the lock: true while a living call holds it
  [ -e "$1" ] || return 1
  local p; p=$(cat "$1" 2>/dev/null)
  if [ -n "$p" ]; then kill -0 "$p" 2>/dev/null; else [ -n "$(find "$1" -newermt '-60 seconds' 2>/dev/null)" ]; fi
}
