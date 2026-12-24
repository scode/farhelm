# A recipe or sandbox with one CPU is listed as "1 CPUs"

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A user with a recipe sized at 1 CPU sees "1 CPUs" beside it when choosing a recipe for a new sandbox, and again in that
sandbox's details in Hosts. The creation question for the same recipe correctly says "1 CPU".

## Details

Bucket: `other`. Wording only.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-misc-1/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/environment_ui.rs:1088`.

`ProviderUi::recipe_listing` formats "{} CPUs · {} GB memory" with no singular (`environment_ui.rs:1086-1088`). The
Hosts details line does the same at `crates/gui/farhelm-gui/src/hosts/identity/phase.rs:352-355`. `CreationSummary::new`
chooses CPU or CPUs (`environment_ui.rs:358`), as does the helm's `setup_disclosure`
(`crates/farhelm-helm/src/environment/mod.rs:606`). `check_size` accepts 1 to 64 CPUs
(`crates/farhelm-proto/src/recipes.rs:872-874`), so the recipe editor can save size 1. Verify: read the two format
strings; the tests found by grep use 2 or 4 CPUs in these lines. Fix: one shared size wording that picks the unit, used
by both lines.

Confidence: confirmed by source, not observed running.
