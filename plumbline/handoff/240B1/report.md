# W-240B1 report (contract 240B1, window builder; notes appended after every run and decision)

Started 2026-11-30 01:3x UTC. Tree = HEAD 121a408 (part A as mended). Nothing committed by me.
Build dir: SCRATCH/tgt-mine. Window results: plumbline/target/window-run-b1.

## Log
- Read: contract, CLAUDE.md, calls 239/240/242/257/258, VISUAL G, quietw.md, judgment sections 2-6, 240A pictures judgment findings.
- First build (tree untouched) queued behind the lead's window-run lock (benchw quietw renow). No source edited until it finishes.
- Found while reading (to rule): there is NO Copy, NO Keys sheet and NO Messages list in the program today
  (the contract names them: job menu Keys/Messages; panel for a thing "Move, Copy and Delete"). Tab today steps
  the roof plane (main.rs keys); contract says Tab hides the glass.
- 02:06 Baseline build done (up to date at 121a408). quietw baseline run queued (call 1, frozen 01:49) -> target/window-run-b1/quietw.*.log.
- Stage-0 slice built OK (48 s): Doc.glass (clusters.rs: Menu::Job, Glass, ways(), job_menu with Lettering rows only), top_bar job name = opener "Job menu",
  Lettering moved out of the status line, map `way` rows, kit `on` follows way (demos/window.sh), scratch demo demos/waysw.sh (to be deleted; copy kept in review/).
  waysw queued (call 2).
- 02:10 ANSWER 1 (quietw on the tree as part A left it, 121a408, run 01:49-02:04, PASS as part A's script reads it; full log: review/240B1/quietw-baseline-121a408.log).
  Figures: at rest 1600x960 G1 76.5 % free (B needs 90: RED), G2 67 to press, 18 tools (needs <=24: RED), G10 tallest float 797 (needs <=64: RED),
  G3 11;13;12 ok, G4 3 sizes ok, G5 56x52 ok, G6 6;16 ok, G7 3 groups ok, G13 0 key labels ok, G15 0 cut ok, G11 price once ok, G12 1 red word ok.
  1366 (window 1366x696): G1 67.6 % (needs 85: RED), G2 60 (RED), G10 565 (RED). 1920x1080: G1 80.8 (RED, 85), G2 67, G10 835. 2560: G1 87.3, G2 82, G10 1145 (RED).
  At work 1600: G1 58.6 % (needs 75: RED), G14 0 px2 ok; at work 1366: G1 62.0 (RED), G14 0 ok. New job: G2 50 (needs <=16: RED), G12 1 ok.
  G15 0 cut at every lettering step ok; G16 10 tabs on 2 lines (part C). M1-M8 all PASS (M4 "85 to verify, $17,060.62 riding"; M7 name 259 of 640 px; M8 least 4.73).
  The script's own 'not yet: part B' lines hid these as not red; I edited demos/quietw.sh so that B1 owes every line but G16 (OWED={16:C}; G1 90/85/75 as quietw.md has it).
  I did not re-run the edited script on the baseline binary (replaced by my build); it is queued on the Stage-0 slice, which differs only by the Lettering rows.
- 02:30 Stage 1-3 code written in one batch and `cargo check -p plumbline-app` is clean (1m25s). Files: crates/app/src/clusters.rs (new: Menu, Glass, Came, ways(), job_cluster,
  price_cluster, next_step, menus(), Layers/Levels/View sheets, view_cluster, flyout), panels.rs (left() cut into levels_block/show_block/drawings_block/bring_block/systems_block/
  chest_block/write_block; bottom_stack/toast/pointer_chip/build_bar dock in two levels; thing_header/disclosure/selection in rows; view_buttons; north_card small;
  layers_state; layout/glass_edges/dock_width/view_width), model.rs (Doc.glass, say() keeps Messages), map.rs (way rows; away rows from the scrolling panel's own box),
  main.rs (Esc closes a menu; Tab = hide glass, Shift+Tab = next roof plane; plan back-off), scene.rs (RIGHT_W 320; free_band, plan_back_off), tools.rs (begin closes menus, last used; Copy = Move that copies).
  Build + scratch demos queued next (b1shots). NOT yet built into a binary or run.
- 02:27 ANSWER 2 (the way, proven on ONE control, run 02:23-02:26 on the Stage-0 slice): map rows added `way<TAB>control<TAB>opener` (map.rs, from clusters::ways()).
  Kit `on` (demos/window.sh): if the control is not in view and the map has a way row for it, `on "<opener>"` (recursive), drawn_for 3 1, then press the control.
  waysw log: WAYROWS 2 (way Smaller lettering -> Job menu; way Larger lettering -> Job menu); with the menu shut Larger lettering was not in view;
  "the way to Larger lettering is through Job menu"; lettering read 1 after Larger, 0 after Smaller. RED PROOF: `on "No such control"` (no way, not in view) failed with
  the kit's present message "not on screen in the model window: No such control / what is: ..." (missing.txt), RED PROOF line printed. PASS (run 1). Log: target/window-run-b1/waysw.1.log.
- 02:59 `cargo test -p plumbline-app` on the Stage 1-4 code (tests built 02:40): 112 passed, 4 FAILED, each one a test of the Job panel / Details panel, which are gone. NOT edited, for the lead to rule:
  1. panels::bar_tests::the_glass_at_the_edges_is_what_the_view_is_fitted_inside (panels.rs ~4239): expects glass_edges at 1600 = (LEFT_W+2*GAP, 6*GAP, GAP) = (272, 60, 10); gets (16, 104, 16) (the Job panel is gone: left is the margin 16; top is the job's cluster 16+40+8 plus the next-step line 40; right the margin).
  2. screen::tests::a_narrow_window_gives_the_models_room_back_and_a_panel_asked_for_stands_over_it (screen.rs:1187): at 1300 with a wall selected expects shown (true,false,true) [Job panel shown, Details folded away by the width]; gets (false,true,true): no Job panel; the panel for a thing is shown at every width on a selection (contract: 75 % free with a thing selected at 1366).
  3. screen::tests::at_the_old_size_the_layout_has_no_panel_for_a_thing_when_nothing_is_selected (screen.rs:1170): expects ([true,false,true], left_in=LEFT_W 252, 0, false); gets ([false,false,true], 0, 0, false).
  4. screen::tests::the_job_panel_open_in_a_narrow_window_puts_the_tools_on_more_lines (screen.rs:1209): expects lines >= 2 at width 1200 with both panels opened; gets Layout { shown:[false,false,true], left_in:0, right_in:0, bar:616, tight:true, lines:0 } (no panel narrows the tools; they are one line at 1200 wide: dock 740 would need bar>=740, here 616 -> lines computed as 1 -> 0).
     (3 and 4's quantities no longer exist; 1 and 2 are the new layout's figures.)
- Also done in code since the check: finding 11 (a dark hairline edge and a deeper shadow on glass over a plan's paper: ON_PAPER static in panels.rs, theme::panel_shadow_on_paper), finding 17 (the name of the selected thing is lifted clear above it in place_labels).
- 03:06 build with wording fixes done; call 4 queued: b1shots quietw (frozen 03:06).
- 03:40 FIRST PICTURES of the built layout (b1shots on the 03:05 build; pictures demos/captured/b1/{a,n,w}; to be copied to review/240B1): read each. At rest 1600x960 and 1366x768: quiet, house fills the window, dock and view cluster side by side in ONE row even at 1366;
  PRESSABLE at rest 24 (1600) and 24 (1366); new job 17 (>16: fixed after, Whole job and View come with the first thing drawn). Found & fixed from the run: ways() had the Cabinets/Systems/More condition
  inverted (`on "All items"` stopped with More tools not on screen); closed rows' caret pointed the wrong way; Keys sheet listed an M key that is not "move"; "Next: .. 10 of 10" counted the step, now the steps done.
- 03:59 build4 (G1 work 1366 fixes: no help footer in the thing's panel (moved to Keys), 300 wide below 1440; menu 288 wide; new job: Whole job and View come later; dock groups wrap) ; cabinetsw.sh:114 and tradesw.sh:180 'Frame' -> 'Whole job'. driver1 started (quietw b1shots glassw | screensw tradesw trimw)
- 04:08 quietw on the 03:05 build (frozen 29046, run 03:26-03:42, log review/240B1/quietw-b1-0305.log): every at-rest line passes at 1600/1366/1920/2560: G1 92.9/88.6/94.3/96.9 %, G2 24 (limit 24; includes the Last message control),
  G3-G7, G10 64, G11, G12 0, G13, G15 0; at work 1600 G1 82.3 % G14 0; M1-M8 PASS. FAILED: at work 1366 G1 72.3 % (<75): fixed after (thing's panel 300 wide below 1440, its help footer moved to Keys);
  new job G2 17 (>16): fixed after (Whole job and View come with the first thing drawn); G15 'Bring in' cut at lettering x1.15..1.5 (the job's menu left open by quietw's `bigger`): menu widened 256->288, hints shortened;
  at 1366 x1.5 Wall (window) cut: dock groups now wrap inside themselves. Not yet re-run. 
  Sheets now close when what they were opened for is done (file picked/given up, level added, item taken in hand, write-out, starters).
- 04:56 build6 (all fixes above + sheets close when done + Layers chip with a plan + pinned scroll + opening message in Messages); driver2 started: (quietw b1shots b1scroll) (glassw screensw tradesw)
- 05:55 LEAD'S RULINGS (call 259) taken: the four tests rewritten in panels.rs/screen.rs as the call says (figures from MARGIN, CLUSTER_H, dock_width, view_width). On (4): the "lines 0 at 1200, room 616, tools 740" I reported was NOT the fault: that test's doc is a NEW job (glass.came.more false), whose dock is the six tools and "More tools", 482 wide, which fits 616 (one line is right). The whole dock (740) at 1200 gives lines=2; the new test sets came.more and asserts 1 line at 1366, >=2 at 1200, and lines == ceil(dock/room) at seven widths.
  waysw: README row + demos/waysw.md written, waysw.sh now asserts. README's window tour rewritten (it described the Job panel). "Frame": only presses were cabinetsw.sh:114 and tradesw.sh:180 (edited); mentions left as they are: README (rewritten), manual/index.html:76 and manual/manual.md:29 (manual is the lead's), DECISIONS/STATUS-history (history).
  quietw run 05:16-05:32 on build6: every line passes but G15 at larger lettering: the job's menu lay over the next-step line (menu now under it) and my dock-group wrap broke the dock at x1.15 (now wraps only when layout().lines>1). Test run 05:40: 115 passed 1 failed (my share estimate), fixed.
