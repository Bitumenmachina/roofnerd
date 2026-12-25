# Contract 472S-more, hand-back. On top of 472S (base 0a2daee + 452E.diff, then 472S.diff).

Changed: demos/movew.sh only. The command line's sentence is said as the screen says it before it is looked for in the
window's log: "center line" to "centerline", the plural with it (theme::spoken; demos/window.sh has no helper for it).
This is the check made to compare like with like, not eased: every line must still be said, word for word.

The window was right. 472S.md says the reverse ("the window says 'center line', the script compares 'centerline'"): wrong.
crates/world keeps "center lines" (building/model.rs:356, and the saved value at :352); not touched (the words pass's).

Red before: 472S's movew run, and on base: "FAIL: what went with it: not said: ... to the center lines of the walls".
After: tools/window-run.sh movew PASS whole (run 1, 13:45 to 13:49), 472S's two checks of the card included.
No expectation moved. No program code, test, control name or word on screen changed.
