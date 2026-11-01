# nijii Home: hand-written vs generated (first pass, 2026-11-01)

**Before:** nijii's light-mode `home` golden (`spec/goldens/android/light/home.png` on
rust-port). It's the reference nijii's fidelity gate holds the hand-written app to, so it stands
in for the hand-written screen in this pass.

**After:** `examples/nijii-home` built by twinui, with the same data as nijii's `home` capture
state (Margaret Smith, one contact, no health notes). Captured on the API 36 emulator.

![golden vs twinui](golden-vs-twinui.png)

**Pixels changed** (status and navigation bars excluded): **10.7%**. The first run was 12.7%,
before the generator fixes below.

## Differences

| Difference | Kind | What it takes |
|---|---|---|
| Theme text styles named like built-ins (`headline`, `body`, `caption`) rendered as Material's | **generator bug, fixed** | theme.toml styles now take precedence |
| A rigid Card's contents filled the row (the 911 Script pill squeezed "Emergency Info" to one letter per line) | **generator bug, fixed** | children of a rigid Card, and rows inside it, keep their natural size |
| Emergency button and pill are wider than tall | **twinui couldn't express it, now can** | Card `padding_x` / `padding_y` |
| Vertical rhythm: nijii's header starts lower; its button and cards are taller, so everything below sits lower | acceptable (tuning) | spacing values in the example, not the generator |
| Pencil badge over the profile circle | twinui can't express it | overlays (a child pinned to a corner) |
| Letter spacing on "CARING FOR" | twinui can't express it | `tracking:` on Text and in theme text styles |
| Profile photo (a file path) | twinui can't express it | Image from a file path |
| Emergency button's sweep fill while a search runs (not in this state) | twinui can't express it | a partial-width fill bound to a value |
| Per-second countdown (not in this state) | twinui can't express it | a timer hook (`every_second:`) |

## Not covered yet

- The hand-written rust-port app itself, run through ui-capture for its accessibility tree
  (this pass compares pixels against the golden only).
- Dark and large-text modes, and the `home-emergency-active` state.
