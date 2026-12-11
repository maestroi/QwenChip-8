# CHECKS.md — ground-truth checks (one bullet per check that passes right now)

Checks that pass right now (2026-12-11, skeleton increment):

- **verify** (M1): `./verify.sh` — exits 0 printing `PASS: fmt, build, tests, clippy`.
  Seen failing for real: `no Cargo.toml` on the fresh bootstrap, and a clippy
  `-D warnings` failure (unnecessary_lazy_evaluations) during the skeleton work.
- **ibm-reference** (M5, partial): headless 2-ibm-logo compared against the
  reference picture fetched by the loop (`.git/openloop-ref/ibm-logo.png`,
  never vendored). Box-downscale the 12x reference to 64x32 and count mismatching
  pixels; exit 0 only at zero mismatches. Real output: `ibm mismatches: 0`, exit 0.
  Seen failing on deliberately wrong input: same comparison against
  1-chip8-logo's screen gives `mismatches: 546`, exit 1.
  Command:
  `./target/debug/chip8-cli --headless --frames 10 --screenshot /tmp/opencode/ibm.ppm roms/2-ibm-logo.ch8 && python3 -c "from PIL import Image; d=open('/tmp/opencode/ibm.ppm','rb').read(); ours=Image.frombytes('L',(64,32),bytes(d[13:])); ref=Image.open('.git/openloop-ref/ibm-logo.png').convert('L').resize((64,32),Image.BOX); m=sum(1 for x,y in zip(ref.getdata(),ours.getdata()) if (x>127)!=(y>127)); print('ibm mismatches:',m); raise SystemExit(1 if m else 0)"`

Weak-check notes (checks to strengthen or not trust as sole proof):

- The `[skeleton]` check (`chip8-cli --headless --frames 300 --screenshot ... roms/br8kout.ch8`
  exits 0, PPM header `P6 64 32`) is weak by design — exit-0/file-exists class: it proves the
  binary runs, not that the ROM emulates. Behavioural proof lives in M3 (paddle/ball/brick
  pixels move between screenshots) and M5 (test-ROM screens vs the REFERENCES.md pictures).
  Any milestone whose only check is of this class gets a strengthening increment (compare
  against a known-good reference, assert exact values) before it is trusted.
- Evidence files, when produced, must be named per check: `<check>.png/.ppm` (our frame),
  `<check>.ref.png` (reference), `<check>.txt` (text report), under the git dir's
  `openloop-evidence/` — overwrite, never numbered copies (LESSONS.md).
