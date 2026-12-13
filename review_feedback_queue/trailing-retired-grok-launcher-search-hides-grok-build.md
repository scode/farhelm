# Typing 'grok' in Replace with or Clone of an old Grok session hides Grok Build 2.x

Reviewed commit: 65877eaec99edf83a8de31c8ac5019985cb8293a

## TLDR

When you click Replace with or Clone on an old Grok session and type `grok` into the focused launcher search box to
switch to Grok Build 2.x, search returns no results and tells you to enter a custom model ID in a model field that does
not exist.

## Details

Bucket: `high`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Bucket uncertainty: borderline between `high` and `other`. Kept in `high` under the unattended trailing-review rule
because it breaks the primary keyboard upgrade flow on Replace with and Clone of old Grok sessions (and also misroutes
bare `yolo`/`guarded` searches on retired harnesses to session names), though clicking the Grok Build 2.x chip or typing
`grok b` / `harness:grok` still works.

### Typing 'grok' in Replace with or Clone of an old Grok session hides Grok Build 2.x and shows a bogus 'No model matches' message

Reviewer record `grok-gui/f2` (finding, log line 2); location: `crates/gui/farhelm-gui/src/launcher/search.rs:608`.

Reviewed commit: 65877eaec99edf83a8de31c8ac5019985cb8293a Suggested bucket: high (borderline high/other: breaks the
primary keyboard upgrade path when repairing an old Grok session via Replace with or Clone, though clicking the Grok
Build 2.x chip or typing 'grok b' / 'harness:grok' still works) Confidence: confirmed Proposed drop: none Possible
cover: none TLDR: When a user follows Farhelm's guidance to click 'Replace with…' or 'Clone' on an old Grok session and
types 'grok' into the focused launcher search box to switch to Grok Build 2.x, search returns no matches at all and
tells the user to enter a custom model ID in a model field that does not exist. Details: Opening Clone or Replace with
on an old Grok session opens the launcher on the Agent tab with `draft.agent.harness == Some(LaunchHarness::Grok)`
(retired) and focus in the command/search field (R-E3V4R). The form hides the retired agent's model/effort/permission
controls (`crates/gui/farhelm-gui/src/launcher/view.rs:2156-2173`) and instructs the user to choose another agent. In
`crates/gui/farhelm-gui/src/launcher/search.rs:608-627`, commit 65877eaec99edf83a8de31c8ac5019985cb8293a updated
`colliding_harness` so `grok` matches `LaunchHarness::GrokBuild`'s first word, but line 608 computes
`let harness = inputs.harness.filter(|_| agent_tab);` without excluding retired harnesses (`!h.is_retired()`), and line
609 computes `agent_without_harness = agent_tab && inputs.harness.is_none()`. When `inputs.harness` is
`Some(LaunchHarness::Grok)` (or `Some(LaunchHarness::Cursor)`), typing `grok` hits `match (colliding_harness, harness)`
-> `(Some(_), Some(_)) => (Scope::Model, None)` at lines 624-627. Because `scope` becomes `Scope::Model`,
`any(Scope::Harness)` is false (hiding `Harness: Grok Build 2.x`), `catalog` filtering at line 717 finds zero models
offered by the retired harness, and `empty_message(Scope::Model, ...)` at line 956 displays
`No model matches; enter a custom model ID in the model field` even though no model field is shown. The same root cause
also affects bare permission/effort words while a retired harness is loaded in the draft: `SearchPermission::offered_by`
returns false for retired harnesses (`search.rs:197`), while `agent_without_harness` is false (`search.rs:609`), so
typing `yolo` or `guarded` falls through line 854 to `Set session name: yolo` / `Set session name: guarded` instead of
offering permissions or asking for a harness first (R-6HS4Y / R-PZ31S). How to verify: call `search()` with
`Inputs { query: "grok", tab: Tab::Agent, harness: Some(LaunchHarness::Grok), .. }` and inspect `Results::rows` (empty)
and `Results::message` (`No model matches; enter a custom model ID in the model field`). Fix: treat a retired harness on
the Agent tab as no active harness for search scoping
(`let harness = inputs.harness.filter(|h| agent_tab && !h.is_retired());` and
`let agent_without_harness = agent_tab && harness.is_none();`), and add unit tests in `search_tests.rs` for searching
`grok`, models, and permissions while a retired `LaunchHarness::Grok` or `LaunchHarness::Cursor` is prefilled.

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `grok-gui/f2` (finding), group `grok-gui`, findings log line 2
