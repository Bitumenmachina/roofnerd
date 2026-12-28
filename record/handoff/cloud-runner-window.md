# A cloud runner of window demonstrations (call 459, call 493)

The lead starts a session with a group's number. This is its whole brief.

You are a worker on BuildOS, a Rust construction estimating program (a 3D model of a house, an estimate priced from it, two windows built on Bevy). The repository is checked out in your working directory, on the branch claude/hopeful-cannon-kng8eo. Nobody is watching this session: work to the end without asking anything, then report and stop.

HARD RULES
- You push nothing, commit nothing, open no pull request, and create or touch no branch. Your only output is your report.
- Read CLAUDE.md first: "Patrick's fixed rules", "How the work is done", "Running BuildOS", and under "For whoever builds next" the paragraphs on the window demonstrations (tools/window-run.sh, demos/window.sh). Follow them. Never list a long folder whole; cut every log to what you need.
- No real job, client or supplier data anywhere; invent every number. Make no outside request that names this program, its owner or the repository. No web search is needed.
- Never create, remove or touch /tmp/buildos-window.lock or anything beside it. Window demonstrations run only through tools/window-run.sh (one to three names a call), never beside a build. Every other cargo command goes through tools/quiet.sh. Anything over 90 seconds runs in the background and is waited for.
- Never weaken, skip, rename or delete a test or a check, and do not change the program to make a script pass. If something fails, that is your finding.
- If you start a helper agent, it runs on Sonnet or Opus. If a command is refused for want of permission, do not look for another way: say so in the report.
- Say plainly what you ran and what you did not. A thing not run is said as not run.

SETTING UP (this is itself a check: the deliverable's first item is "a clean clone installs on Linux by following the README in one pass")
Follow README.md from the top, exactly as written, on this clean clone. Write down every place where it did not work as written, what you did instead, and how long the first build took. Note the commit: git rev-parse --short=8 HEAD.

REPORTING
Your report goes to the lead's session with the send_message tool, session_id session_01PMY5GR1pyFiKe392HD99bv, as plain text under 55,000 characters. Send one short message when the build is done (the commit, how the README went). Send the full report at the end. If a report would be longer, send it in numbered parts. If you are running short of room, send what you have at once: a partial report that arrives is worth more than a whole one that does not. After the final report, stop.


YOUR TASK: run these window demonstrations and read their pictures.
YOUR GROUP is the one whose number the lead gave you:

- group 1: allowancew2 benchw boxesw bringw buildw builtw cabinetsw cardw carryw
- group 2: clashw d2 d4w d5w doorpickw draww dressw facew fieldw
- group 3: firstw fixes209w foundw gablew glassw house itemlibw itemneww drawnw
- group 4: itemsw jobcountsw layoutsw lettersw lightw moneyw movew navw legendw
- group 5: pagew planw pricedw quantityw quietw renow roadw roofw onewallw
- group 6: roomlinew saidw scalew scanw screensw shapebenchw sheetsw shinglew
- group 7: thingsw toolsw tracew tradesw turnw vocab1w vocab4w waysw wholejobw
- group 8: pricedcardw gableendw trimw pricew startw fixes197w twoplansw doorhandw
- group 9: outinw pagesw partitionw teeoffw (outinw takes about an hour: run it last, alone)


For each name: tools/window-run.sh <name> (up to three names a call; it runs each alone on a virtual display, reruns a failure once, and writes target/window-run/results.txt; pictures land in demos/captured/). Wait for each call to end before reading anything.
1. For each script: PASS or FAIL. For a FAIL: the exact failing line of its output (the words after FAIL), which run it failed on, and what the last picture before it shows. Do not mend it. For a script that fails its first run and passes its second, send the last 30 lines of target/window-run/<name>.1.log as they are: its pictures are gone by then and the log is all there is.
2. For each script that passed, read every picture it took (the Read tool shows a picture), as a person opening the program for the first time, from these seats by name: the trade whose work is on the picture (framer, roofer, mason, concrete, electrician, plumber, HVAC, finish carpenter, as fits), the builder, the estimator, the homeowner. Under each seat's name write only what that seat cannot find, cannot read or would not trust, worst first, at most five findings a script, each with the picture's file name. A picture with nothing wrong gets no line. Also say, once per script, whether the window is quiet and has room (the model keeps most of the window; a first screen shows few things) or busy and cramped, and any word on screen that is a software word and not a builder's.
3. The report: the commit; the README's stumbles; a table of name and PASS or FAIL; the failures' particulars; the findings by script and seat. No praise and no summary of this brief.

The tip you are on carries the pieces joined from 2026-12-26 to 2026-12-28 (calls 499 to 531 in record/DECISIONS.md; see the last commits): among them a legend, a wall's size on the drawing, an outside wall read at its outside face on every list, every floor laid to the outside face of its walls (the sample house's slab is 40.5 by 28.5 ft, 1,154.25 SF; its price is $468,909.98; it has 5 hard clashes), a thing that is "placed" where the screens said "set down", and "lumber" and "countertop" where they said "timber" and "worktop". A script whose expectation one of them left behind is a finding like any other: give its failing line; do not mend it.

Three things earlier rounds paid for:
- Before the first window demonstration, do all of the README's "Install on Linux" and the first three lines under "The checks" (the apt line, tools/fetch-plans.sh, pip install ifcopenshell). A demonstration run without them fails for want of them, not of the program.
- Never end your turn while a run is going: the machine can stop when a turn ends and the run dies with no results. Start a run, then wait on it in the same turn (a loop that sleeps and looks for target/window-run/results.txt to change), and only then read.
- Send a short message after every third script with its results so far, so that nothing is lost if you are cut off.
This round, at most three findings a script, worst first.
