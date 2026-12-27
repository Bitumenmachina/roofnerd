# Contract 506S: two window scripts a door's hand left behind (2026-12-26)

Since contract 485O a door with no hand is drawn on the plan with a
red "?" over its opening, and says so. Two window demonstrations
were written before it and are red for it, not for a fault of the
program:

- `demos/builtw.sh`: "plan: no face line across the door's opening
  (91 against 204)". Picture 10 has the "?" ring over the opening,
  and the dot the check reads is under it (a cloud runner on
  904c4cf6, both runs; it adds that the "leaf is a line" check
  probably reads the ring too and passes for the wrong reason).
- `demos/screensw.sh`: session f differs by the door's hinge and
  swing, which its script never sets (contract 498X's notes).

Read `record/handoff/cloud-builder.md` first, then calls 485 and 496
in `record/DECISIONS.md` (a door's hand and its swing), and each
script's page (`demos/builtw.md`, `demos/screensw.md`).

**The files you may touch:** `demos/builtw.sh`, `demos/builtw.md`,
`demos/screensw.sh`, `demos/screensw.md`, and what they read under
`demos/` of their own. **No file of the program.** If a script is red
for a fault of the program, that is your finding: say it and leave
the script red.

1. Each script gives its door a hinge side and a swing the way a
   person does, from the door's panel, by the controls' names (the
   kit's `on`), before the pictures its checks read. Search
   `demos/doorhandw.sh` for how it is done.
2. Before the hand is given, each script checks once that the door
   is marked as having none (the mark on the plan, or the panel's
   words): the check must be able to fail.
3. Every check a script had it still has, with the limits it had.
   `builtw`'s three plan checks at picture 10 read what they say
   they read: prove the "leaf is a line" check red on a picture
   where the leaf is not drawn (say how in your notes).
4. Run each through `tools/window-run.sh`, never beside a build;
   both pass, and you read every picture each takes, as a finish
   carpenter and as a builder, and write what each would not find or
   trust, by seat.

No test, check or limit is deleted, skipped, renamed or weakened. A
changed expectation is listed before and after with its reason.
Made-up names and figures only. Hand back `506S.diff` and `506S.md`.
