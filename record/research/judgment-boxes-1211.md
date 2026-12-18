# Judgment of call 305 (boxes typed before a run), 2026-12-11

Read by a judge who did not build it. Read only: no program, no script, no build was run.
Files: crates/app/src/main.rs (diff), tools.rs, model.rs, scene.rs, panels.rs, demos/boxesw.sh.

## Answers

**1. Run started, field open.** Clicking the wall's face with Cabinets in hand calls `doc.open_form(Entry::Cabinets, ...)`
(tools.rs:908), so `doc.entry` is Some while the run is being typed. `box_before_a_run` gets `field_open = doc.entry.is_some()`
(main.rs:668) and returns false, so boxes go to the field. A refused set reopens the form (`reopen_form`, tools.rs:1485, 1519).
Esc in the field sets `draw.cabinets = None` (main.rs:880); Enter that sets the run clears it (tools.rs:1507ish). So there is no
state "run started, no field open" in which boxes were ever typed to something. One state is worth knowing: a click on any
panel button runs `Doc::press` (model.rs:704), which takes the entry away (a half-typed run is let go); typing after that is
swallowed with "No run is started yet", which is true. Not a fault. NOTE K6 for the same-frame order.

**2. Taking the tool.** No field opens. `tools.rs:285` (`Tool::Cabinets => {}` in the settings check) and the only
`open_form(Entry::Cabinets...)` is after a click on a wall face (tools.rs:908). So after taking the tool, the first typing has
no field; that is exactly the case the change handles. Unchanged: Cabinets has no sizes card.

**3. Other keyboard readers (the fault).** Readers of the keyboard: `keys` in main.rs (the struck/typed readers and the
`acting` replacement), `scene::orbit_input` (scene.rs:2623, raw `ButtonInput<KeyCode>`), scene.rs:556 and :2740 (Shift only),
tools.rs:2131 (Shift only), screen.rs:158 (Ctrl/Super). The one that matters is scene.rs:2923-2934: the only guard is
`doc.entry.is_some() || command_held`. With Cabinets in hand and no field, W A S D Q E still move the camera (scene.rs:2931),
and scene.rs:2703 treats them as a hand taking over a flight. A person typing "SB36" or "W3030" or "B18 [..]E" moves the
view while being told "the boxes were not set". The call's text "never a key of the window" is false for these six letters.
F, L, U, C, Z, B, 1, Space, G, T, V, X, Y and the rest are routed through `acting` (main.rs:1135 onward) and do not get through.
Shift+B: the logical key is Character("B"), so it counts as a box. Good. = - . ' [ ] are not boxes (see K4).

**4. Said-once guard.** `Doc::say` (model.rs:524-525) sets `card_away = false`, so after the line is said the guard
(`card_away || message != boxes_said`) is false for the next key; it is said once per run of keys. `boxes_said` is the final
message after `say`, which includes any `lost` prefix, so a prefix does not defeat it. It re-fires after anything else says
something (a new message), after the x on the card (panels.rs:2926) or Esc on the card (main.rs:1378: reachable only with no
tool in hand, so for Cabinets only the x). Esc with the tool in hand says "Tool put away." (main.rs:1066): a new message, so
retaking the tool and typing says it again. It cannot say on every key. One miss: if the standing message is already
BOXES_NO_RUN from the old burst branch while `boxes_said` is empty, it says once more (harmless, same text). One more: the
guard compares text, so if a different message happened to be equal to the stored one nothing is lost in practice.

**5. Other keys.** Ctrl chords: `ctrl && entry.is_none()` is tested first (main.rs:664), so Ctrl+S/Z/Y are unchanged (also with
Super). Esc, Enter, Tab, F2, F12, Delete, arrows, PageUp/Down, Home are not Character/Space and go to `at_once`: unchanged. +/-
(`=`, `-`) and `[` `]` `.` are Character but not alphanumeric, so they remain keys of the window with Cabinets in hand
(still change eave/pitch on a roof plane, steps) - intended by the test (`letter("=")`), but the call says only letters,
numbers, space. Shift+letter: a box (capital B). OK.

**6. Other tools / no tool.** `box_before_a_run` requires `tool == Some(Cabinets)`; with any other tool or none `boxes` is
never set and the loop reduces to the old code. Laser burst with another tool: unchanged.

**7. Old burst branch (main.rs:1113).** Now almost dead: a burst starts only from `alone` keys (main.rs:675-681), and boxes no
longer enter `alone`. With Cabinets in hand and no field, a laser reading's digits are boxes, so no burst starts; it stays
reachable only for two or more non-alphanumeric Characters (",", ".", "'", "-", "=") inside the gap, or a burst already
running. If both fire in one frame the same line is said twice (identical text; the second `say` resets nothing visible).
Also changed, not in the call: a laser's second reading arriving after an entry just closed (`after_entry`, 1109) used to say
"A second reading came straight after..."; with Cabinets in hand its digits are now boxes and get the cabinet line instead.
This is a different line for a laser with Cabinets only; no number moves.

**8. Tests.** Both tests are honest as far as they go, and they are only about the pure predicate and the constant. They do not
test: the `keys` system (the say-once guard, `card_away`, the order against the Ctrl chord, `entry` Some), Shift+letter (the
capital is only tested as "B"/"S"/"W" - good), multi-character `Key::Character` (e.g. "BB" from an input method; accepted by
`all()`), non-ASCII letters (rejected: an accented letter or AltGr character still acts as a key), dead keys, numpad. The
test for "B opens an allowance" is only in the demonstration.

**9. demos/boxesw.sh.** Path: opens the window, selects the wall by a click on the plan, takes Cabinets by name, strikes B, 1, 8
(one key per frame cluster, two seconds apart: the hand's pace), Enter. That is the path a person takes. Weak points:
- B2 (line 62 of the script) greps the map for `model` rows whose name ends " field". `form_field` (panels.rs:1198) is the only
  thing that names a control "<label> field", and it is used for forms (Starts at, boxes), not for the single value card
  that Allowance opens (`entry_words`, panels.rs:2299-2305, the card titled "Allowance for <name>"). So on the old program
  an open allowance field produced no row, and B2 passed. B2 as written can only ever see a Cabinets form, which no box typing
  here opens, so it cannot fail. Write B2 on what the person sees: the `type` rows (map.rs:127) or the `text` rows of
  map-3 do not contain "Allowance for", and the message card lines in said-3 do not; or add a map row for an open single
  field (`entry\t<title>`) and check that none is open. B3 (grep for "allowance" in said-5) is the real guard, plus B5.
- B1 counts the line "said once" in the lines said since step 2; fine. B4 requires the last line after Enter to equal the
  cabinet line; fine.
- Nothing in the script strikes W, A, S, D, Q or E, so K1 is not seen. The script also never checks the view did not move.
  Add one strike of S and a check that the map's `plan`/`arrow` rows (map.rs:312, 432) did not change.
- Nothing runs a hand-paced box then a second typing after the line has been put away (the re-say case).

## Findings

**K1 (fault) scene.rs:2923-2934, 2703** With Cabinets in hand and no field, W A S D Q E still move the camera, so typing
SB36, W3030 or a D box moves the view while the window says the boxes were not set; call 305's claim "never a key of the
window" does not hold for these. The guard `doc.entry.is_some() || command_held` knows nothing of the tool. Needs the same
predicate (tool == Cabinets && no field) in `orbit_input` (or a flag on Doc set by `keys`), at both places.

**K2 (weak check) demos/boxesw.sh B2 (line starting `fields=`)** The check cannot fail: the allowance card is not named
"... field" in the map (panels.rs:1198 names form fields only; the card is `entry_words`, panels.rs:2299). Rewrite on the card's
title text ("Allowance for") in `type`/`text` rows of map-3, or add a row to the map for any open value.

**K3 (weak check) main.rs:1523-1536 (tests)** Tests cover only `box_before_a_run` and the constant, not the guard, the Ctrl
order, `card_away`, or the keys system. The claims "once", "again after something else" and "Ctrl unchanged" are tested
nowhere except by the demonstration (and the demo does not test them).

**K4 (note) main.rs:606-612** Only ASCII alphanumerics and space count. "." "'" "=" "-" "[" "]" and non-ASCII letters remain keys
of the window with Cabinets in hand (+/- change a roof pitch, "[" "]" move eaves, if a plane is selected). The code
box codes B18 SB36 W3030 use none of these, and `[Dishwasher]` appliances are typed in the field only. Say so in the call, or
include the brackets.

**K5 (note) main.rs:1113 and 675-681** The old Cabinets branch is nearly dead (see answer 7); it can double-say the same line;
and the "second reading" line for a laser with Cabinets is replaced by the cabinet line. Keep or delete, but write the change in
the call's "as built" (call 305 does not mention it).

**K6 (note) main.rs:664-669** `doc.entry` is read as keys are read in the frame; a wall click that opens the form in the same frame
(tools::pointer runs in another system) can order either way. A box typed in that frame is the old behaviour at worst (lost,
not misrouted). No fault found.

**K7 (note) main.rs:683-688** The guard compares the whole message, so the cabinet line is not repeated for each box but a person
who types, reads, types again without anything between is told once. As designed. The demonstration line B1 shows this.

**K8 (note) panels.rs:3169-3181, main.rs:1135** Buttons on screen (`doc.press`) still act with Cabinets in hand (Allowance, Unit
cost, Labor): that is a click, not a typed box; correct.

## Verdict

Not accepted yet. The routing of letters, numbers and Space through `keys` is right and the guard says the line once, never on
every key; a run that has been started always has a field open, so no box a person types into a field is swallowed (answers 1 and
2). The claim is too wide, though: W, A, S, D, Q and E still drive the camera through `scene::orbit_input` (K1), so B18
SB36 W3030 moves the view. That is a fault in the call's own words, and the demonstration does not strike those keys. B2
cannot go red (K2). Fix K1, make B2 look at what a person sees, add a strike of S to the demonstration with a check that the view
did not move, then it can be accepted. K3-K8 are notes.
