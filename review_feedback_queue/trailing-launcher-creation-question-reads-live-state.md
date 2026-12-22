# Launcher creation question reads live Recipes and RecipePlaces at press time

Reviewed commit: 73f95d5493754e46e50e5b40bb340789f10edbe7

## TLDR

When the user clicks Launch or presses Enter in New sandbox (or answers the inline hook setup question to launch), the
launcher decides whether to skip confirmation and what recipe size is being launched from the live store at handler time
instead of the presented frame. With "Create Tensorlake sandboxes without asking" enabled, a recipe size increase pushed
just before a click or during GPUI's dirty-frame redraw before Enter silently creates a larger billed sandbox than the
user saw on screen (borderline `highest`/`high`).

## Details

Bucket: `highest` (borderline `highest`/`high`, recorded in the higher bucket under the unattended bucketing rule in
`review_feedback_queue/.agents/trailing-review.md`, "Unattended by default"). What keeps it in `highest`: this is a
direct `R-DT3YT`/`R-TS3VJ` live-state handler violation on a billed cloud-creation skip path that can authorize and
create a much larger billed sandbox than the user saw on the pressed frame. What would move it down to `high`: it
requires "Create Tensorlake sandboxes without asking" to be enabled plus a concurrent recipe edit during the press or
dirty-redraw window, and no user data or credentials are lost.

From the trailing review of `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc` (run
`6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `hold_for_creation_question` and `hook_question::continue_launch` read live store collections

Reviewer record `env-create-consent/f4` (finding, log line 4); location:
`crates/gui/farhelm-gui/src/launcher/view/sandbox_question.rs:84-150`.

- Reviewed commit: `73f95d5493754e46e50e5b40bb340789f10edbe7`
- Suggested bucket: `highest` (borderline `highest`/`high`)
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `R-H5QV0` and `R-EPZTY` specify that a launcher skip sends no confirmed size on the wire, but neither
  accepts deciding a skip from live unpresented GUI state against `R-DT3YT`/`R-TS3VJ`
- Caveats: When `create_without_asking` is off, `hold_for_creation_question` opens the inline confirmation prompt, which
  freezes `SandboxAsk` (including `words.scope`) and checks `when_shown` on its own answers, so the unconfirmed-size
  bypass applies on the skip path (and the live read can also open a confirmation for a newly pushed size without
  refusing the stale press first).

In `crates/gui/farhelm-gui/src/launcher/view.rs:3215-3245` (`launcher-launch` `on_click`) and `view.rs:1460-1470`
(`press_current`), the launcher captures `ShownAction` snapshots only for the default folder (`default_folder_frame`)
and Replace/Restart source consent (`source_frame`). It does not snapshot the drawn recipe size
(`RecipeView::applicable_size()`) or `CreationProposal` (`skip_authorized`, `scope`).

`Launcher::hold_for_creation_question` (`crates/gui/farhelm-gui/src/launcher/view/sandbox_question.rs:84-150`) reads
live `self.store.read(cx).collections()` for both `Collection::RecipePlaces` (`proposal`) and `Collection::Recipes`
(`size`), builds `expected`, checks `proposal.scope != expected`, and checks `proposal.skip_authorized` against
`self.account.settings()`. If both collections update a recipe from e.g. 2 CPUs to 64 CPUs right before the click
handler runs or during GPUI's dirty-frame redraw before Enter (`R-TS3VJ`), `hold_for_creation_question` sees
`proposal.scope == expected` and `skip_authorized == true`, returns `false` without asking, and submits an unconfirmed
`POST /api/environment-sessions` that the helm admits at the new 64-CPU size. The same live-state read runs when
`hook_question.rs:334-349` (`continue_launch`) resumes a New sandbox launch, because
`HookDestination::Disposable(LaunchTarget)` (`hook_question.rs:47`) freezes only the recipe name and place.

This violates `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`, `R-DT3YT` ("The same rule (act on what was shown) starts
at the control that asks the question or sends the request directly, not at the question alone. Its handlers carry the
drawn session key, row, skip preference and the parts of the environment's state that determine the command") and
`R-TS3VJ`.

How to verify: Inspect `crates/gui/farhelm-gui/src/launcher/view/sandbox_question.rs:66-152`,
`crates/gui/farhelm-gui/src/launcher/view.rs:1460-1470,1655-1666,3215-3245`, and
`crates/gui/farhelm-gui/src/launcher/view/hook_question.rs:45-58,334-349`.

Fix: Capture a `ShownAction` snapshot of the drawn environment creation state (recipe `CreationScope` and
`skip_authorized` from the presented frame, admitted via `prompt::when_shown`) on `Launcher` and carry it through the
Launch click handler, Enter handler, and `HookDestination::Disposable`, refusing or re-asking when live `proposal` or
`size` no longer matches what was presented.

### Provenance

Trailing code review of `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc` (run
`6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `env-create-consent/f4` (finding), group `env-create-consent`, findings log line 4
