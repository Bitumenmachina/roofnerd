"""The made-up whole house (`buildos sixteen`, or `house`) with the hot branch to lavatory 1 drawn back up inside the hot main it comes off,
0.3 ft west, as the sample had it until contract 488F2: a pipe in a pipe, and two fittings where a third end meets.
  python3 -I demos/branch-back.py <job> <copy>        used by clash.sh, ifc-whole.sh and judged-1125.sh
"""
import json, sys
job = json.load(open(sys.argv[1])); moved = 0
for e in job["data"]:
    if e["path"] in ("pipe-0202", "pipe-0204"):
        for p in e["attributes"]["pl::segment"]["line"]["value"]:
            p[0] = 16.3
        moved += 1
    if e["path"] == "fitting-0203":
        e["attributes"]["pl::placed"]["at"]["value"][0] = 16.3
        moved += 1
assert moved == 3, "the house has another branch to lavatory 1: %d of 3 found" % moved
json.dump(job, open(sys.argv[2], "w"))
