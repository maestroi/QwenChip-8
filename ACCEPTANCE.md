# ACCEPTANCE.md — can the GOAL be judged met without trusting anyone?

Target: a CHIP-8 emulator in Rust (cargo workspace `chip8-core` lib + `chip8-cli` bin), headless-verifiable and terminal-playable [known: GOAL.md].
ROMs present in roms/ [known: ls + xxd]:
- roms/1-chip8-logo.ch8 … 7-beep.ch8 — the Timendus chip8-test-suite (GPL-3.0) [known: roms/LICENSES.md]; xxd shows real CHIP-8 code at byte 0 (CHIP-8 files have no header), e.g. 1- starts `00e0` (CLS) then `a250 d01f` (draw sprite at 0x050) [known].
- roms/br8kout.ch8 (199 B) — Breakout clone, paddle keys A/D [known: LICENSES.md]; roms/danm8ku.ch8 (1319 B) — bullet-hell shooter [known: LICENSES.md]; both CC0 from JohnEarnest/chip8Archive.
- Current repo state [known]: no Cargo.toml/src, verify.sh fails closed ("no Cargo.toml"), no scripts/evidence.sh, no .git/openloop-evidence/, no reference images in the worktree (a flags.png exists only inside a .git archive of an old branch).

Milestones, in order:
M1: workspace exists and builds — root Cargo.toml with members chip8-core + chip8-cli; check: `./verify.sh` prints cargo/rustc versions then "PASS: fmt, build, tests, clippy" and exits 0 (today it exits non-zero) [known: verify.sh read].
M2: headless screenshot mode works — check: `target/debug/chip8-cli --frames N --screenshot out.ppm roms/1-chip8-logo.ch8` exits 0 and writes a 64x32 PPM whose pixels are not all one value [known: GOAL.md defines the flags; frame content must be checked, never a colour count alone].
M3: evidence ratchet in place — check: `sh scripts/evidence.sh` exits 0, writes $(git rev-parse --git-dir)/openloop-evidence/frame.ppm + evidence.txt, and compares against evidence.min which may only rise [known: GOAL.md]; the number in evidence.min and the pasted output must appear in NOTES.md.
M4: all 7 test ROMs render their documented "all pass" screen — check: per-ROM headless run compared to a golden frame hash/reference recorded once [known: GOAL.md]. Appearance [from memory]: 64x32 monochrome; 1-chip8-logo shows a blocky "CHIP-8" logo mid-screen and waits for a key; 2-ibm-logo shows an "IBM" logo; 3-corax+/4-flags/5-quirks run opcode/flag/quirks checks then show a small pass number top-left; 6-keypad waits for each of the 16 keys (scripted input required); 7-beep has no visible pass screen — verify the beep flag only.
M5: a game runs with scripted input — check: `chip8-cli --input keys.txt roms/br8kout.ch8` produces a title frame and a later frame after moves/shot that DIFFER, are non-blank, and match recorded golden frames [known: GOAL.md]. Appearance [from memory]: Br8kout = brick rows near the top, a ball, a paddle near the bottom that moves with A/D [paddle keys known from LICENSES.md]; Danm8ku = player ship at the bottom firing upward while enemy bullets come down.
M6: terminal play over SSH — check: `chip8-cli --tui roms/danm8ku.ch8` draws the 64x32 screen with unicode half-blocks, maps keys 1234/QWER/ASDF/ZXCV, runs ~60 Hz timers and ~500-700 instructions/s, and exits cleanly on Esc [known: GOAL.md defines these; none observed yet — no binary exists].

Ground truth outside the code:
- roms/LICENSES.md records every ROM's source URL and licence [known: read].
- xxd -l 16 on each roms/*.ch8 was run here; the first bytes are program code, so ROM identity comes from LICENSES.md + size, not a header [known].
- Test-ROM "pass" appearance is [from memory] only; the binding truth is the golden frame hash recorded once per ROM, stored under .git/openloop-evidence/ — no reference images exist in the worktree yet [known].
- Toolchain facts in TOOLS.md (cargo/rustc 1.100.1, /bin/sh = dash, fail-closed verify.sh) were read from that file [known].

Verdict rule: the goal is met only when M1-M6 each pass with real command output pasted into NOTES.md; a blank frame, a colour count, or a passing note alone is never proof [known: GOAL.md evidence rule].
