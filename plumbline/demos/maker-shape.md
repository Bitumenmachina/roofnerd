# maker-shape: a maker's OBJ or STEP model imported as an item (`demos/maker-shape.sh`)

Call 307 (lane F, piece F1b). Written before the program reads either kind.
Every file is made up and kept in `demos/maker-shape/`: `range-hood.obj` was
written by hand; `base-box.step` and `hinge-leaf.step` were made for the trial
of call 302 by a modelling program run beside this one, at made-up sizes;
`cut-short.step` is the first 2,600 bytes of `base-box.step`.

A length of an item is shown as the program shows one today (to the sixteenth
of an inch, as `demos/maker-model.sh` reads "3 15/16 in"). By hand:

| file | the body, in the file | in inches | shown |
|---|---|---|---|
| `range-hood.obj`, said to be cm and to stand on y | 76.2 across, 45.72 high, 50.8 front to back | 76.2 / 2.54 = 30; 50.8 / 2.54 = 20; 45.72 / 2.54 = 18 | width 30 in, depth 20 in, height 18 in |
| `base-box.step`, mm stated | 600 x 500 x 850 | 23.622; 19.685; 33.465 | width 23 5/8 in, depth 19 11/16 in, height 33 7/16 in |
| `hinge-leaf.step`, mm stated | 100 x 45 x 10 | 3.937; 1.772; 0.394 | width 3 15/16 in, depth 1 3/4 in, height 3/8 in |

(23.622 lies between 23 9/16 = 23.5625 and 23 5/8 = 23.625: nearer 5/8. 19.685
between 19 5/8 = 19.625 and 19 11/16 = 19.6875: nearer 11/16. 33.465 between 33
7/16 = 33.4375 and 33 1/2: nearer 7/16. 1.772 between 1 3/4 and 1 13/16 =
1.8125: nearer 3/4. 0.394 between 3/8 = 0.375 and 7/16 = 0.4375: nearer 3/8.)

## What a person does, and what he must be told

1. `plumbline kind demos/maker-shape/range-hood.obj` and the same for
   `base-box.step`: each is said to be "a maker's model".
2. A new job. `import maker-model <job> range-hood.obj --as equipment --unit cm
   --up y`: one item named "range-hood", equipment; width 30 in, depth 20 in,
   height 18 in, each Assumed, each naming the file and saying it is the extent
   of its body and that the unit was said by the person, not by the file. The
   reply says: 12 triangles read; maker and model Unknown, "not said in the
   model"; no connection is read from this kind of file; it is drawn as a box
   and the body's own shape was not kept. Nothing is placed.
3. The same file with no `--unit`, under another name (`--name "Hood, no
   unit"`): the item comes in with its three sizes Unknown, and the reply says
   the file states no unit, gives the body as it lies in the file (76.2 x 45.72
   x 50.8) and says how to say the unit. Nothing is guessed.
4. The same file with no `--as`: refused, saying a file of this kind does not
   say what the thing is and how to say it (fixture, equipment, furnishing).
   The job is byte for byte what it was.
5. `import maker-model <job> base-box.step --as furnishing --name "Base box"`:
   one item "Base box", a furnishing, width 23 5/8 in, depth 19 11/16 in,
   height 33 7/16 in, Assumed, naming the file and "the extent of its body";
   the reply says the file states millimetres and counts what was read (1
   solid, 6 faces).
6. `import maker-model <job> hinge-leaf.step --as furnishing`: one item
   "hinge-leaf", width 3 15/16 in, depth 1 3/4 in, height 3/8 in (the part
   with arcs on which the first reader tried in call 302 took memory without
   limit: it is read, 12 faces).
7. `cut-short.step`: refused in the reader's own words, named as the reader's;
   the job is byte for byte what it was.
8. `base-box.step` a second time under the same name: refused by name, the job
   byte for byte what it was.
9. A level made and "Base box" placed: `takeoff` counts 1 furnishing placed on
   the level; `estimate` and `check` run as before.
10. The saved job is read back and written again byte for byte; nothing in its
    format is new: the items are rows as an IFC maker's model makes them.

Red before the piece: 1, 2, 3, 5, 6 (the program says of each file that it is
not a kind it reads). Green after.
