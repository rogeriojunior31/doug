# Journal

Overnight work, on branches (never pushed, never merged into `main` from here). Each entry: what
changed, why, how it was checked, and which game requests (`DOUG-PEDIDOS.md` in the game repo)
were handled.

## 2026-12-23, branch `night/2026-12-23`

Started from `main` at 0eb1b96 (overlap, flowing keys, overshoot and settle already on `main`).

- Springs on any joint: `joint ... loose=K spring=F,Z`. The fixed loose spring (2.4 Hz, .35) is
  the default, so every existing file draws the same bytes. Checked on the game fighter's heavy:
  hands at `loose=.5 spring=3,.4` and `loose=.4 spring=5,.5` part the two blades on the rise,
  the contact and the recovery; `torn` 0, pops 9 as before. Found: above about 5 Hz a 60 ms frame
  hides the lag. Regression: all checks passed.
- Game requests: `DOUG-PEDIDOS.md` not there yet.
