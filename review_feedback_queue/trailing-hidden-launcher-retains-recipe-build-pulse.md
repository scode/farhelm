# Hidden launcher retains recipe-build pulse ticker while pending or behind a failed-launch notice

Reviewed commit: 251ee4a514e17cd31c4aae92d9e4ff2f0f3f137a

## TLDR

If the user starts a session from New sandbox while another unbuilt recipe's snapshot is building, the hidden launcher
keeps Farhelm's animation timer awake continuously until the launch finishes or the launcher reopens — even after the
snapshot build finishes and even while the window is inactive — or indefinitely if the launch fails after the user moved
on and the launcher waits behind the failed-launch notice.

## Details

Bucket: `other` (unnecessary background timer wakeups and off-screen notifications while the launcher entity is hidden;
no data loss or direct UX failure).

From the trailing review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..f7c380967876199507cee652fc7ab56e9749c3ba` (run
`5ab26c2e-9d4a-43fe-8c54-90e3c1af472c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `Launcher::recipe_builds.pulse` is not dropped when hiding the launcher layer

Reviewer record `launcher-recipe-build/f1` (finding, log line 1); location:
`crates/gui/farhelm-gui/src/launcher/view/recipe_build.rs:162-166` and
`crates/gui/farhelm-gui/src/launcher/view.rs:1704-1710,3426-3428` (commit `251ee4a514e17cd31c4aae92d9e4ff2f0f3f137a`,
also present at tip `f7c380967876199507cee652fc7ab56e9749c3ba`).

- Reviewed commit: `251ee4a514e17cd31c4aae92d9e4ff2f0f3f137a` (also present at
  `f7c380967876199507cee652fc7ab56e9749c3ba`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: Source and contract analysis only; not executed in tests.

In `crates/gui/farhelm-gui/src/launcher/view/recipe_build.rs:162-166`, `Launcher::recipe_builds` acquires
`self.recipe_builds.pulse = Some(ticker::pulse(window, cx))` during `Render` whenever any drawn recipe row is building
in an active window. When the user submits a launch (`launcher/view.rs:1704-1710`) or begins waking a host
(`launcher/view.rs:3426-3428`), `launch::start` retains a strong `Entity<Launcher>` in `LaunchSlot::held`
(`launcher/launch.rs:101`) while `layers::close` hides the launcher's layer.

Neither hide path clears `self.recipe_builds.pulse`. Because `Launcher::render` does not run while the layer is hidden,
`self.recipe_builds.pulse` remains `Some(...)` for the entire pending launch — or indefinitely if the launch fails after
the user moved on and the held launcher waits behind `Notice::LaunchNotStarted`. Per
`crates/gui/farhelm-gui/src/ticker.rs:306-310` (`Pulsing` contract, `R-YHQG8`), holding a `Pulsing` handle while not
drawing a pulsing mark or while the window is inactive keeps the tick loop running for nothing and notifies the
off-screen entity on every pulse step. Compare `Settings → Recipes`, which explicitly clears its `pulse` handle in
`Recipes::hidden` (`crates/gui/farhelm-gui/src/settings/recipes.rs`).

How to verify: Start a recipe snapshot build in the launcher, submit a launch for a ready recipe so `LaunchSlot::held`
retains the hidden `Launcher` entity, and observe that `launcher.recipe_builds.pulse` stays `Some(...)` and the ticker
remains active after the launcher layer closes and after the build finishes.

Fix: Drop `self.recipe_builds.pulse` (for example via a `self.recipe_builds.hide()` helper) whenever the launcher closes
its layer to hide in `Launcher::submit` (`view.rs:1707`) and `start_wake` (`view.rs:3426`), and in `cancel`
(`view.rs:1759`) / `save.rs:121` for symmetry.

### Provenance

Trailing code review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..f7c380967876199507cee652fc7ab56e9749c3ba` (run
`5ab26c2e-9d4a-43fe-8c54-90e3c1af472c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `launcher-recipe-build/f1` (finding), group `launcher-recipe-build`, findings log line 1
