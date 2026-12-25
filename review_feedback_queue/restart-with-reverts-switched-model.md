# Restart with silently goes back to the model from before the user's /model switch

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user starts Antigravity (Farhelm) on one model and later switches to another with /model. They open "Restart with…"
only to change permissions. The form shows the first model, with nothing to say that the session is now on another one.
After the restart the conversation is back on the first model. A plain Restart would have kept the switched model. A
user who opens the form to return to the first model finds it already selected and the Restart button inactive because
nothing has changed.

## Details

`LaunchDraft::restart_with` (`crates/gui/farhelm-gui/src/launcher/draft.rs:607-633`) fills the form from the stored
launch. The "Changed" marks (`crates/gui/farhelm-gui/src/launcher/view/changed.rs`) compare with that same launch, so
they cannot show the difference. On submit the supervisor stores the edited launch and clears the saved choices
(`crates/farhelm-supervisor/src/store.rs:5305-5311`). For a plain Restart the next branch keeps them, and fails if it
can't read them, because "falling back to launch settings could silently switch models".

The help of Reset choices says "Restore the session's current settings"
(`crates/gui/farhelm-gui/src/launcher/view.rs:3278`), which isn't what it restores in this case. The documentation says
both things: `website/src/content/docs/docs/using/stop-restart-resume.mdx` line 80 says that the dialog starts with the
session's current settings, and line 210 says its original launch settings.

To verify, read those places. Nothing was run. A fix either fills the form with the running choices or says beside Model
and Effort what the session uses now and what the restart will use, and counts that difference as a change so that
Restart becomes active.

The bucket is `high` because the form shows an outdated model as the session's own and undoes a deliberate choice in
ordinary use. It affects only agents that Farhelm runs directly.

Possible cover: R-RXD4A says that the form shows launch settings "rather than mid-session `/model` or `/effort`
choices", and R-QHC43 says that submitting clears them. Neither gives a reason or says that leaving the user uninformed
is accepted.

Confidence: confirmed from source, not run. Suggested bucket: `high`. This came from the whole-product user-experience
review at the reviewed commit. The problem is still in the source on main as of 2026-12-24.

The choice made during the session is stored on the host and is not part of the session listing, so the app has nothing
to show until the listing carries it. The host clears the choice on every Restart with
(`crates/farhelm-supervisor/src/service/core/direct_agents.rs:3653-3668`). After the restart, only the small strip under
the editor shows the old model.
