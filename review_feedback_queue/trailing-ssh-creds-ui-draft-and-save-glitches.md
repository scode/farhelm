# SSH host credentials editor has four draft, redraw, pending-catalog, and stale-alert UI bugs

Reviewed commit: 6e9144dd037522f4da26912fff4900e2eba269d3

## TLDR

In Host settings' Credentials section: untouched drafts stay stale after a refused save (and an undecodable 200 reply
assumes disconnected); pushed updates that only change a base URL or match touched drafts skip redrawing Save
credentials; controls stay editable while the credential catalog is still loading or failed while Save stays busy; and
stale validation, refusal, or busy-key error alerts persist after edits or alternating failures. Note: `g06/l1` could
move to `highest` if a second client or CLI can later adopt a host or clear its credentials concurrently with an open
GUI.

## Details

Bucket: `other`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer records below are copied from the run's findings logs.

### HostCredentialsSection leaves untouched drafts stale after a refused save (and assumes disconnected on undecodable 200)

Reviewer record `g06/l1` (finding); location: crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:346-349,529-558
(commit 6e9144dd0).

**Reviewed commit**: 6e9144dd037522f4da26912fff4900e2eba269d3 **Suggested bucket**: other (Note: could move to `highest`
if a concurrent path outside this GUI window—e.g. a future CLI/agent or second client—can adopt the host or clear
credentials while Save credentials is in flight and gets refused, because retrying Save credentials sends a complete
replacement `SaveHostCredentials` and would silently re-send the stale untouched token onto the adopted/updated host. In
the shipped single-UI embedded-helm build, only this GUI sends `/api/hosts/{id}/credentials` and `/api/hosts/{id}/adopt`
and both share `OpKey::host`, so that highest route is not established in shipped code.) **Confidence**: confirmed
**TLDR**: If a host's stored credentials change on the helm while a Save credentials request is in flight and that save
is refused, any credential field the user did not touch stays stuck on its pre-save value instead of catching up to the
pushed state, and a retry would send the stale untouched value back as part of the complete replacement. **Details**:

- In `crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:346-349`, `HostCredentialsSection::pushed` returns early
  whenever `self.saving` is true so drafts on screen stay stable while a save is in flight.
- In `crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:529-558`, `HostCredentialsSection::settled` clears
  `self.saving = false` and sets `self.error` on `Outcome::Refused` (and does nothing on `Outcome::Accepted`), but never
  re-syncs untouched drafts from `session::current_store(cx)`.
- This diverges from `DraftInput::save` (`crates/gui/farhelm-gui/src/drafts.rs:323-325,345-347`), which explicitly calls
  `follow_after_refusal` after `Outcome::Refused` so an untouched draft takes up the latest pushed value ("saving it
  again must not send back a value someone else has since replaced"), and violates `R-67WK1` and `R-VJ0D4` ("a host push
  replaces the choices the user has not touched and keeps the ones they have").
- Additionally, on `Outcome::Done(body)` when `body` fails to deserialize as `SavedHostCredentials`
  (`credentials.rs:545`), the fallback hardcodes `connected = false` and `failure = None` instead of checking the
  store's `HostStateView`, which would report "Credentials saved; Farhelm sends them when this host connects" even for a
  connected host.
- **How to verify**: In a GPUI test in `crates/gui/farhelm-gui/src/hosts/settings/tests.rs`, touch only Claude Code,
  click Save credentials, push a `HostView` changing the untouched GitHub token while the PUT is in flight, reply
  400/409, and observe `drafted(cx).github_token_credential` still holding the stale pre-push value.
- **Fix**: After clearing `self.saving` in `settled` on `Outcome::Refused` (and `Outcome::Accepted`), look up
  `session::current_store(cx)` and call `self.pushed(&store, window, cx)`. For the `Outcome::Done(None)` fallback,
  derive `connected` from the store's `HostView::state`. **possible_cover**: none **proposed_drop**: none

### HostCredentialsSection::pushed skips redrawing Save credentials when a push only changes base_url or matches touched drafts

Reviewer record `g06/f5` (finding); location: crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:346-372,793-809
(commit 6e9144dd0).

**Reviewed commit**: 6e9144dd037522f4da26912fff4900e2eba269d3 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: When a host push updates stored credentials in a way that only changes an agent's base URL or matches choices
the user already selected, the Credentials section does not redraw, leaving the Save credentials button looking
clickable when there is nothing to save (or looking busy when there is). **Details**:

- In `crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:358-371`, `HostCredentialsSection::pushed` computes
  `changed` only from `self.github.follow(...)`, `fields.mode.follow(...)`, and `fields.token.follow(...)`, while
  `fields.url.follow(&draft.base_url, window, cx)` returns `()` and never sets `changed = true`.
- `HostCredentialsSection::pushed` then gates `cx.notify()` on `if changed`.
- However, `HostCredentialsSection::render` (lines 793-809) computes
  `let dirty = self.stored(cx).is_some_and(|stored| stored != self.drafted())` to control
  `.busy(self.saving || !self.catalog.is_loaded() || !dirty)` on **Save credentials**.
- Concrete failure routes:
  1. User picks `github = "ci-token"` (touched, `dirty = true`, Save credentials active). A host push arrives setting
     `stored.github_token_credential = Some("ci-token")`. `self.github.follow(...)` returns `false` (because
     `self.github` is touched), so `changed` is `false` and `cx.notify()` is skipped; Save credentials stays rendered as
     active (not busy) even though `stored == drafted()` and clicking it is a no-op.
  2. User has an untouched or touched endpoint where only `stored.claude.base_url` changes in the push:
     `fields.url.follow(...)` does not set `changed = true`, so `HostCredentialsSection` does not call `cx.notify()` to
     recompute `dirty` for Save credentials.
- **How to verify**: In `crates/gui/farhelm-gui/src/hosts/settings/tests.rs`, select `ci-token`, push `build-box` with
  `github_token_credential: Some("ci-token")`, and inspect the rendered busy state of `host-credentials-save` without
  clicking anything else.
- **Fix**: Call `cx.notify()` whenever the host's pushed `credentials` changed (or unconditionally after finding the
  host in `pushed`, since `HostSettingsDialog` only observes the store while open). **possible_cover**: none
  **proposed_drop**: none

### HostCredentialsSection lets users edit agent modes/URLs while catalog load is pending or failed, while Save credentials stays permanently busy

Reviewer record `g06/l2` (finding); location:
crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:468,644,666-674,809 (commit 6e9144dd0).

**Reviewed commit**: 6e9144dd037522f4da26912fff4900e2eba269d3 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: If loading the credential catalog fails or is slow when opening an SSH host's settings, the user can still
switch Claude Code or Codex to None or edit a base URL, but Save credentials ignores clicks with no explanation on the
button, and closing the dialog asks whether to discard those unsaved changes. **Details**:

- In `crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:468`, `HostCredentialsSection::save` returns early
  whenever `!self.catalog.is_loaded()`, and `render` (line 809) keeps the button
  `.busy(self.saving || !self.catalog.is_loaded() || !dirty)`.
- However, `agent_block` only gates the mode `RadioGroup` on `.disabled(self.saving)` (line 644), and the endpoint URL
  `TextInput`s are only set read-only during `self.saving` (lines 518, 532, 666-674). Only the token `Select` pickers
  are disabled while `!loaded` (`settings/named_credentials.rs:277`).
- Failure route: Open Host settings for an SSH host with a saved Claude/Codex endpoint while `GET /api/credentials`
  fails (or has not answered yet). Switch Claude Code to None (e.g., to stop delivering an endpoint) or edit the base
  URL. Neither change requires the catalog list, yet **Save credentials** is stuck busy and silently ignores clicks;
  pressing Close or Escape then triggers the "Discard credential changes?" confirmation (`unsaved(cx)` is true at line
  309).
- Contrast with `RecipeEditor::save` (`crates/gui/farhelm-gui/src/settings/recipes/editor.rs:512-540`), which does not
  block saving on `catalog.is_loaded()`, and `CheckoutField`
  (`crates/gui/farhelm-gui/src/settings/checkout_field.rs:322`), which locks its input read-only until loaded.
- **How to verify**: In `crates/gui/farhelm-gui/src/hosts/settings/tests.rs`, reply 500 to `GET /api/credentials` on
  opening `build-box`'s settings, switch Claude Code mode to API endpoint or None (or type a URL), observe `drafted(cx)`
  changes, clicking `host-credentials-save` sends nothing, and pressing Escape opens `DISCARD_TITLE`.
- **Fix**: Either allow `Save credentials` when `!self.catalog.is_loaded()` (matching `RecipeEditor::save`, since
  pickers are already disabled until loaded and the helm validates any retained token names), or disable the mode radios
  and set the URL inputs read-only until `self.catalog.is_loaded()`. **possible_cover**: none **proposed_drop**: none

### Stale validation/refusal and busy-key error alerts persist in HostCredentialsSection after edits or alternating failures

Reviewer record `g06/l3` (finding); location:
crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:477-524,553,561-582,708-732 (commit 6e9144dd0).

**Reviewed commit**: 6e9144dd037522f4da26912fff4900e2eba269d3 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: After a validation error (such as missing base URL) or a refused credential save in Host settings, reverting
the selection back to the saved state leaves the red error alert stuck on screen because Save credentials becomes
unclickable; similarly, alternating between a validation error and a busy-key refusal displays both alerts at the same
time. **Details**:

- In `crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:146`, `HostCredentialsSection` stores bare
  `error: Option<HostText>` instead of pairing the error with the draft snapshot as
  `settings/credentials/editor.rs:51,127-132` (`error: Option<(HostText, String)>`) and
  `settings/recipes/editor.rs:283,463-468` (`error: Option<(HostText, Draft)>`) do.
- `self.error` is only cleared in `save()` when a new request actually starts (`Ok(())` at line 515). Neither `pick()`
  (line 561), `choose_mode()` (line 575), URL text edits, nor `pushed()` clears `self.error`.
- **Failure route 1 (stuck error)**: On a host where Claude Code is None, switch Claude Code to API endpoint, leave base
  URL empty, and click Save credentials -> `host-credentials-error` displays "Claude Code API endpoint needs a base
  URL". Switch Claude Code back to None -> `dirty` is now `false` so Save credentials is busy/inactive, and the red
  error alert remains permanently displayed until the dialog is closed and reopened. The same happens after a helm
  refusal if the user reverts the selection back to stored.
- **Failure route 2 (two contradictory alerts at once)**: After `self.error` is set by `to_save()`, fix the URL and
  click Save credentials while another host save holds `OpKey::host`: `self.refused.record(SAVE, &started)` records the
  busy alert without clearing `self.error`, so both the obsolete validation error and the busy alert render
  simultaneously (lines 708-732). Conversely, if `self.refused` is set and the next Save fails client-side validation
  (`to_save()` returns `Err` at line 479), it returns early before clearing `self.refused`, showing both the validation
  error and the stale busy error.
- **How to verify**: In `crates/gui/farhelm-gui/src/hosts/settings/tests.rs`, select Claude API endpoint with blank URL,
  click Save credentials (see `host-credentials-error`), switch Claude back to None, and check
  `label(cx, "host-credentials-error")` is still `Some("Claude Code API endpoint needs a base URL")`.
- **Fix**: Pair `self.error` with the drafted `HostCredentialsView` snapshot (like `RecipeEditor::error`) so any edit
  hides a stale error, and clear `self.refused` on validation failure / clear `self.error` on `NotStarted::Busy`.
  **possible_cover**: none **proposed_drop**: none

### Triage notes

`g06/l1` is bucketed `other` per the established-route rule: in the shipped single-UI embedded-helm build, only this GUI
sends `/api/hosts/{id}/credentials` and `/api/hosts/{id}/adopt` and both share `OpKey::host`. If a CLI, agent, or second
UI can later adopt or clear host credentials concurrently, retrying Save credentials would silently overwrite those
changes with stale untouched drafts, moving `g06/l1` to `highest`.

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g06/l1` (finding, verified), group `g06-ssh-creds-gui`, findings log line 5
- `g06/f5` (finding, verified), group `g06-ssh-creds-gui`, findings log line 9
- `g06/l2` (finding, verified), group `g06-ssh-creds-gui`, findings log line 6
- `g06/l3` (finding, verified), group `g06-ssh-creds-gui`, findings log line 7
