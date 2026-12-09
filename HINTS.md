
## 1 (from the web UI)
Do NOT add roms/ to .gitignore. roms/ is committed and holds free ROMs: test suite 1-chip8-logo ... 7-beep (GPL-3.0) and games br8kout, danm8ku (CC0), sources in roms/LICENSES.md. The build ignore (target/) is all item 1 needs. Checks and the CI fresh-clone build rely on these ROMs being in git (an ignored tracked file gets untracked at the next loop start).
