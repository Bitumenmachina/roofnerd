# Mounting heights are the builder's table (contract 493H)

How high a thing hangs when it is set down and nobody has said is a row of a table: what it is drawn as, where it hangs, how
sure that is and where it came from. The table goes out as the tab "Mounting heights" of the workbook of tables, after Crew
rates, and comes back. `demos/mounting.sh` drives the program from an empty job; every size, place and job is made up.

A row is written "top 6 ft up" or "center 1 ft 6 in up": how far the top or the center is above its level's floor. What is
held is how far up the thing's foot is.

**The starter's rows**, worked by hand for the starter items' sizes:

| Drawn as | Hangs | High | Its foot |
| panelboard | top 6 ft up | 30 in | 72 - 30 = 42 in = 3.5 ft |
| receptacle | center 1 ft 6 in up | 4 1/2 in | 18 - 2 1/4 = 15 3/4 in = 1.3125 ft |
| switch | top 4 ft up | 4 1/2 in | 48 - 4 1/2 = 43 1/2 in = 3.625 ft |
| thermostat | center 5 ft up | 4 13/16 in | 60 - 2 13/32 = 57 19/32 in = 4.799479 ft |

- **m1. In the open.** The database's folder has `mounting heights.csv`, byte for byte `library/mounting-heights.csv`: a heading
  and four rows. The workbook's tabs end with "Mounting heights", and the message counts "Mounting heights 4".
- **m2. A thing set down** with no height said hangs as the table above, Assumed; with a height said (4 ft) it is at 4 ft.
- **m3. Nothing changed, nothing saved.** The table brought in as it went sets nothing: the job is byte for byte what it was,
  with no `pl::mounting` in it.
- **m4. A height changed.** The panelboard's row made "top 5 ft 6 in up", Known, "our own, made-up", and a row added, "tank,
  center 4 ft up": the message says both, and "5 heights read; things already set keep theirs". The panelboard set before
  stays at 3.5 ft; one set after it is at 66 - 30 = 36 in = 3 ft, Known, "our own, made-up"; a water heater 60 in high set
  after it is at 48 - 30 = 18 in = 1.5 ft. The key is in the job with those two rows and no other.
- **m5. Out and back whole.** That job's workbook into an empty job, and its folder out again, is the same, byte for byte.
- **m6. A row that cannot be used** refuses the whole workbook, as any tab's does, and says its row and why, a line each: no
  source; "6 ft up"; a thing nothing is drawn as; a kind said twice. The job is as it was.
- **m7. Put back.** The starter's own table brought in sets the panelboard back; with the tank's row left the key holds that
  one alone, and the message says the tank is not in the table and is left as it is.
- **m8. The sample does not move.** `sixteen` begins 4ef18e97639121c1, and has no `pl::mounting`.

What the electrician and the builder met in it (contract 499M). Each point starts from an empty job with the starter's items.

- **n1. A height changed is not sourced to the standard it left.** The switch's Hangs made "top 3 ft 8 in up" and nothing else on
  its row: it comes back Assumed, "typed in the mounting heights table; it was top 4 ft up: " and the source it had. A switch set
  after is at 44 - 4 1/2 = 39 1/2 in = 3.291667 ft with that source. Its Where from changed too, to "our own, made-up", Known: kept.
- **n2. Too tall for its row.** The panelboard's row "top 2 ft up", Known, one panelboard 30 in high in the job already: the import
  says "panelboard: 1 thing in the job is too tall to hang at top 2 ft up". One set after it, its place Known: 24 - 30 is under
  the floor, so it stands on the floor, 0 ft, Assumed, its source naming the row, and `place` says so. A water heater set with
  no height, for which there is no row, is at 0 ft, Assumed. One set at "0 ft" is Known.
- **n3. A row for an item.** An item "Counter receptacle", 4 1/2 in high, drawn as a receptacle, with a row "center 3 ft 6 in up": one
  set is at 42 - 2 1/4 = 39 3/4 in = 3.3125 ft, and a duplex receptacle at 1.3125 ft as before. A name that is neither an item nor
  a kind ("hat rack") is refused in three lines, the kinds not run together.
- **n4. The trade's writing.** "48 in AFF to top", "center 18 in" and `60" to center` come in, and go out "top 48 in up", "center 18 in
  up" and "center 60 in up". "48 in AFF" does not say top or center and is refused with the two ways: no survey in
  `record/research/` says which the trade means by it alone.
- **n5. A row taken out.** The counter receptacle's row emptied of its Hangs is taken out; the next one set is at 1.3125 ft. A
  table of that one row says nothing of the program's four.
- **n6. Higher than its level.** "top 30 ft up" for a switch on a level 9 ft high is taken, and the import and `place` each say "top 30 ft
  up is higher than Ground (9 ft)".
- **n7. Set, and the way that works.** `set` of a switch's offset is refused with the `measure` that does it, and that one does: 6 ft.
