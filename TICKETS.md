# Tickets

User reports from the web UI. The lead files each open `- [ ]` ticket into PLAN.md, marks it `- [~]` with the increment ids, and `- [x]` once they are done and its check passes (or `- [x] wontfix: why`).

- [ ] T1 · bug · urgent · 2026-12-11 08:52
  TUI is not playable over SSH. A person ran `chip8-cli --tui roms/br8kout.ch8` in a real terminal over SSH: the screen is never cleared, so the bricks are drawn on top of the old shell text (login banner, ls output), rows land at the wrong places, and after exit the shell is left with leftover pieces. The pty checks passed because they only read the raw bytes. The TUI must take over the whole screen (clear it, or use the alternate screen), draw every row in the right place, and restore a clean shell on exit. Prove it in tmux from a screen full of text: tmux new-session -d -s ui -x 100 -y 40 'ls -la /; seq 30; exec bash', send the command, read `tmux capture-pane -p -t ui` and compare it row by row with the headless screenshot of the same frame; then the exit key must give a clean, working prompt.
