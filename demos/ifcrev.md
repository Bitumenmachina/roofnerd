# This job's BIM file come back with changes (call 533, contract 533F point 2)

The architect was sent the job's BIM file, changed three things in it and sent it back. It is
read against the job and says, thing by thing, what differs; nothing in the job is changed by
reading it. Taking the changes is a second step, said again as it is made.

## Figures, by hand

The made-up whole house (`buildos sixteen`); the first floor is 40 ft by 28 ft on center lines,
in 6 in walls.

* The south wall from 40 ft to 44 ft: **4 ft longer, 44 ft where the job has 40 ft**.
* The bath door and its hole are not in the file, and neither is a 3 ft door the estimator put in
  the south wall at 37 ft while the file was out. The file cannot say which of the two a designer
  took out, and the job keeps no mark of what went out in it, so neither is guessed at: both are
  listed under a head of their own, **in the job and not in the model, and they stay**.
* The second floor cut back 6 ft from the east. It was 40.5 x 28.5 = 1,154.25 SF and is
  34.5 x 28.5 = 983.25 SF: **171.00 SF less** (6 x 28.5).
* Everything else the same, and the job's file the same byte for byte.

Taken (`--take`): the wall and the floor, Assumed, the source the file and the thing's number in
it. **Both doors stay** and are named, with the word that takes them out. The second floor's
framing at $8.75/SF goes from 1,154.25 x 8.75 = $10,099.69 to 983.25 x 8.75 = **$8,603.44**.
The south wall now runs 4 ft past the east wall, so there is no outside corner there: the south
and the east wall have one corner each where they had two, each is named with why, and no corner
board is left out of the job cost (contract 542C; until then all four walls' were).

Read again after: the south and east walls' bodies are 3 in apart from the file's, on the same
lines. The job meets a corner by its own rule and the file kept the old corner; it is said, and
not offered to be taken. The two doors are listed as before.

Taken out (`--take --take-out`): each is named with the dollars of its priced lines: the bath
door's three cost lines, **$945.00** (640 + 185 + 120); door 1, nothing priced on it. `--take-out` alone is refused.

What was not compared is said: the names of types, what a thing is built of, notes, systems.
