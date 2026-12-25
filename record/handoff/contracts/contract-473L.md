# Contract 473L: the estimate window reads whole and marks one way (2026-12-25)

Call 473 point 2; `record/research/window-group4-1225.md` (quietw,
lettersw, screensw, waysw, layoutsw, fixes197w; section G lines 8, 12,
15). Read `record/handoff/cloud-builder.md` and `docs/VISUAL.md`
section G first.

May touch: `crates/app/src/sheet.rs`, `theme.rs`, their tests,
`demos/quietw.*` and the window demonstrations named. Not the sheet's
foot bar, the job's name in it, or the tabs (472S has them). No figure
is worked in the window; no word on a control changes; no control's
name on the map changes.

1. **Nothing is cut at any lettering** (G15; quiet l/02 to l/04, s/04;
   letters b/01 to b/03; screens e/02, e/03): a figure is never cut; a
   name that cannot fit ends in dots and is whole one step away. Red
   first: `quietw` asserts on the sheet what it asserts on the model
   (the map says what is cut), at every lettering it runs.
2. **Two red words in a card at most** (G12; quiet a/01-sheet,
   fixes197w c/06, d/03): a recap card says what is missing once.
3. **A reason is said once**: "has no price", "no production rate";
   never "(no price entered)" after the same words (the model gives
   the reason; if it gives it doubled, say where, and mend it there
   only if no printed sheet's words move; else report it).
4. **One mark before a figure, one set of colours** (G8 and the rule
   under G): Known, Assumed and Unknown read the same on the sheet as
   on the model window: the same mark before the figure, the same
   three colours, on every tab, Alternates included. Red is not also
   the colour of a wall to demolish.
5. **"Left out: None" is never beside "2 things not priced"**
   (layouts 06-sheet against 06-model): find which is right from the
   model and make the two windows say the one thing.

Checks: a test per point, red first; `tools/window-run.sh` for quietw,
lettersw, screensw, layoutsw, fixes197w, each call to its end; the
pictures read from the seats of the man in the field (largest
lettering) and the builder.
