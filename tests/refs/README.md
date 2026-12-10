# tests/refs — upstream reference screens

- `ibm-logo.png` — from the Timendus CHIP-8 test suite, `pictures/ibm-logo.png`
  (https://github.com/Timendus/chip8-test-suite), downloaded verbatim from
  upstream on 2026-12-10 (sha256 226089ccc84a68c400777345f9aecce84944ed3693cc738ec416800ad0986247,
  768x384 = 12x scale of the 64x32 screen). Licence: GPL-3.0 (suite-wide);
  used unmodified as the pixel-match reference for `scripts/evidence.sh` and
  the m3 check. Never re-recorded from this project's own output.
- `corax+.png` — from the Timendus CHIP-8 test suite, `pictures/corax+.png`
  (https://github.com/Timendus/chip8-test-suite), downloaded verbatim from
  upstream on 2026-12-10 (sha256
  b6ff2869d1bb3f122a6eac8f9debd04cda83092e672370f3f7de9051a85dd895,
  768x384 = 12x scale of the 64x32 screen). Licence: GPL-3.0 (suite-wide);
  used unmodified as the pass-screen reference for the m4 corax+ check.
  Never re-recorded from this project's own output.
- `chip-8-logo.png` — from the Timendus CHIP-8 test suite, `pictures/chip-8-logo.png`
  (https://github.com/Timendus/chip8-test-suite; the ROM section for `1-chip8-logo.ch8`
  links this picture), downloaded verbatim from upstream on 2026-12-10 (sha256
  50ada4a8b26260ef21a94204fc5514fb3a8a7e4b9b31f0e92c86693588d1f18d,
  768x384 = 12x scale of the 64x32 screen). Licence: GPL-3.0 (suite-wide);
  used unmodified as the reference for the strengthened m2 check.
  Never re-recorded from this project's own output. Sanity compare on download day:
  our frame 10 of `roms/1-chip8-logo.ch8`, point-sampled and binarized, matches it
  EXACTLY (ImageMagick AE = 0 differing pixels).