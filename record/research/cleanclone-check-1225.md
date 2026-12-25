# The README followed on a clean clone, and the whole check (cloud runner, 2026-12-25)

On 1201ff5a. Filed as it arrived. The README names IfcOpenShell and the screen since 89c648df.

```
RESULT: tools/check.sh FAILED on this machine: "check: FAIL", exit 1, 7135 s. All 1762 tests passed; 3 of 90 command-line demonstrations failed (export, ifc-whole, spec), each because IfcOpenShell is not installed. The README does not list it. tools/committed.sh was therefore NOT run.

COMMIT: 1201ff5a, both in the checkout I was given and in the README's clone. Everything below ran in the README's clone, a shallow one (--depth 1), in my scratch folder.

MACHINE: Ubuntu 24.04.5, 4 processors, 15 GB memory, no display. It was not bare: rustup with Rust 1.97.0 was there, and all but 3 of the first apt list's packages. So this does not prove the README's package list on a bare machine.

1. README, STEP BY STEP
- sudo apt-get update: worked, 4 s.
- sudo apt-get install (first list): worked, 4 s. New: libxcb-xkb1, libxkbcommon-x11-0, mesa-vulkan-drivers.
- rustup line, then . "$HOME/.cargo/env": worked, 12 s. It moved the machine's stable Rust from 1.97.0 to 1.101.0. The repository's 1.97.1 was then fetched by itself; a "rustup toolchain list" of mine set that off, not the first build as the README says.
- git clone --depth 1 -b claude/nifty-tesla-qmn44n ...: worked, 1 s, not refused.
- cargo build: worked, 801 s (13 min). One warning: proc-macro-error2 v2.0.1 will be rejected by a future Rust.
- cargo test --workspace: worked, 5173 s (86 min). 171 runs, 1913 passed, 0 failed, 0 ignored. target/ was 27 GB afterwards. The README gives neither the time nor the disk needed.
- cargo run -p buildos-app: did NOT work as written here, exit 101: "Failed to build event loop: ... neither WAYLAND_DISPLAY nor WAYLAND_SOCKET nor DISPLAY is set." The container has no display; the README does not say one is needed. With xvfb-run -a in front (after the README's later apt line) it started and was still running when I stopped it at 25 s; same with house.json.
- tools/fetch-plans.sh: worked, 1 s. I did not pick the plan in the window.
- cargo run -p buildos -- sixteen house.json: worked, but the first "-p buildos" after the workspace build compiles much of it again, about 3.5 min in all. The README does not say so. (My own 85 s limit cut this off twice; I ran it again once built.)
- estimate, vif, clashes on house.json: worked, about 1 s each. Estimate total $393,981.66.
- cargo run -p buildos (every verb): prints the list but ends with exit 1.
- house.json shows as untracked in git. I moved it out before the check.
- sudo apt-get install (second list, "The checks"): worked. IfcOpenShell is not in it, and tools/check.sh needs it.
- tools/check.sh: FAIL, below.
- demos/d1.sh: exit 0, no FAIL line. Without BUILDOS_BIN it rebuilds the programs first.
- tools/window-run.sh pricew: PASS, run 1.

2. JOBS=4 tools/check.sh ("on 1201ff5, 2026-12-25 04:30 UTC")
Before it I deleted target/debug/incremental in my clone, for disk.
Tests, passed / failed / ignored:
  buildos-world 1000 / 0 / 0
  buildos 173 / 0 / 0
  buildos-sheets 8 / 0 / 0
  buildos-ifc 131 / 0 / 0
  buildos-roofing 122 / 0 / 0
  buildos-plans 233 / 0 / 0
  buildos-files 11 / 0 / 0
  buildos-bodies 84 / 0 / 0
The window's crate is not in this list (it needs --window); its tests ran in cargo test --workspace above.
Demonstrations: "87 passed; failed: export ifc-whole spec". None of the three logs has a FAIL line. Each stops at its last line:
  demos/export.sh needs IfcOpenShell to validate the model (python3 -c 'import ifcopenshell' fails; set PYTHONPATH to where it is)
  demos/ifc-whole.sh needs IfcOpenShell to validate the model (same words)
  demos/spec.sh needs IfcOpenShell to validate the model (same words)
Gates:
  gate-language.sh: pass
  gate-egress.sh: pass
  gate-name.sh: pass
  gate-clientdata.sh --all: pass
licences: pass
window lock: pass
port map: not run (BIMCRAFT does not name BIMCraft's source)
the sample whole house: 880d9fd3c364b5f7, as it was
check: FAIL

A separate try, NOT part of the check: I installed IfcOpenShell 0.9.0.post1 by pip into my scratch folder and ran the three again, side by side, with PYTHONPATH set to it and BUILDOS_BIN set to the built programs. All three exit 0 with no FAIL line: export 18 s, ifc-whole 44 s, spec 4 s. The whole check has not been run again with it there, so there is no PASS of the whole check from this machine.

3. COMMITTED_LEAN=1 tools/committed.sh: NOT RUN, because your condition was that the whole check pass.

4. tools/portmap.sh: exit 2. Last line: "and set BIMCRAFT to it. The map cannot be checked, or written, without the source."

5. tools/window-run.sh startw pricew: exit 0, 1177 s in all.
  PASS startw (run 1) 06:31 to 06:45
  PASS pricew (run 1) 06:45 to 06:51
I opened two of the pictures only (startw 01-model, price 08-model): both show the window drawn, the second with the brick wall, roof and wall panel. The rest I have not read.

LEFT AS IT WAS: nothing mended, committed or pushed; the checkout I was given is clean in git. I did not touch the window lock by hand; tools/window-run.sh left its own folder /tmp/buildos-window.lock.queue behind.
```
