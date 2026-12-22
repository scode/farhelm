# SnapshotBuild::button disables instead of staying busy-focusable while a build request is in flight

Reviewed commit: 251ee4a514e17cd31c4aae92d9e4ff2f0f3f137a

## TLDR

If a recipe's Tensorlake account or place availability drops in the brief window while a Build, Rebuild, or Retry
request is in flight (before the helm pushes the running build), the build button becomes disabled instead of staying
busy and focusable, dropping keyboard focus and its Tab stop.

## Details

Bucket: `other` (narrow timing window while a build POST is in flight; drops keyboard focus / Tab stop against
`R-7P3DR`, and in the launcher contradicts `SnapshotBuild::button`'s own rationale against shifting focus into a form
where Enter submits).

From the trailing review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..ee83080ac531a020e31579c8274936a4ec8ba21a` (run
`029acdd0-64be-4a03-9003-266b486426ca`, Antigravity CLI `agy -p`, `gemini-4-neon` at xhigh effort under
`persistent-review`). Source and contract analysis only.

### `.disabled(!self.enabled && !running)` omits `&& !in_flight`

Reviewer record `launcher-recipe-build/l5` (finding, closed from lead at log line 10); location:
`crates/gui/farhelm-gui/src/settings/recipes/build.rs:286-287` (commit `251ee4a514e17cd31c4aae92d9e4ff2f0f3f137a`, still
present at `ee83080ac531a020e31579c8274936a4ec8ba21a` and `649b5362b83a683d669e47dc7d139a506cf09eed`, line `287-288`
after `649b5362`).

- Reviewed commit: `251ee4a514e17cd31c4aae92d9e4ff2f0f3f137a` (still present at
  `ee83080ac531a020e31579c8274936a4ec8ba21a` and `649b5362b83a683d669e47dc7d139a506cf09eed`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: Source and contract analysis only; not executed in tests.

In `crates/gui/farhelm-gui/src/settings/recipes/build.rs:286-287` (at `ee83080ac531a020e31579c8274936a4ec8ba21a`):

```rust
.disabled(!self.enabled && !running)
.busy(in_flight || running)
```

In `Button::render` (`crates/gui/farhelm-gui/src/components/button.rs:1138-1149`), `let enabled = !self.disabled;`
controls both focusability and the busy key-swallowing handler (`if enabled && self.busy`). When `in_flight` is `true`
and `running` is still `false` (the `POST /api/tensorlake/recipes/{name}/build` request has not answered yet and no
`Building` push has arrived), if `self.enabled` flips to `false` (for example an intervening `RecipePlaces` push drops
the account row or marks it unavailable, or an account check becomes refused/unread), `.disabled(true)` overrides
`.busy(true)` and strips focusability.

This violates `R-7P3DR` ("While a save is in flight its Save button is busy, not disabled: it keeps focus and its Tab
position and ignores presses") and `SnapshotBuild::button`'s own doc rationale (`build.rs:253-255`: losing focus from
the build button in the launcher risks a second Enter reaching the launcher form).

How to verify: Start a recipe snapshot build (leaving `in_flight == true` and `running == false`), push `RecipePlaces`
marking the account unavailable before the HTTP reply returns, and check that `SnapshotBuild::button` renders disabled
and loses focus rather than staying busy-focusable.

Fix: Change `.disabled(!self.enabled && !running)` to `.disabled(!self.enabled && !running && !in_flight)`.

### Provenance

Trailing code review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..ee83080ac531a020e31579c8274936a4ec8ba21a` (run
`029acdd0-64be-4a03-9003-266b486426ca`), Antigravity CLI `agy -p` (`gemini-4-neon` at xhigh effort) under
`persistent-review`.

- `launcher-recipe-build/l5` (finding, closed from lead), group `launcher-recipe-build`, findings log line 10
